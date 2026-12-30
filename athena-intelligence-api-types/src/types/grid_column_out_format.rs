pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// What an answer is. `options`: one or more of the column's own `options`. `date`: a day, a month or a year, such as 2026-12-30, 2026-12 or 2026.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GridColumnOutFormat {
    Text,
    Number,
    Date,
    Options,
    Url,
    Email,
    Phone,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for GridColumnOutFormat {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Text => serializer.serialize_str("text"),
            Self::Number => serializer.serialize_str("number"),
            Self::Date => serializer.serialize_str("date"),
            Self::Options => serializer.serialize_str("options"),
            Self::Url => serializer.serialize_str("url"),
            Self::Email => serializer.serialize_str("email"),
            Self::Phone => serializer.serialize_str("phone"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for GridColumnOutFormat {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "text" => Ok(Self::Text),
            "number" => Ok(Self::Number),
            "date" => Ok(Self::Date),
            "options" => Ok(Self::Options),
            "url" => Ok(Self::Url),
            "email" => Ok(Self::Email),
            "phone" => Ok(Self::Phone),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for GridColumnOutFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Text => write!(f, "text"),
            Self::Number => write!(f, "number"),
            Self::Date => write!(f, "date"),
            Self::Options => write!(f, "options"),
            Self::Url => write!(f, "url"),
            Self::Email => write!(f, "email"),
            Self::Phone => write!(f, "phone"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
