mod m20261127_000001_payment;
pub async fn up(pool: &sqlx::PgPool) -> Result<(), sqlx::Error> {
    m20261127_000001_payment::up(pool).await
}
