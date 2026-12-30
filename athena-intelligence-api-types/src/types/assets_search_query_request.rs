pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for search
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AssetsSearchQueryRequest {
    /// Words to find: every one must match. `"a phrase"` matches exactly, `a OR b` either, and `-word` leaves out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    /// Only assets of these types, such as `spreadsheet`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub types: Option<Vec<String>>,
    /// Only assets these users made: user ids, or `me`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_by: Option<Vec<String>>,
    /// Only the caller's own favorites.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub favorites_only: Option<bool>,
    /// Only assets made at or after this ISO 8601 moment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_after: Option<DateTime<FixedOffset>>,
    /// Only assets made before this ISO 8601 moment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_before: Option<DateTime<FixedOffset>>,
    /// Only assets last changed at or after this ISO 8601 moment. A published asset counts by when it was published, its draft's editors included.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_after: Option<DateTime<FixedOffset>>,
    /// Only assets last changed before this ISO 8601 moment, counted as `updated_after` counts them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_before: Option<DateTime<FixedOffset>>,
    /// Only what sits directly in this folder or, given a drive's id, at that drive's top. `root` is what answers null for both `parent_folder_id` and `drive_id`, such as the top of My Drive or of the Workspace Drive.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_folder_id: Option<String>,
    /// Only what is inside this folder, project or drive, at any depth.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub within_folder_id: Option<String>,
    /// What to order by. `relevance` puts the best title match for `query` first, whichever the direction.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_by: Option<SearchAssetsRequestSortBy>,
    /// `desc`: the newest, or the last by title, first. `updated_at` takes no other.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_direction: Option<SearchAssetsRequestSortDirection>,
    /// How many assets to return.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// `next_cursor` of the page before, with the same filters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// The workspace to search; the caller must be a member. Left out, the one the person has selected in Athena.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workspace_id: Option<String>,
}

impl AssetsSearchQueryRequest {
    pub fn builder() -> AssetsSearchQueryRequestBuilder {
        <AssetsSearchQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AssetsSearchQueryRequestBuilder {
    query: Option<String>,
    types: Option<Vec<String>>,
    created_by: Option<Vec<String>>,
    favorites_only: Option<bool>,
    created_after: Option<DateTime<FixedOffset>>,
    created_before: Option<DateTime<FixedOffset>>,
    updated_after: Option<DateTime<FixedOffset>>,
    updated_before: Option<DateTime<FixedOffset>>,
    parent_folder_id: Option<String>,
    within_folder_id: Option<String>,
    sort_by: Option<SearchAssetsRequestSortBy>,
    sort_direction: Option<SearchAssetsRequestSortDirection>,
    limit: Option<i64>,
    cursor: Option<String>,
    workspace_id: Option<String>,
}

impl AssetsSearchQueryRequestBuilder {
    pub fn query(mut self, value: impl Into<String>) -> Self {
        self.query = Some(value.into());
        self
    }

    pub fn types(mut self, value: Vec<String>) -> Self {
        self.types = Some(value);
        self
    }

    pub fn created_by(mut self, value: Vec<String>) -> Self {
        self.created_by = Some(value);
        self
    }

    pub fn favorites_only(mut self, value: bool) -> Self {
        self.favorites_only = Some(value);
        self
    }

    pub fn created_after(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_after = Some(value);
        self
    }

    pub fn created_before(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_before = Some(value);
        self
    }

    pub fn updated_after(mut self, value: DateTime<FixedOffset>) -> Self {
        self.updated_after = Some(value);
        self
    }

    pub fn updated_before(mut self, value: DateTime<FixedOffset>) -> Self {
        self.updated_before = Some(value);
        self
    }

    pub fn parent_folder_id(mut self, value: impl Into<String>) -> Self {
        self.parent_folder_id = Some(value.into());
        self
    }

    pub fn within_folder_id(mut self, value: impl Into<String>) -> Self {
        self.within_folder_id = Some(value.into());
        self
    }

    pub fn sort_by(mut self, value: SearchAssetsRequestSortBy) -> Self {
        self.sort_by = Some(value);
        self
    }

    pub fn sort_direction(mut self, value: SearchAssetsRequestSortDirection) -> Self {
        self.sort_direction = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn workspace_id(mut self, value: impl Into<String>) -> Self {
        self.workspace_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AssetsSearchQueryRequest`].
    pub fn build(self) -> Result<AssetsSearchQueryRequest, BuildError> {
        Ok(AssetsSearchQueryRequest {
            query: self.query,
            types: self.types,
            created_by: self.created_by,
            favorites_only: self.favorites_only,
            created_after: self.created_after,
            created_before: self.created_before,
            updated_after: self.updated_after,
            updated_before: self.updated_before,
            parent_folder_id: self.parent_folder_id,
            within_folder_id: self.within_folder_id,
            sort_by: self.sort_by,
            sort_direction: self.sort_direction,
            limit: self.limit,
            cursor: self.cursor,
            workspace_id: self.workspace_id,
        })
    }
}

