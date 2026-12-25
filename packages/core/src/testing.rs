//! In-memory implementations of the ports.
//!
//! [`Files`] stands for a place documents live in. Tests change it behind the back of the services
//! the way other programs would.

use std::collections::BTreeMap;
use std::io;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, SystemTime};

use async_trait::async_trait;
use bytes::Bytes;
use futures_util::{StreamExt, stream};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::domains::connections::{
    CloudGateway, CloudServer, Connection, ConnectionRepository, ConnectionService, Credential,
    CredentialSource, RemoteAccount, StartedGrant, TokenGrant,
};
use crate::domains::editing::{
    Edit, EditGrant, EditRepository, Editor, EditorAction, EditorInfo, SpoolStore, Spooled,
};
use crate::domains::encrypted::{EncryptedFile, EncryptedFileRepository};
use crate::domains::library::error::{
    changed, exists, locked, missing, sign_in_expired, unavailable,
};
use crate::domains::library::{
    ByteStream, DocumentFilter, DocumentPath, Entry, LibraryService, LocalFiles, Locking, OpenFile,
    Opened, OpenedRepository, Replace, Source, SourceCatalog, SourceId, SourceInfo, SourceKind,
};
use crate::domains::search::TextReader;
use crate::ports::accounts::{Accounts, Caller};
use crate::ports::encryption::Encryption;
use crate::ports::secret_cipher::SecretCipher;
use crate::shared::errors::{DomainError, DomainResult};

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().expect("no panic while locked")
}

/// `text` as the services receive content.
pub fn bytes(text: &str) -> ByteStream {
    let chunk = Bytes::copy_from_slice(text.as_bytes());
    Box::pin(stream::iter([Ok::<_, io::Error>(chunk)]))
}

/// Reads content to its end.
pub async fn text(mut content: ByteStream) -> String {
    let mut all = Vec::new();
    while let Some(chunk) = content.next().await {
        all.extend_from_slice(&chunk.expect("readable"));
    }
    String::from_utf8(all).expect("text")
}

/// Content and lock state of a [`Files`]. Fields are what a test wants the source to do.
#[derive(Default)]
pub struct FilesState {
    files: BTreeMap<String, (String, u64)>,
    revision: u64,
    /// The token of the lock and its holder: `None` for Inkspace.
    pub lock: Option<(String, Option<String>)>,
    pub is_offline: bool,
    pub has_no_locks: bool,
    pub is_read_only: bool,
    /// Like Nextcloud: a lock or unlock gives the file a new revision.
    pub locks_change_revision: bool,
    /// How many writes reached a file.
    pub writes: usize,
}

#[derive(Clone)]
pub struct Files {
    info: SourceInfo,
    state: Arc<Mutex<FilesState>>,
}

impl Files {
    pub fn new(id: SourceId, kind: SourceKind) -> Self {
        Self {
            info: SourceInfo {
                name: id.to_string(),
                id,
                kind,
                account: None,
                address: None,
                is_writable: true,
            },
            state: Arc::default(),
        }
    }

    pub fn state(&self) -> MutexGuard<'_, FilesState> {
        lock(&self.state)
    }

    /// Changes a file the way another program does.
    pub fn put(&self, path: &str, text: &str) {
        self.state().put(path, text);
    }

    pub fn remove(&self, path: &str) {
        self.state().files.remove(path);
    }

    pub fn text(&self, path: &str) -> Option<String> {
        self.state().files.get(path).map(|(text, _)| text.clone())
    }

    pub fn paths(&self) -> Vec<String> {
        self.state().files.keys().cloned().collect()
    }

    fn online(&self) -> DomainResult<MutexGuard<'_, FilesState>> {
        let state = self.state();
        if state.is_offline {
            Err(unavailable(&self.info.name))
        } else {
            Ok(state)
        }
    }
}

impl FilesState {
    fn put(&mut self, path: &str, text: &str) {
        self.revision += 1;
        self.files
            .insert(path.to_owned(), (text.to_owned(), self.revision));
    }

    fn entry(&self, path: &DocumentPath) -> DomainResult<Entry> {
        let (text, revision) = self.files.get(path.as_str()).ok_or_else(|| missing(path))?;
        Ok(Entry {
            path: path.clone(),
            is_folder: false,
            size: text.len() as u64,
            modified: Some(SystemTime::UNIX_EPOCH + Duration::from_secs(*revision)),
            revision: revision.to_string(),
            can_write: !self.is_read_only,
            is_external: false,
        })
    }

    fn locking(&mut self, path: &DocumentPath) {
        if self.locks_change_revision {
            self.revision += 1;
            let revision = self.revision;
            if let Some(file) = self.files.get_mut(path.as_str()) {
                file.1 = revision;
            }
        }
    }
}

#[async_trait]
impl Source for Files {
    fn info(&self) -> &SourceInfo {
        &self.info
    }

    async fn stat(&self, path: &DocumentPath) -> DomainResult<Entry> {
        self.online()?.entry(path)
    }

    async fn list(&self, _folder: &DocumentPath) -> DomainResult<Vec<Entry>> {
        self.find(&DocumentFilter::default()).await
    }

    async fn find(&self, filter: &DocumentFilter) -> DomainResult<Vec<Entry>> {
        let state = self.online()?;
        let mut found = Vec::new();
        for path in state.files.keys() {
            let entry = state.entry(&DocumentPath::parse(path)?)?;
            if filter.matches(entry.path.name()) {
                found.push(entry);
            }
        }
        Ok(found)
    }

    async fn read(&self, path: &DocumentPath) -> DomainResult<OpenFile> {
        let state = self.online()?;
        let entry = state.entry(path)?;
        let content = bytes(&state.files[path.as_str()].0);
        Ok(OpenFile { entry, content })
    }

    async fn write(
        &self,
        path: &DocumentPath,
        content: ByteStream,
        _size: u64,
        replace: Replace,
        token: Option<&str>,
    ) -> DomainResult<Entry> {
        let content = text(content).await;
        let mut state = self.online()?;
        let current = state.entry(path);
        match replace {
            Replace::Never if current.is_ok() => return Err(exists(path)),
            Replace::Never => {}
            Replace::Revision(revision) => {
                if let Some((held, _)) = &state.lock
                    && token != Some(held)
                {
                    return Err(locked(path));
                }
                let has_lost_lock = token.is_some() && state.lock.is_none();
                if current?.revision != revision || has_lost_lock {
                    return Err(changed(path));
                }
            }
        }
        state.put(path.as_str(), &content);
        state.writes += 1;
        state.entry(path)
    }

    async fn delete(&self, path: &DocumentPath) -> DomainResult<()> {
        self.online()?.files.remove(path.as_str());
        Ok(())
    }

    async fn lock(&self, path: &DocumentPath) -> DomainResult<Locking> {
        let mut state = self.online()?;
        if state.has_no_locks {
            return Ok(Locking::Unsupported);
        }
        if let Some((_, holder)) = &state.lock {
            return Ok(Locking::HeldByOther(holder.clone()));
        }
        let token = Uuid::new_v4().to_string();
        state.lock = Some((token.clone(), None));
        state.locking(path);
        Ok(Locking::Locked(token))
    }

    async fn refresh_lock(&self, path: &DocumentPath, token: &str) -> DomainResult<()> {
        match &self.online()?.lock {
            Some((held, _)) if held == token => Ok(()),
            _ => Err(locked(path)),
        }
    }

    async fn unlock(&self, path: &DocumentPath, token: &str) -> DomainResult<()> {
        self.refresh_lock(path, token).await?;
        let mut state = self.online()?;
        state.lock = None;
        state.locking(path);
        Ok(())
    }

    /// Links look like `<address>/f/<path>`.
    async fn resolve(&self, link: &str) -> DomainResult<Option<DocumentPath>> {
        let state = self.online()?;
        link.split_once("/f/")
            .map(|(_, path)| path)
            .filter(|path| state.files.contains_key(*path))
            .map(DocumentPath::parse)
            .transpose()
    }
}

/// Inkspace Storage, the same for everyone, and folders that are open to everyone.
pub struct FakeLocalFiles {
    pub mine: Files,
    pub folders: Vec<Files>,
}

impl LocalFiles for FakeLocalFiles {
    fn my_files(&self, _caller: &Caller) -> Arc<dyn Source> {
        Arc::new(self.mine.clone())
    }

    fn folders(&self, _caller: &Caller) -> Vec<Arc<dyn Source>> {
        self.folders
            .iter()
            .map(|folder| Arc::new(folder.clone()) as Arc<dyn Source>)
            .collect()
    }
}

/// Edits and grants in memory.
#[derive(Default)]
pub struct Edits {
    edits: Mutex<Vec<Edit>>,
    grants: Mutex<Vec<(Vec<u8>, EditGrant)>>,
}

impl Edits {
    /// Changes every edit, for example to let time pass.
    pub fn change(&self, change: impl Fn(&mut Edit)) {
        lock(&self.edits).iter_mut().for_each(change);
    }
}

#[async_trait]
impl EditRepository for Edits {
    async fn find(&self, id: Uuid) -> DomainResult<Option<Edit>> {
        Ok(lock(&self.edits).iter().find(|edit| edit.id == id).cloned())
    }

    async fn find_open(
        &self,
        owner: Option<Uuid>,
        source: &SourceId,
        path: &DocumentPath,
    ) -> DomainResult<Option<Edit>> {
        let open = self.list_open().await?;
        Ok(open
            .into_iter()
            .find(|edit| edit.owner == owner && edit.source == *source && edit.path == *path))
    }

    async fn list_open(&self) -> DomainResult<Vec<Edit>> {
        let mut edits = lock(&self.edits).clone();
        edits.retain(|edit| edit.closed_at.is_none());
        Ok(edits)
    }

    async fn list_by_user(&self, user_id: Uuid) -> DomainResult<Vec<Edit>> {
        let mut edits = lock(&self.edits).clone();
        edits.retain(|edit| edit.user_id == user_id);
        Ok(edits)
    }

    async fn save(&self, edit: &Edit) -> DomainResult<()> {
        let mut edits = lock(&self.edits);
        edits.retain(|known| known.id != edit.id);
        edits.push(edit.clone());
        Ok(())
    }

    async fn insert_grant(&self, token_hash: &[u8], grant: &EditGrant) -> DomainResult<()> {
        lock(&self.grants).push((token_hash.to_vec(), grant.clone()));
        Ok(())
    }

    async fn find_grant(&self, token_hash: &[u8]) -> DomainResult<Option<EditGrant>> {
        let grants = lock(&self.grants);
        let found = grants.iter().find(|(hash, _)| hash == token_hash);
        Ok(found.map(|(_, grant)| grant.clone()))
    }

    async fn purge(&self, closed_before: SystemTime) -> DomainResult<()> {
        lock(&self.edits).retain(|edit| edit.closed_at.is_none_or(|at| at >= closed_before));
        Ok(())
    }
}

/// What people opened, in memory.
#[derive(Default)]
pub struct OpenedDocuments(Mutex<Vec<(Uuid, Opened)>>);

#[async_trait]
impl OpenedRepository for OpenedDocuments {
    async fn list(&self, user_id: Uuid) -> DomainResult<Vec<Opened>> {
        let known = lock(&self.0);
        let mine = known.iter().filter(|(owner, _)| *owner == user_id);
        let mut opened: Vec<_> = mine.map(|(_, opened)| opened.clone()).collect();
        opened.sort_by_key(|opened| std::cmp::Reverse(opened.at));
        Ok(opened)
    }

    async fn record(&self, user_id: Uuid, opened: &Opened) -> DomainResult<()> {
        self.forget(user_id, &opened.source, Some(&opened.path))
            .await?;
        lock(&self.0).push((user_id, opened.clone()));
        Ok(())
    }

    async fn forget(
        &self,
        user_id: Uuid,
        source: &SourceId,
        path: Option<&DocumentPath>,
    ) -> DomainResult<()> {
        lock(&self.0).retain(|(owner, opened)| {
            *owner != user_id
                || opened.source != *source
                || path.is_some_and(|path| opened.path != *path)
        });
        Ok(())
    }
}

/// Accounts that turned encryption on, with the id of their key.
#[derive(Default)]
pub struct FakeEncryption(Mutex<BTreeMap<Uuid, String>>);

impl FakeEncryption {
    pub fn turn_on(&self, user_id: Uuid, kid: &str) {
        lock(&self.0).insert(user_id, kid.to_owned());
    }
}

#[async_trait]
impl Encryption for FakeEncryption {
    async fn admit(&self, user_id: Uuid, kid: Option<&str>) -> DomainResult<()> {
        if lock(&self.0).get(&user_id).map(String::as_str) == kid {
            Ok(())
        } else {
            Err(DomainError::business_rule("Not this key.", "NOT_ADMITTED"))
        }
    }
}

/// Encrypted files in memory.
#[derive(Default)]
pub struct EncryptedFiles(Mutex<Vec<EncryptedFile>>);

#[async_trait]
impl EncryptedFileRepository for EncryptedFiles {
    async fn list(&self, user_id: Uuid) -> DomainResult<Vec<EncryptedFile>> {
        let mut files = lock(&self.0).clone();
        files.retain(|file| file.user_id == user_id);
        Ok(files)
    }

    async fn find(&self, user_id: Uuid, id: Uuid) -> DomainResult<Option<EncryptedFile>> {
        let files = self.list(user_id).await?;
        Ok(files.into_iter().find(|file| file.id == id))
    }

    async fn save(&self, file: &EncryptedFile) -> DomainResult<bool> {
        let mut files = lock(&self.0);
        let same = |known: &EncryptedFile| known.user_id == file.user_id && known.id == file.id;
        let before = files.iter().find(|known| same(known));
        if before.map_or(0, |known| known.revision) + 1 != file.revision {
            return Ok(false);
        }
        files.retain(|known| !same(known));
        files.push(file.clone());
        Ok(true)
    }

    async fn delete(&self, user_id: Uuid, id: Uuid, revision: i64) -> DomainResult<bool> {
        let mut files = lock(&self.0);
        let before = files.len();
        files.retain(|file| (file.user_id, file.id, file.revision) != (user_id, id, revision));
        Ok(files.len() < before)
    }

    async fn list_content(&self) -> DomainResult<Vec<Uuid>> {
        Ok(lock(&self.0).iter().map(|file| file.content_id).collect())
    }
}

/// Connections in memory, oldest first.
#[derive(Default)]
pub struct Connections(Mutex<Vec<Connection>>);

impl Connections {
    pub fn all(&self) -> Vec<Connection> {
        lock(&self.0).clone()
    }
}

#[async_trait]
impl ConnectionRepository for Connections {
    async fn list(&self, user_id: Uuid) -> DomainResult<Vec<Connection>> {
        let mut connections = self.all();
        connections.retain(|connection| connection.user_id == user_id);
        Ok(connections)
    }

    async fn find(&self, id: Uuid) -> DomainResult<Option<Connection>> {
        let connections = self.all();
        Ok(connections
            .into_iter()
            .find(|connection| connection.id == id))
    }

    async fn find_account(
        &self,
        user_id: Uuid,
        server_id: &str,
        account_id: &str,
    ) -> DomainResult<Option<Connection>> {
        let connections = self.list(user_id).await?;
        Ok(connections.into_iter().find(|connection| {
            connection.server_id == server_id && connection.account.id == account_id
        }))
    }

    async fn insert(&self, connection: &Connection) -> DomainResult<()> {
        lock(&self.0).push(connection.clone());
        Ok(())
    }

    async fn set_credential(&self, id: Uuid, credential: &[u8]) -> DomainResult<()> {
        for connection in lock(&self.0).iter_mut() {
            if connection.id == id {
                connection.credential = credential.to_vec();
            }
        }
        Ok(())
    }

    async fn delete(&self, id: Uuid) -> DomainResult<()> {
        lock(&self.0).retain(|connection| connection.id != id);
        Ok(())
    }
}

/// Keeps content in memory.
#[derive(Default)]
pub struct Spool(Mutex<BTreeMap<Uuid, String>>);

impl Spool {
    pub fn len(&self) -> usize {
        lock(&self.0).len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[async_trait]
impl SpoolStore for Spool {
    async fn receive(&self, content: ByteStream) -> DomainResult<Spooled> {
        let content = text(content).await;
        let spooled = Spooled {
            id: Uuid::new_v4(),
            size: content.len() as u64,
            sha256: Sha256::digest(&content).to_vec(),
        };
        lock(&self.0).insert(spooled.id, content);
        Ok(spooled)
    }

    async fn open(&self, id: Uuid) -> DomainResult<ByteStream> {
        lock(&self.0)
            .get(&id)
            .map(|content| bytes(content))
            .ok_or_else(|| DomainError::not_found("Content", id))
    }

    async fn remove(&self, id: Uuid) -> DomainResult<()> {
        lock(&self.0).remove(&id);
        Ok(())
    }

    async fn prune(&self, keep: &[Uuid]) -> DomainResult<()> {
        lock(&self.0).retain(|id, _| keep.contains(id));
        Ok(())
    }
}

/// An editor that changes `docx` files and only shows `doc` files.
pub struct FakeEditor;

#[async_trait]
impl Editor for FakeEditor {
    async fn action(&self, extension: &str, edit_id: Uuid) -> DomainResult<EditorAction> {
        let page = |action: &str| Some(format!("https://editor.example/{action}/{edit_id}"));
        Ok(EditorAction {
            edit: page("edit").filter(|_| extension == "docx"),
            view: page("view"),
        })
    }

    async fn check(&self) -> DomainResult<EditorInfo> {
        Ok(EditorInfo {
            address: "https://editor.example".to_owned(),
            editable: vec!["docx".to_owned()],
            viewable: vec!["doc".to_owned()],
        })
    }
}

/// Takes the content of every file for its text.
pub struct PlainText;

#[async_trait]
impl TextReader for PlainText {
    async fn text(&self, _name: &str, content: Vec<u8>) -> DomainResult<String> {
        Ok(String::from_utf8_lossy(&content).into_owned())
    }
}

/// Inkspace Storage, and a library that has nothing else.
pub fn library() -> (Files, Arc<LibraryService>) {
    let mine = Files::new(SourceId::my_files(), SourceKind::MyFiles);
    let connections = Arc::new(ConnectionService::new(
        Vec::new(),
        Arc::new(Connections::default()),
        Arc::new(FakeCloud::default()),
        Arc::new(ClearCipher),
    ));
    let local = FakeLocalFiles {
        mine: mine.clone(),
        folders: Vec::new(),
    };
    let library = LibraryService::new(
        Arc::new(SourceCatalog::new(Arc::new(local), connections.clone())),
        connections,
        Arc::new(FakeEncryption::default()),
        Arc::new(OpenedDocuments::default()),
    );
    (mine, Arc::new(library))
}

/// The accounts of the service, and when their access ended.
#[derive(Default)]
pub struct FakeAccounts(Mutex<Vec<(Caller, Option<SystemTime>)>>);

impl FakeAccounts {
    pub fn add(&self, name: &str) -> Caller {
        let caller = Caller {
            user_id: Uuid::new_v4(),
            name: name.to_owned(),
            is_admin: false,
        };
        lock(&self.0).push((caller.clone(), None));
        caller
    }

    /// What a new password does.
    pub fn end_access(&self, caller: &Caller) {
        for (person, ended_at) in lock(&self.0).iter_mut() {
            if person == caller {
                *ended_at = Some(SystemTime::now());
            }
        }
    }
}

#[async_trait]
impl Accounts for FakeAccounts {
    async fn find(&self, user_id: Uuid) -> DomainResult<Option<Caller>> {
        self.admit(user_id, SystemTime::now()).await
    }

    async fn admit(&self, user_id: Uuid, given_at: SystemTime) -> DomainResult<Option<Caller>> {
        let accounts = lock(&self.0);
        let found = accounts.iter().find(|(person, ended_at)| {
            person.user_id == user_id && ended_at.is_none_or(|ended_at| given_at > ended_at)
        });
        Ok(found.map(|(person, _)| person.clone()))
    }
}

/// Binds a value to its context without hiding it.
pub struct ClearCipher;

impl SecretCipher for ClearCipher {
    fn seal(&self, plain: &[u8], context: &str) -> DomainResult<Vec<u8>> {
        Ok([context.as_bytes(), b"\n", plain].concat())
    }

    fn open(&self, sealed: &[u8], context: &str) -> Option<Vec<u8>> {
        let plain = sealed.strip_prefix(context.as_bytes())?;
        plain.strip_prefix(b"\n").map(<[u8]>::to_vec)
    }
}

/// A server with the account `ada`. It accepts the app password `app-password` and one pair of
/// tokens at a time.
pub struct FakeCloud {
    pub files: Files,
    /// Whether the person has agreed to the sign-in.
    pub has_agreed: Mutex<bool>,
    /// Whether the server fails to say whose a credential is.
    pub has_no_accounts: Mutex<bool>,
    /// The number of the pair of tokens that works.
    pub generation: Mutex<u32>,
    pub revoked: Mutex<Vec<Credential>>,
    /// The credentials the opened sources were given.
    pub credentials: Mutex<Vec<Arc<dyn CredentialSource>>>,
}

impl Default for FakeCloud {
    fn default() -> Self {
        Self {
            files: Files::new(SourceId::my_files(), SourceKind::Nextcloud),
            has_agreed: Mutex::default(),
            has_no_accounts: Mutex::default(),
            generation: Mutex::default(),
            revoked: Mutex::default(),
            credentials: Mutex::default(),
        }
    }
}

impl FakeCloud {
    pub fn tokens(&self) -> TokenGrant {
        let generation = *lock(&self.generation);
        TokenGrant {
            access: format!("access-{generation}"),
            refresh: format!("refresh-{generation}"),
        }
    }
}

#[async_trait]
impl CloudGateway for FakeCloud {
    async fn start(&self, server: &CloudServer) -> DomainResult<StartedGrant> {
        Ok(StartedGrant {
            url: format!("{}/agree", server.public_url),
            user_code: None,
            interval: Duration::from_secs(1),
            secret: "poll-secret".to_owned(),
        })
    }

    async fn poll(&self, _server: &CloudServer, secret: &str) -> DomainResult<Option<Credential>> {
        assert_eq!(secret, "poll-secret");
        Ok(lock(&self.has_agreed).then(|| Credential::Tokens(self.tokens())))
    }

    fn authorize_url(&self, server: &CloudServer, state: &str) -> DomainResult<String> {
        Ok(format!("{}/authorize?state={state}", server.public_url))
    }

    async fn exchange(&self, server: &CloudServer, code: &str) -> DomainResult<Credential> {
        if code == "code" {
            Ok(Credential::Tokens(self.tokens()))
        } else {
            Err(sign_in_expired(&server.name))
        }
    }

    async fn refresh(&self, server: &CloudServer, tokens: &TokenGrant) -> DomainResult<TokenGrant> {
        // Lets others ask at the same time.
        tokio::task::yield_now().await;
        if *tokens != self.tokens() {
            return Err(sign_in_expired(&server.name));
        }
        *lock(&self.generation) += 1;
        Ok(self.tokens())
    }

    async fn revoke(&self, _server: &CloudServer, credential: &Credential) -> DomainResult<()> {
        lock(&self.revoked).push(credential.clone());
        Ok(())
    }

    async fn account(
        &self,
        server: &CloudServer,
        credential: &Credential,
    ) -> DomainResult<RemoteAccount> {
        if *lock(&self.has_no_accounts) {
            return Err(unavailable(&server.name));
        }
        let is_valid = match credential {
            Credential::AppPassword(login) => login.password == "app-password",
            Credential::Tokens(tokens) => *tokens == self.tokens(),
        };
        if !is_valid {
            return Err(sign_in_expired(&server.name));
        }
        Ok(RemoteAccount {
            id: "ada".to_owned(),
            name: "Ada".to_owned(),
        })
    }

    fn source(
        &self,
        _server: &CloudServer,
        info: SourceInfo,
        _account: &RemoteAccount,
        credentials: Arc<dyn CredentialSource>,
    ) -> Arc<dyn Source> {
        lock(&self.credentials).push(credentials);
        Arc::new(Files {
            info,
            state: Arc::clone(&self.files.state),
        })
    }
}
