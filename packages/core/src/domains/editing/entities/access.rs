use std::time::SystemTime;

use uuid::Uuid;

/// What a person can do with a document they opened.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Access {
    Edit {
        /// `false` when nothing keeps others from changing the file at the same time. Their
        /// changes are still never overwritten.
        is_protected: bool,
    },
    View(ViewReason),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ViewReason {
    /// The person may only read the file.
    NoPermission,
    /// Someone else is editing it. Their name, when the source tells.
    LockedBy(Option<String>),
    /// The editor can show this type of file but not change it.
    Format,
}

/// What the token of an editor window allows. Tokens are only stored as hashes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EditGrant {
    pub edit_id: Uuid,
    pub user_id: Uuid,
    pub can_write: bool,
    pub expires_at: SystemTime,
}
