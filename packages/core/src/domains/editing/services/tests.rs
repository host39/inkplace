use std::sync::Arc;
use std::time::{Duration, SystemTime};

use uuid::Uuid;

use crate::domains::connections::{AppPassword, CloudServer, ConnectionService, ServerKind};
use crate::domains::editing::{
    Access, ConflictChoice, Edit, EditGrant, EditService, LockRequest, LockResult, OpenEdit,
    PutResult, UnsavedReason, ViewReason,
};
use crate::domains::library::{DocumentPath, SourceCatalog, SourceId, SourceKind};
use crate::ports::accounts::Caller;
use crate::testing::{
    ClearCipher, Connections, Edits, FakeAccounts, FakeCloud, FakeEditor, FakeEncryption,
    FakeLocalFiles, Files, OpenedDocuments, Spool, bytes, text,
};

const PLAN: &str = "team/plan.docx";

struct World {
    accounts: Arc<FakeAccounts>,
    edits: Arc<Edits>,
    spool: Arc<Spool>,
    mine: Files,
    folder: Files,
    /// The files of the connected account.
    cloud: Files,
    service: EditService,
    ada: Caller,
    connection: Uuid,
}

/// One editor window.
struct Window {
    caller: Caller,
    grant: EditGrant,
    open: OpenEdit,
}

impl World {
    async fn new() -> Self {
        let accounts = Arc::new(FakeAccounts::default());
        let ada = accounts.add("ada");
        let gateway = Arc::new(FakeCloud::default());
        let cloud = gateway.files.clone();
        cloud.state().locks_change_revision = true;
        cloud.put(PLAN, "one");
        let mine = Files::new(SourceId::my_files(), SourceKind::MyFiles);
        mine.state().has_no_locks = true;
        let folder = Files::new(SourceId::parse("team").expect("id"), SourceKind::Folder);
        folder.state().has_no_locks = true;

        let server = CloudServer {
            id: "cloud".to_owned(),
            name: "Cloud".to_owned(),
            kind: ServerKind::Nextcloud,
            url: "http://cloud".to_owned(),
            public_url: "http://cloud".to_owned(),
            oauth: None,
        };
        let connections = Arc::new(ConnectionService::new(
            vec![server],
            Arc::new(Connections::default()),
            gateway,
            Arc::new(ClearCipher),
        ));
        let login = AppPassword {
            username: "ada".to_owned(),
            password: "app-password".to_owned(),
        };
        let connection = connections
            .connect(&ada, "cloud", login)
            .await
            .expect("connected")
            .id;
        let local = FakeLocalFiles {
            mine: mine.clone(),
            folders: vec![folder.clone()],
        };
        let catalog = Arc::new(SourceCatalog::new(Arc::new(local), connections.clone()));
        let edits = Arc::new(Edits::default());
        let spool = Arc::new(Spool::default());
        let service = EditService::new(
            edits.clone(),
            catalog,
            Arc::new(OpenedDocuments::default()),
            accounts.clone(),
            Arc::new(FakeEncryption::default()),
            spool.clone(),
            Some(Arc::new(FakeEditor)),
        );
        Self {
            accounts,
            edits,
            spool,
            mine,
            folder,
            cloud,
            service,
            ada,
            connection,
        }
    }

    async fn open(&self, caller: &Caller, source: &SourceId, path: &str) -> Window {
        let path = DocumentPath::parse(path).expect("path");
        let open = self
            .service
            .open(caller, source, &path)
            .await
            .expect("opened");
        let (caller, grant) = self
            .service
            .authorize(&open.token, open.edit.id)
            .await
            .expect("looked up")
            .expect("allowed");
        Window {
            caller,
            grant,
            open,
        }
    }

    /// Opens the document of the connected account and loads it, as the editor does.
    async fn start(&self) -> Window {
        let source = SourceId::connection(self.connection);
        let window = self.open(&self.ada, &source, PLAN).await;
        self.lock(&window, LockRequest::Lock("L".to_owned())).await;
        self.load(&window).await;
        window
    }

    async fn load(&self, window: &Window) -> String {
        let (size, content) = self
            .service
            .contents(&window.caller, &window.grant)
            .await
            .expect("loaded");
        let content = text(content).await;
        assert_eq!(size, content.len() as u64);
        content
    }

    async fn lock(&self, window: &Window, request: LockRequest) -> LockResult {
        self.service
            .lock(&window.caller, &window.grant, request)
            .await
            .expect("answered")
    }

    async fn close(&self, window: &Window) {
        self.lock(window, LockRequest::Unlock("L".to_owned())).await;
    }

    async fn put(&self, window: &Window, content: &str) -> PutResult {
        self.service
            .put(&window.caller, &window.grant, Some("L"), bytes(content))
            .await
            .expect("answered")
    }

    async fn edit(&self, window: &Window) -> Edit {
        self.service
            .get(&window.caller, window.grant.edit_id)
            .await
            .expect("found")
    }

    /// Lets `time` pass for every document, then tidies up.
    async fn wait(&self, time: Duration) {
        self.edits.change(|edit| {
            edit.touched_at -= time;
            if let Some(lock) = &mut edit.editor_lock {
                lock.expires_at -= time;
            }
            if let Some(lock) = &mut edit.source_lock {
                lock.expires_at -= time;
            }
            if let Some(unsaved) = &mut edit.unsaved {
                unsaved.since -= time;
            }
        });
        self.service.sweep().await.expect("swept");
    }
}

const MINUTES: Duration = Duration::from_secs(6 * 60);
const DAY: Duration = Duration::from_secs(25 * 60 * 60);

#[tokio::test]
async fn saves_to_the_file_and_gives_the_lock_back() {
    let world = World::new().await;
    let window = world.start().await;
    assert_eq!(window.open.access, Access::Edit { is_protected: true });
    assert!(world.cloud.state().lock.is_some());

    for content in ["two", "three"] {
        let saved = world.put(&window, content).await;
        assert!(matches!(saved, PutResult::Saved { .. }), "{saved:?}");
        assert_eq!(world.cloud.text(PLAN).as_deref(), Some(content));
    }
    assert!(world.spool.is_empty());

    world.close(&window).await;
    assert!(world.cloud.state().lock.is_none());
    // The last save arrives after the window is gone.
    let late = world
        .service
        .put(&window.caller, &window.grant, Some("L"), bytes("four"))
        .await
        .expect("answered");
    assert!(matches!(late, PutResult::Saved { .. }), "{late:?}");
    assert_eq!(world.cloud.text(PLAN).as_deref(), Some("four"));

    world.wait(MINUTES).await;
    assert!(world.edit(&window).await.closed_at.is_some());
    assert!(world.cloud.state().lock.is_none());
    assert_eq!(world.cloud.paths(), [PLAN]);
}

#[tokio::test]
async fn writes_nothing_when_nothing_changed() {
    let world = World::new().await;
    let window = world.start().await;
    let saved = world.put(&window, "one").await;
    assert!(matches!(saved, PutResult::Saved { .. }));
    assert_eq!(world.cloud.state().writes, 0);
    assert!(world.spool.is_empty());
}

#[tokio::test]
async fn a_new_revision_of_the_same_content_is_no_conflict() {
    let world = World::new().await;
    let window = world.start().await;
    world.cloud.put(PLAN, "one");
    let saved = world.put(&window, "two").await;
    assert!(matches!(saved, PutResult::Saved { .. }), "{saved:?}");
    assert_eq!(world.cloud.text(PLAN).as_deref(), Some("two"));
}

#[tokio::test]
async fn never_overwrites_what_the_editor_has_not_seen() {
    let world = World::new().await;
    let window = world.start().await;
    world.cloud.put(PLAN, "theirs");
    assert_eq!(
        world.put(&window, "ours").await,
        PutResult::Conflict(UnsavedReason::Changed)
    );
    assert_eq!(world.cloud.text(PLAN).as_deref(), Some("theirs"));
    let waiting = world.service.list_unsaved(&world.ada).await.expect("list");
    assert_eq!(waiting.len(), 1);
    assert_eq!(world.load(&window).await, "ours", "nothing is lost");
}

#[tokio::test]
async fn the_person_decides_about_a_conflict() {
    for choice in [
        ConflictChoice::Overwrite,
        ConflictChoice::Copy,
        ConflictChoice::Discard,
    ] {
        let world = World::new().await;
        let window = world.start().await;
        world.cloud.put(PLAN, "theirs");
        world.put(&window, "ours").await;
        let id = window.grant.edit_id;
        let edit = world
            .service
            .resolve(&world.ada, id, choice)
            .await
            .expect("resolved");
        assert!(edit.unsaved.is_none());
        assert!(world.spool.is_empty());

        let original = world.cloud.text(PLAN).expect("still there");
        match choice {
            ConflictChoice::Overwrite => assert_eq!(original, "ours"),
            ConflictChoice::Discard => {
                assert_eq!(original, "theirs");
                assert!(edit.closed_at.is_some());
                assert_eq!(world.cloud.paths(), [PLAN]);
            }
            ConflictChoice::Copy => {
                assert_eq!(original, "theirs");
                let (_, copy) = edit.saved_as.expect("a copy");
                assert_eq!(world.cloud.text(copy.as_str()).as_deref(), Some("ours"));
                // The open window goes on with the copy.
                let saved = world.put(&window, "more").await;
                assert!(matches!(saved, PutResult::Saved { .. }), "{saved:?}");
                assert_eq!(world.cloud.text(copy.as_str()).as_deref(), Some("more"));
                assert_eq!(world.cloud.text(PLAN).as_deref(), Some("theirs"));
            }
        }
        let again = world.service.resolve(&world.ada, id, choice).await;
        assert!(again.is_err());
    }
}

#[tokio::test]
async fn an_undecided_conflict_ends_in_a_copy() {
    let world = World::new().await;
    let window = world.start().await;
    world.cloud.put(PLAN, "theirs");
    world.put(&window, "ours").await;
    world.wait(Duration::ZERO).await;
    assert_eq!(world.cloud.paths().len(), 1, "the window is still open");

    world.close(&window).await;
    world.wait(MINUTES).await;
    let edit = world.edit(&window).await;
    let (_, copy) = edit.saved_as.expect("a copy");
    assert_eq!(world.cloud.text(copy.as_str()).as_deref(), Some("ours"));
    assert_eq!(world.cloud.text(PLAN).as_deref(), Some("theirs"));
    assert!(edit.closed_at.is_some());
    assert!(world.spool.is_empty());
    assert!(world.cloud.state().lock.is_none());
}

#[tokio::test]
async fn a_deleted_file_is_not_brought_back_unasked() {
    let world = World::new().await;
    let window = world.start().await;
    world.cloud.remove(PLAN);
    assert_eq!(
        world.put(&window, "ours").await,
        PutResult::Conflict(UnsavedReason::Missing)
    );
    assert!(world.cloud.paths().is_empty());
    world
        .service
        .resolve(&world.ada, window.grant.edit_id, ConflictChoice::Overwrite)
        .await
        .expect("written again");
    assert_eq!(world.cloud.text(PLAN).as_deref(), Some("ours"));
}

#[tokio::test]
async fn changes_wait_for_a_source_that_does_not_answer() {
    let world = World::new().await;
    let window = world.start().await;
    world.cloud.state().is_offline = true;
    assert_eq!(world.put(&window, "two").await, PutResult::Waiting);
    assert_eq!(world.put(&window, "three").await, PutResult::Waiting);
    assert_eq!(world.spool.len(), 1, "only the newest is kept");
    world.wait(MINUTES).await;
    assert_eq!(world.spool.len(), 1);

    world.cloud.state().is_offline = false;
    world.wait(Duration::ZERO).await;
    assert_eq!(world.cloud.text(PLAN).as_deref(), Some("three"));
    assert!(world.spool.is_empty());
}

#[tokio::test]
async fn a_source_that_forgot_the_lock_is_no_conflict() {
    let world = World::new().await;
    let window = world.start().await;
    world.cloud.state().lock = None;
    let saved = world.put(&window, "two").await;
    assert!(matches!(saved, PutResult::Saved { .. }), "{saved:?}");
    assert_eq!(world.cloud.text(PLAN).as_deref(), Some("two"));
    assert!(world.cloud.state().lock.is_some());
}

#[tokio::test]
async fn changes_go_to_my_files_when_the_source_stays_away() {
    let world = World::new().await;
    let window = world.start().await;
    world.cloud.state().is_offline = true;
    world.put(&window, "two").await;
    world.wait(DAY).await;
    let (source, copy) = world.edit(&window).await.saved_as.expect("a copy");
    assert_eq!(source, SourceId::my_files());
    assert_eq!(world.mine.text(copy.as_str()).as_deref(), Some("two"));
    assert!(world.spool.is_empty());
}

#[tokio::test]
async fn a_lock_of_someone_else_makes_the_document_read_only() {
    let world = World::new().await;
    world.cloud.state().lock = Some(("theirs".to_owned(), Some("Grace".to_owned())));
    let window = world.start_view().await;
    assert_eq!(
        window.open.access,
        Access::View(ViewReason::LockedBy(Some("Grace".to_owned())))
    );
    let refused = world
        .service
        .put(&window.caller, &window.grant, None, bytes("two"))
        .await;
    assert!(refused.is_err());
    assert_eq!(world.cloud.text(PLAN).as_deref(), Some("one"));
    assert!(world.spool.is_empty());
}

#[tokio::test]
async fn a_document_without_write_access_opens_read_only() {
    let world = World::new().await;
    world.cloud.state().is_read_only = true;
    let window = world.start_view().await;
    assert_eq!(window.open.access, Access::View(ViewReason::NoPermission));
    let info = world
        .service
        .file_info(&window.caller, &window.grant)
        .await
        .expect("info");
    assert!(!info.can_write);
    assert_eq!((info.name.as_str(), info.size), ("plan.docx", 3));
    assert!(world.cloud.state().lock.is_none());
    let lock = LockRequest::Lock("L".to_owned());
    let refused = world
        .service
        .lock(&window.caller, &window.grant, lock)
        .await;
    assert!(refused.is_err());

    world.mine.put("old.doc", "one");
    let old = world
        .open(&world.ada, &SourceId::my_files(), "old.doc")
        .await;
    assert_eq!(old.open.access, Access::View(ViewReason::Format));
    assert!(old.open.url.contains("/view/"));
}

impl World {
    async fn start_view(&self) -> Window {
        let source = SourceId::connection(self.connection);
        self.open(&self.ada, &source, PLAN).await
    }
}

#[tokio::test]
async fn takes_the_lock_again_when_it_ran_out() {
    let world = World::new().await;
    let window = world.start().await;
    world.cloud.state().lock = None;
    let refreshed = world
        .lock(&window, LockRequest::Refresh("L".to_owned()))
        .await;
    assert!(matches!(refreshed, LockResult::Done { .. }));
    assert!(world.cloud.state().lock.is_some());

    // Someone else was faster this time.
    world.cloud.state().lock = Some(("theirs".to_owned(), None));
    assert_eq!(
        world.put(&window, "two").await,
        PutResult::Conflict(UnsavedReason::Locked)
    );
    world.cloud.state().lock = None;
    world.wait(Duration::ZERO).await;
    assert_eq!(world.cloud.text(PLAN).as_deref(), Some("two"));
}

#[tokio::test]
async fn follows_the_lock_rules_of_wopi() {
    let world = World::new().await;
    let window = world.start().await;
    let id = |id: &str| id.to_owned();
    for request in [
        LockRequest::Lock(id("M")),
        LockRequest::Refresh(id("M")),
        LockRequest::Unlock(id("M")),
        LockRequest::Relock {
            old: id("M"),
            new: id("N"),
        },
    ] {
        assert_eq!(
            world.lock(&window, request).await,
            LockResult::Mismatch(id("L"))
        );
    }
    let relock = LockRequest::Relock {
        old: id("L"),
        new: id("N"),
    };
    world.lock(&window, relock).await;
    let LockResult::Done { lock, .. } = world.lock(&window, LockRequest::Get).await else {
        panic!("the lock");
    };
    assert_eq!(lock, "N");
    assert_eq!(
        world.put(&window, "two").await,
        PutResult::Mismatch(id("N"))
    );
    assert!(world.spool.is_empty());
}

#[tokio::test]
async fn only_an_empty_file_is_filled_without_a_lock() {
    let world = World::new().await;
    let put = async |path: &str| {
        let window = world.open(&world.ada, &SourceId::my_files(), path).await;
        world
            .service
            .put(&window.caller, &window.grant, None, bytes("text"))
            .await
            .expect("answered")
    };
    world.mine.put("new.docx", "");
    world.mine.put("full.docx", "one");
    assert!(matches!(put("new.docx").await, PutResult::Saved { .. }));
    assert_eq!(world.mine.text("new.docx").as_deref(), Some("text"));
    assert_eq!(put("full.docx").await, PutResult::Mismatch(String::new()));
    assert_eq!(world.mine.text("full.docx").as_deref(), Some("one"));
}

#[tokio::test]
async fn people_work_together_on_a_shared_folder_only() {
    let world = World::new().await;
    let bob = world.accounts.add("bob");
    world.folder.put("a.docx", "one");
    let team = SourceId::parse("team").expect("id");
    let ada = world.open(&world.ada, &team, "a.docx").await;
    let both = world.open(&bob, &team, "a.docx").await;
    assert_eq!(ada.grant.edit_id, both.grant.edit_id);
    assert_eq!(
        both.open.access,
        Access::Edit {
            is_protected: false
        }
    );
    world.edit(&ada).await;
    world.edit(&both).await;

    world.mine.put("a.docx", "one");
    let mine = SourceId::my_files();
    let first = world.open(&world.ada, &mine, "a.docx").await;
    let second = world.open(&bob, &mine, "a.docx").await;
    assert_ne!(first.grant.edit_id, second.grant.edit_id);
    let foreign = world.service.get(&bob, first.grant.edit_id).await;
    assert!(foreign.is_err());
}

#[tokio::test]
async fn a_token_opens_one_document_until_a_new_password() {
    let world = World::new().await;
    let window = world.start().await;
    let authorize = async |token: &str, id: Uuid| {
        world
            .service
            .authorize(token, id)
            .await
            .expect("looked up")
            .is_some()
    };
    let (token, id) = (window.open.token.as_str(), window.grant.edit_id);
    assert!(authorize(token, id).await);
    assert!(!authorize(token, Uuid::new_v4()).await);
    assert!(!authorize("made-up", id).await);
    world.accounts.end_access(&world.ada);
    assert!(!authorize(token, id).await);
    let next = world.start().await;
    assert!(authorize(&next.open.token, next.grant.edit_id).await);
}

#[tokio::test]
async fn an_account_stays_connected_while_a_document_is_open() {
    let world = World::new().await;
    let window = world.start().await;
    let refused = world
        .service
        .disconnect(&world.ada, world.connection)
        .await
        .expect_err("in use");
    assert_eq!(refused.code(), "CONNECTION_IN_USE");
    world.close(&window).await;
    world
        .service
        .disconnect(&world.ada, world.connection)
        .await
        .expect("disconnected");
    let gone = world.service.contents(&window.caller, &window.grant).await;
    assert!(gone.is_err());
}

#[tokio::test]
async fn a_restart_loses_nothing() {
    let world = World::new().await;
    let window = world.start().await;
    world.cloud.state().is_offline = true;
    world.put(&window, "two").await;
    let edit = world.edit(&window).await;
    let unsaved = edit.unsaved.expect("on the disk");
    assert!(unsaved.since <= SystemTime::now());
    // Left behind by a crash in the middle of a save.
    world
        .service
        .spool
        .receive(bytes("half"))
        .await
        .expect("kept");
    world.wait(Duration::ZERO).await;
    assert_eq!(world.spool.len(), 1);
    assert_eq!(world.load(&window).await, "two");
}

#[tokio::test]
async fn a_late_save_does_not_overwrite_what_only_another_window_has_seen() {
    let world = World::new().await;
    let first = world.start().await;
    world.close(&first).await;
    world.cloud.put(PLAN, "theirs");
    let second = world.start_view().await;
    assert_eq!(world.load(&second).await, "theirs");

    assert_eq!(
        world.put(&first, "ours").await,
        PutResult::Conflict(UnsavedReason::Changed)
    );
    assert_eq!(world.cloud.text(PLAN).as_deref(), Some("theirs"));
    assert_eq!(world.load(&second).await, "ours", "nothing is lost");
}

#[tokio::test]
async fn a_late_save_works_after_another_window_loaded_the_same_content() {
    let world = World::new().await;
    world.cloud.state().locks_change_revision = false;
    let first = world.start().await;
    world.close(&first).await;
    let second = world.start_view().await;
    world
        .service
        .file_info(&second.caller, &second.grant)
        .await
        .expect("info");
    world.load(&second).await;

    let saved = world.put(&first, "two").await;
    assert!(matches!(saved, PutResult::Saved { .. }), "{saved:?}");
    assert_eq!(world.cloud.text(PLAN).as_deref(), Some("two"));
}
