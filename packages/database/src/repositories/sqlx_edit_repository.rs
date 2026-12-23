use std::time::SystemTime;

use async_trait::async_trait;
use inkspace_core::{
    Base, DocumentPath, DomainError, DomainResult, Edit, EditGrant, EditRepository, EditorLock,
    SourceId, SourceLock, Spooled, Unsaved, UnsavedReason,
};
use sqlx::FromRow;
use uuid::Uuid;

use crate::repositories::time::{seconds, time};
use crate::types::DbPool;

pub struct SqlxEditRepository {
    pool: DbPool,
}

impl SqlxEditRepository {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }
}

#[derive(FromRow)]
struct EditRow {
    touched_at: f64,
    closed_at: Option<f64>,
    source_lock_expires_at: Option<f64>,
    editor_lock_expires_at: Option<f64>,
    unsaved_since: Option<f64>,
    saved_at: Option<f64>,
    version: i64,
    base_size: Option<i64>,
    unsaved_size: Option<i64>,
    id: Uuid,
    owner_id: Option<Uuid>,
    user_id: Uuid,
    unsaved_id: Option<Uuid>,
    source: String,
    path: String,
    seen_revision: String,
    base_revision: Option<String>,
    base_sha256: Option<Vec<u8>>,
    source_lock: Option<String>,
    editor_lock: Option<String>,
    unsaved_sha256: Option<Vec<u8>>,
    unsaved_reason: Option<String>,
    saved_as_source: Option<String>,
    saved_as_path: Option<String>,
}

/// The columns of [`EditRow`]. A macro, because sqlx takes only literals as queries.
macro_rules! select {
    ($rest:literal) => {
        concat!(
            "SELECT extract(epoch FROM touched_at)::double precision AS touched_at, ",
            "extract(epoch FROM closed_at)::double precision AS closed_at, ",
            "extract(epoch FROM source_lock_expires_at)::double precision ",
            "AS source_lock_expires_at, ",
            "extract(epoch FROM editor_lock_expires_at)::double precision ",
            "AS editor_lock_expires_at, ",
            "extract(epoch FROM unsaved_since)::double precision AS unsaved_since, ",
            "extract(epoch FROM saved_at)::double precision AS saved_at, ",
            "version, base_size, unsaved_size, id, owner_id, user_id, unsaved_id, source, path, ",
            "seen_revision, base_revision, base_sha256, source_lock, editor_lock, ",
            "unsaved_sha256, unsaved_reason, saved_as_source, saved_as_path FROM edits ",
            $rest
        )
    };
}

const REASONS: [(UnsavedReason, &str); 5] = [
    (UnsavedReason::Unavailable, "unavailable"),
    (UnsavedReason::Changed, "changed"),
    (UnsavedReason::Missing, "missing"),
    (UnsavedReason::Locked, "locked"),
    (UnsavedReason::Refused, "refused"),
];

fn reason_name(reason: UnsavedReason) -> &'static str {
    REASONS
        .iter()
        .find(|(known, _)| *known == reason)
        .map_or("refused", |(_, name)| name)
}

/// The checks of the table keep the columns of one part together.
fn unsaved(row: &EditRow) -> Option<Unsaved> {
    let name = row.unsaved_reason.as_deref()?;
    Some(Unsaved {
        content: Spooled {
            id: row.unsaved_id?,
            size: row.unsaved_size?.unsigned_abs(),
            sha256: row.unsaved_sha256.clone()?,
        },
        reason: REASONS.iter().find(|(_, known)| *known == name)?.0,
        since: time(row.unsaved_since?),
    })
}

impl TryFrom<EditRow> for Edit {
    type Error = DomainError;

    fn try_from(row: EditRow) -> DomainResult<Self> {
        let unsaved = unsaved(&row);
        let base = row.base_revision.zip(row.base_sha256).zip(row.base_size);
        let saved_as = match row.saved_as_source.zip(row.saved_as_path) {
            Some((source, path)) => Some((SourceId::parse(&source)?, DocumentPath::parse(&path)?)),
            None => None,
        };
        Ok(Self {
            id: row.id,
            owner: row.owner_id,
            user_id: row.user_id,
            source: SourceId::parse(&row.source)?,
            path: DocumentPath::parse(&row.path)?,
            version: row.version,
            seen_revision: row.seen_revision,
            base: base.map(|((revision, sha256), size)| Base {
                revision,
                sha256,
                size: size.unsigned_abs(),
            }),
            source_lock: row.source_lock.zip(row.source_lock_expires_at).map(
                |(token, expires_at)| SourceLock {
                    token,
                    expires_at: time(expires_at),
                },
            ),
            editor_lock: row
                .editor_lock
                .zip(row.editor_lock_expires_at)
                .map(|(id, expires_at)| EditorLock {
                    id,
                    expires_at: time(expires_at),
                }),
            unsaved,
            saved_as,
            saved_at: row.saved_at.map(time),
            touched_at: time(row.touched_at),
            closed_at: row.closed_at.map(time),
        })
    }
}

fn failed(operation: &str, error: sqlx::Error) -> DomainError {
    DomainError::internal(format!("database.edits.{operation}.failed"), error)
}

fn size(size: u64) -> i64 {
    i64::try_from(size).unwrap_or(i64::MAX)
}

fn edits(rows: Vec<EditRow>) -> DomainResult<Vec<Edit>> {
    rows.into_iter().map(Edit::try_from).collect()
}

#[async_trait]
impl EditRepository for SqlxEditRepository {
    async fn find(&self, id: Uuid) -> DomainResult<Option<Edit>> {
        let row: Option<EditRow> = sqlx::query_as(select!("WHERE id = $1"))
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|error| failed("find", error))?;
        row.map(Edit::try_from).transpose()
    }

    async fn find_open(
        &self,
        owner: Option<Uuid>,
        source: &SourceId,
        path: &DocumentPath,
    ) -> DomainResult<Option<Edit>> {
        let row: Option<EditRow> = sqlx::query_as(select!(
            "WHERE closed_at IS NULL AND owner_id IS NOT DISTINCT FROM $1 AND source = $2 \
             AND md5(path) = md5($3) AND path = $3"
        ))
        .bind(owner)
        .bind(source.as_str())
        .bind(path.as_str())
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| failed("find-open", error))?;
        row.map(Edit::try_from).transpose()
    }

    async fn list_open(&self) -> DomainResult<Vec<Edit>> {
        let rows = sqlx::query_as(select!("WHERE closed_at IS NULL"))
            .fetch_all(&self.pool)
            .await
            .map_err(|error| failed("list-open", error))?;
        edits(rows)
    }

    async fn list_by_user(&self, user_id: Uuid) -> DomainResult<Vec<Edit>> {
        let rows = sqlx::query_as(select!("WHERE user_id = $1 ORDER BY touched_at DESC, id"))
            .bind(user_id)
            .fetch_all(&self.pool)
            .await
            .map_err(|error| failed("list-by-user", error))?;
        edits(rows)
    }

    async fn save(&self, edit: &Edit) -> DomainResult<()> {
        let source_lock = edit.source_lock.as_ref();
        let editor_lock = edit.editor_lock.as_ref();
        let unsaved = edit.unsaved.as_ref();
        let base = edit.base.as_ref();
        let saved_as = edit.saved_as.as_ref();
        sqlx::query(
            "INSERT INTO edits (touched_at, closed_at, source_lock_expires_at, \
             editor_lock_expires_at, unsaved_since, version, base_size, unsaved_size, id, \
             owner_id, user_id, unsaved_id, source, path, seen_revision, base_revision, \
             base_sha256, source_lock, editor_lock, unsaved_sha256, unsaved_reason, \
             saved_as_source, saved_as_path, saved_at) \
             VALUES (to_timestamp($1), to_timestamp($2), to_timestamp($3), to_timestamp($4), \
             to_timestamp($5), $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19, \
             $20, $21, $22, $23, to_timestamp($24)) \
             ON CONFLICT (id) DO UPDATE SET touched_at = excluded.touched_at, \
             closed_at = excluded.closed_at, \
             source_lock_expires_at = excluded.source_lock_expires_at, \
             editor_lock_expires_at = excluded.editor_lock_expires_at, \
             unsaved_since = excluded.unsaved_since, version = excluded.version, \
             base_size = excluded.base_size, unsaved_size = excluded.unsaved_size, \
             owner_id = excluded.owner_id, user_id = excluded.user_id, \
             unsaved_id = excluded.unsaved_id, source = excluded.source, path = excluded.path, \
             seen_revision = excluded.seen_revision, base_revision = excluded.base_revision, \
             base_sha256 = excluded.base_sha256, source_lock = excluded.source_lock, \
             editor_lock = excluded.editor_lock, unsaved_sha256 = excluded.unsaved_sha256, \
             unsaved_reason = excluded.unsaved_reason, \
             saved_as_source = excluded.saved_as_source, saved_as_path = excluded.saved_as_path, \
             saved_at = excluded.saved_at",
        )
        .bind(seconds(edit.touched_at))
        .bind(edit.closed_at.map(seconds))
        .bind(source_lock.map(|lock| seconds(lock.expires_at)))
        .bind(editor_lock.map(|lock| seconds(lock.expires_at)))
        .bind(unsaved.map(|unsaved| seconds(unsaved.since)))
        .bind(edit.version)
        .bind(base.map(|base| size(base.size)))
        .bind(unsaved.map(|unsaved| size(unsaved.content.size)))
        .bind(edit.id)
        .bind(edit.owner)
        .bind(edit.user_id)
        .bind(unsaved.map(|unsaved| unsaved.content.id))
        .bind(edit.source.as_str())
        .bind(edit.path.as_str())
        .bind(&edit.seen_revision)
        .bind(base.map(|base| base.revision.as_str()))
        .bind(base.map(|base| base.sha256.as_slice()))
        .bind(source_lock.map(|lock| lock.token.as_str()))
        .bind(editor_lock.map(|lock| lock.id.as_str()))
        .bind(unsaved.map(|unsaved| unsaved.content.sha256.as_slice()))
        .bind(unsaved.map(|unsaved| reason_name(unsaved.reason)))
        .bind(saved_as.map(|(source, _)| source.as_str()))
        .bind(saved_as.map(|(_, path)| path.as_str()))
        .bind(edit.saved_at.map(seconds))
        .execute(&self.pool)
        .await
        .map_err(|error| failed("save", error))?;
        Ok(())
    }

    async fn insert_grant(&self, token_hash: &[u8], grant: &EditGrant) -> DomainResult<()> {
        sqlx::query(
            "INSERT INTO edit_grants (expires_at, edit_id, user_id, can_write, token_hash) \
             VALUES (to_timestamp($1), $2, $3, $4, $5)",
        )
        .bind(seconds(grant.expires_at))
        .bind(grant.edit_id)
        .bind(grant.user_id)
        .bind(grant.can_write)
        .bind(token_hash)
        .execute(&self.pool)
        .await
        .map_err(|error| failed("insert-grant", error))?;
        Ok(())
    }

    async fn find_grant(&self, token_hash: &[u8]) -> DomainResult<Option<EditGrant>> {
        let row: Option<(f64, Uuid, Uuid, bool)> = sqlx::query_as(
            "SELECT extract(epoch FROM expires_at)::double precision, edit_id, user_id, \
             can_write FROM edit_grants WHERE token_hash = $1",
        )
        .bind(token_hash)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| failed("find-grant", error))?;
        Ok(
            row.map(|(expires_at, edit_id, user_id, can_write)| EditGrant {
                edit_id,
                user_id,
                can_write,
                expires_at: time(expires_at),
            }),
        )
    }

    async fn purge(&self, closed_before: SystemTime) -> DomainResult<()> {
        sqlx::query("DELETE FROM edit_grants WHERE expires_at < now()")
            .execute(&self.pool)
            .await
            .map_err(|error| failed("purge-grants", error))?;
        sqlx::query("DELETE FROM edits WHERE closed_at < to_timestamp($1)")
            .bind(seconds(closed_before))
            .execute(&self.pool)
            .await
            .map_err(|error| failed("purge", error))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use inkspace_core::BoxError;

    use super::*;
    use crate::repositories::testing::scratch;

    fn at(seconds: u64) -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_secs(seconds)
    }

    fn edit(owner: Option<Uuid>) -> Result<Edit, BoxError> {
        Ok(Edit {
            id: Uuid::new_v4(),
            owner,
            user_id: Uuid::new_v4(),
            source: SourceId::parse("team")?,
            path: DocumentPath::parse("a/plan.docx")?,
            version: 1,
            seen_revision: "r1".to_owned(),
            base: None,
            source_lock: None,
            editor_lock: None,
            unsaved: None,
            saved_as: None,
            saved_at: None,
            touched_at: at(1_800_000_000),
            closed_at: None,
        })
    }

    #[tokio::test]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn keeps_every_part_of_an_edit() -> Result<(), BoxError> {
        let pool = scratch().await?;
        let edits = SqlxEditRepository::new(pool.clone());
        let mut edit = edit(None)?;
        edits.save(&edit).await?;
        assert_eq!(edits.find(edit.id).await?, Some(edit.clone()));

        edit.base = Some(Base {
            revision: "r2".to_owned(),
            sha256: vec![1],
            size: 5,
        });
        edit.source_lock = Some(SourceLock {
            token: "source".to_owned(),
            expires_at: at(1_800_000_001),
        });
        edit.editor_lock = Some(EditorLock {
            id: "editor".to_owned(),
            expires_at: at(1_800_000_002),
        });
        edit.saved_as = Some((SourceId::my_files(), DocumentPath::parse("copy.docx")?));
        edit.saved_at = Some(at(1_800_000_004));
        for (reason, _) in REASONS {
            edit.unsaved = Some(Unsaved {
                content: Spooled {
                    id: Uuid::new_v4(),
                    size: 7,
                    sha256: vec![2],
                },
                reason,
                since: at(1_800_000_003),
            });
            edits.save(&edit).await?;
            assert_eq!(edits.find(edit.id).await?, Some(edit.clone()));
        }
        assert_eq!(edits.list_open().await?, [edit.clone()]);
        assert_eq!(edits.list_by_user(edit.user_id).await?, [edit]);
        pool.close().await;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn a_file_is_open_once() -> Result<(), BoxError> {
        let pool = scratch().await?;
        let edits = SqlxEditRepository::new(pool.clone());
        let mut shared = edit(None)?;
        edits.save(&shared).await?;
        assert!(edits.save(&edit(None)?).await.is_err());

        // The same path of someone's own source is another file.
        let owned = edit(Some(Uuid::new_v4()))?;
        edits.save(&owned).await?;
        let find = |owner| edits.find_open(owner, &owned.source, &owned.path);
        assert_eq!(find(None).await?, Some(shared.clone()));
        assert_eq!(find(owned.owner).await?, Some(owned.clone()));
        assert_eq!(find(Some(Uuid::new_v4())).await?, None);

        shared.closed_at = Some(at(1_800_000_000));
        edits.save(&shared).await?;
        assert_eq!(find(None).await?, None);
        edits.save(&edit(None)?).await?;
        pool.close().await;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn purges_what_is_over() -> Result<(), BoxError> {
        let pool = scratch().await?;
        let edits = SqlxEditRepository::new(pool.clone());
        let mut closed = edit(None)?;
        closed.closed_at = Some(at(1_000));
        edits.save(&closed).await?;
        let mut grant = EditGrant {
            edit_id: closed.id,
            user_id: closed.user_id,
            can_write: true,
            expires_at: at(4_000_000_000),
        };
        edits.insert_grant(&[1], &grant).await?;
        assert_eq!(edits.find_grant(&[1]).await?, Some(grant.clone()));
        grant.expires_at = at(1_000);
        edits.insert_grant(&[2], &grant).await?;

        edits.purge(at(1_000)).await?;
        assert!(edits.find(closed.id).await?.is_some());
        assert!(edits.find_grant(&[1]).await?.is_some());
        assert_eq!(edits.find_grant(&[2]).await?, None);
        edits.purge(at(1_001)).await?;
        assert_eq!(edits.find(closed.id).await?, None);
        pool.close().await;
        Ok(())
    }
}
