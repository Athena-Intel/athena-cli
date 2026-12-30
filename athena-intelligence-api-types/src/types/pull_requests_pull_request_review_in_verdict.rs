pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// What the review says.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PullRequestReviewInVerdict {
    Approve,
    RequestChanges,
    Comment,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PullRequestReviewInVerdict {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Approve => serializer.serialize_str("approve"),
            Self::RequestChanges => serializer.serialize_str("request_changes"),
            Self::Comment => serializer.serialize_str("comment"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PullRequestReviewInVerdict {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "approve" => Ok(Self::Approve),
            "request_changes" => Ok(Self::RequestChanges),
            "comment" => Ok(Self::Comment),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PullRequestReviewInVerdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Approve => write!(f, "approve"),
            Self::RequestChanges => write!(f, "request_changes"),
            Self::Comment => write!(f, "comment"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
