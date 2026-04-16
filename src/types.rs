use std::{fmt, ops::Sub};

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Address(pub u64);

impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "0x{:X}", self.0)
    }
}

impl Serialize for Address {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&format!("0x{:X}", self.0))
    }
}

impl PartialEq<u64> for Address {
    fn eq(&self, other: &u64) -> bool {
        self.0 == *other
    }
}

impl PartialEq<Address> for u64 {
    fn eq(&self, other: &Address) -> bool {
        *self == other.0
    }
}

impl Sub for Address {
    type Output = u64;

    fn sub(self, rhs: Address) -> Self::Output {
        self.0 - rhs.0
    }
}

impl<'de> Deserialize<'de> for Address {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;

        let s = s.strip_prefix("0x").unwrap_or(&s);

        let value = u64::from_str_radix(s, 16)
            .map_err(serde::de::Error::custom)?;

        Ok(Address(value))
    }
}

pub struct CodeRegion<'a> {
    pub bytes: &'a [u8],
    pub va: u64,
}