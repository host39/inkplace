//! Accounts on Nextcloud and OxiCloud servers as document sources. Both speak WebDAV; what differs
//! is how a person signs in, how files are searched, and what links look like. See
//! `docs/adr/006-nextcloud-and-oxicloud-in-place-editing.md`.

mod gateway;
mod http;
mod nextcloud;
mod oxicloud;
mod source;
mod webdav;

pub use crate::gateway::Cloud;
