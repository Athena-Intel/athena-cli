pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// The SQL the statement is written in. `starrocks`, the default, runs as sent. `databricks` is translated to StarRocks SQL first, and the answer's `executed_sql` is what ran; a statement with a part that has no faithful translation is refused (400), naming the part and what to write instead.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum LakehouseNamespaceSqlRequestInDialect {
    Starrocks,
    Databricks,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for LakehouseNamespaceSqlRequestInDialect {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Starrocks => serializer.serialize_str("starrocks"),
            Self::Databricks => serializer.serialize_str("databricks"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for LakehouseNamespaceSqlRequestInDialect {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "starrocks" => Ok(Self::Starrocks),
            "databricks" => Ok(Self::Databricks),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for LakehouseNamespaceSqlRequestInDialect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Starrocks => write!(f, "starrocks"),
            Self::Databricks => write!(f, "databricks"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
