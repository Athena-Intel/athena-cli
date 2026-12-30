pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// `saved`: somebody saved or published it, or it was kept before a restore or a discard. `autosave`: kept by itself. `restore`: not a version but the moment one was restored (`restored_version_id`).
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DashboardVersionOutKind {
    Saved,
    Autosave,
    Restore,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for DashboardVersionOutKind {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Saved => serializer.serialize_str("saved"),
            Self::Autosave => serializer.serialize_str("autosave"),
            Self::Restore => serializer.serialize_str("restore"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for DashboardVersionOutKind {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "saved" => Ok(Self::Saved),
            "autosave" => Ok(Self::Autosave),
            "restore" => Ok(Self::Restore),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for DashboardVersionOutKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Saved => write!(f, "saved"),
            Self::Autosave => write!(f, "autosave"),
            Self::Restore => write!(f, "restore"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
