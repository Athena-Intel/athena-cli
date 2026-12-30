pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// What one row is. `other` for anything the first four are not.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GridOutRowKind {
    Company,
    Person,
    Article,
    ResearchPaper,
    Other,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for GridOutRowKind {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Company => serializer.serialize_str("company"),
            Self::Person => serializer.serialize_str("person"),
            Self::Article => serializer.serialize_str("article"),
            Self::ResearchPaper => serializer.serialize_str("research_paper"),
            Self::Other => serializer.serialize_str("other"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for GridOutRowKind {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "company" => Ok(Self::Company),
            "person" => Ok(Self::Person),
            "article" => Ok(Self::Article),
            "research_paper" => Ok(Self::ResearchPaper),
            "other" => Ok(Self::Other),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for GridOutRowKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Company => write!(f, "company"),
            Self::Person => write!(f, "person"),
            Self::Article => write!(f, "article"),
            Self::ResearchPaper => write!(f, "research_paper"),
            Self::Other => write!(f, "other"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
