//! From the types of the core to those on the wire.

use std::time::SystemTime;

use inkspace_contracts::{
    AccessDto, AccessNotice, AnswerDto, CertificateDto, CloudServerDto, ConflictChoiceDto,
    ConnectionDto, CountsDto, DocumentKindDto, DocumentsDto, EditDto, EditorStatusDto,
    EncryptedFileDto, EntryDto, OpenEditDto, PlaceDto, SearchHitDto, SearchResultsDto,
    SignInMethodDto, SmartFilterDto, SnippetDto, SourceCheckDto, SourceDto, SourceKindDto,
    SourceStatusDto, StartedSignInDto, UnsavedDto, UnsavedReasonDto,
};
use inkspace_core::{
    Access, Answer, CloudServer, ConflictChoice, Connection, DocumentKind, DocumentPath,
    DomainError, DomainResult, Edit, EditorInfo, EncryptedFile, Entry, Found, Listing, OpenEdit,
    SearchResults, SignInMethod, SmartFilter, SourceCheck, SourceId, SourceInfo, SourceKind,
    SourceStatus, StartedSignIn, UnsavedReason, ViewReason,
};
use inkspace_security::CertificateInfo;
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
        account: info.account,
        address: info.address,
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

fn document_kind_dto(kind: DocumentKind) -> DocumentKindDto {
    match kind {
        DocumentKind::Document => DocumentKindDto::Document,
        DocumentKind::Spreadsheet => DocumentKindDto::Spreadsheet,
        DocumentKind::Presentation => DocumentKindDto::Presentation,
    }
}

pub fn entry(source: &SourceId, entry: Entry) -> EntryDto {
    EntryDto {
        source_id: source.to_string(),
        name: entry.path.name().to_owned(),
        kind: entry.kind().map(document_kind_dto),
        path: entry.path.to_string(),
        is_folder: entry.is_folder,
        size: entry.size,
        modified_at: entry.modified.map(time),
        opened_at: None,
        is_reachable: true,
        can_write: entry.can_write,
    }
}

pub fn found(found: Found) -> EntryDto {
    EntryDto {
        opened_at: found.opened_at.map(time),
        is_reachable: found.is_reachable,
        ..entry(&found.source, found.entry)
    }
}

pub fn listing(listing: Listing) -> DocumentsDto {
    DocumentsDto {
        documents: listing.documents.into_iter().map(found).collect(),
        sources: statuses(listing.sources),
    }
}

/// The code and the message of a problem, without what only the log may say.
fn problem(error: &DomainError) -> (String, String) {
    match error {
        DomainError::Internal { .. } => (
            "INTERNAL_ERROR".to_owned(),
            "An unexpected error occurred".to_owned(),
        ),
        error => (error.code().to_owned(), error.to_string()),
    }
}

fn statuses(statuses: Vec<SourceStatus>) -> Vec<SourceStatusDto> {
    let statuses = statuses.into_iter().map(|status| {
        let (code, error) = status.problem.as_ref().map(problem).unzip();
        SourceStatusDto {
            source: source(status.info),
            error,
            code,
        }
    });
    statuses.collect()
}

pub fn source_check(check: SourceCheck) -> SourceCheckDto {
    let number = |count: usize| u32::try_from(count).unwrap_or(u32::MAX);
    let (code, error) = check.problem.as_deref().map(problem).unzip();
    SourceCheckDto {
        source_id: check.source.to_string(),
        counts: check.counts.map(|counts| CountsDto {
            documents: number(counts.documents),
            spreadsheets: number(counts.spreadsheets),
            presentations: number(counts.presentations),
            is_complete: counts.is_complete,
        }),
        checked_at: time(check.checked_at),
        failing_since: check.failing_since.map(time),
        error,
        code,
    }
}

pub fn search_results(results: SearchResults) -> SearchResultsDto {
    let hits = results.hits.into_iter().map(|hit| SearchHitDto {
        entry: found(hit.found),
        snippet: hit.snippet.map(|snippet| SnippetDto {
            before: snippet.before,
            matched: snippet.matched,
            after: snippet.after,
        }),
    });
    SearchResultsDto {
        hits: hits.collect(),
        sources: statuses(results.sources),
        is_complete: results.is_complete,
    }
}

pub fn smart_filter(filter: SmartFilter) -> SmartFilterDto {
    SmartFilterDto {
        words: filter.words,
        kind: filter.kind.map(document_kind_dto),
        source_id: filter.source.map(|source| source.id.to_string()),
        changed_from: filter.changed_from.map(|day| day.to_string()),
        changed_to: filter.changed_to.map(|day| day.to_string()),
    }
}

pub fn answer(answer: Answer) -> AnswerDto {
    AnswerDto {
        text: answer.text,
        documents: answer.documents.into_iter().map(found).collect(),
        sources: statuses(answer.sources),
    }
}

pub fn editor(editor: Option<DomainResult<EditorInfo>>) -> EditorStatusDto {
    let is_set_up = editor.is_some();
    let info = editor.and_then(Result::ok);
    let is_connected = info.is_some();
    let info = info.unwrap_or_default();
    EditorStatusDto {
        is_set_up,
        is_connected,
        address: is_connected.then_some(info.address),
        editable: info.editable,
        viewable: info.viewable,
    }
}

pub fn certificate(server: &CloudServer, certificate: CertificateInfo) -> CertificateDto {
    CertificateDto {
        server_name: server.name.clone(),
        server_url: server.public_url.clone(),
        subject: certificate.subject,
        issuer: certificate.issuer,
        fingerprint: certificate.fingerprint,
        expires_at: time(certificate.expires_at),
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
        saved_at: edit.saved_at.map(time),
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
