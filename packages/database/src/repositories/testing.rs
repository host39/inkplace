use inkspace_core::BoxError;

use crate::config::{connect_options, pool_options};
use crate::types::DbPool;
use crate::{DbConfig, Env};

/// A single session in which empty temporary tables hide the real ones. They have the same columns
/// and checks, but no foreign keys, so tests need no accounts.
pub async fn scratch() -> Result<DbPool, BoxError> {
    let config = DbConfig::parse(&Env::load())?;
    let pool = pool_options(&config)
        .max_connections(1)
        .connect_with(connect_options(&config))
        .await?;
    for create in [
        "CREATE TEMPORARY TABLE connections (LIKE public.connections INCLUDING ALL)",
        "CREATE TEMPORARY TABLE opened_documents (LIKE public.opened_documents INCLUDING ALL)",
        "CREATE TEMPORARY TABLE edits (LIKE public.edits INCLUDING ALL)",
        "CREATE TEMPORARY TABLE edit_grants (LIKE public.edit_grants INCLUDING ALL)",
        "CREATE TEMPORARY TABLE encrypted_files (LIKE public.encrypted_files INCLUDING ALL)",
    ] {
        sqlx::query(create).execute(&pool).await?;
    }
    Ok(pool)
}
