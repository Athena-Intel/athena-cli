pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct SetDashboardLifecycleIn {
    /// The `lifecycle` you saw it in. If it changed since, nothing does.
    pub expected: SetDashboardLifecycleInExpected,
    /// `publish`: from the next publish on, viewers see what was published, and a dashboard published before shows them that version again at once. `in_place`: everybody who can view it sees the draft as it is now, then each change as it is saved.
    pub lifecycle: SetDashboardLifecycleInLifecycle,
}

impl SetDashboardLifecycleIn {
    pub fn builder() -> SetDashboardLifecycleInBuilder {
        <SetDashboardLifecycleInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SetDashboardLifecycleInBuilder {
    expected: Option<SetDashboardLifecycleInExpected>,
    lifecycle: Option<SetDashboardLifecycleInLifecycle>,
}

impl SetDashboardLifecycleInBuilder {
    pub fn expected(mut self, value: SetDashboardLifecycleInExpected) -> Self {
        self.expected = Some(value);
        self
    }

    pub fn lifecycle(mut self, value: SetDashboardLifecycleInLifecycle) -> Self {
        self.lifecycle = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SetDashboardLifecycleIn`].
    /// This method will fail if any of the following fields are not set:
    /// - [`expected`](SetDashboardLifecycleInBuilder::expected)
    /// - [`lifecycle`](SetDashboardLifecycleInBuilder::lifecycle)
    pub fn build(self) -> Result<SetDashboardLifecycleIn, BuildError> {
        Ok(SetDashboardLifecycleIn {
            expected: self.expected.ok_or_else(|| BuildError::missing_field("expected"))?,
            lifecycle: self.lifecycle.ok_or_else(|| BuildError::missing_field("lifecycle"))?,
        })
    }
}

