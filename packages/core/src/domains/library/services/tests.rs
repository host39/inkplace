use std::sync::Arc;
use std::time::SystemTime;

use crate::domains::connections::{AppPassword, CloudServer, ConnectionService, ServerKind};
use crate::domains::library::{
    DocumentFilter, DocumentPath, LibraryService, Opened, OpenedRepository, SourceCatalog,
    SourceId, SourceKind, SourceMonitor,
};
use crate::error::UNAVAILABLE;
use crate::ports::accounts::Caller;
use crate::testing::{
    ClearCipher, Connections, FakeAccounts, FakeCloud, FakeEncryption, FakeLocalFiles, Files,
    OpenedDocuments, bytes,
};

struct World {
    mine: Files,
    cloud: Files,
    connections: Arc<ConnectionService>,
    service: LibraryService,
    monitor: SourceMonitor,
    opened: Arc<OpenedDocuments>,
    ada: Caller,
}

fn world() -> World {
    let gateway = Arc::new(FakeCloud::default());
    let cloud = gateway.files.clone();
    let mine = Files::new(SourceId::my_files(), SourceKind::MyFiles);
    let server = CloudServer {
        id: "cloud".to_owned(),
        name: "Cloud".to_owned(),
        kind: ServerKind::Nextcloud,
        url: "http://cloud".to_owned(),
        public_url: "https://cloud.example".to_owned(),
        oauth: None,
    };
    let connections = Arc::new(ConnectionService::new(
        vec![server],
        Arc::new(Connections::default()),
        gateway,
        Arc::new(ClearCipher),
    ));
    let local = FakeLocalFiles {
        mine: mine.clone(),
        folders: Vec::new(),
    };
    let catalog = Arc::new(SourceCatalog::new(Arc::new(local), connections.clone()));
    let opened = Arc::<OpenedDocuments>::default();
    World {
        mine,
        cloud,
        monitor: SourceMonitor::new(catalog.clone()),
        opened: opened.clone(),
        service: LibraryService::new(
            catalog,
            connections.clone(),
            Arc::new(FakeEncryption::default()),
            opened,
        ),
        connections,
        ada: FakeAccounts::default().add("ada"),
    }
}

impl World {
    async fn connect(&self) {
        let login = AppPassword {
            username: "ada".to_owned(),
            password: "app-password".to_owned(),
        };
        self.connections
            .connect(&self.ada, "cloud", login)
            .await
            .expect("connected");
    }
}

#[tokio::test]
async fn finds_documents_everywhere_and_says_what_is_missing() {
    let world = world();
    world.connect().await;
    world.mine.put("notes.docx", "");
    world.cloud.put("a/one.docx", "");
    world.cloud.put("a/two.docx", "");
    world.cloud.put("photo.jpg", "");
    let filter = DocumentFilter {
        limit: 2,
        ..DocumentFilter::default()
    };
    let listing = world
        .service
        .documents(&world.ada, None, &filter)
        .await
        .expect("found");
    let found: Vec<_> = listing
        .documents
        .iter()
        .map(|found| found.entry.path.as_str())
        .collect();
    assert_eq!(found.len(), 2);
    assert_eq!(found[0], "a/two.docx", "the newest first");
    assert!(
        listing
            .sources
            .iter()
            .all(|source| source.problem.is_none())
    );

    world.cloud.state().is_offline = true;
    let listing = world
        .service
        .documents(&world.ada, None, &filter)
        .await
        .expect("found");
    assert_eq!(listing.documents.len(), 1);
    assert!(listing.documents[0].is_reachable);
    let problem = listing.sources[1].problem.as_ref().expect("a problem");
    assert_eq!(problem.code(), UNAVAILABLE);
}

#[tokio::test]
async fn opens_links_of_connected_accounts_only() {
    let world = world();
    world.cloud.put("plan.docx", "");
    world.cloud.put("photo.jpg", "");
    let code = async |link: &str| {
        world
            .service
            .resolve(&world.ada, link)
            .await
            .expect_err("refused")
            .code()
            .to_owned()
    };
    let link = " https://cloud.example/f/plan.docx";
    assert_eq!(code(link).await, "NOT_CONNECTED");
    world.connect().await;
    let elsewhere = "https://other.example/f/plan.docx";
    assert_eq!(code(elsewhere).await, "LINK_NOT_RECOGNIZED");
    let gone = "https://cloud.example/f/gone.docx";
    assert_eq!(code(gone).await, "LINK_NOT_FOUND");
    let photo = "https://cloud.example/f/photo.jpg";
    assert_eq!(code(photo).await, "NOT_A_DOCUMENT");
    let found = world
        .service
        .resolve(&world.ada, link)
        .await
        .expect("found");
    assert_eq!(found.entry.path.as_str(), "plan.docx");
}

#[tokio::test]
async fn adds_documents_without_replacing_any() {
    let world = world();
    let add = async |path: &str| {
        let path = DocumentPath::parse(path).expect("path");
        world
            .service
            .add(&world.ada, &SourceId::my_files(), &path, bytes("new"), 3)
            .await
    };
    add("a.docx").await.expect("stored");
    add("a.docx").await.expect_err("taken");
    add("run.exe").await.expect_err("not a document");
    let missing = SourceId::parse("nowhere").expect("id");
    let filter = DocumentFilter::default();
    let refused = world
        .service
        .documents(&world.ada, Some(&missing), &filter)
        .await;
    assert!(refused.is_err());
}

#[tokio::test]
async fn lists_what_was_opened_last_first_and_while_its_source_is_down() {
    let world = world();
    world.connect().await;
    for path in ["old.docx", "gone.docx", "new.docx"] {
        world.cloud.put(path, "");
    }
    let sources = world.service.sources(&world.ada).await.expect("sources");
    let cloud = sources[1].id.clone();
    assert_eq!(sources[1].account.as_deref(), Some("Ada"));
    for path in ["gone.docx", "old.docx"] {
        let opened = Opened {
            source: cloud.clone(),
            path: DocumentPath::parse(path).expect("path"),
            at: SystemTime::now(),
        };
        let recorded = world.opened.record(world.ada.user_id, &opened).await;
        recorded.expect("recorded");
    }
    world.cloud.remove("gone.docx");
    let list = async |limit| {
        let filter = DocumentFilter {
            limit,
            ..DocumentFilter::default()
        };
        let listing = world.service.documents(&world.ada, None, &filter).await;
        let documents = listing.expect("found").documents.into_iter();
        documents
            .map(|found| (found.entry.path.to_string(), found.is_reachable))
            .collect::<Vec<_>>()
    };
    let known = |path: &str, is_reachable| (path.to_owned(), is_reachable);
    assert_eq!(
        list(5).await,
        [known("old.docx", true), known("new.docx", true)]
    );
    world.cloud.state().is_offline = true;
    // The file that is gone was forgotten.
    assert_eq!(list(5).await, [known("old.docx", false)]);
}

#[tokio::test]
async fn a_folder_says_when_its_files_were_opened() {
    let world = world();
    world.mine.put("Home/a.docx", "");
    world.mine.put("Home/b.docx", "");
    let opened = Opened {
        source: SourceId::my_files(),
        path: DocumentPath::parse("Home/b.docx").expect("path"),
        at: SystemTime::now(),
    };
    let recorded = world.opened.record(world.ada.user_id, &opened).await;
    recorded.expect("recorded");
    let folder = DocumentPath::parse("Home").expect("path");
    let found = world
        .service
        .browse(&world.ada, &SourceId::my_files(), &folder)
        .await
        .expect("listed");
    let times: Vec<_> = found.iter().map(|found| found.opened_at).collect();
    assert_eq!(times, [None, Some(opened.at)]);
}

#[tokio::test]
async fn counts_files_and_remembers_the_count_of_a_source_that_is_down() {
    let world = world();
    world.connect().await;
    world.cloud.put("a.docx", "");
    world.cloud.put("b.xlsx", "");
    let check = async |is_forced| {
        let checks = world.monitor.check(&world.ada, is_forced).await;
        checks.expect("checked").remove(1)
    };
    let first = check(false).await;
    let counts = first.counts.expect("counted");
    assert_eq!((counts.documents, counts.spreadsheets), (1, 1));
    assert!(counts.is_complete && first.failing_since.is_none());

    world.cloud.state().is_offline = true;
    assert!(check(false).await.problem.is_none(), "still fresh");
    let down = check(true).await;
    assert_eq!(down.counts, Some(counts));
    assert_eq!(down.problem.expect("a problem").code(), UNAVAILABLE);
    let since = down.failing_since.expect("since when");
    assert_eq!(check(false).await.failing_since, Some(since));

    world.cloud.state().is_offline = false;
    assert!(check(false).await.problem.is_none());
}
