//! Questions and filters in plain language, when the operator set up a language model.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use inkspace_contracts::{
    AnswerDto, AssistantDto, AssistantRequest, DetailsResponse, ErrorResponse, SmartFilterDto,
};
use inkspace_core::{AssistantService, DomainError, DomainResult};
use inkspace_middleware::{HttpError, JsonBody};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::config::AppState;
use crate::helpers::auth::SignedIn;
use crate::helpers::convert;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(describe))
}

/// A model on a small machine takes longer than other requests may. Its adapter has a limit.
pub fn answers() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(filter))
        .routes(routes!(ask))
}

fn assistant(state: &AppState) -> DomainResult<&Arc<AssistantService>> {
    state.assistant.as_ref().ok_or_else(|| {
        DomainError::unavailable("No assistant is set up on this server.", "AI_NOT_SET_UP")
    })
}

/// Whether there is an assistant
#[utoipa::path(
    get,
    path = "/assistant",
    tag = "assistant",
    responses((status = OK, body = DetailsResponse<AssistantDto>))
)]
async fn describe(State(state): State<AppState>) -> Json<DetailsResponse<AssistantDto>> {
    let model = state.config.assistant.as_ref();
    Json(DetailsResponse {
        data: AssistantDto {
            is_available: model.is_some(),
            model: model.map(|config| config.model.clone()),
        },
    })
}

/// Turn a sentence into a filter
///
/// The model gets the sentence and the names of the sources, nothing from the documents.
#[utoipa::path(
    post,
    path = "/assistant/filter",
    tag = "assistant",
    request_body = AssistantRequest,
    responses(
        (status = OK, body = DetailsResponse<SmartFilterDto>),
        (status = UNPROCESSABLE_ENTITY, description = "`FILTER_NOT_UNDERSTOOD`", body = ErrorResponse),
        (status = SERVICE_UNAVAILABLE, description = "`AI_NOT_SET_UP` or `AI_UNAVAILABLE`", body = ErrorResponse)
    )
)]
async fn filter(
    State(state): State<AppState>,
    SignedIn(caller): SignedIn,
    JsonBody(request): JsonBody<AssistantRequest>,
) -> Result<Json<DetailsResponse<SmartFilterDto>>, HttpError> {
    let assistant = assistant(&state)?;
    let sources = state.library.sources(&caller).await?;
    let filter = assistant.filter(&caller, &request.text, sources).await?;
    Ok(Json(DetailsResponse {
        data: convert::smart_filter(filter),
    }))
}

/// Ask about the documents the person can read
///
/// The model gets the question and the parts of the documents that fit it best.
#[utoipa::path(
    post,
    path = "/assistant/answers",
    tag = "assistant",
    request_body = AssistantRequest,
    responses(
        (status = OK, body = DetailsResponse<AnswerDto>),
        (status = SERVICE_UNAVAILABLE, description = "`AI_NOT_SET_UP` or `AI_UNAVAILABLE`", body = ErrorResponse)
    )
)]
async fn ask(
    State(state): State<AppState>,
    SignedIn(caller): SignedIn,
    JsonBody(request): JsonBody<AssistantRequest>,
) -> Result<Json<DetailsResponse<AnswerDto>>, HttpError> {
    let answer = assistant(&state)?.ask(&caller, &request.text).await?;
    Ok(Json(DetailsResponse {
        data: convert::answer(answer),
    }))
}

#[cfg(test)]
mod tests {
    use axum::http::{Method, StatusCode};
    use serde_json::json;

    use crate::helpers::testing::{Server, app, register, request, send};

    #[tokio::test]
    async fn answers_only_from_files_the_person_can_read() {
        let server = Server::start().await;
        server.write("team/ups.csv", "battery,40 minutes");
        server.write("archive/secret.csv", "battery,hidden");
        let member = register(&server.app, "member").await;
        let body = json!({ "text": "How long does the battery last?" }).to_string();
        let uri = "/api/assistant/answers";
        let answer = server.with(&member, Method::POST, uri, body.clone()).await;
        assert_eq!(answer.status, StatusCode::OK, "{}", answer.text);
        // The stand-in for the model repeats what it was asked.
        let text = answer.body["data"]["text"].as_str().expect("a text");
        assert!(text.contains("40 minutes") && !text.contains("hidden"));
        assert_eq!(answer.body["data"]["documents"][0]["name"], "ups.csv");
        let answer = server.owner(Method::POST, uri, body).await;
        assert!(answer.text.contains("hidden"));
    }

    #[tokio::test]
    async fn is_absent_until_it_is_set_up() {
        let app = app().await;
        let owner = register(&app, "owner").await;
        let described = request(Method::GET, "/api/assistant", Some(&owner), "");
        let described = send(app.clone(), described).await;
        assert_eq!(described.body["data"]["isAvailable"], false);
        let body = json!({ "text": "sheets" }).to_string();
        let asked = request(Method::POST, "/api/assistant/filter", Some(&owner), body);
        let asked = send(app, asked).await;
        assert_eq!(asked.status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(asked.body["code"], "AI_NOT_SET_UP");
    }
}
