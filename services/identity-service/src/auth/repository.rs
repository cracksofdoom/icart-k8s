use super::model::{Session, UserRow};
use sqlx::{PgPool, Postgres, Transaction};
use time::OffsetDateTime;
use uuid::Uuid;

pub async fn insert_user(
    pool: &PgPool,
    id: Uuid,
    email: &str,
    password_hash: &str,
) -> Result<UserRow, sqlx::Error> {
    sqlx::query_as::<_, UserRow>(
        "INSERT INTO users (id,email,password_hash,role) VALUES ($1,$2,$3,'customer') RETURNING id,email,password_hash,role",
    )
    .bind(id).bind(email).bind(password_hash).fetch_one(pool).await
}

pub async fn user_by_email(pool: &PgPool, email: &str) -> Result<Option<UserRow>, sqlx::Error> {
    sqlx::query_as::<_, UserRow>("SELECT id,email,password_hash,role FROM users WHERE email=$1")
        .bind(email)
        .fetch_optional(pool)
        .await
}

pub async fn insert_session(
    tx: &mut Transaction<'_, Postgres>,
    token_hash: &[u8],
    user_id: Uuid,
    expires_at: OffsetDateTime,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO refresh_tokens (token_hash,user_id,expires_at) VALUES ($1,$2,$3)")
        .bind(token_hash)
        .bind(user_id)
        .bind(expires_at)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

pub async fn session_for_update(
    tx: &mut Transaction<'_, Postgres>,
    token_hash: &[u8],
) -> Result<Option<Session>, sqlx::Error> {
    let row: Option<(Uuid, String, OffsetDateTime)> = sqlx::query_as(
        "SELECT rt.user_id,u.role,rt.expires_at FROM refresh_tokens rt JOIN users u ON u.id=rt.user_id WHERE rt.token_hash=$1 AND rt.revoked_at IS NULL FOR UPDATE OF rt",
    ).bind(token_hash).fetch_optional(&mut **tx).await?;
    Ok(row.map(|(user_id, role, expires_at)| Session {
        user_id,
        role,
        expires_at,
    }))
}

pub async fn revoke_session(
    tx: &mut Transaction<'_, Postgres>,
    token_hash: &[u8],
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE refresh_tokens SET revoked_at=now(),updated_at=now() WHERE token_hash=$1 AND revoked_at IS NULL")
        .bind(token_hash).execute(&mut **tx).await?;
    Ok(())
}

pub async fn audit(pool: &PgPool, user_id: Option<Uuid>, action: &str) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO audit_log (id,user_id,action) VALUES ($1,$2,$3)")
        .bind(Uuid::now_v7())
        .bind(user_id)
        .bind(action)
        .execute(pool)
        .await?;
    Ok(())
}
