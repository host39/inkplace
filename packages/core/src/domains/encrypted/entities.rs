use uuid::Uuid;

/// What the browser sealed about a file: where it is, its size, and which content belongs to it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SealedRecord {
    /// Id of the key that sealed it.
    pub kid: String,
    pub sealed: String,
}

/// A file that only its owner can read.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EncryptedFile {
    /// Chosen by the browser, because the content is sealed for it.
    pub id: Uuid,
    pub user_id: Uuid,
    /// Grows with every save.
    pub revision: i64,
    pub content_id: Uuid,
    pub record: SealedRecord,
}
