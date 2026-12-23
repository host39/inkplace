use std::sync::Arc;
use std::time::{Duration, SystemTime};

use crate::domains::library::DocumentKind;
use crate::domains::search::{SearchQuery, SearchResults, SearchService};
use crate::ports::accounts::Caller;
use crate::testing::{FakeAccounts, Files, PlainText, library};

fn world() -> (Files, SearchService, Caller) {
    let (mine, library) = library();
    let search = SearchService::new(library, Arc::new(PlainText));
    (mine, search, FakeAccounts::default().add("ada"))
}

fn query(text: &str) -> SearchQuery {
    SearchQuery {
        text: text.to_owned(),
        ..SearchQuery::default()
    }
}

fn paths(results: &SearchResults) -> Vec<&str> {
    let hits = results.hits.iter();
    hits.map(|hit| hit.found.entry.path.as_str()).collect()
}

#[tokio::test]
async fn finds_by_name_first_and_then_by_content() {
    let (mine, search, ada) = world();
    mine.put("budget.xlsx", "the UPS battery, 40 EUR");
    mine.put("a/UPS battery.docx", "");
    mine.put("notes.docx", "battery for the ups");
    mine.put("lunch.docx", "soup");
    let results = search.search(&ada, &query("ups battery")).await;
    let results = results.expect("found");
    assert_eq!(
        paths(&results),
        ["a/UPS battery.docx", "notes.docx", "budget.xlsx"]
    );
    assert!(results.is_complete && results.hits[0].snippet.is_none());
    let snippet = results.hits[2].snippet.as_ref().expect("a snippet");
    assert_eq!(snippet.matched, "UPS battery");
    assert_eq!(snippet.after, ", 40 EUR");

    // A new version is read again.
    mine.put("budget.xlsx", "nothing");
    let results = search.search(&ada, &query("ups 40")).await;
    assert!(results.expect("found").hits.is_empty());
}

#[tokio::test]
async fn filters_without_words() {
    let (mine, search, ada) = world();
    mine.put("one.docx", "");
    mine.put("two.xlsx", "");
    mine.put("three.xlsx", "");
    let sheets = SearchQuery {
        kind: Some(DocumentKind::Spreadsheet),
        changed_after: Some(SystemTime::UNIX_EPOCH + Duration::from_secs(3)),
        ..SearchQuery::default()
    };
    let results = search.search(&ada, &sheets).await.expect("found");
    assert_eq!(paths(&results), ["three.xlsx"]);
}

#[tokio::test]
async fn refuses_a_query_that_is_too_long() {
    let (_, search, ada) = world();
    let long = "word ".repeat(200);
    let error = search.search(&ada, &query(&long)).await;
    assert_eq!(error.expect_err("too long").code(), "VALIDATION_ERROR");
}
