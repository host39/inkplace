use std::time::SystemTime;

use uuid::Uuid;

/// An account on a [`CloudServer`](crate::CloudServer) that a person connected.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Connection {
    pub id: Uuid,
    pub user_id: Uuid,
    pub server_id: String,
    pub account: RemoteAccount,
    /// The [`Credential`](crate::Credential), sealed.
    pub credential: Vec<u8>,
    pub created_at: SystemTime,
}

/// Who a credential signs in as on the other server.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RemoteAccount {
    /// The id that is part of the account's WebDAV address.
    pub id: String,
    pub name: String,
}
