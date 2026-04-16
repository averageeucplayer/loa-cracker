use crate::{context::BinaryContext, instr::DecodedInstruction, predicates::Predicate};

pub struct TruePredicate;

impl TruePredicate {
    pub fn new() -> Box<Self> {
        Box::new(Self)
    }
}

impl Predicate for TruePredicate {
    fn matches(&self, _insn: &DecodedInstruction, _context: &dyn BinaryContext) -> bool {
        true
    }

    fn name(&self) -> &'static str {
        "true"
    }
}

pub struct FalsePredicate;

impl FalsePredicate {
    pub fn new() -> Box<Self> {
        Box::new(Self)
    }
}

impl Predicate for FalsePredicate {
    fn matches(&self, _insn: &DecodedInstruction, _context: &dyn BinaryContext) -> bool {
        false
    }

    fn name(&self) -> &'static str {
        "false"
    }
}