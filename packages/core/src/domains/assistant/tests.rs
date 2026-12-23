use std::sync::{Arc, Mutex};

use async_trait::async_trait;

use crate::domains::assistant::{AssistantService, LanguageModel};
use crate::domains::library::{DocumentKind, SourceId};
use crate::domains::search::SearchService;
use crate::ports::accounts::Caller;
use crate::shared::errors::DomainResult;
use crate::testing::{FakeAccounts, Files, PlainText, library};

/// Says what a test wants and keeps what it was asked.
#[derive(Default)]
struct FakeModel {
    reply: Mutex<String>,
    prompts: Mutex<Vec<String>>,
}

#[async_trait]
impl LanguageModel for FakeModel {
    async fn answer(&self, _instructions: &str, prompt: &str) -> DomainResult<String> {
        self.prompts.lock().expect("lock").push(prompt.to_owned());
        Ok(self.reply.lock().expect("lock").clone())
    }
}

struct World {
    mine: Files,
    model: Arc<FakeModel>,
    service: AssistantService,
    ada: Caller,
}

fn world(reply: &str) -> World {
    let (mine, library) = library();
    let model = Arc::<FakeModel>::default();
    reply.clone_into(&mut model.reply.lock().expect("lock"));
    let search = Arc::new(SearchService::new(library, Arc::new(PlainText)));
    World {
        mine,
        service: AssistantService::new(model.clone(), search),
        model,
        ada: FakeAccounts::default().add("ada"),
    }
}

#[tokio::test]
async fn answers_from_the_files_and_names_them() {
    let world = world("The **battery** lasts 40 minutes [1]. See the plan [1, 9][x].");
    world.mine.put("ups.docx", "The battery lasts 40 minutes.");
    world.mine.put("lunch.docx", "Soup and bread.");
    let answer = world
        .service
        .ask(&world.ada, "How long does the battery last?")
        .await
        .expect("answered");
    assert_eq!(
        answer.text,
        "The **battery** lasts 40 minutes. See the plan[x]."
    );
    assert_eq!(answer.documents.len(), 1);
    assert_eq!(answer.documents[0].entry.path.as_str(), "ups.docx");
    let prompts = world.model.prompts.lock().expect("lock").clone();
    assert!(prompts[0].contains("lasts 40 minutes") && !prompts[0].contains("Soup"));
}

#[tokio::test]
async fn asks_the_model_nothing_when_no_file_fits() {
    let world = world("made up");
    world.mine.put("lunch.docx", "Soup and bread.");
    let answer = world.service.ask(&world.ada, "Where is the battery?").await;
    let answer = answer.expect("answered");
    assert!(answer.documents.is_empty() && !answer.text.contains("made up"));
    assert!(world.model.prompts.lock().expect("lock").is_empty());
    world.service.ask(&world.ada, " ").await.expect_err("empty");
}

#[tokio::test]
async fn reads_a_filter_out_of_a_reply() {
    let world = world(
        "Sure:\n```json\n{\"words\": [\"ups\", \"battery\"], \"kind\": \"spreadsheet\", \
         \"source\": \"my-files\", \"changed_from\": \"2026-12-01\", \"changed_to\": \"soon\"}\n```",
    );
    let sources = vec![crate::domains::library::Source::info(&world.mine).clone()];
    let filter = world
        .service
        .filter(&world.ada, "ups sheets of this month", sources)
        .await
        .expect("a filter");
    assert_eq!(filter.words, "ups battery");
    assert_eq!(filter.kind, Some(DocumentKind::Spreadsheet));
    assert_eq!(filter.source.expect("a source").id, SourceId::my_files());
    assert_eq!(
        filter.changed_from.expect("a day").to_string(),
        "2026-12-01"
    );
    assert_eq!(filter.changed_to, None);
}

#[tokio::test]
async fn says_when_a_request_is_no_filter() {
    for reply in ["I cannot do that.", "{}", "{\"kind\": \"song\"}", "} {"] {
        let world = world(reply);
        let refused = world.service.filter(&world.ada, "sing", Vec::new()).await;
        let error = refused.expect_err(reply);
        assert_eq!(error.code(), "FILTER_NOT_UNDERSTOOD", "{reply}");
    }
}
