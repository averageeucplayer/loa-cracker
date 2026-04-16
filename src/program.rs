use std::path::{Path, PathBuf};
use iced_x86::Code;
use log::*;
use anyhow::{Context, Result, anyhow};
use serde::{Deserialize, Serialize};

use crate::{config::Configuration, context::*, instr::DecodedInstruction, iter::InsnCursor, misc::*, patcher::*, types::Address, utils::*, winapi::*};
use crate::{config::*, misc::PatchAction, patcher::PatcherImpl, predicates::*};

pub struct Program {
    pub app_path: PathBuf,
    pub actions: Vec<ActionPlan>,
}

#[derive(Default)]
pub struct ExecutionSummary {
    pub actions_executed: usize,
    pub patches_applied: usize,
    pub instructions_found: usize,
    pub retries: usize,
}

impl Program {
    pub async fn run(mut self, mut patcher: &mut dyn PatcherImpl, mut context: impl BinaryContext) -> Result<ExecutionSummary> {
        
        let mut summary = ExecutionSummary::default();
        
        for action in &self.actions {
            info!("Executing action: {}", action.name);
            let result = Self::execute_action(action, &mut context, patcher, &mut summary).await;
            if let Err(err) = result {
                error!("Action '{}' failed: {}", action.name, err);
            }

            summary.actions_executed += 1;
        }
        
        info!("Finished - {} actions, {} patches applied", summary.actions_executed, summary.patches_applied);

        Ok(summary)
    }
    
    async fn execute_action(
        action: &ActionPlan,
        context: &mut impl BinaryContext,
        patcher: &mut dyn PatcherImpl,
        summary: &mut ExecutionSummary,
    ) -> Result<()> {
        let max_retries = match action.on_failure {
            FailureBehavior::Retry(n) => n as u32,
            _ => 0,
        };
        
        let max_repeats = match action.on_success {
            SuccessBehavior::Repeat(Some(n)) => n as u32,
            SuccessBehavior::Repeat(None) => 10,
            SuccessBehavior::Continue => 1,
        };
        
        let mut retry_count = 0;
        let mut repeat_count = 0;
        
        loop {
            let mut cursor = {
                let text = context.text().ok_or_else(|| anyhow!("No .text section found"))?;
                InsnCursor::new(text.decode())
            };
            
            let mut patches_in_this_run = 0;
            let mut step_failed = false;
            
            for step in &action.steps {
                match Self::execute_step(step, &mut cursor, context, patcher).await {
                    Ok(patches) => patches_in_this_run += patches,
                    Err(err) => {
                        warn!("Step failed: {}", err);
                        step_failed = true;
                        break;
                    }
                }
            }
            
            if step_failed {
                match action.on_failure {
                    FailureBehavior::Stop => anyhow::bail!("Action '{}' failed", action.name),
                    FailureBehavior::Skip => return Ok(()),
                    FailureBehavior::Retry(max) => {
                        retry_count += 1;
                        if retry_count > max as u32 {
                            anyhow::bail!("Action '{}' failed after {} retries", action.name, max);
                        }
                        warn!("Action '{}' failed, retry {}/{}", action.name, retry_count, max);
                        continue;
                    }
                }
            }
            
            summary.patches_applied += patches_in_this_run;
            
            match action.on_success {
                SuccessBehavior::Continue => return Ok(()),
                SuccessBehavior::Repeat(_) => {
                    if patches_in_this_run == 0 {
                        info!("Action '{}': no more patches to apply", action.name);
                        return Ok(());
                    }
                    repeat_count += 1;
                    if repeat_count >= max_repeats {
                        warn!("Action '{}' reached max repeats ({})", action.name, max_repeats);
                        return Ok(());
                    }
                    info!("Action '{}' repeated {}/{}", action.name, repeat_count, max_repeats);
                    continue;
                }
            }
        }
    }
    
    async fn execute_step(
        step: &Step,
        cursor: &mut InsnCursor,
        context: &mut impl BinaryContext,
        patcher: &mut dyn PatcherImpl,
    ) -> Result<usize> {
        match step {
            Step::ForwardUntil(pred) => {
                let found = cursor.forward_until(pred.as_ref(), context)
                    .ok_or_else(|| anyhow!("Forward search failed"))?;
                Ok(0)
            }
            
            Step::BackwardUntil(pred) => {
                let found = cursor.backward_until(pred.as_ref(), context)
                    .ok_or_else(|| anyhow!("Backward search failed"))?;
                Ok(0)
            }
            
            Step::Patch(patch_op) => {
                Self::apply_patch(patch_op, cursor, context, patcher).await?;
                Ok(1)
            }
        }
    }
    
    async fn apply_patch(
        patch_op: &PatchOp,
        cursor: &InsnCursor,
        context: &mut impl BinaryContext,
        patcher: &mut dyn PatcherImpl,
    ) -> Result<()> {
        let addr = Self::resolve_address(&patch_op.target, cursor)?;
        let file_offset = context.va_to_file_offset(addr)?;
        let current_insn = cursor.current()
            .ok_or_else(|| anyhow!("No instruction at current position"))?;
        
        match &patch_op.action {
            PatchAction::NopFill => {
                let nops = current_insn.to_nops();
                patcher.patch(file_offset, &nops).await?;
                context.update_bytes(file_offset, &nops)?;
                info!("NOP-filled at {}", addr);
            }
            PatchAction::ByteFill(byte) => {
                let fill = vec![*byte; current_insn.len];
                patcher.patch(file_offset, &fill).await?;
                context.update_bytes(file_offset, &fill)?;
                info!("Byte-filled at {} with {}", addr, &hex::encode(fill)[..10]);
            }
            PatchAction::Replace(items) => {
                patcher.patch(file_offset, items).await?;
                context.update_bytes(file_offset, items)?;
                info!("Replaced value {} at {}", &hex::encode(items)[..10], addr);
            }
        }
        Ok(())
    }
    
    fn resolve_address(target: &PatchTarget, cursor: &InsnCursor) -> Result<Address> {
        match target {
            PatchTarget::Current => {
                cursor.current()
                    .ok_or_else(|| anyhow!("No current instruction"))
                    .map(|insn| insn.ip)
            }
            PatchTarget::Absolute(offset) => Ok(Address(*offset)),
            PatchTarget::Relative(delta) => {
                let current = cursor.current()
                    .ok_or_else(|| anyhow!("No current instruction"))?;
                Ok(Address((current.ip.0 as isize + delta) as u64))
            }
            PatchTarget::StringAtCurrent => {
                  let current = cursor.current()
                    .ok_or_else(|| anyhow!("No current instruction"))?;
    
                current.get_memory_address()
                    .ok_or_else(|| anyhow!("No memory address referenced"))
            },
        }
    }
}