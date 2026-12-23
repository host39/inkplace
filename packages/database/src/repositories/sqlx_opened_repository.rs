use async_trait::async_trait;
use inkspace_core::{DocumentPath, DomainError, DomainResult, Opened, OpenedRepository, SourceId};
use uuid::Uuid;

use crate::repositories::time::{seconds, time};
use crate::types::DbPool;

/// How many documents are kept per person.
const MAX_KEPT: i64 = 500;

pub struct SqlxOpenedRepository {
    pool: DbPool,
}

impl SqlxOpenedRepository {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }
}

fn failed(operation: &str, error: sqlx::Error) -> DomainError {
    DomainError::internal(format!("database.opened.{operation}.failed"), error)
}

#[async_trait]
impl OpenedRepository for SqlxOpenedRepository {
    async fn list(&self, user_id: Uuid) -> DomainResult<Vec<Opened>> {
        let rows: Vec<(f64, String, String)> = sqlx::query_as(
            "SELECT extract(epoch FROM opened_at)::double precision, source, path \
             FROM opened_documents WHERE user_id = $1 ORDER BY opened_at DESC LIMIT $2",
        )
        .bind(user_id)
        .bind(MAX_KEPT)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| failed("list", error))?;
        rows.into_iter()
            .map(|(at, source, path)| {
                Ok(Opened {
                    source: SourceId::parse(&source)?,
                    path: DocumentPath::parse(&path)?,
                    at: time(at),
                })
            })
            .collect()
    }

    async fn record(&self, user_id: Uuid, opened: &Opened) -> DomainResult<()> {
        sqlx::query(
            "INSERT INTO opened_documents (opened_at, user_id, source, path) \
             VALUES (to_timestamp($1), $2, $3, $4) \
             ON CONFLICT (user_id, source, md5(path)) \
             DO UPDATE SET opened_at = excluded.opened_at",
        )
        .bind(seconds(opened.at))
        .bind(user_id)
        .bind(opened.source.as_str())
        .bind(opened.path.as_str())
        .execute(&self.pool)
        .await
        .map_err(|error| failed("record", error))?;
        sqlx::query(
            "DELETE FROM opened_documents WHERE user_id = $1 AND opened_at < \
             (SELECT opened_at FROM opened_documents WHERE user_id = $1 \
             ORDER BY opened_at DESC OFFSET $2 LIMIT 1)",
        )
        .bind(user_id)
        .bind(MAX_KEPT - 1)
        .execute(&self.pool)
        .await
        .map_err(|error| failed("trim", error))?;
        Ok(())
    }

    async fn forget(
        &self,
        user_id: Uuid,
        source: &SourceId,
        path: Option<&DocumentPath>,
    ) -> DomainResult<()> {
        sqlx::query(
            "DELETE FROM opened_documents \
             WHERE user_id = $1 AND source = $2 AND ($3::text IS NULL OR path = $3)",
        )
        .bind(user_id)
        .bind(source.as_str())
        .bind(path.map(DocumentPath::as_str))
        .execute(&self.pool)
        .await
        .map_err(|error| failed("forget", error))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, SystemTime};

    use inkspace_core::BoxError;

    use super::*;
    use crate::repositories::testing::scratch;

    #[tokio::test]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn keeps_the_newest_documents_of_each_person() -> Result<(), BoxError> {
        let pool = scratch().await?;
        let repository = SqlxOpenedRepository::new(pool.clone());
        let (ada, bo) = (Uuid::new_v4(), Uuid::new_v4());
        let opened = |source: &str, path: &str, seconds: u64| -> DomainResult<Opened> {
            Ok(Opened {
                source: SourceId::parse(source)?,
                path: DocumentPath::parse(path)?,
                at: SystemTime::UNIX_EPOCH + Duration::from_secs(seconds),
            })
        };
        let plan = opened("team", "plan.docx", 10)?;
        repository
            .record(ada, &opened("team", "plan.docx", 5)?)
            .await?;
        repository
            .record(ada, &opened("cloud", "a.docx", 7)?)
            .await?;
        repository.record(ada, &plan).await?;
        repository.record(bo, &plan).await?;
        let list = repository.list(ada).await?;
        assert_eq!(list, [plan.clone(), opened("cloud", "a.docx", 7)?]);

        repository
            .forget(ada, &plan.source, Some(&plan.path))
            .await?;
        repository
            .forget(ada, &SourceId::parse("cloud")?, None)
            .await?;
        assert!(repository.list(ada).await?.is_empty());
        assert_eq!(repository.list(bo).await?, [plan]);

        for at in 100..(105 + u64::try_from(MAX_KEPT)?) {
            repository
                .record(ada, &opened("team", &format!("{at}.docx"), at)?)
                .await?;
        }
        let kept: i64 =
            sqlx::query_scalar("SELECT count(*) FROM opened_documents WHERE user_id = $1")
                .bind(ada)
                .fetch_one(&pool)
                .await?;
        assert_eq!(kept, MAX_KEPT);
        pool.close().await;
        Ok(())
    }
}
