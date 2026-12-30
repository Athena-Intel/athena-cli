pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A pull request: what it says of itself, its branches and who reviews it.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct PullRequestDetailsOut {
    /// Lines added, over all its files.
    #[serde(default)]
    pub additions: i64,
    /// Who opened it, by GitHub login. Null for a deleted account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    /// The author's picture.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author_avatar_url: Option<String>,
    /// The branch it is to be merged into.
    #[serde(default)]
    pub base_branch: String,
    /// Its description in GitHub's Markdown, as it was written: untrusted text, never to be drawn as HTML. Empty when there is none.
    #[serde(default)]
    pub body: String,
    /// How many files it changes.
    #[serde(default)]
    pub changed_files: i64,
    /// When it was closed or merged (ISO 8601). Null while open.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub closed_at: Option<String>,
    /// How many commits it has. GitHub counts to 10,000 at most.
    #[serde(default)]
    pub commit_count: i64,
    /// When it was opened (ISO 8601).
    #[serde(default)]
    pub created_at: String,
    /// Lines removed, over all its files.
    #[serde(default)]
    pub deletions: i64,
    /// The branch its changes are on.
    #[serde(default)]
    pub head_branch: String,
    /// Its newest commit: name it on a review.
    #[serde(default)]
    pub head_sha: String,
    #[serde(default)]
    pub is_draft: bool,
    /// The first 100.
    #[serde(default)]
    pub labels: Vec<PullRequestLabelOut>,
    /// Whether its branch merges without conflicts; it says nothing of reviews or checks. unknown while GitHub works it out, which being asked starts: read again in a few seconds. A closed one stays unknown.
    pub mergeable: PullRequestDetailsOutMergeable,
    /// When it was merged (ISO 8601). Null when it was not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merged_at: Option<String>,
    #[serde(default)]
    pub number: i64,
    /// Whose review is asked for and not given yet: people and teams, the first 100.
    #[serde(default)]
    pub requested_reviewers: Vec<PullRequestRequestedReviewerOut>,
    /// How many were submitted in all.
    #[serde(default)]
    pub review_count: i64,
    /// What its reviews come to under the base branch's rules. Null when those ask for no review.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub review_decision: Option<PullRequestDetailsOutReviewDecision>,
    /// The reviews submitted, oldest first: the first 100.
    #[serde(default)]
    pub reviews: Vec<PullRequestSubmittedReviewOut>,
    /// closed is closed without being merged.
    pub state: PullRequestDetailsOutState,
    #[serde(default)]
    pub title: String,
    /// When it last changed (ISO 8601).
    #[serde(default)]
    pub updated_at: String,
    /// The pull request on GitHub.
    #[serde(default)]
    pub url: String,
}

impl PullRequestDetailsOut {
    pub fn builder() -> PullRequestDetailsOutBuilder {
        <PullRequestDetailsOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PullRequestDetailsOutBuilder {
    additions: Option<i64>,
    author: Option<String>,
    author_avatar_url: Option<String>,
    base_branch: Option<String>,
    body: Option<String>,
    changed_files: Option<i64>,
    closed_at: Option<String>,
    commit_count: Option<i64>,
    created_at: Option<String>,
    deletions: Option<i64>,
    head_branch: Option<String>,
    head_sha: Option<String>,
    is_draft: Option<bool>,
    labels: Option<Vec<PullRequestLabelOut>>,
    mergeable: Option<PullRequestDetailsOutMergeable>,
    merged_at: Option<String>,
    number: Option<i64>,
    requested_reviewers: Option<Vec<PullRequestRequestedReviewerOut>>,
    review_count: Option<i64>,
    review_decision: Option<PullRequestDetailsOutReviewDecision>,
    reviews: Option<Vec<PullRequestSubmittedReviewOut>>,
    state: Option<PullRequestDetailsOutState>,
    title: Option<String>,
    updated_at: Option<String>,
    url: Option<String>,
}

impl PullRequestDetailsOutBuilder {
    pub fn additions(mut self, value: i64) -> Self {
        self.additions = Some(value);
        self
    }

    pub fn author(mut self, value: impl Into<String>) -> Self {
        self.author = Some(value.into());
        self
    }

    pub fn author_avatar_url(mut self, value: impl Into<String>) -> Self {
        self.author_avatar_url = Some(value.into());
        self
    }

    pub fn base_branch(mut self, value: impl Into<String>) -> Self {
        self.base_branch = Some(value.into());
        self
    }

    pub fn body(mut self, value: impl Into<String>) -> Self {
        self.body = Some(value.into());
        self
    }

    pub fn changed_files(mut self, value: i64) -> Self {
        self.changed_files = Some(value);
        self
    }

    pub fn closed_at(mut self, value: impl Into<String>) -> Self {
        self.closed_at = Some(value.into());
        self
    }

    pub fn commit_count(mut self, value: i64) -> Self {
        self.commit_count = Some(value);
        self
    }

    pub fn created_at(mut self, value: impl Into<String>) -> Self {
        self.created_at = Some(value.into());
        self
    }

    pub fn deletions(mut self, value: i64) -> Self {
        self.deletions = Some(value);
        self
    }

    pub fn head_branch(mut self, value: impl Into<String>) -> Self {
        self.head_branch = Some(value.into());
        self
    }

    pub fn head_sha(mut self, value: impl Into<String>) -> Self {
        self.head_sha = Some(value.into());
        self
    }

    pub fn is_draft(mut self, value: bool) -> Self {
        self.is_draft = Some(value);
        self
    }

    pub fn labels(mut self, value: Vec<PullRequestLabelOut>) -> Self {
        self.labels = Some(value);
        self
    }

    pub fn mergeable(mut self, value: PullRequestDetailsOutMergeable) -> Self {
        self.mergeable = Some(value);
        self
    }

    pub fn merged_at(mut self, value: impl Into<String>) -> Self {
        self.merged_at = Some(value.into());
        self
    }

    pub fn number(mut self, value: i64) -> Self {
        self.number = Some(value);
        self
    }

    pub fn requested_reviewers(mut self, value: Vec<PullRequestRequestedReviewerOut>) -> Self {
        self.requested_reviewers = Some(value);
        self
    }

    pub fn review_count(mut self, value: i64) -> Self {
        self.review_count = Some(value);
        self
    }

    pub fn review_decision(mut self, value: PullRequestDetailsOutReviewDecision) -> Self {
        self.review_decision = Some(value);
        self
    }

    pub fn reviews(mut self, value: Vec<PullRequestSubmittedReviewOut>) -> Self {
        self.reviews = Some(value);
        self
    }

    pub fn state(mut self, value: PullRequestDetailsOutState) -> Self {
        self.state = Some(value);
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn updated_at(mut self, value: impl Into<String>) -> Self {
        self.updated_at = Some(value.into());
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PullRequestDetailsOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`additions`](PullRequestDetailsOutBuilder::additions)
    /// - [`base_branch`](PullRequestDetailsOutBuilder::base_branch)
    /// - [`body`](PullRequestDetailsOutBuilder::body)
    /// - [`changed_files`](PullRequestDetailsOutBuilder::changed_files)
    /// - [`commit_count`](PullRequestDetailsOutBuilder::commit_count)
    /// - [`created_at`](PullRequestDetailsOutBuilder::created_at)
    /// - [`deletions`](PullRequestDetailsOutBuilder::deletions)
    /// - [`head_branch`](PullRequestDetailsOutBuilder::head_branch)
    /// - [`head_sha`](PullRequestDetailsOutBuilder::head_sha)
    /// - [`is_draft`](PullRequestDetailsOutBuilder::is_draft)
    /// - [`labels`](PullRequestDetailsOutBuilder::labels)
    /// - [`mergeable`](PullRequestDetailsOutBuilder::mergeable)
    /// - [`number`](PullRequestDetailsOutBuilder::number)
    /// - [`requested_reviewers`](PullRequestDetailsOutBuilder::requested_reviewers)
    /// - [`review_count`](PullRequestDetailsOutBuilder::review_count)
    /// - [`reviews`](PullRequestDetailsOutBuilder::reviews)
    /// - [`state`](PullRequestDetailsOutBuilder::state)
    /// - [`title`](PullRequestDetailsOutBuilder::title)
    /// - [`updated_at`](PullRequestDetailsOutBuilder::updated_at)
    /// - [`url`](PullRequestDetailsOutBuilder::url)
    pub fn build(self) -> Result<PullRequestDetailsOut, BuildError> {
        Ok(PullRequestDetailsOut {
            additions: self.additions.ok_or_else(|| BuildError::missing_field("additions"))?,
            author: self.author,
            author_avatar_url: self.author_avatar_url,
            base_branch: self.base_branch.ok_or_else(|| BuildError::missing_field("base_branch"))?,
            body: self.body.ok_or_else(|| BuildError::missing_field("body"))?,
            changed_files: self.changed_files.ok_or_else(|| BuildError::missing_field("changed_files"))?,
            closed_at: self.closed_at,
            commit_count: self.commit_count.ok_or_else(|| BuildError::missing_field("commit_count"))?,
            created_at: self.created_at.ok_or_else(|| BuildError::missing_field("created_at"))?,
            deletions: self.deletions.ok_or_else(|| BuildError::missing_field("deletions"))?,
            head_branch: self.head_branch.ok_or_else(|| BuildError::missing_field("head_branch"))?,
            head_sha: self.head_sha.ok_or_else(|| BuildError::missing_field("head_sha"))?,
            is_draft: self.is_draft.ok_or_else(|| BuildError::missing_field("is_draft"))?,
            labels: self.labels.ok_or_else(|| BuildError::missing_field("labels"))?,
            mergeable: self.mergeable.ok_or_else(|| BuildError::missing_field("mergeable"))?,
            merged_at: self.merged_at,
            number: self.number.ok_or_else(|| BuildError::missing_field("number"))?,
            requested_reviewers: self.requested_reviewers.ok_or_else(|| BuildError::missing_field("requested_reviewers"))?,
            review_count: self.review_count.ok_or_else(|| BuildError::missing_field("review_count"))?,
            review_decision: self.review_decision,
            reviews: self.reviews.ok_or_else(|| BuildError::missing_field("reviews"))?,
            state: self.state.ok_or_else(|| BuildError::missing_field("state"))?,
            title: self.title.ok_or_else(|| BuildError::missing_field("title"))?,
            updated_at: self.updated_at.ok_or_else(|| BuildError::missing_field("updated_at"))?,
            url: self.url.ok_or_else(|| BuildError::missing_field("url"))?,
        })
    }
}
