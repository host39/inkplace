use std::sync::Arc;

use crate::domains::connections::{AppPassword, CloudServer, ConnectionService, ServerKind};
use crate::domains::library::{
    DocumentFilter, DocumentPath, LibraryService, SourceCatalog, SourceId, SourceKind,
};
use crate::error::UNAVAILABLE;
use crate::ports::accounts::Caller;
use crate::testing::{
    ClearCipher, Connections, FakeAccounts, FakeCloud, FakeEncryption, FakeLocalFiles, Files, bytes,
};

struct World {
    mine: Files,
    cloud: Files,
    connections: Arc<ConnectionService>,
    service: LibraryService,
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
    World {
        mine,
        cloud,
        service: LibraryService::new(
            catalog,
            connections.clone(),
            Arc::new(FakeEncryption::default()),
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
