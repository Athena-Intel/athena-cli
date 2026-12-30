pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CollabTokenRequest {
    /// Requested access ceiling. This is a ceiling, not a grant: 'edit' is clamped to read-only unless the caller has edit permission on the asset, and always on a spreadsheet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access: Option<CollabTokenRequestAccess>,
    /// Experimental. The branch of the asset to open instead of its live version, by its id (`br_…`). Leave it out for the live version. A Notepad opens the caller's own suggestion on it, which other people see once it is sent for review. Any other branch is refused with 404 and `detail.code` `branch_not_open`, never answered with the live version in its place. Check the answer's `branch`: an older Athena ignores this field and answers `main`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    /// Only for a spreadsheet, and required there: the highest cell format the spreadsheet engine in this build of the app reads, a whole number of 1 or more. The @athenaintel/react spreadsheet sends its own. It grants nothing: a spreadsheet in a newer format, and a request that names none, answer 426. Ignored on every other type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sheet_cells: Option<i64>,
}

impl CollabTokenRequest {
    pub fn builder() -> CollabTokenRequestBuilder {
        <CollabTokenRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CollabTokenRequestBuilder {
    access: Option<CollabTokenRequestAccess>,
    branch: Option<String>,
    sheet_cells: Option<i64>,
}

impl CollabTokenRequestBuilder {
    pub fn access(mut self, value: CollabTokenRequestAccess) -> Self {
        self.access = Some(value);
        self
    }

    pub fn branch(mut self, value: impl Into<String>) -> Self {
        self.branch = Some(value.into());
        self
    }

    pub fn sheet_cells(mut self, value: i64) -> Self {
        self.sheet_cells = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CollabTokenRequest`].
    pub fn build(self) -> Result<CollabTokenRequest, BuildError> {
        Ok(CollabTokenRequest {
            access: self.access,
            branch: self.branch,
            sheet_cells: self.sheet_cells,
        })
    }
}

