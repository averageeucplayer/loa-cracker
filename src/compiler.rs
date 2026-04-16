use std::path::PathBuf;

use anyhow::{anyhow, Result};
use log::debug;

use crate::{config::*, misc::*, patcher::PatcherImpl, predicates::*, program::*, types::Address, utils::parse_replace_bytes};

/// Compiles JSON Configuration into executable IR
///
/// # Example
/// ```no_run
/// let config = Configuration { ... };
/// let program = Compiler::new().compile(config)?;
/// ```
pub struct Compiler{ }

impl Compiler {
    pub fn new() -> Self {
        Self {}
    }

    pub fn compile(mut self, config: Configuration) -> Result<Program> {
        let mut actions = Vec::new();

        for action in config.actions {
            debug!("Compiling action {}", action);
            actions.push(Self::compile_action(action)?);
        }

        Ok(Program {
            app_path: config.app_path,
            actions,
        })
    }

    pub fn compile_action(action: Action) -> Result<ActionPlan> {
        let mut steps = Vec::new();

        for step in action.steps {
            steps.push(Self::compile_step(step)?);
        }

        Ok(ActionPlan {
            name: action.name,
            on_failure: action.on_failure,
            on_success: action.on_success,
            steps,
        })
    }

    fn compile_step(step: StepSpec) -> Result<Step> {
        match step {
            StepSpec::StepForward(until) => Ok(Step::ForwardUntil(Self::compile_predicate(until))),
            StepSpec::StepBackward(until) => Ok(Step::BackwardUntil(Self::compile_predicate(until))),
            StepSpec::Patch(spec) => {
                Ok(Step::Patch(PatchOp {
                    target: spec.target,
                    action: Self::compile_patch(spec)?,
                }))
            }
        }
    }

    fn compile_patch(patch: PatchSpec) -> Result<PatchAction> {
        match patch.kind {
            PatchType::Nop => Ok(PatchAction::NopFill),

            PatchType::Fill => {
                match patch.value.as_deref() {
                    Some("nop") => Ok(PatchAction::NopFill),
                    Some(v) => {
                        // try parse byte or fallback
                        if let Ok(byte) = u8::from_str_radix(v, 16) {
                            Ok(PatchAction::ByteFill(byte))
                        } else {
                            Err(anyhow!("invalid patch value: {}", v))
                        }
                    }
                    None => Ok(PatchAction::NopFill),
                }
            }

            PatchType::Replace => {
                let value = patch.value
                    .ok_or_else(|| anyhow!("Replace requires a value"))?;
                
                let bytes = parse_replace_bytes(&value)?;
                Ok(PatchAction::Replace(bytes))
            }
            PatchType::Zero => todo!(),
        }
    }

    fn compile_predicate(predicate: PredicateSpec) -> Box<dyn Predicate> {
        match predicate {
            PredicateSpec::All(list) => {
                let preds = list.into_iter().map(Self::compile_predicate).collect();
                AllPredicate::new(preds)
            }

            PredicateSpec::Any(list) => {
                let preds = list.into_iter().map(Self::compile_predicate).collect();
                AnyPredicate::new(preds)
            }

            PredicateSpec::Instr(instr) => InstrPredicate::new(instr),
            PredicateSpec::InstrClass(instr_class) => InstructionClassPredicate::new(instr_class),
            PredicateSpec::MemRegion(mem_region) => IsInRegionPredicate::new(mem_region),
            PredicateSpec::Value(value) => ContainsValuePredicate::new(value),
            PredicateSpec::ValueAtAddress(value) => ValueAtAddressPredicate::new(value),
            PredicateSpec::StringAtAddress(value) => StringAtAddressPredicate::new(value),
            PredicateSpec::StringAtPointerAddress(value) => StringAtPointerAddressPredicate::new(value),
            PredicateSpec::True => TruePredicate::new(),
            PredicateSpec::False => FalsePredicate::new(),
        }
    }
}