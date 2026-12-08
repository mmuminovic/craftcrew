//! `audit.verify`: whether the audit is as CraftCrew wrote it.

use serde::{Deserialize, Serialize};

/// Where the audit's chain breaks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditBreak {
    /// The row at which it shows (`craftcrew audit` prints the numbers).
    pub row: i64,
    /// What does not hold there, in words.
    pub what: String,
}

/// `audit.verify`: the audit's rows followed from the first to the last.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AuditVerify {
    /// Every row there is.
    pub rows: u64,
    /// Rows that carry a hash (written since the audit is chained). The others are older: they
    /// are covered together by the first chained row.
    pub chained: u64,
    /// The first place where the chain does not hold; `None`: the audit is whole.
    pub broken: Option<AuditBreak>,
}

impl AuditVerify {
    pub fn is_whole(&self) -> bool {
        self.broken.is_none()
    }
}
