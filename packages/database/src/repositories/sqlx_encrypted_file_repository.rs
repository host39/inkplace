use async_trait::async_trait;
use inkspace_core::{
    DomainError, DomainResult, EncryptedFile, EncryptedFileRepository, SealedRecord,
};
use sqlx::FromRow;
use uuid::Uuid;

use crate::types::DbPool;

pub struct SqlxEncryptedFileRepository {
    pool: DbPool,
}

impl SqlxEncryptedFileRepository {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }
}

#[derive(FromRow)]
struct EncryptedFileRow {
    revision: i64,
    user_id: Uuid,
    id: Uuid,
    content_id: Uuid,
    kid: String,
    sealed: String,
}

impl From<EncryptedFileRow> for EncryptedFile {
    fn from(row: EncryptedFileRow) -> Self {
        Self {
            id: row.id,
            user_id: row.user_id,
            revision: row.revision,
            content_id: row.content_id,
            record: SealedRecord {
                kid: row.kid,
                sealed: row.sealed,
            },
        }
    }
}

fn failed(operation: &str, error: sqlx::Error) -> DomainError {
    DomainError::internal(
        format!("database.encrypted-files.{operation}.failed"),
        error,
    )
}

#[async_trait]
impl EncryptedFileRepository for SqlxEncryptedFileRepository {
    async fn list(&self, user_id: Uuid) -> DomainResult<Vec<EncryptedFile>> {
        let rows: Vec<EncryptedFileRow> = sqlx::query_as(
            "SELECT revision, user_id, id, content_id, kid, sealed FROM encrypted_files \
             WHERE user_id = $1",
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| failed("list", error))?;
        Ok(rows.into_iter().map(EncryptedFile::from).collect())
    }

    async fn find(&self, user_id: Uuid, id: Uuid) -> DomainResult<Option<EncryptedFile>> {
        let row: Option<EncryptedFileRow> = sqlx::query_as(
            "SELECT revision, user_id, id, content_id, kid, sealed FROM encrypted_files \
             WHERE user_id = $1 AND id = $2",
        )
        .bind(user_id)
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| failed("find", error))?;
        Ok(row.map(EncryptedFile::from))
    }

    async fn save(&self, file: &EncryptedFile) -> DomainResult<bool> {
        let query = if file.revision == 1 {
            sqlx::query(
                "INSERT INTO encrypted_files (user_id, id, revision, content_id, kid, sealed) \
                 VALUES ($1, $2, $3, $4, $5, $6) ON CONFLICT (user_id, id) DO NOTHING",
            )
        } else {
            sqlx::query(
                "UPDATE encrypted_files SET revision = $3, content_id = $4, kid = $5, sealed = $6 \
                 WHERE user_id = $1 AND id = $2 AND revision = $3 - 1",
            )
        };
        let saved = query
            .bind(file.user_id)
            .bind(file.id)
            .bind(file.revision)
            .bind(file.content_id)
            .bind(&file.record.kid)
            .bind(&file.record.sealed)
            .execute(&self.pool)
            .await
            .map_err(|error| failed("save", error))?;
        Ok(saved.rows_affected() == 1)
    }

    async fn delete(&self, user_id: Uuid, id: Uuid, revision: i64) -> DomainResult<bool> {
        let deleted = sqlx::query(
            "DELETE FROM encrypted_files WHERE user_id = $1 AND id = $2 AND revision = $3",
        )
        .bind(user_id)
        .bind(id)
        .bind(revision)
        .execute(&self.pool)
        .await
        .map_err(|error| failed("delete", error))?;
        Ok(deleted.rows_affected() == 1)
    }

    async fn list_content(&self) -> DomainResult<Vec<Uuid>> {
        sqlx::query_scalar("SELECT content_id FROM encrypted_files")
            .fetch_all(&self.pool)
            .await
            .map_err(|error| failed("list-content", error))
    }
}

#[cfg(test)]
mod tests {
    use inkspace_core::BoxError;

    use super::*;
    use crate::repositories::testing::scratch;

    #[tokio::test]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn saves_only_over_the_version_before() -> Result<(), BoxError> {
        let pool = scratch().await?;
        let files = SqlxEncryptedFileRepository::new(pool.clone());
        let mut file = EncryptedFile {
            id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            revision: 1,
            content_id: Uuid::new_v4(),
            record: SealedRecord {
                kid: "key".to_owned(),
                sealed: "one".to_owned(),
            },
        };
        assert!(files.save(&file).await?);
        assert!(!files.save(&file).await?);
        let other = EncryptedFile {
            user_id: Uuid::new_v4(),
            content_id: Uuid::new_v4(),
            ..file.clone()
        };
        assert!(files.save(&other).await?, "ids are per person");

        file.revision = 2;
        file.content_id = Uuid::new_v4();
        file.record.sealed = "two".to_owned();
        assert!(files.save(&file).await?);
        assert!(!files.save(&file).await?);
        assert_eq!(files.list(file.user_id).await?, [file.clone()]);
        assert_eq!(files.list_content().await?.len(), 2);

        assert!(!files.delete(file.user_id, file.id, 1).await?);
        assert!(files.delete(file.user_id, file.id, 2).await?);
        assert_eq!(files.find(file.user_id, file.id).await?, None);
        pool.close().await;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn a_vault_stays_as_long_as_it_has_files() -> Result<(), BoxError> {
        let config = crate::DbConfig::parse(&crate::Env::load())?;
        let pool = crate::create_pool(&config);
        let mut transaction = pool.begin().await?;
        let user = Uuid::new_v4();
        for insert in [
            "INSERT INTO auth.users (id, username, display_name, role, created_at, updated_at) \
             VALUES ($1, 'vault-' || $1::text, '\\x00112233445566778899', 'user', now(), now())",
            "INSERT INTO auth.vaults \
             (user_id, created_at, updated_at, epoch, kid, verifier, seal, scheme) \
             VALUES ($1, now(), now(), 1, 'key', '', '', 'rsauth/v1')",
            "INSERT INTO encrypted_files (user_id, id, revision, content_id, kid, sealed) \
             VALUES ($1, $1, 1, $1, 'key', '')",
            "SAVEPOINT before_delete",
        ] {
            let query = sqlx::query(insert);
            let query = if insert.contains("$1") {
                query.bind(user)
            } else {
                query
            };
            query.execute(&mut *transaction).await?;
        }
        let refused = sqlx::query("DELETE FROM auth.vaults WHERE user_id = $1")
            .bind(user)
            .execute(&mut *transaction)
            .await;
        assert!(refused.is_err());
        sqlx::query("ROLLBACK TO SAVEPOINT before_delete")
            .execute(&mut *transaction)
            .await?;
        sqlx::query("DELETE FROM auth.users WHERE id = $1")
            .bind(user)
            .execute(&mut *transaction)
            .await?;
        transaction.rollback().await?;
        pool.close().await;
        Ok(())
    }
}
