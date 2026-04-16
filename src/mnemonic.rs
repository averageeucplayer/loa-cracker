use iced_x86::Mnemonic;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
#[repr(u16)]
pub enum AsmMnemonic {
    Lea,
    Mov
}

impl PartialEq<Mnemonic> for AsmMnemonic {
    fn eq(&self, other: &Mnemonic) -> bool {
        match (self, other) {
            (AsmMnemonic::Lea, Mnemonic::Lea) => true,
            (AsmMnemonic::Mov, Mnemonic::Mov) => true,
            _ => false,
        }
    }
}