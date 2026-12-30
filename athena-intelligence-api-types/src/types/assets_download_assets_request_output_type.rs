pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum DownloadAssetsRequestOutputType {
    #[serde(rename = "pdf")]
    Pdf,
}
impl fmt::Display for DownloadAssetsRequestOutputType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Pdf => "pdf",
        };
        write!(f, "{}", s)
    }
}
