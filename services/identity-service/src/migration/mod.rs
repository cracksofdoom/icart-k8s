mod m20261127_000001_init;

pub async fn up(pool: &sqlx::PgPool) -> Result<(), sqlx::Error> {
    m20261127_000001_init::up(pool).await
}
