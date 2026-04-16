use anyhow::{Result, anyhow};
use iced_x86::*;
use serde::{Deserialize, Serialize};

use crate::{types::Address, utils::configure_formatter};

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
#[repr(u16)]
pub enum InstructionClass {
    ConditionalJump,
    UnconditionalJump,
    Call,
    Return,
    Lea,
    Mov,
    Cmov,
    Load,
    Store,
    Arithmetic,
    Logic,
    Stack,
    Other,
}

impl InstructionClass {
    pub fn from_decoded(insn: &DecodedInstruction) -> Self {
        let code = insn.code();

        match code {
            c if insn.is_conditional_jump() => Self::ConditionalJump,
            c if insn.is_unconditional_jump() => Self::UnconditionalJump,
            c if insn.is_call() => Self::Call,
            c if insn.is_ret() => Self::Return,
            c if insn.is_lea() => Self::Lea,
            c if insn.is_mov() => Self::Mov,
            c if insn.is_cmov() => Self::Cmov,
            _ => Self::Other,
        }
    }
}

#[derive(Debug, Clone)]
pub struct DecodedInstruction {
    pub instr: Instruction,
    pub ip: Address,
    pub len: usize,
}

impl DecodedInstruction {

    pub fn from_bytes(bytes: &[u8], addr: Address) -> Result<Self> {
        let mut decoder = Decoder::with_ip(
            64,
            bytes,
            addr.0,
            DecoderOptions::NONE,
        );
        let instr = decoder.decode();

        if instr.is_invalid() {
            let err = decoder.last_error();
            return Err(anyhow!("Could not decode instruction {:?}", err));
        }

        Ok(Self {
            instr,
            ip: Address(instr.ip()),
            len: instr.len(),
        })
    }

    pub fn asm(&self) -> String {
        let mut formatter = NasmFormatter::new();
        configure_formatter(&mut formatter);
        let mut asm = String::new();
        formatter.format(&self.instr, &mut asm);
        
        asm
    }

    pub fn get_memory_address(&self) -> Option<Address> {

        if let Some(target) = self.rip_target() {
            return Some(Address(target));
        }
        
        
        if self.instr.op_kind(0) == OpKind::Memory {
            let base = self.instr.memory_base();
            let index = self.instr.memory_index();
            
            if base == Register::None && index == Register::None {
                let displacement = self.instr.memory_displacement64();
                return Some(Address(displacement));
            }
        }
        
        None
    }
        
    pub fn is_load(&self) -> bool {
        let instr = &self.instr;

        if instr.op_count() < 2 {
            return false;
        }

        matches!(instr.op_kind(1), OpKind::Memory)
    }

    pub fn is_arithmetic(&self) -> bool {
        let code = self.instr.code();
        matches!(code,
            Code::Add_rm8_r8 | Code::Add_rm16_r16 | Code::Add_rm32_r32 | Code::Add_rm64_r64 |
            Code::Sub_rm8_r8 | Code::Sub_rm16_r16 | Code::Sub_rm32_r32 | Code::Sub_rm64_r64 |
            Code::Mul_rm8 | Code::Mul_rm16 | Code::Mul_rm32 | Code::Mul_rm64 |
            Code::Div_rm8 | Code::Div_rm16 | Code::Div_rm32 | Code::Div_rm64 |
            Code::Inc_rm8 | Code::Inc_rm16 | Code::Inc_rm32 | Code::Inc_rm64 |
            Code::Dec_rm8 | Code::Dec_rm16 | Code::Dec_rm32 | Code::Dec_rm64)
    }

    pub fn is_logic(&self) -> bool {  
        let code = self.instr.code();
        matches!(code,
            Code::And_rm8_r8 | Code::And_rm16_r16 | Code::And_rm32_r32 | Code::And_rm64_r64 |
            Code::Or_rm8_r8 | Code::Or_rm16_r16 | Code::Or_rm32_r32 | Code::Or_rm64_r64 |
            Code::Xor_rm8_r8 | Code::Xor_rm16_r16 | Code::Xor_rm32_r32 | Code::Xor_rm64_r64 |
            Code::Not_rm8 | Code::Not_rm16 | Code::Not_rm32 | Code::Not_rm64 |
            Code::Neg_rm8 | Code::Neg_rm16 | Code::Neg_rm32 | Code::Neg_rm64)
    }

    pub fn is_store(&self) -> bool {
        self.instr.op_count() >= 1 && matches!(self.instr.op_kind(0), OpKind::Memory)
    }

    pub fn mnemonic(&self) -> Mnemonic {
        self.instr.mnemonic()
    }

    pub fn code(&self) -> Code {
        self.instr.code()
    }

    pub fn is_mov(&self) -> bool {
        matches!(
            self.instr.mnemonic(),
            Mnemonic::Mov
        )
    }

    pub fn is_cmov(&self) -> bool {
        matches!(
            self.instr.mnemonic(),
            Mnemonic::Cmovb
            | Mnemonic::Cmovbe
            | Mnemonic::Cmovl
            | Mnemonic::Cmovle
            | Mnemonic::Cmovno
            | Mnemonic::Cmovnp
            | Mnemonic::Cmovns
            | Mnemonic::Cmovp
            | Mnemonic::Cmovs
            | Mnemonic::Cmova
        )
    }

    pub fn is_ret(&self) -> bool {
        let code = self.instr.code();
        matches!(code,
        Code::Retnd | Code::Retfw |
        Code::Retnd_imm16 | Code::Retfw_imm16 |
        Code::Retfd | Code::Retfd_imm16)
    }

    pub fn is_stack(&self) -> bool {
        let code = self.instr.code();
        matches!(code,
            Code::Push_r16 | Code::Push_r32 | Code::Push_r64 |
            Code::Push_imm16 | Code::Pushaw | Code::Pushad | Code::Pushfq |
            Code::Pop_r16 | Code::Pop_r32 | Code::Pop_r64 |
            Code::Pop_rm16 | Code::Pop_rm32 | Code::Pushfd | Code::Pushfq |
            Code::Pop_rm64 | Code::Popfd | Code::Popfq)
    }

    pub fn is_call(&self) -> bool {
        self.instr.is_call_near() || self.instr.is_call_far()
    }

    pub fn is_unconditional_jump(&self) -> bool {
        self.instr.is_jmp_short_or_near()
        || self.instr.is_jmp_far()
    }

    pub fn is_conditional_jump(&self) -> bool {
        let code: Code = self.instr.code();
        
        self.instr.is_jcc_short_or_near()
        || self.instr.is_jcx_short()
    }

    pub fn is_lea(&self) -> bool {
        let code: Code = self.instr.code();

        code == Code::Lea_r64_m
        || code == Code::Lea_r32_m
        || code == Code::Lea_r16_m
    }

    pub fn rip_target(&self) -> Option<u64> {
        if self.instr.is_ip_rel_memory_operand() {
            Some(self.instr.ip_rel_memory_address())
        } else {
            None
        }
    }

    pub fn to_nops(&self) -> Vec<u8> {
        let mut remaining = self.len;
        let mut out = Vec::with_capacity(remaining);

        const NOPS: [&[u8]; 9] = [
            &[0x90],
            &[0x66, 0x90],
            &[0x0F, 0x1F, 0x00],
            &[0x0F, 0x1F, 0x40, 0x00],
            &[0x0F, 0x1F, 0x44, 0x00, 0x00],
            &[0x66, 0x0F, 0x1F, 0x44, 0x00, 0x00],
            &[0x0F, 0x1F, 0x80, 0x00, 0x00, 0x00, 0x00],
            &[0x0F, 0x1F, 0x84, 0x00, 0x00, 0x00, 0x00, 0x00],
            &[0x66, 0x0F, 0x1F, 0x84, 0x00, 0x00, 0x00, 0x00, 0x00],
        ];

        while remaining > 0 {
            let size = remaining.min(9);
            let nop = NOPS[size - 1];
            out.extend_from_slice(nop);
            remaining -= nop.len();
        }

        out
    }

    pub fn inner(&self) -> &Instruction {
        &self.instr
    }
}