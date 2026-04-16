use iced_x86::{Mnemonic, OpKind, Register};
use serde::{Deserialize, Serialize};
use log::*;
use crate::{context::{BinaryContext, PeContext}, instr::*, misc::SectionKind, mnemonic::AsmMnemonic, predicates::Predicate, types::Address};

pub struct InstructionClassPredicate(InstructionClass);

impl InstructionClassPredicate {
    pub fn new(class: InstructionClass) -> Box<Self> {
        Box::new(Self(class))
    }
}

impl Predicate for InstructionClassPredicate {
    fn matches(&self, insn: &DecodedInstruction, _context: &dyn BinaryContext) -> bool {
        match self.0 {
            InstructionClass::Lea => insn.is_lea(),
            InstructionClass::ConditionalJump => insn.is_conditional_jump(),
            InstructionClass::UnconditionalJump => insn.is_unconditional_jump(),
            InstructionClass::Call => insn.is_call(),
            InstructionClass::Return => insn.is_ret(),
            InstructionClass::Mov => insn.is_mov(),
            InstructionClass::Cmov => insn.is_cmov(),
            InstructionClass::Load => insn.is_load(),
            InstructionClass::Store => insn.is_store(),
            InstructionClass::Arithmetic => insn.is_arithmetic(),
            InstructionClass::Logic => insn.is_logic(),
            InstructionClass::Stack => insn.is_stack(),
            InstructionClass::Other => true,
        }
    }

    fn name(&self) -> &'static str {
        "instruction-class"
    }
}

pub struct InstrPredicate(AsmMnemonic);

impl InstrPredicate {
    pub fn new(mnemonic: AsmMnemonic) -> Box<Self> {
        Box::new(Self(mnemonic))
    }
}

impl Predicate for InstrPredicate {
    fn matches(&self, insn: &DecodedInstruction, context: &dyn BinaryContext) -> bool {
        self.0 == insn.mnemonic()
    }

    fn name(&self) -> &'static str {
        "instr"
    }
}

pub struct NotPredicate(Box<dyn Predicate>);

impl NotPredicate {
    pub fn new(inner: Box<dyn Predicate>) -> Self {
        Self(inner)
    }
}

impl Predicate for NotPredicate {
    fn matches(&self, insn: &DecodedInstruction, context: &dyn BinaryContext) -> bool {
        !self.0.matches(insn, context)
    }

    fn name(&self) -> &'static str {
        "not-predicate"
    }
}

pub struct AllPredicate(Vec<Box<dyn Predicate>>);

impl AllPredicate {
    pub fn new(preds: Vec<Box<dyn Predicate>>) -> Box<Self> {
        Box::new(Self(preds))
    }
}

impl Predicate for AllPredicate {
    fn matches(&self, insn: &DecodedInstruction, context: &dyn BinaryContext) -> bool {
        self.0.iter().all(|p| p.matches(insn, context))
    }

    fn name(&self) -> &'static str {
        "all"
    }
}

pub struct AnyPredicate(Vec<Box<dyn Predicate>>);

impl AnyPredicate {
    pub fn new(preds: Vec<Box<dyn Predicate>>) -> Box<Self> {
        Box::new(Self(preds))
    }
}

impl Predicate for AnyPredicate {
    fn matches(&self, insn: &DecodedInstruction, context: &dyn BinaryContext) -> bool {
        self.0.iter().any(|p| p.matches(insn, context))
    }

    fn name(&self) -> &'static str {
        "any"
    }
}

pub struct IsLea;

impl IsLea {
    pub fn new() -> Box<Self> {
        Box::new(Self)
    }
}

impl Predicate for IsLea {
    fn matches(&self, insn: &DecodedInstruction, context: &dyn BinaryContext) -> bool {
        insn.is_lea()
    }

    fn name(&self) -> &'static str {
        "is-lea"
    }
}

pub struct ContainsAddress(Address);

impl ContainsAddress {
    pub fn new(value: Address) -> Box<Self> {
        Box::new(Self(value))
    }
}

impl Predicate for ContainsAddress {
    fn matches(&self, insn: &DecodedInstruction, context: &dyn BinaryContext) -> bool {

        if let Some(target) = insn.rip_target() {
            if Address(target) == self.0 {
                return true;
            }
        }
        
        for i in 0..insn.instr.op_count() {
            if insn.instr.op_kind(i) == OpKind::Memory {
                let base = insn.instr.memory_base();
                let index = insn.instr.memory_index();
                
                if base == Register::None && index == Register::None {
                    let displacement = insn.instr.memory_displacement64();
                    if Address(displacement) == self.0 {
                        return true;
                    }
                }
            }
        }
        
        for i in 0..insn.instr.op_count() {
            if let Ok(imm) = insn.instr.try_immediate(i) {
                if Address(imm) == self.0 {
                    return true;
                }
            }
        }
        
        false
    }

    fn name(&self) -> &'static str {
        "contains-address"
    }
}

pub struct IsInRegionPredicate(SectionKind);

impl IsInRegionPredicate {
    pub fn new(kind: SectionKind) -> Box<Self> {
        Box::new(Self(kind))
    }
}

impl Predicate for IsInRegionPredicate {
    fn matches(&self, insn: &DecodedInstruction, context: &dyn BinaryContext) -> bool {

        let target = match insn.rip_target() {
            Some(target) => Address(target),
            None => return false,
        };

        match self.0 {
            SectionKind::Text => {
                context.text()
                    .map(|s| s.contains(target))
                    .unwrap_or(false)
            }

            SectionKind::Rdata => {
                context.rdata()
                    .map(|s| s.contains(target))
                    .unwrap_or(false)
            }

            SectionKind::Data => {
                context.data()
                    .map(|s| s.contains(target))
                    .unwrap_or(false)
            }
            SectionKind::Unknown => false,
        }
    }
    
    fn name(&self) -> &'static str {
        "is-in-region"
    }
}

pub struct IsConditionalJump;

impl IsConditionalJump {
    pub fn new() -> Box<Self> {
        Box::new(Self)
    }
}

impl Predicate for IsConditionalJump {
    fn matches(&self, insn: &DecodedInstruction, context: &dyn BinaryContext) -> bool {
        insn.is_conditional_jump()
    }

    fn name(&self) -> &'static str {
        "is-conditional-jump"
    }
}

#[cfg(test)]
mod tests {

    use crate::testing::MockContext;

    use super::*;

   #[test]
    fn test_contains_address_rip_relative() {
        // lea rax, [rip + 0x1234] (48 8D 05 34 12 00 00)
        let bytes = vec![0x48, 0x8D, 0x05, 0x34, 0x12, 0x00, 0x00];
        let ip = Address(0x140001000);
        let insn = DecodedInstruction::from_bytes(&bytes, ip).unwrap();
        
        // The target address = ip + instruction_len + displacement
        // instruction_len = 7 bytes, displacement = 0x1234
        let target_addr = Address(0x140001000 + 7 + 0x1234);
        
        let predicate = ContainsAddress::new(target_addr);
        let context = MockContext::new();
        
        assert!(predicate.matches(&insn, &context));
    }

    #[test]
    fn test_contains_address_absolute() {
        // mov rax, [0x12345678] (48 A1 78 56 34 12 00 00 00)
        let bytes = vec![0x48, 0x8B, 0x04, 0x25, 0x78, 0x56, 0x34, 0x12];
        let ip = Address(0x140001000);
        let insn = DecodedInstruction::from_bytes(&bytes, ip).unwrap();
        
        let predicate = ContainsAddress::new(Address(0x12345678));
        let context = MockContext::new();
        
        assert!(predicate.matches(&insn, &context));
    }
}