mod m20261127_000001_inventory;

pub async fn up(pool: &sqlx::PgPool) -> Result<(), sqlx::Error> {
    m20261127_000001_inventory::up(pool).await
}

