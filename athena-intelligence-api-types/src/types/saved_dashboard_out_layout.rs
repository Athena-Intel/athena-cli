pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// How the dashboard is laid out, which says what `definition` holds. `panels`: panels that query a semantic model. `grid`: figures on a grid. `spec`: a layout of components with shared state.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SavedDashboardOutLayout {
    Panels,
    Grid,
    Spec,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for SavedDashboardOutLayout {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Panels => serializer.serialize_str("panels"),
            Self::Grid => serializer.serialize_str("grid"),
            Self::Spec => serializer.serialize_str("spec"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for SavedDashboardOutLayout {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "panels" => Ok(Self::Panels),
            "grid" => Ok(Self::Grid),
            "spec" => Ok(Self::Spec),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for SavedDashboardOutLayout {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Panels => write!(f, "panels"),
            Self::Grid => write!(f, "grid"),
            Self::Spec => write!(f, "spec"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
