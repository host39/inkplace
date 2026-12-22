//! From the types of the core to those on the wire.

use std::time::SystemTime;

use inkspace_contracts::{
    AccessDto, AccessNotice, CloudServerDto, ConflictChoiceDto, ConnectionDto, DocumentKindDto,
    DocumentsDto, EditDto, EncryptedFileDto, EntryDto, OpenEditDto, PlaceDto, SignInMethodDto,
    SourceDto, SourceKindDto, SourceStatusDto, StartedSignInDto, UnsavedDto, UnsavedReasonDto,
};
use inkspace_core::{
    Access, CloudServer, ConflictChoice, Connection, DocumentKind, DocumentPath, DomainError, Edit,
    EncryptedFile, Entry, Found, Listing, OpenEdit, SignInMethod, SourceId, SourceInfo, SourceKind,
    StartedSignIn, UnsavedReason, ViewReason,
};
use jiff::Timestamp;

/// RFC 3339, in whole seconds.
pub fn time(time: SystemTime) -> String {
    let seconds = time
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    i64::try_from(seconds)
        .ok()
        .and_then(|seconds| Timestamp::from_second(seconds).ok())
        .unwrap_or_default()
        .to_string()
}

pub fn source_kind(kind: SourceKind) -> SourceKindDto {
    match kind {
        SourceKind::MyFiles => SourceKindDto::MyFiles,
        SourceKind::Folder => SourceKindDto::Folder,
        SourceKind::Nextcloud => SourceKindDto::Nextcloud,
        SourceKind::OxiCloud => SourceKindDto::OxiCloud,
    }
}

pub fn source(info: SourceInfo) -> SourceDto {
    SourceDto {
        id: info.id.to_string(),
        name: info.name,
        kind: source_kind(info.kind),
        is_writable: info.is_writable,
    }
}

pub fn document_kind(kind: DocumentKindDto) -> DocumentKind {
    match kind {
        DocumentKindDto::Document => DocumentKind::Document,
        DocumentKindDto::Spreadsheet => DocumentKind::Spreadsheet,
        DocumentKindDto::Presentation => DocumentKind::Presentation,
    }
}

pub fn entry(source: &SourceId, entry: Entry) -> EntryDto {
    EntryDto {
        source_id: source.to_string(),
        name: entry.path.name().to_owned(),
        kind: entry.kind().map(|kind| match kind {
            DocumentKind::Document => DocumentKindDto::Document,
            DocumentKind::Spreadsheet => DocumentKindDto::Spreadsheet,
            DocumentKind::Presentation => DocumentKindDto::Presentation,
        }),
        path: entry.path.to_string(),
        is_folder: entry.is_folder,
        size: entry.size,
        modified_at: entry.modified.map(time),
        can_write: entry.can_write,
    }
}

pub fn found(found: Found) -> EntryDto {
    entry(&found.source, found.entry)
}

pub fn listing(listing: Listing) -> DocumentsDto {
    DocumentsDto {
        documents: listing.documents.into_iter().map(found).collect(),
        sources: listing
            .sources
            .into_iter()
            .map(|status| SourceStatusDto {
                source: source(status.info),
                code: status.problem.as_ref().map(|error| match error {
                    DomainError::Internal { .. } => "INTERNAL_ERROR".to_owned(),
                    error => error.code().to_owned(),
                }),
                error: status.problem.map(|error| match error {
                    DomainError::Internal { .. } => "An unexpected error occurred".to_owned(),
                    error => error.to_string(),
                }),
            })
            .collect(),
    }
}

pub fn server(server: &CloudServer) -> CloudServerDto {
    let mut sign_in_methods = vec![SignInMethodDto::Browser];
    if server.oauth.is_some() {
        sign_in_methods.push(SignInMethodDto::Oauth);
    }
    CloudServerDto {
        id: server.id.clone(),
        name: server.name.clone(),
        kind: source_kind(server.kind.into()),
        url: server.public_url.clone(),
        sign_in_methods,
    }
}

pub fn sign_in_method(method: SignInMethodDto) -> SignInMethod {
    match method {
        SignInMethodDto::Browser => SignInMethod::Browser,
        SignInMethodDto::Oauth => SignInMethod::OAuth,
    }
}

pub fn started(started: StartedSignIn) -> StartedSignInDto {
    match started {
        StartedSignIn::Poll {
            url,
            user_code,
            interval,
            ticket,
        } => StartedSignInDto {
            url,
            user_code,
            ticket: Some(ticket),
            interval_seconds: Some(interval.as_secs()),
        },
        StartedSignIn::Redirect { url } => StartedSignInDto {
            url,
            user_code: None,
            ticket: None,
            interval_seconds: None,
        },
    }
}

pub fn connection(connection: Connection) -> ConnectionDto {
    ConnectionDto {
        id: connection.id.to_string(),
        server_id: connection.server_id,
        account_name: connection.account.name,
        created_at: time(connection.created_at),
    }
}

fn place(source: &SourceId, path: &DocumentPath) -> PlaceDto {
    PlaceDto {
        source_id: source.to_string(),
        path: path.to_string(),
    }
}

pub fn edit(edit: &Edit) -> EditDto {
    EditDto {
        id: edit.id.to_string(),
        place: place(&edit.source, &edit.path),
        is_open: edit.closed_at.is_none(),
        unsaved: edit.unsaved.as_ref().map(|unsaved| UnsavedDto {
            reason: match unsaved.reason {
                UnsavedReason::Unavailable => UnsavedReasonDto::Unavailable,
                UnsavedReason::Changed => UnsavedReasonDto::Changed,
                UnsavedReason::Missing => UnsavedReasonDto::Missing,
                UnsavedReason::Locked => UnsavedReasonDto::Locked,
                UnsavedReason::Refused => UnsavedReasonDto::Refused,
            },
            since: time(unsaved.since),
        }),
        saved_as: edit
            .saved_as
            .as_ref()
            .map(|(source, path)| place(source, path)),
    }
}

pub fn open_edit(open: OpenEdit) -> OpenEditDto {
    let (access, notice, locked_by) = match open.access {
        Access::Edit { is_protected: true } => (AccessDto::Edit, None, None),
        Access::Edit {
            is_protected: false,
        } => (AccessDto::Edit, Some(AccessNotice::NotProtected), None),
        Access::View(ViewReason::NoPermission) => {
            (AccessDto::View, Some(AccessNotice::NoPermission), None)
        }
        Access::View(ViewReason::Format) => (AccessDto::View, Some(AccessNotice::Format), None),
        Access::View(ViewReason::LockedBy(name)) => {
            (AccessDto::View, Some(AccessNotice::Locked), name)
        }
    };
    let ends = open
        .expires_at
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default();
    OpenEditDto {
        edit: edit(&open.edit),
        editor_url: open.url,
        access_token: open.token,
        access_token_ttl: u64::try_from(ends.as_millis()).unwrap_or(u64::MAX),
        access,
        notice,
        locked_by,
    }
}

pub fn conflict_choice(choice: ConflictChoiceDto) -> ConflictChoice {
    match choice {
        ConflictChoiceDto::Overwrite => ConflictChoice::Overwrite,
        ConflictChoiceDto::Copy => ConflictChoice::Copy,
        ConflictChoiceDto::Discard => ConflictChoice::Discard,
    }
}

pub fn encrypted_file(file: EncryptedFile) -> EncryptedFileDto {
    EncryptedFileDto {
        id: file.id.to_string(),
        revision: file.revision,
        kid: file.record.kid,
        sealed: file.record.sealed,
    }
}
