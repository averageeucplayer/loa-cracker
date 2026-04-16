use iced_x86::{Decoder, DecoderOptions, Instruction};
use log::debug;

use crate::{context::{BinaryContext, PeContext}, instr::DecodedInstruction, predicates::Predicate, types::{Address, CodeRegion}};

pub struct DecodeIter<'a> {
    decoder: Decoder<'a>,
}

impl<'a> DecodeIter<'a> {
    pub fn from_region(region: CodeRegion<'a>) -> Self {
        let decoder = Decoder::with_ip(
            64,
            region.bytes,
            region.va,
            DecoderOptions::NONE,
        );

        Self { decoder }
    }
}

impl<'a> Iterator for DecodeIter<'a> {
    type Item = DecodedInstruction;

    fn next(&mut self) -> Option<Self::Item> {
        if !self.decoder.can_decode() {
            return None;
        }

        let instr = self.decoder.decode();

        if instr.is_invalid() {
            return None;
        }

        Some(DecodedInstruction {
            ip: Address(instr.ip()),
            len: instr.len(),
            instr,
        })
    }
}

pub struct InsnCursor {
    insns: Vec<DecodedInstruction>,
    index: usize,
}

impl InsnCursor {
    pub fn from_vec(insns: Vec<DecodedInstruction>) -> Self {
        Self {
            insns,
            index: 0
        }
    }

    pub fn new(iter: DecodeIter) -> Self {
        Self {
            insns: iter.collect(),
            index: 0
        }
    }

    pub fn current(&self) -> Option<&DecodedInstruction> {
        self.insns.get(self.index)
    }

    pub fn next(&mut self) -> Option<&DecodedInstruction> {
        if self.index >= self.insns.len() {
            return None;
        }

        let ins = &self.insns[self.index];
        self.index += 1;
        Some(ins)
    }

    pub fn prev(&mut self) -> Option<&DecodedInstruction> {
        if self.index == 0 {
            return None;
        }

        self.index -= 1;
        Some(&self.insns[self.index])
    }

    pub fn forward_until(&mut self, pred: &dyn Predicate, context: &impl BinaryContext) -> Option<DecodedInstruction> {
        while let Some(insn) = self.current() {

            if pred.matches(insn, context) {
                return Some(insn.clone());
            }

            self.index += 1;
        }

        None
    }
    
    pub fn backward_until(&mut self, pred: &dyn Predicate, context: &dyn BinaryContext) -> Option<DecodedInstruction> {
        while let Some(insn) = self.current() {

            // debug!("Running predicate: {}", pred.name());
            if pred.matches(insn, context) {
                return Some(insn.clone());
            }

            if self.index == 0 {
                debug!("Reached the start of cursor");
                break;
            }

            self.index -= 1;
        }

        None
    }

    pub fn set_position(&mut self, index: usize) -> bool {
        if index < self.insns.len() {
            self.index = index;
            true
        } else {
            false
        }
    }
    
    pub fn position(&self) -> usize {
        self.index
    }
}