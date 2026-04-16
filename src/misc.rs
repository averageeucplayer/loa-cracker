use std::{path::{Path, PathBuf}};
use iced_x86::Code;
use log::*;
use anyhow::{Context, Result, anyhow};
use serde::{Deserialize, Serialize};

use crate::{config::*, context::PeContext, instr::DecodedInstruction, iter::InsnCursor, patcher::*, predicates::Predicate, types::Address, winapi::*};

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SectionKind {
    #[default]
    Unknown,
    Text,
    Rdata,
    Data,
}

impl SectionKind {
    pub fn from(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            ".text" | "text" => SectionKind::Text,
            ".rdata" | "rdata" => SectionKind::Rdata,
            ".data" | "data" => SectionKind::Data,
            _ => SectionKind::Unknown,
        }
    }
}

impl From<&str> for SectionKind {
    fn from(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            ".text" | "text" => SectionKind::Text,
            ".rdata" | "rdata" => SectionKind::Rdata,
            ".data" | "data" => SectionKind::Data,
            _ => SectionKind::Unknown,
        }
    }
}

impl AsRef<str> for SectionKind {
    fn as_ref(&self) -> &str {
        match self {
            SectionKind::Text => ".text",
            SectionKind::Rdata => ".rdata",
            SectionKind::Data => ".data",
            SectionKind::Unknown => "unknown",
        }
    }
}

pub struct ActionPlan {
    pub name: String,
    pub on_failure: FailureBehavior,
    pub on_success: SuccessBehavior, 
    pub steps: Vec<Step>,
}

pub struct PatchOp {
    pub target: PatchTarget,
    pub action: PatchAction,
}

pub struct PatternHit {
    pub start_addr_va: Address,
    pub offset: usize,
    pub len: usize,
}

impl PatternHit {
    pub fn to_zeros(&self) -> Vec<u8> {
        vec![0u8; self.len]
    }
}

pub enum Step {
    ForwardUntil(Box<dyn Predicate>),
    BackwardUntil(Box<dyn Predicate>),
    Patch(PatchOp),
}

pub enum PatchAction {
    NopFill,
    ByteFill(u8),
    Replace(Vec<u8>),
}