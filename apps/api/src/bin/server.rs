//! HTTP server, with one-shot commands to create its secrets and to migrate.

use std::path::Path;
use std::process::ExitCode;

use inkspace_api::helpers::bootstrap::ApiContext;
use inkspace_api::helpers::serve::{Limits, serve as serve_app};
use inkspace_api::helpers::setup::add_secrets;
use inkspace_core::BoxError;
use inkspace_database::operations::migrate;
use tokio::net::TcpListener;
use tokio::sync::watch;

#[tokio::main]
async fn main() -> Result<ExitCode, BoxError> {
    let mut args = std::env::args_os().skip(1);
    match (args.next(), args.next()) {
        (None, _) => Ok(run().await),
        (Some(command), None) if command == "migrate" => Ok(migrate::execute().await),
        (Some(command), Some(file)) if command == "setup" => Ok(set_up(Path::new(&file))),
        _ => Err("usage: server [migrate | setup <environment file>]".into()),
    }
}

#[expect(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "a command that answers the operator at the terminal"
)]
fn set_up(file: &Path) -> ExitCode {
    match add_secrets(file) {
        Ok(added) if added.is_empty() => println!("Nothing to add to {}", file.display()),
        Ok(added) => println!("Added {} to {}", added.join(", "), file.display()),
        Err(error) => {
            eprintln!("api.setup.failed {}: {error}", file.display());
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}

async fn run() -> ExitCode {
    let context = match ApiContext::create().await {
        Ok(context) => context,
        Err(error) => {
            #[expect(
                clippy::print_stderr,
                reason = "the logger is not installed yet, so stderr is the only output"
            )]
            {
                eprintln!("api.server.start.failed {error}");
            }
            return ExitCode::FAILURE;
        }
    };

    match serve(context).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!(error = %error, "api.server.failed");
            ExitCode::FAILURE
        }
    }
}

async fn serve(context: ApiContext) -> Result<(), BoxError> {
    let ApiContext { config, apps, db } = context;
    let listener = TcpListener::bind((config.host.as_str(), config.port)).await?;
    let (stop, _) = watch::channel(());
    let stopped = |mut stop: watch::Receiver<()>| async move {
        let _ = stop.changed().await;
    };
    let api = serve_app(
        listener,
        apps.api,
        Limits::default(),
        stopped(stop.subscribe()),
    );
    let wopi_port = config.editor.as_ref().map(|editor| editor.wopi_port);
    let wopi = match apps.wopi.zip(wopi_port) {
        Some((app, port)) => {
            let listener = TcpListener::bind((config.host.as_str(), port)).await?;
            Some(serve_app(
                listener,
                app,
                Limits::default(),
                stopped(stop.subscribe()),
            ))
        }
        None => None,
    };
    tracing::info!(
        host = config.host,
        port = config.port,
        wopi_port,
        environment = %config.environment,
        "api.server.listening"
    );

    let wopi = async {
        match wopi {
            Some(wopi) => wopi.await,
            None => Ok(()),
        }
    };
    let signal = async {
        shutdown().await;
        let _ = stop.send(());
    };
    let (api, wopi, ()) = tokio::join!(api, wopi, signal);
    api.and(wopi)?;

    db.close().await;
    tracing::info!("api.server.stopped");
    Ok(())
}

/// Resolves on Ctrl+C or SIGTERM so in-flight requests can finish.
async fn shutdown() {
    let interrupt = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(error) => {
                tracing::warn!(error = %error, "api.server.signal.unavailable");
                std::future::pending::<()>().await;
            }
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = interrupt => tracing::info!(signal = "SIGINT", "api.server.shutdown"),
        () = terminate => tracing::info!(signal = "SIGTERM", "api.server.shutdown"),
    }
}
