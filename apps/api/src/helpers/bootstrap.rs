//! The composition root prepares the schema before building the HTTP apps.

use std::fs::DirBuilder;
use std::os::unix::fs::DirBuilderExt;
use std::sync::Arc;
use std::time::Duration;

use inkspace_cloud::Cloud;
use inkspace_core::{
    BoxError, ConnectionService, EditService, Editor, LibraryService, SourceCatalog,
};
use inkspace_database::operations::migrate;
use inkspace_database::{DbPool, Env, SqlxConnectionRepository, SqlxEditRepository};
use inkspace_editor::WopiEditor;
use inkspace_logger::LoggerOptions;
use inkspace_storage::{DiskSpool, LocalStore};
use rsauth::{AuthConfig, RsAuth};

use crate::config::{AppConfig, Sources};
use crate::helpers::auth::Directory;
use crate::{AppDependencies, Apps, create_apps};

/// How often expired sessions and old sign-in failures are deleted.
const PURGE_INTERVAL: Duration = Duration::from_secs(60 * 60);
/// How often changes that wait are tried again and closed documents are tidied up.
const SWEEP_INTERVAL: Duration = Duration::from_secs(60);

pub struct ApiContext {
    pub config: AppConfig,
    pub apps: Apps,
    pub db: DbPool,
}

impl ApiContext {
    /// Builds the context from the process environment. Must run inside a Tokio runtime.
    pub async fn create() -> Result<Self, BoxError> {
        let env = Env::load();
        let config = AppConfig::parse(&env)?;
        let sources = match &config.sources_file {
            Some(path) => Sources::read(path)?,
            None => Sources::default(),
        };
        let auth_config = AuthConfig::parse(env.vars())?;
        inkspace_logger::init(LoggerOptions {
            environment: config.environment,
            level: config.log_level,
        })?;

        let db = inkspace_database::create_pool(&config.db);
        migrate::prepare(&db, config.auto_migrate).await?;
        let auth = RsAuth::builder()
            .pool(db.clone())
            .config(auth_config)
            .build()
            .await?;
        let dependencies = wire(config.clone(), sources, db.clone(), auth.clone())?;
        tokio::spawn(purge(auth));
        tokio::spawn(sweep(Arc::clone(&dependencies.edits)));

        let apps = create_apps(dependencies);
        Ok(Self { config, apps, db })
    }
}

/// Connects the services with their adapters.
fn wire(
    config: AppConfig,
    sources: Sources,
    db: DbPool,
    auth: RsAuth,
) -> Result<AppDependencies, BoxError> {
    let callback = format!(
        "{}/connections/callback",
        config.app_url.as_str().trim_end_matches('/')
    );
    let cloud = Cloud::new(
        sources
            .servers
            .iter()
            .map(|entry| (&entry.server, entry.certificate.as_deref())),
        callback,
    )?;
    let connections = Arc::new(ConnectionService::new(
        sources
            .servers
            .into_iter()
            .map(|entry| entry.server)
            .collect(),
        Arc::new(SqlxConnectionRepository::new(db.clone())),
        Arc::new(cloud),
        Arc::new(config.cipher.clone()),
    ));
    let local = LocalStore::new(
        config.data_dir.join("files"),
        sources.folders,
        config.max_file_size,
    );
    // Other accounts of the machine have no business in there.
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&config.data_dir)?;
    let spool = DiskSpool::open(config.data_dir.join("spool"), config.max_file_size)?;
    let catalog = Arc::new(SourceCatalog::new(
        Arc::new(local),
        Arc::clone(&connections),
    ));
    let editor = match &config.editor {
        Some(editor) => Some(Arc::new(WopiEditor::new(editor.wopi.clone())?)),
        None => {
            tracing::warn!("api.editor.none");
            None
        }
    };
    let edits = Arc::new(EditService::new(
        Arc::new(SqlxEditRepository::new(db.clone())),
        Arc::clone(&catalog),
        Arc::clone(&connections),
        Arc::new(Directory(Arc::clone(auth.service()))),
        Arc::new(spool),
        editor.clone().map(|editor| editor as Arc<dyn Editor>),
    ));
    Ok(AppDependencies {
        library: Arc::new(LibraryService::new(catalog, Arc::clone(&connections))),
        config,
        db,
        auth,
        connections,
        edits,
        editor,
    })
}

async fn purge(auth: RsAuth) {
    let mut hourly = tokio::time::interval(PURGE_INTERVAL);
    loop {
        hourly.tick().await;
        match auth.service().purge().await {
            Ok(removed) => tracing::debug!(removed, "api.accounts.purged"),
            Err(error) => tracing::warn!(error = %error, "api.accounts.purge.failed"),
        }
    }
}

async fn sweep(edits: Arc<EditService>) {
    let mut every = tokio::time::interval(SWEEP_INTERVAL);
    every.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        every.tick().await;
        if let Err(error) = edits.sweep().await {
            tracing::warn!(error = %error, "api.edits.sweep.failed");
        }
    }
}
