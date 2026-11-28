pub async fn up(pool: &sqlx::PgPool) -> Result<(), sqlx::Error> {
    sqlx::raw_sql(include_str!("../../migrations/000001_init.up.sql"))
        .execute(pool)
        .await?;
    Ok(())
}
