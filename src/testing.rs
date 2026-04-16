#![cfg(test)]

use crate::{
    context::{BinaryContext, Section},
    instr::DecodedInstruction,
    types::Address,
};
use anyhow::Result;

/// Mock context for testing predicates without a real PE file
pub struct MockContext {
    image_base: Address,
    sections: Vec<Section>,
}

impl MockContext {
    pub fn new() -> Self {
        Self {
            image_base: Address(0x140000000),
            sections: Vec::new(),
        }
    }

    /// Add a section for testing
    pub fn with_section(mut self, section: Section) -> Self {
        self.sections.push(section);
        self
    }

    /// Create a default .text section with bytes
    pub fn with_text_bytes(bytes: Vec<u8>, start_va: u64) -> Self {
        let section = Section {
            name: ".text".into(),
            kind: crate::misc::SectionKind::Text,
            start_va: Address(start_va),
            end_va: Address(start_va + bytes.len() as u64),
            size: bytes.len() as u64,
            pointer_to_raw_data: 0,
            bytes,
        };
        Self::new().with_section(section)
    }
}

impl Default for MockContext {
    fn default() -> Self {
        Self::new()
    }
}

impl BinaryContext for MockContext {
    fn image_base(&self) -> Address {
        self.image_base
    }

    fn sections(&self) -> &[Section] {
        &self.sections
    }

    fn find_section(&self, addr: Address) -> Option<&Section> {
        self.sections.iter().find(|s| s.contains(addr))
    }

    fn get_bytes(&self, addr: Address, len: usize) -> Result<&[u8]> {
        let section = self.find_section(addr)
            .ok_or_else(|| anyhow::anyhow!("Address {} not in any section", addr))?;
        
        let offset = (addr - section.start_va) as usize;
        
        if offset + len > section.bytes.len() {
            anyhow::bail!("Not enough bytes at address {}", addr);
        }
        
        Ok(&section.bytes[offset..offset + len])
    }

    fn get_instruction(&self, addr: Address) -> Result<DecodedInstruction> {
        let bytes = self.get_bytes(addr, 15)?; // Max x86/x64 instruction size
        DecodedInstruction::from_bytes(bytes, addr)
    }

    fn va_to_file_offset(&self, addr: Address) -> Result<u64> {
        let section = self.find_section(addr)
            .ok_or_else(|| anyhow::anyhow!("Address {} not in any section", addr))?;
        
        let offset = addr - section.start_va;
        Ok(section.pointer_to_raw_data + offset)
    }

    fn update_bytes(&mut self, file_offset: u64, bytes: &[u8]) -> Result<()> {
        // Find section containing this file offset
        for section in &mut self.sections {
            let start = section.pointer_to_raw_data;
            let end = start + section.size;
            
            if file_offset >= start && file_offset + bytes.len() as u64 <= end {
                let offset_in_section = (file_offset - start) as usize;
                let end_offset = offset_in_section + bytes.len();
                
                if end_offset <= section.bytes.len() {
                    section.bytes[offset_in_section..end_offset].copy_from_slice(bytes);
                    return Ok(());
                }
            }
        }
        
        anyhow::bail!("File offset {} not found in any section", file_offset)
    }
}

/// Helper to decode instruction bytes for testing
pub fn decode_instruction(bytes: &[u8], ip: u64) -> DecodedInstruction {
    use iced_x86::{Decoder, DecoderOptions};
    
    let mut decoder = Decoder::with_ip(64, bytes, ip, DecoderOptions::NONE);
    let instr = decoder.decode();
    DecodedInstruction {
        ip: Address(instr.ip()),
        len: instr.len(),
        instr,
    }
}

/// Helper to create a mock context with a string at a specific address
pub fn mock_context_with_string(va: u64, string: &str) -> MockContext {
    let bytes = string.as_bytes().to_vec();
    let section = Section {
        name: ".rdata".into(),
        kind: crate::misc::SectionKind::Rdata,
        start_va: Address(va),
        end_va: Address(va + bytes.len() as u64),
        size: bytes.len() as u64,
        pointer_to_raw_data: va, // Simplified: VA = file offset for testing
        bytes,
    };
    MockContext::new().with_section(section)
}