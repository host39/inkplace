use std::sync::Arc;

use futures_util::future::join_all;

use crate::domains::connections::{
    AppPassword, CloudServer, ConnectionService, Credential, OAuthClient, ServerKind, SignInMethod,
    SignInOutcome, StartedSignIn,
};
use crate::error::SIGN_IN_EXPIRED;
use crate::ports::accounts::Caller;
use crate::testing::{ClearCipher, Connections, FakeAccounts, FakeCloud};

struct World {
    cloud: Arc<FakeCloud>,
    connections: Arc<Connections>,
    service: ConnectionService,
    ada: Caller,
    eve: Caller,
}

fn world() -> World {
    let accounts = FakeAccounts::default();
    let cloud = Arc::new(FakeCloud::default());
    let connections = Arc::new(Connections::default());
    let server = CloudServer {
        id: "cloud".to_owned(),
        name: "Cloud".to_owned(),
        kind: ServerKind::Nextcloud,
        url: "http://cloud".to_owned(),
        public_url: "https://cloud.example".to_owned(),
        oauth: Some(OAuthClient {
            client_id: "ink".to_owned(),
            client_secret: "secret".to_owned(),
        }),
    };
    World {
        service: ConnectionService::new(
            vec![server],
            connections.clone(),
            cloud.clone(),
            Arc::new(ClearCipher),
        ),
        cloud,
        connections,
        ada: accounts.add("ada"),
        eve: accounts.add("eve"),
    }
}

fn login(password: &str) -> AppPassword {
    AppPassword {
        username: "ada".to_owned(),
        password: password.to_owned(),
    }
}

#[tokio::test]
async fn connects_only_with_a_credential_that_works() {
    let world = world();
    let refused = world
        .service
        .connect(&world.ada, "cloud", login("wrong"))
        .await
        .expect_err("refused");
    assert_eq!(refused.code(), SIGN_IN_EXPIRED);
    assert!(world.connections.all().is_empty());

    let connection = world
        .service
        .connect(&world.ada, "cloud", login("app-password"))
        .await
        .expect("connected");
    let source = |caller: Caller| {
        let service = &world.service;
        async move { service.source(&caller, connection.id).await.expect("found") }
    };
    assert!(source(world.ada.clone()).await.is_some());
    assert!(source(world.eve.clone()).await.is_none());
}

#[tokio::test]
async fn a_browser_sign_in_belongs_to_the_person_who_started_it() {
    let world = world();
    let started = world
        .service
        .start(&world.ada, "cloud", SignInMethod::Browser)
        .await
        .expect("started");
    let StartedSignIn::Poll { ticket, .. } = started else {
        panic!("a ticket");
    };
    let poll = async |caller: &Caller, ticket: &str| world.service.poll(caller, ticket).await;
    assert_eq!(
        poll(&world.ada, &ticket).await.expect("pending"),
        SignInOutcome::Pending
    );
    *world.cloud.has_agreed.lock().expect("lock") = true;
    for (caller, ticket) in [(&world.eve, ticket.as_str()), (&world.ada, "made-up")] {
        let error = poll(caller, ticket).await.expect_err("refused");
        assert_eq!(error.code(), "SIGN_IN_NOT_FOUND");
    }
    let outcome = poll(&world.ada, &ticket).await.expect("connected");
    assert!(matches!(outcome, SignInOutcome::Connected(_)));
}

#[tokio::test]
async fn nobody_can_finish_an_oauth_sign_in_of_someone_else() {
    let world = world();
    let started = world
        .service
        .start(&world.eve, "cloud", SignInMethod::OAuth)
        .await
        .expect("started");
    let StartedSignIn::Redirect { url } = started else {
        panic!("a redirect");
    };
    let state = url.split_once("state=").expect("a state").1;
    let error = world
        .service
        .finish(&world.ada, state, "code")
        .await
        .expect_err("refused");
    assert_eq!(error.code(), "SIGN_IN_NOT_FOUND");
    let poll = world.service.poll(&world.eve, state).await;
    assert!(poll.is_err(), "the state is no ticket");
    world
        .service
        .finish(&world.eve, state, "code")
        .await
        .expect("connected");
}

#[tokio::test]
async fn signing_in_again_replaces_and_revokes_the_credential() {
    let world = world();
    let first = world
        .service
        .connect(&world.ada, "cloud", login("app-password"))
        .await
        .expect("connected");
    let started = world
        .service
        .start(&world.ada, "cloud", SignInMethod::OAuth)
        .await
        .expect("started");
    let StartedSignIn::Redirect { url } = started else {
        panic!("a redirect");
    };
    let state = url.split_once("state=").expect("a state").1;
    let second = world
        .service
        .finish(&world.ada, state, "code")
        .await
        .expect("connected");
    assert_eq!(first.id, second.id);
    assert_eq!(world.connections.all().len(), 1);

    world
        .service
        .disconnect(&world.eve, first.id)
        .await
        .expect_err("not theirs");
    world
        .service
        .disconnect(&world.ada, first.id)
        .await
        .expect("disconnected");
    assert!(world.connections.all().is_empty());
    assert_eq!(
        *world.cloud.revoked.lock().expect("lock"),
        [
            Credential::AppPassword(login("app-password")),
            Credential::Tokens(world.cloud.tokens()),
        ]
    );
}

#[tokio::test]
async fn requests_at_the_same_time_renew_tokens_once() {
    let world = world();
    let old = Credential::Tokens(world.cloud.tokens());
    let started = world
        .service
        .start(&world.ada, "cloud", SignInMethod::OAuth)
        .await
        .expect("started");
    let StartedSignIn::Redirect { url } = started else {
        panic!("a redirect");
    };
    let state = url.split_once("state=").expect("a state").1;
    world
        .service
        .finish(&world.ada, state, "code")
        .await
        .expect("connected");
    world.service.sources(&world.ada).await.expect("sources");
    let credentials = world.cloud.credentials.lock().expect("lock")[0].clone();

    let renewed = join_all((0..5).map(|_| credentials.renew(&old))).await;
    let new = Credential::Tokens(world.cloud.tokens());
    for credential in renewed {
        assert_eq!(credential.expect("renewed"), Some(new.clone()));
    }
    assert_eq!(*world.cloud.generation.lock().expect("lock"), 1);
    assert_eq!(credentials.current().await.expect("stored"), new);

    // The server ended the session.
    *world.cloud.generation.lock().expect("lock") = 9;
    assert_eq!(credentials.renew(&new).await.expect("answered"), None);
}

#[tokio::test]
async fn a_credential_that_could_not_be_stored_is_revoked() {
    let world = world();
    let started = world
        .service
        .start(&world.ada, "cloud", SignInMethod::OAuth)
        .await
        .expect("started");
    let StartedSignIn::Redirect { url } = started else {
        panic!("a redirect");
    };
    let state = url.split_once("state=").expect("a state").1;
    *world.cloud.has_no_accounts.lock().expect("lock") = true;
    world
        .service
        .finish(&world.ada, state, "code")
        .await
        .expect_err("no account");
    assert_eq!(
        *world.cloud.revoked.lock().expect("lock"),
        [Credential::Tokens(world.cloud.tokens())]
    );
}
