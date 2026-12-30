pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PullRequestDetailsOutReviewDecision {
    Approved,
    ChangesRequested,
    ReviewRequired,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PullRequestDetailsOutReviewDecision {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Approved => serializer.serialize_str("approved"),
            Self::ChangesRequested => serializer.serialize_str("changes_requested"),
            Self::ReviewRequired => serializer.serialize_str("review_required"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PullRequestDetailsOutReviewDecision {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "approved" => Ok(Self::Approved),
            "changes_requested" => Ok(Self::ChangesRequested),
            "review_required" => Ok(Self::ReviewRequired),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PullRequestDetailsOutReviewDecision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Approved => write!(f, "approved"),
            Self::ChangesRequested => write!(f, "changes_requested"),
            Self::ReviewRequired => write!(f, "review_required"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
