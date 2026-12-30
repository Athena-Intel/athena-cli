pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// The `lifecycle` you saw it in. If it changed since, nothing does.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SetDashboardLifecycleInExpected {
    InPlace,
    Publish,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for SetDashboardLifecycleInExpected {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::InPlace => serializer.serialize_str("in_place"),
            Self::Publish => serializer.serialize_str("publish"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for SetDashboardLifecycleInExpected {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "in_place" => Ok(Self::InPlace),
            "publish" => Ok(Self::Publish),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for SetDashboardLifecycleInExpected {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InPlace => write!(f, "in_place"),
            Self::Publish => write!(f, "publish"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
