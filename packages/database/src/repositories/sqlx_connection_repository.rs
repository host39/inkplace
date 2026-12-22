use async_trait::async_trait;
use inkspace_core::{Connection, ConnectionRepository, DomainError, DomainResult, RemoteAccount};
use sqlx::FromRow;
use uuid::Uuid;

use crate::repositories::time::{seconds, time};
use crate::types::DbPool;

pub struct SqlxConnectionRepository {
    pool: DbPool,
}

impl SqlxConnectionRepository {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }
}

#[derive(FromRow)]
struct ConnectionRow {
    created_at: f64,
    id: Uuid,
    user_id: Uuid,
    server_id: String,
    account_id: String,
    account_name: String,
    credential: Vec<u8>,
}

/// The columns of [`ConnectionRow`]. A macro, because sqlx takes only literals as queries.
macro_rules! select {
    ($rest:literal) => {
        concat!(
            "SELECT extract(epoch FROM created_at)::double precision AS created_at, id, user_id, ",
            "server_id, account_id, account_name, credential FROM connections ",
            $rest
        )
    };
}

impl From<ConnectionRow> for Connection {
    fn from(row: ConnectionRow) -> Self {
        Self {
            id: row.id,
            user_id: row.user_id,
            server_id: row.server_id,
            account: RemoteAccount {
                id: row.account_id,
                name: row.account_name,
            },
            credential: row.credential,
            created_at: time(row.created_at),
        }
    }
}

fn failed(operation: &str, error: sqlx::Error) -> DomainError {
    DomainError::internal(format!("database.connections.{operation}.failed"), error)
}

#[async_trait]
impl ConnectionRepository for SqlxConnectionRepository {
    async fn list(&self, user_id: Uuid) -> DomainResult<Vec<Connection>> {
        let rows: Vec<ConnectionRow> =
            sqlx::query_as(select!("WHERE user_id = $1 ORDER BY created_at, id"))
                .bind(user_id)
                .fetch_all(&self.pool)
                .await
                .map_err(|error| failed("list", error))?;
        Ok(rows.into_iter().map(Connection::from).collect())
    }

    async fn find(&self, id: Uuid) -> DomainResult<Option<Connection>> {
        let row: Option<ConnectionRow> = sqlx::query_as(select!("WHERE id = $1"))
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|error| failed("find", error))?;
        Ok(row.map(Connection::from))
    }

    async fn find_account(
        &self,
        user_id: Uuid,
        server_id: &str,
        account_id: &str,
    ) -> DomainResult<Option<Connection>> {
        let row: Option<ConnectionRow> = sqlx::query_as(select!(
            "WHERE user_id = $1 AND server_id = $2 AND account_id = $3"
        ))
        .bind(user_id)
        .bind(server_id)
        .bind(account_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| failed("find-account", error))?;
        Ok(row.map(Connection::from))
    }

    async fn insert(&self, connection: &Connection) -> DomainResult<()> {
        sqlx::query(
            "INSERT INTO connections \
             (created_at, id, user_id, server_id, account_id, account_name, credential) \
             VALUES (to_timestamp($1), $2, $3, $4, $5, $6, $7)",
        )
        .bind(seconds(connection.created_at))
        .bind(connection.id)
        .bind(connection.user_id)
        .bind(&connection.server_id)
        .bind(&connection.account.id)
        .bind(&connection.account.name)
        .bind(&connection.credential)
        .execute(&self.pool)
        .await
        .map_err(|error| failed("insert", error))?;
        Ok(())
    }

    async fn set_credential(&self, id: Uuid, credential: &[u8]) -> DomainResult<()> {
        sqlx::query("UPDATE connections SET credential = $2 WHERE id = $1")
            .bind(id)
            .bind(credential)
            .execute(&self.pool)
            .await
            .map_err(|error| failed("set-credential", error))?;
        Ok(())
    }

    async fn delete(&self, id: Uuid) -> DomainResult<()> {
        sqlx::query("DELETE FROM connections WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|error| failed("delete", error))?;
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
    async fn keeps_the_accounts_of_each_person() -> Result<(), BoxError> {
        let pool = scratch().await?;
        let connections = SqlxConnectionRepository::new(pool.clone());
        let mut connection = Connection {
            id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            server_id: "cloud".to_owned(),
            account: RemoteAccount {
                id: "ann".to_owned(),
                name: "Ann".to_owned(),
            },
            credential: vec![1, 2],
            created_at: SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000),
        };
        connections.insert(&connection).await?;
        assert!(connections.insert(&connection).await.is_err());

        connections.set_credential(connection.id, &[3]).await?;
        connection.credential = vec![3];
        let known = Some(connection.clone());
        assert_eq!(connections.find(connection.id).await?, known);
        let user = connection.user_id;
        assert_eq!(connections.find_account(user, "cloud", "ann").await?, known);
        assert_eq!(connections.find_account(user, "cloud", "bo").await?, None);
        assert_eq!(connections.list(user).await?, [connection.clone()]);
        assert_eq!(connections.list(Uuid::new_v4()).await?, []);

        connections.delete(connection.id).await?;
        assert_eq!(connections.find(connection.id).await?, None);
        pool.close().await;
        Ok(())
    }
}
