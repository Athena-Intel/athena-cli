pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A review thread: comments on one place of the change.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PullRequestReviewThreadOut {
    /// Whether GitHub lets the person reply.
    #[serde(default)]
    pub can_reply: bool,
    /// Whether GitHub lets them resolve it now.
    #[serde(default)]
    pub can_resolve: bool,
    /// Whether GitHub lets them open it again now.
    #[serde(default)]
    pub can_unresolve: bool,
    /// How many comments it has in all.
    #[serde(default)]
    pub comment_count: i64,
    /// Its first comments, at most 50, oldest first.
    #[serde(default)]
    pub comments: Vec<PullRequestCommentOut>,
    /// Name it to reply, resolve or open it again.
    #[serde(default)]
    pub id: String,
    /// Whether the code it is on changed since it was opened.
    #[serde(default)]
    pub is_outdated: bool,
    #[serde(default)]
    pub is_resolved: bool,
    /// The line it is on, the last of several. Null when the thread is on the whole file, or its line is no longer in the change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<i64>,
    /// The file it is on.
    #[serde(default)]
    pub path: String,
    /// Who resolved it, by login.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolved_by: Option<String>,
    /// left for the file as it was, right for the file as changed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub side: Option<String>,
    /// The first line, when it is on several; else null.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_line: Option<i64>,
}

impl PullRequestReviewThreadOut {
    pub fn builder() -> PullRequestReviewThreadOutBuilder {
        <PullRequestReviewThreadOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PullRequestReviewThreadOutBuilder {
    can_reply: Option<bool>,
    can_resolve: Option<bool>,
    can_unresolve: Option<bool>,
    comment_count: Option<i64>,
    comments: Option<Vec<PullRequestCommentOut>>,
    id: Option<String>,
    is_outdated: Option<bool>,
    is_resolved: Option<bool>,
    line: Option<i64>,
    path: Option<String>,
    resolved_by: Option<String>,
    side: Option<String>,
    start_line: Option<i64>,
}

impl PullRequestReviewThreadOutBuilder {
    pub fn can_reply(mut self, value: bool) -> Self {
        self.can_reply = Some(value);
        self
    }

    pub fn can_resolve(mut self, value: bool) -> Self {
        self.can_resolve = Some(value);
        self
    }

    pub fn can_unresolve(mut self, value: bool) -> Self {
        self.can_unresolve = Some(value);
        self
    }

    pub fn comment_count(mut self, value: i64) -> Self {
        self.comment_count = Some(value);
        self
    }

    pub fn comments(mut self, value: Vec<PullRequestCommentOut>) -> Self {
        self.comments = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn is_outdated(mut self, value: bool) -> Self {
        self.is_outdated = Some(value);
        self
    }

    pub fn is_resolved(mut self, value: bool) -> Self {
        self.is_resolved = Some(value);
        self
    }

    pub fn line(mut self, value: i64) -> Self {
        self.line = Some(value);
        self
    }

    pub fn path(mut self, value: impl Into<String>) -> Self {
        self.path = Some(value.into());
        self
    }

    pub fn resolved_by(mut self, value: impl Into<String>) -> Self {
        self.resolved_by = Some(value.into());
        self
    }

    pub fn side(mut self, value: impl Into<String>) -> Self {
        self.side = Some(value.into());
        self
    }

    pub fn start_line(mut self, value: i64) -> Self {
        self.start_line = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PullRequestReviewThreadOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`can_reply`](PullRequestReviewThreadOutBuilder::can_reply)
    /// - [`can_resolve`](PullRequestReviewThreadOutBuilder::can_resolve)
    /// - [`can_unresolve`](PullRequestReviewThreadOutBuilder::can_unresolve)
    /// - [`comment_count`](PullRequestReviewThreadOutBuilder::comment_count)
    /// - [`comments`](PullRequestReviewThreadOutBuilder::comments)
    /// - [`id`](PullRequestReviewThreadOutBuilder::id)
    /// - [`is_outdated`](PullRequestReviewThreadOutBuilder::is_outdated)
    /// - [`is_resolved`](PullRequestReviewThreadOutBuilder::is_resolved)
    /// - [`path`](PullRequestReviewThreadOutBuilder::path)
    pub fn build(self) -> Result<PullRequestReviewThreadOut, BuildError> {
        Ok(PullRequestReviewThreadOut {
            can_reply: self.can_reply.ok_or_else(|| BuildError::missing_field("can_reply"))?,
            can_resolve: self.can_resolve.ok_or_else(|| BuildError::missing_field("can_resolve"))?,
            can_unresolve: self.can_unresolve.ok_or_else(|| BuildError::missing_field("can_unresolve"))?,
            comment_count: self.comment_count.ok_or_else(|| BuildError::missing_field("comment_count"))?,
            comments: self.comments.ok_or_else(|| BuildError::missing_field("comments"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            is_outdated: self.is_outdated.ok_or_else(|| BuildError::missing_field("is_outdated"))?,
            is_resolved: self.is_resolved.ok_or_else(|| BuildError::missing_field("is_resolved"))?,
            line: self.line,
            path: self.path.ok_or_else(|| BuildError::missing_field("path"))?,
            resolved_by: self.resolved_by,
            side: self.side,
            start_line: self.start_line,
        })
    }
}
