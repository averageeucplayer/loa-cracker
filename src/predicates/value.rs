use crate::{context::BinaryContext, instr::DecodedInstruction, predicates::Predicate, types::Address};


pub struct ValueAtAddressPredicate(String);

impl ValueAtAddressPredicate {
    pub fn new(value: String) -> Box<Self> {
        Box::new(Self(value))
    }
}

impl Predicate for ValueAtAddressPredicate {
    fn matches(&self, insn: &DecodedInstruction, context: &dyn BinaryContext) -> bool {
        let mem_addr = match insn.get_memory_address() {
            Some(addr) => addr,
            None => return false,
        };
        
        let section = match context.find_section(mem_addr) {
            Some(s) => s,
            None => return false,
        };

        let offset = match section.va_to_offset(mem_addr) {
            Ok(o) => o as usize,
            Err(_) => return false,
        };

        let expected = parse_value(&self.0);
        
        match expected {
            ParsedValue::Byte(b) => {
                if offset + 1 > section.bytes.len() { return false; }
                section.bytes[offset] == b
            }
            ParsedValue::Word(w) => {
                if offset + 2 > section.bytes.len() { return false; }
                u16::from_le_bytes([section.bytes[offset], section.bytes[offset + 1]]) == w
            }
            ParsedValue::Dword(d) => {
                if offset + 4 > section.bytes.len() { return false; }
                u32::from_le_bytes([
                    section.bytes[offset], section.bytes[offset + 1],
                    section.bytes[offset + 2], section.bytes[offset + 3]
                ]) == d
            }
            ParsedValue::Qword(q) => {
                if offset + 8 > section.bytes.len() { return false; }
                u64::from_le_bytes([
                    section.bytes[offset], section.bytes[offset + 1],
                    section.bytes[offset + 2], section.bytes[offset + 3],
                    section.bytes[offset + 4], section.bytes[offset + 5],
                    section.bytes[offset + 6], section.bytes[offset + 7]
                ]) == q
            }
        }
    }

    fn name(&self) -> &'static str {
        "value-at-address"
    }
}

enum ParsedValue {
    Byte(u8),
    Word(u16),
    Dword(u32),
    Qword(u64),
}

fn parse_value(s: &str) -> ParsedValue {
    let s = s.trim();
    let num = if s.starts_with("0x") || s.starts_with("0X") {
        u64::from_str_radix(&s[2..], 16).unwrap_or(0)
    } else {
        s.parse().unwrap_or(0)
    };
    
    match num {
        0..=0xFF => ParsedValue::Byte(num as u8),
        0x100..=0xFFFF => ParsedValue::Word(num as u16),
        0x10000..=0xFFFFFFFF => ParsedValue::Dword(num as u32),
        _ => ParsedValue::Qword(num),
    }
}

pub struct StringAtAddressPredicate(String);

impl StringAtAddressPredicate {
    pub fn new(value: String) -> Box<Self> {
        Box::new(Self(value))
    }
}

impl Predicate for StringAtAddressPredicate {
    fn matches(&self, insn: &DecodedInstruction, context: &dyn BinaryContext) -> bool {
        let mem_addr = match insn.get_memory_address() {
            Some(addr) => addr,
            None => return false,
        };
        
        let section = match context.find_section(mem_addr) {
            Some(s) => s,
            None => return false,
        };

        let offset = match section.va_to_offset(mem_addr) {
            Ok(o) => o as usize,
            Err(_) => return false,
        };

        let needle = self.0.as_bytes();
        
        if offset + needle.len() > section.bytes.len() {
            return false;
        }

        let slice = &section.bytes[offset..offset + needle.len()];
        match str::from_utf8(slice) {
            Ok(value) => {
            },
            Err(_) => {}
        }
        
        slice == needle
    }

    fn name(&self) -> &'static str {
        "string-at-address"
    }
}

pub struct ContainsValuePredicate(String);

impl ContainsValuePredicate {
    pub fn new(value: String) -> Box<Self> {
        Box::new(Self(value))
    }
}

impl Predicate for ContainsValuePredicate {
    fn matches(&self, insn: &DecodedInstruction, context: &dyn BinaryContext) -> bool {
        true
    }

    fn name(&self) -> &'static str {
        "contains-value"
    }
}

pub struct StringAtPointerAddressPredicate(String);

impl StringAtPointerAddressPredicate {
    pub fn new(value: String) -> Box<Self> {
        Box::new(Self(value))
    }
}

impl Predicate for StringAtPointerAddressPredicate {
    fn matches(&self, insn: &DecodedInstruction, context: &dyn BinaryContext) -> bool {
         let ptr_addr = match insn.get_memory_address() {
            Some(addr) => addr,
            None => return false,
        };
        
        let section = match context.find_section(ptr_addr) {
            Some(s) => s,
            None => return false,
        };

        let offset = match section.va_to_offset(ptr_addr) {
            Ok(o) => o as usize,
            Err(_) => return false,
        };

        if offset + 8 > section.bytes.len() {
            return false;
        }

        let string_addr = u64::from_le_bytes([
            section.bytes[offset], section.bytes[offset + 1],
            section.bytes[offset + 2], section.bytes[offset + 3],
            section.bytes[offset + 4], section.bytes[offset + 5],
            section.bytes[offset + 6], section.bytes[offset + 7]
        ]);
        
        let string_addr = Address(string_addr);
        
        let string_section = match context.find_section(string_addr) {
            Some(s) => s,
            None => return false,
        };

        let string_offset = match string_section.va_to_offset(string_addr) {
            Ok(o) => o as usize,
            Err(_) => return false,
        };

        let needle = self.0.as_bytes();
        
        if string_offset + needle.len() > string_section.bytes.len() {
            return false;
        }

        &string_section.bytes[string_offset..string_offset + needle.len()] == needle
    }

    fn name(&self) -> &'static str {
        "string-at-address"
    }
}
