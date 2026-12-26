pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// The service the token is for, as the token's audience identifier: the editing service of spreadsheets, of Word documents or of decks, or 'pptx-studio-source', the deck editing service reading this asset for a deck (a recording, or a source asked for with 'audience'). 'graphic-studio' is the drawing service of graphics, minted only for an agent's run where graphics are offered, and 'motion-graphic-studio' that of motion graphics, minted the same way, as are 'film-studio', 'audio-mix-studio', 'design-studio', 'animation-studio' and 'layout-studio'. Compare it with the service you call before sending the token.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum StudioTokenResponseOutAudience {
    AnimationStudio,
    AudioMixStudio,
    DesignStudio,
    DocxStudio,
    FilmStudio,
    GraphicStudio,
    LayoutStudio,
    MotionGraphicStudio,
    PptxStudio,
    PptxStudioSource,
    XlsxStudio,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for StudioTokenResponseOutAudience {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::AnimationStudio => serializer.serialize_str("animation-studio"),
            Self::AudioMixStudio => serializer.serialize_str("audio-mix-studio"),
            Self::DesignStudio => serializer.serialize_str("design-studio"),
            Self::DocxStudio => serializer.serialize_str("docx-studio"),
            Self::FilmStudio => serializer.serialize_str("film-studio"),
            Self::GraphicStudio => serializer.serialize_str("graphic-studio"),
            Self::LayoutStudio => serializer.serialize_str("layout-studio"),
            Self::MotionGraphicStudio => serializer.serialize_str("motion-graphic-studio"),
            Self::PptxStudio => serializer.serialize_str("pptx-studio"),
            Self::PptxStudioSource => serializer.serialize_str("pptx-studio-source"),
            Self::XlsxStudio => serializer.serialize_str("xlsx-studio"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for StudioTokenResponseOutAudience {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "animation-studio" => Ok(Self::AnimationStudio),
            "audio-mix-studio" => Ok(Self::AudioMixStudio),
            "design-studio" => Ok(Self::DesignStudio),
            "docx-studio" => Ok(Self::DocxStudio),
            "film-studio" => Ok(Self::FilmStudio),
            "graphic-studio" => Ok(Self::GraphicStudio),
            "layout-studio" => Ok(Self::LayoutStudio),
            "motion-graphic-studio" => Ok(Self::MotionGraphicStudio),
            "pptx-studio" => Ok(Self::PptxStudio),
            "pptx-studio-source" => Ok(Self::PptxStudioSource),
            "xlsx-studio" => Ok(Self::XlsxStudio),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for StudioTokenResponseOutAudience {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AnimationStudio => write!(f, "animation-studio"),
            Self::AudioMixStudio => write!(f, "audio-mix-studio"),
            Self::DesignStudio => write!(f, "design-studio"),
            Self::DocxStudio => write!(f, "docx-studio"),
            Self::FilmStudio => write!(f, "film-studio"),
            Self::GraphicStudio => write!(f, "graphic-studio"),
            Self::LayoutStudio => write!(f, "layout-studio"),
            Self::MotionGraphicStudio => write!(f, "motion-graphic-studio"),
            Self::PptxStudio => write!(f, "pptx-studio"),
            Self::PptxStudioSource => write!(f, "pptx-studio-source"),
            Self::XlsxStudio => write!(f, "xlsx-studio"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
