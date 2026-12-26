pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateSheetRangeRequest {
    /// The ID of the spreadsheet asset
    #[serde(default)]
    pub asset_id: String,
    /// Optional source citation of each written cell: a 2D list with exactly the shape of `values`, one entry per cell. An entry is the citation URL of that cell's value, or null (or an empty string) for a cell without a citation. A citation URL is an Athena source link, such as `https://<app host>/dashboard/spaces/?asset_ids=<source asset id>&type=pdf&page=<page>&excerpt=<URL-encoded quote>` (a relative `/dashboard/spaces/?...` link is resolved against this deployment), or an external https URL. An Athena source link names its source once, as one asset id, and gives each parameter once. This is the citation the spreadsheet agent's update_sheet_range writes, stored by the same writer.
    ///
    /// When `citations` is sent, the citations already in the written rectangle are replaced by these: a null entry leaves its cell with no citation, and a citation that covers a range reaching into the rectangle is removed whole, as the agent's writer removes it. When it is omitted, the request writes values exactly as before and leaves existing citations as they are. With `citations`, `values` must be a rectangle (every row the same length).
    ///
    /// Who can read a citation: everyone who can open the spreadsheet sees its link (source, page, cell); its quoted text and highlight region are stored sealed to the source and shown only to people who can open the source. A deployment that cannot seal stores the link alone, and the answer counts those citations in `citations_stored_as_link_only`. The server may read a source (to place a quote on its page) only when the caller may view it: a PDF is searched for a quote that has its page and no region (`bbox_left`, `bbox_top`, `bbox_width`, `bbox_height`), and a Word document is searched for its quote whatever the link says of it, unless the link names its paragraph (`anchor=pm_node`). An image is never searched for its quote here: an image citation keeps the region its URL gives (`anchor=pixel_range` with `x`, `y`, `width` and `height` in the image's pixels), or none. A citation is written to the spreadsheet itself, never to a suggestion: a spreadsheet that takes suggestions only refuses the request with 409 and writes nothing. On a spreadsheet in the newest storage format, the values and their citations are written together or not at all.
    ///
    /// Limits per request: 1000 cited cells, 10000 cells, 8192 characters per URL and 524288 characters for all the URLs together (413 past any of these, before anything is read), and 25 distinct Athena sources (422). So split a batch by its size as well as by its count: 1000 citations fit in one request only while their URLs average 524 characters or fewer. The server reads at most 20 sources a request to place quotes, within 15 seconds: a citation past either is stored without its region, and `warnings` says how many. A caller runs at most 2 writes at once whose citations name an Athena source with a quote; another answers 429 with `Retry-After`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub citations: Option<Vec<Vec<Option<String>>>>,
    /// Optional 2D list of cell formats matching the structure of values. Each row is a list of CellFormat objects for each cell in that row. Use None for cells without formatting. numberFormat is not required unless user explicity asked to change
    #[serde(skip_serializing_if = "Option::is_none")]
    pub formatting: Option<Vec<Vec<Option<CellFormat>>>>,
    /// Sheet ID (defaults to 1)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sheet_id: Option<i64>,
    /// 1-based starting column index
    #[serde(default)]
    pub start_column: i64,
    /// 1-based starting row index
    #[serde(default)]
    pub start_row: i64,
    /// Store every value in the range as text (plain-text cell format): no numeric coercion, leading zeros preserved, formula-looking input kept literal — like text-formatted cells in Excel. Use for string identifiers such as zero-padded codes, ZIP codes, and long numeric IDs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub treat_as_text: Option<bool>,
    /// 2D list of cells for each row
    #[serde(default)]
    pub values: Vec<Vec<Option<UpdateSheetRangeRequestValuesItemItem>>>,
}

impl UpdateSheetRangeRequest {
    pub fn builder() -> UpdateSheetRangeRequestBuilder {
        <UpdateSheetRangeRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateSheetRangeRequestBuilder {
    asset_id: Option<String>,
    citations: Option<Vec<Vec<Option<String>>>>,
    formatting: Option<Vec<Vec<Option<CellFormat>>>>,
    sheet_id: Option<i64>,
    start_column: Option<i64>,
    start_row: Option<i64>,
    treat_as_text: Option<bool>,
    values: Option<Vec<Vec<Option<UpdateSheetRangeRequestValuesItemItem>>>>,
}

impl UpdateSheetRangeRequestBuilder {
    pub fn asset_id(mut self, value: impl Into<String>) -> Self {
        self.asset_id = Some(value.into());
        self
    }

    pub fn citations(mut self, value: Vec<Vec<Option<String>>>) -> Self {
        self.citations = Some(value);
        self
    }

    pub fn formatting(mut self, value: Vec<Vec<Option<CellFormat>>>) -> Self {
        self.formatting = Some(value);
        self
    }

    pub fn sheet_id(mut self, value: i64) -> Self {
        self.sheet_id = Some(value);
        self
    }

    pub fn start_column(mut self, value: i64) -> Self {
        self.start_column = Some(value);
        self
    }

    pub fn start_row(mut self, value: i64) -> Self {
        self.start_row = Some(value);
        self
    }

    pub fn treat_as_text(mut self, value: bool) -> Self {
        self.treat_as_text = Some(value);
        self
    }

    pub fn values(mut self, value: Vec<Vec<Option<UpdateSheetRangeRequestValuesItemItem>>>) -> Self {
        self.values = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateSheetRangeRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`asset_id`](UpdateSheetRangeRequestBuilder::asset_id)
    /// - [`start_column`](UpdateSheetRangeRequestBuilder::start_column)
    /// - [`start_row`](UpdateSheetRangeRequestBuilder::start_row)
    /// - [`values`](UpdateSheetRangeRequestBuilder::values)
    pub fn build(self) -> Result<UpdateSheetRangeRequest, BuildError> {
        Ok(UpdateSheetRangeRequest {
            asset_id: self.asset_id.ok_or_else(|| BuildError::missing_field("asset_id"))?,
            citations: self.citations,
            formatting: self.formatting,
            sheet_id: self.sheet_id,
            start_column: self.start_column.ok_or_else(|| BuildError::missing_field("start_column"))?,
            start_row: self.start_row.ok_or_else(|| BuildError::missing_field("start_row"))?,
            treat_as_text: self.treat_as_text,
            values: self.values.ok_or_else(|| BuildError::missing_field("values"))?,
        })
    }
}

