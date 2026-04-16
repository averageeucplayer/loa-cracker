mod basic;
mod value;
mod binary;

pub use basic::*;
pub use value::*;
pub use binary::*;

use crate::{context::BinaryContext, instr::DecodedInstruction};

pub trait Predicate {
    fn name(&self) -> &'static str;
    fn matches(&self, insn: &DecodedInstruction, context: &dyn BinaryContext) -> bool;
}
