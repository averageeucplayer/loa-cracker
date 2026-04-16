use std::{ops::Add, path::Path};

use anyhow::*;
use iced_x86::{Code, Decoder, DecoderOptions, Formatter, Instruction, NasmFormatter};
use pelite::pe::{Pe, PeFile};
use tokio::fs;

use crate::{instr::DecodedInstruction, iter::DecodeIter, misc::PatternHit, misc::SectionKind, types::*, utils::configure_formatter};

pub trait BinaryContext {
    fn image_base(&self) -> Address;
    fn sections(&self) -> &[Section];
    fn find_section(&self, addr: Address) -> Option<&Section>;
    fn get_bytes(&self, addr: Address, len: usize) -> Result<&[u8]>;
    fn get_instruction(&self, addr: Address) -> Result<DecodedInstruction>;
    fn va_to_file_offset(&self, addr: Address) -> Result<u64>;
    fn update_bytes(&mut self, file_offset: u64, bytes: &[u8]) -> Result<()>;

    fn text(&self) -> Option<&Section> {
        self.sections().iter().find(|s| &*s.name == ".text")
    }
    
    fn rdata(&self) -> Option<&Section> {
        self.sections().iter().find(|s| &*s.name == ".rdata")
    }
    
    fn data(&self) -> Option<&Section> {
        self.sections().iter().find(|s| &*s.name == ".data")
    }
} 

pub struct PeContext {
    pub image_base: Address,
    pub sections: Vec<Section>,
}

impl PeContext {
    pub async fn new(app_path: &Path) -> Result<Self> {
        let bytes = fs::read(app_path).await?;
        let pe = PeFile::from_bytes(&bytes)?;
        let optional = pe.optional_header();

        let image_base = optional.ImageBase;
        let headers = pe.section_headers();
        let mut sections = Vec::new();

        for header in headers {
            let start_va = image_base + header.VirtualAddress as u64;
            let size = header.VirtualSize as u64;
            let end_va = start_va + size;

            let bytes = pe.get_section_bytes(header)?.to_vec();

            let name: Box<str> = {
                let bytes = header.name_bytes();
                str::from_utf8(bytes).map(Into::into).unwrap_or_else(|_| hex::encode(bytes)).into()
            };
            let kind = SectionKind::from(&name);

            sections.push(Section {
                name,
                kind,
                start_va: Address(start_va),
                end_va: Address(end_va),
                size,
                pointer_to_raw_data: header.PointerToRawData as u64,
                bytes,
            });
        }

        Ok(Self {
            image_base: Address(image_base),
            sections,
        })
    }

    pub fn get_instruction(&self, addr: Address) -> Result<DecodedInstruction> {
        
        let section = self
            .find_section(addr)
            .context(format!("Address {} not inside any section", addr))?;

        let offset = section.va_to_offset(addr)? as usize;

        if offset >= section.bytes.len() {
            return Err(anyhow!(
                "Offset out of bounds: {:X} (section size {:X})",
                offset,
                section.bytes.len()
            ));
        }

        let bytes = &section.bytes[offset..];
        let mut decoder = Decoder::with_ip(
            64,
            bytes,
            addr.0,
            DecoderOptions::NONE,
        );

        let instruction = decoder.decode();

        if instruction.is_invalid() {
            return Err(anyhow!(
                "Invalid instruction at {}: {:?}",
                addr,
                decoder.last_error()
            ));
        }

        Ok(DecodedInstruction {
            ip: Address(instruction.ip()),
            len: instruction.len(),
            instr: instruction,
        })
    }

    pub fn rdata(&self) -> Option<&Section> {
        self.sections.iter().find(|s| &*s.name == ".rdata")
    }

    pub fn data(&self) -> Option<&Section> {
        self.sections.iter().find(|s| &*s.name == ".data")
    }

    pub fn text(&self) -> Option<&Section> {
        self.sections.iter().find(|s| &*s.name == ".text")
    }

    pub fn find_section(&self, addr: Address) -> Option<&Section> {
        self.sections
            .iter()
            .find(|s| addr >= s.start_va && addr < s.end_va)
    }

    pub fn va_to_file_offset(&self, addr: Address) -> Result<u64> {
        let section = self
            .find_section(addr)
            .context("Address not inside any section")?;

        let offset = section.va_to_offset(addr)?;
        Ok(section.pointer_to_raw_data + offset)
    }

    pub fn rva_to_file_offset(&self, rva: u64) -> Result<u64> {
        let va = Address(self.image_base.0 + rva);
        self.va_to_file_offset(va)
    }
}

pub struct Section {
    pub name: Box<str>,
    pub kind: SectionKind,
    pub start_va: Address,
    pub end_va: Address,
    pub size: u64,
    pub pointer_to_raw_data: u64,
    pub bytes: Vec<u8>,
}

impl Section {
    pub fn contains(&self, addr: Address) -> bool {
        addr >= self.start_va && addr < self.end_va
    }

    pub fn decode(&self) -> DecodeIter<'_> {
        DecodeIter::from_region(CodeRegion {
            bytes: &self.bytes,
            va: self.start_va.0,
        })
    }

    pub fn va_to_offset(&self, addr: Address) -> Result<u64> {
        if !self.contains(addr) {
            return Err(anyhow!("Address {} not in section", addr));
        }

        Ok(addr - self.start_va)
    }

    pub fn find_pattern(&self, needle: &str) -> Vec<PatternHit> {
        let needle = needle.as_bytes();
        let mut out = Vec::new();

        if needle.is_empty() || needle.len() > self.bytes.len() {
            return out;
        }

        for offset in self.bytes
            .windows(needle.len())
            .enumerate()
            .filter_map(|(i, w)| (w == needle).then_some(i))
        {
            let start_addr_va = Address(self.start_va.0 + offset as u64);

            out.push(PatternHit {
                start_addr_va,
                offset,
                len: needle.len(),
            });
        }

        out
    }
}


impl BinaryContext for PeContext {
    fn image_base(&self) -> Address {
        self.image_base
    }
    
    fn sections(&self) -> &[Section] {
        &self.sections
    }
    
    fn find_section(&self, addr: Address) -> Option<&Section> {
        self.sections.iter().find(|s| addr >= s.start_va && addr < s.end_va)
    }
    
    fn get_bytes(&self, addr: Address, len: usize) -> Result<&[u8]> {
        let section = self.find_section(addr)
            .ok_or_else(|| anyhow!("Address {} not in any section", addr))?;
        let offset = section.va_to_offset(addr)? as usize;
        
        if offset + len > section.bytes.len() {
            return Err(anyhow!("Not enough bytes at address {} (need {})", addr, len));
        }
        
        Ok(&section.bytes[offset..offset + len])
    }
    
    fn get_instruction(&self, addr: Address) -> Result<DecodedInstruction> {
        let section = self.find_section(addr)
            .ok_or_else(|| anyhow!("Address {} not inside any section", addr))?;
        let offset = section.va_to_offset(addr)? as usize;
        
        let bytes = &section.bytes[offset..];
        let mut decoder = Decoder::with_ip(64, bytes, addr.0, DecoderOptions::NONE);
        let instruction = decoder.decode();
        
        if instruction.is_invalid() {
            return Err(anyhow!("Invalid instruction at {}: {:?}", addr, decoder.last_error()));
        }
        
        Ok(DecodedInstruction {
            ip: Address(instruction.ip()),
            len: instruction.len(),
            instr: instruction,
        })
    }
    
    fn va_to_file_offset(&self, addr: Address) -> Result<u64> {
        let section = self.find_section(addr)
            .context("Address not inside any section")?;
        let offset = section.va_to_offset(addr)?;
        Ok(section.pointer_to_raw_data + offset)
    }
    
    fn update_bytes(&mut self, file_offset: u64, bytes: &[u8]) -> Result<()> {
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
        
        Err(anyhow!("File offset {} not found in any section", file_offset))
    }
}


