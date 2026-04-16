use std::path::{Path, PathBuf};
use std::fmt;
use serde::{Deserialize, Serialize};
use tokio::fs;
use anyhow::{Context, Result};

use crate::{instr::InstructionClass, mnemonic::AsmMnemonic, misc::SectionKind, types::Address};

#[derive(Debug, Serialize, Deserialize)]
pub struct Configuration {
    pub app_path: PathBuf,
    pub actions: Vec<Action>,
}

impl Configuration {
    pub async fn load<R: AsRef<Path>>(path: R) -> Result<Self> {
        let buffer = fs::read(path).await?;
        Ok(serde_json::from_slice(&buffer).context("Could not deserialize config")?)
    }

    pub async fn save<R: AsRef<Path>>(&self, path: R) -> Result<()> {
        let contents = serde_json::to_vec_pretty(self)?;
        fs::write(path, contents).await?;
        
        Ok(())
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Action {
    pub name: String,
    pub on_failure: FailureBehavior,
    pub on_success: SuccessBehavior, 
    pub steps: Vec<StepSpec>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FailureBehavior {
    Stop,
    Skip,
    Retry(u8),
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SuccessBehavior {
    Continue,
    Repeat(Option<u8>),
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum StepSpec {
    StepForward(PredicateSpec),
    StepBackward(PredicateSpec),
    Patch(PatchSpec),
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PredicateSpec {
    True,
    False,
    All(Vec<PredicateSpec>),
    Any(Vec<PredicateSpec>),
    Instr(AsmMnemonic),
    InstrClass(InstructionClass),
    MemRegion(SectionKind),
    Value(String),
    ValueAtAddress(String),
    StringAtAddress(String),
    StringAtPointerAddress(String),
}

impl fmt::Display for PredicateSpec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PredicateSpec::True => write!(f, "true"),
            PredicateSpec::False => write!(f, "false"),
            PredicateSpec::All(preds) => write!(f, "({})", preds.iter().map(|p| format!("{}", p)).collect::<Vec<_>>().join(" & ")),
            PredicateSpec::Any(preds) => write!(f, "({})", preds.iter().map(|p| format!("{}", p)).collect::<Vec<_>>().join(" | ")),
            PredicateSpec::Instr(instr) => write!(f, "instr:{:?}", instr),
            PredicateSpec::InstrClass(class) => write!(f, "class:{:?}", class),
            PredicateSpec::MemRegion(region) => write!(f, "region:{:?}", region),
            PredicateSpec::Value(s) => write!(f, "value:\"{}\"", s),
            PredicateSpec::ValueAtAddress(s) => write!(f, "value@addr:\"{}\"", s),
            PredicateSpec::StringAtAddress(s) => write!(f, "string@addr:\"{}\"", s),
            PredicateSpec::StringAtPointerAddress(s) => write!(f, "string@ptr:\"{}\"", s),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchSpec {
    #[serde(rename = "type")]
    pub kind: PatchType,
    pub target: PatchTarget, 
    pub value: Option<String>,
}

#[derive(Debug, Default, Clone, Copy, Serialize, Deserialize)]
pub enum PatchTarget {
    #[default]
    Current,
    Absolute(u64),
    Relative(isize),
    StringAtCurrent
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PatchType {
    Nop,
    Fill,
    Replace,
    Zero,
}

impl fmt::Display for Action {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Action: {}", self.name)?;
        writeln!(f, "  on_failure: {}", self.on_failure)?;
        writeln!(f, "  on_success: {}", self.on_success)?;
        writeln!(f, "  steps: [")?;
        for step in &self.steps {
            writeln!(f, "    {}", step)?;
        }
        write!(f, "  ]")
    }
}

impl fmt::Display for FailureBehavior {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FailureBehavior::Stop => write!(f, "stop"),
            FailureBehavior::Skip => write!(f, "skip"),
            FailureBehavior::Retry(n) => write!(f, "retry({})", n),
        }
    }
}

impl fmt::Display for SuccessBehavior {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SuccessBehavior::Continue => write!(f, "continue"),
            SuccessBehavior::Repeat(None) => write!(f, "repeat"),
            SuccessBehavior::Repeat(Some(n)) => write!(f, "repeat({})", n),
        }
    }
}

impl fmt::Display for StepSpec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StepSpec::StepForward(pred) => write!(f, "StepForward({})", pred),
            StepSpec::StepBackward(pred) => write!(f, "StepBackward({})", pred),
            StepSpec::Patch(spec) => write!(f, "Patch({:?})", spec),
        }
    }
}