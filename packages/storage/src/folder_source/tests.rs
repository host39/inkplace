use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;

use futures_util::{TryStreamExt, stream};
use inkspace_core::{DocumentKind, SourceId};
use tempfile::TempDir;

use super::*;

fn source(root: &Path, kind: SourceKind) -> FolderSource {
    let info = SourceInfo {
        id: SourceId::parse("test").expect("id"),
        name: "Test".to_owned(),
        kind,
        account: None,
        address: None,
        is_writable: true,
    };
    FolderSource::new(info, root.to_owned(), 100)
}

fn setup() -> (TempDir, FolderSource) {
    let folder = tempfile::tempdir().expect("folder");
    let source = source(folder.path(), SourceKind::Folder);
    (folder, source)
}

fn path(text: &str) -> DocumentPath {
    DocumentPath::parse(text).expect("path")
}

fn content(text: &'static str) -> ByteStream {
    Box::pin(stream::iter([Ok(text.into())]))
}

async fn write(
    source: &FolderSource,
    name: &str,
    text: &'static str,
    replace: Replace,
) -> DomainResult<Entry> {
    source
        .write(&path(name), content(text), text.len() as u64, replace, None)
        .await
}

async fn read(source: &FolderSource, name: &str) -> String {
    let file = source.read(&path(name)).await.expect("read");
    let bytes: Vec<_> = file.content.try_collect().await.expect("content");
    String::from_utf8(bytes.concat()).expect("text")
}

#[tokio::test]
async fn replaces_only_the_revision_it_was_given() {
    let (folder, source) = setup();
    let first = write(&source, "a.docx", "one", Replace::Never)
        .await
        .expect("new");
    let again = write(&source, "a.docx", "two", Replace::Never).await;
    assert_eq!(again.expect_err("exists").code(), error::EXISTS);

    let revision = || Replace::Revision(first.revision.clone());
    let second = write(&source, "a.docx", "two", revision())
        .await
        .expect("replaced");
    assert_ne!(second.revision, first.revision);
    let stale = write(&source, "a.docx", "three", revision()).await;
    assert_eq!(stale.expect_err("changed").code(), error::CHANGED);
    assert_eq!(read(&source, "a.docx").await, "two");
    assert_eq!(folder.path().read_dir().expect("folder").count(), 1);
}

#[tokio::test]
async fn finds_the_newest_documents_in_every_folder() {
    let (folder, source) = setup();
    fs::create_dir_all(folder.path().join("deep/er")).expect("folder");
    fs::create_dir(folder.path().join(".hidden")).expect("folder");
    for (age, name) in [
        (30, "old report.docx"),
        (20, "deep/er/Report.xlsx"),
        (10, "deep/report.docx"),
        (1, "report.txt"),
        (1, ".hidden/report.docx"),
        (1, ".report.docx"),
    ] {
        let file = fs::File::create(folder.path().join(name)).expect("file");
        file.set_modified(SystemTime::now() - std::time::Duration::from_secs(age))
            .expect("time");
    }
    let find = async |kind, limit| {
        let filter = DocumentFilter {
            kind,
            name: Some("REPORT".to_owned()),
            limit,
        };
        let found = source.find(&filter).await.expect("found");
        found
            .iter()
            .map(|entry| entry.path.as_str().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        find(None, 10).await,
        ["deep/report.docx", "deep/er/Report.xlsx", "old report.docx"]
    );
    assert_eq!(find(None, 1).await, ["deep/report.docx"]);
    assert_eq!(
        find(Some(DocumentKind::Spreadsheet), 10).await,
        ["deep/er/Report.xlsx"]
    );
}

#[tokio::test]
async fn never_leaves_its_folder() {
    let (folder, source) = setup();
    let outside = tempfile::tempdir().expect("folder");
    fs::write(outside.path().join("secret.docx"), "secret").expect("file");
    symlink(outside.path(), folder.path().join("out")).expect("link");
    symlink(
        outside.path().join("secret.docx"),
        folder.path().join("link.docx"),
    )
    .expect("link");

    assert!(source.list(&path("")).await.expect("list").is_empty());
    for name in ["out/secret.docx", "link.docx"] {
        assert!(source.read(&path(name)).await.is_err(), "{name}");
        assert!(source.stat(&path(name)).await.is_err(), "{name}");
    }
    assert!(
        write(&source, "out/new.docx", "x", Replace::Never)
            .await
            .is_err()
    );
    assert_eq!(outside.path().read_dir().expect("folder").count(), 1);
}

#[tokio::test]
async fn my_files_appear_with_the_first_document() {
    let folder = tempfile::tempdir().expect("folder");
    let mine = source(&folder.path().join("people/me"), SourceKind::MyFiles);
    assert!(mine.list(&path("")).await.expect("empty").is_empty());
    write(&mine, "work/a.docx", "x", Replace::Never)
        .await
        .expect("new");
    assert_eq!(read(&mine, "work/a.docx").await, "x");

    let (_folder, listed) = setup();
    assert!(
        write(&listed, "work/a.docx", "x", Replace::Never)
            .await
            .is_err()
    );
}

#[tokio::test]
async fn reports_a_missing_disk_and_a_large_file() {
    let (folder, source) = setup();
    let large = "x".repeat(101).leak();
    let error = write(&source, "a.docx", large, Replace::Never)
        .await
        .expect_err("large");
    assert_eq!(error.code(), "FILE_TOO_LARGE");
    assert_eq!(folder.path().read_dir().expect("folder").count(), 0);
    drop(folder);
    let error = source.list(&path("")).await.expect_err("gone");
    assert_eq!(error.code(), error::UNAVAILABLE);
}

#[tokio::test]
async fn a_read_only_folder_takes_no_changes() {
    let (folder, mut source) = setup();
    fs::write(folder.path().join("a.docx"), "one").expect("file");
    let entry = source.stat(&path("a.docx")).await.expect("found");
    // An editor window from before the operator changed the access still has its token.
    source.info.is_writable = false;
    for (name, replace) in [
        ("a.docx", Replace::Revision(entry.revision)),
        ("b.docx", Replace::Never),
    ] {
        let refused = write(&source, name, "two", replace).await;
        assert_eq!(refused.expect_err("refused").code(), "FORBIDDEN");
    }
    let refused = source.delete(&path("a.docx")).await;
    assert_eq!(refused.expect_err("refused").code(), "FORBIDDEN");
    assert_eq!(read(&source, "a.docx").await, "one");
    assert_eq!(folder.path().read_dir().expect("folder").count(), 1);
}
