use super::model::Category;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;
#[derive(FromRow)]
struct Row {
    id: Uuid,
    name: String,
}
pub async fn list(pool: &PgPool) -> Result<Vec<Category>, sqlx::Error> {
    Ok(
        sqlx::query_as::<_, Row>("SELECT id,name FROM categories ORDER BY name LIMIT 100")
            .fetch_all(pool)
            .await?
            .into_iter()
            .map(|row| Category {
                id: row.id,
                name: row.name,
            })
            .collect(),
    )
}
pub async fn insert(pool: &PgPool, category: &Category) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO categories(id,name) VALUES($1,$2)")
        .bind(category.id)
        .bind(&category.name)
        .execute(pool)
        .await?;
    Ok(())
}
