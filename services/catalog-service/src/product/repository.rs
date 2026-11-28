use super::model::Product;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;
#[derive(FromRow)]
struct Row {
    id: Uuid,
    category_id: Uuid,
    name: String,
    description: String,
    price_minor: i64,
    currency: String,
}
impl From<Row> for Product {
    fn from(r: Row) -> Self {
        Self {
            id: r.id,
            category_id: r.category_id,
            name: r.name,
            description: r.description,
            price_minor: r.price_minor,
            currency: r.currency,
        }
    }
}
pub async fn by_id(pool: &PgPool, id: Uuid) -> Result<Option<Product>, sqlx::Error> {
    Ok(sqlx::query_as::<_, Row>(
        "SELECT id,category_id,name,description,price_minor,currency FROM products WHERE id=$1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?
    .map(Into::into))
}
pub async fn list(
    pool: &PgPool,
    cursor: Uuid,
    category: Uuid,
    name: &str,
    limit: i64,
) -> Result<Vec<Product>, sqlx::Error> {
    Ok(sqlx::query_as::<_,Row>("SELECT id,category_id,name,description,price_minor,currency FROM products WHERE ($1::uuid='00000000-0000-0000-0000-000000000000' OR id>$1) AND ($2::uuid='00000000-0000-0000-0000-000000000000' OR category_id=$2) AND ($3::text='' OR name ILIKE '%'||$3||'%') ORDER BY id LIMIT $4")
        .bind(cursor).bind(category).bind(name).bind(limit).fetch_all(pool).await?.into_iter().map(Into::into).collect())
}
pub async fn insert(tx: &mut Transaction<'_, Postgres>, p: &Product) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO products(id,category_id,name,description,price_minor,currency) VALUES($1,$2,$3,$4,$5,$6)")
        .bind(p.id).bind(p.category_id).bind(&p.name).bind(&p.description).bind(p.price_minor).bind(&p.currency).execute(&mut **tx).await?;
    Ok(())
}
pub async fn update(tx: &mut Transaction<'_, Postgres>, p: &Product) -> Result<bool, sqlx::Error> {
    let result=sqlx::query("UPDATE products SET category_id=$2,name=$3,description=$4,price_minor=$5,currency=$6,updated_at=now() WHERE id=$1")
        .bind(p.id).bind(p.category_id).bind(&p.name).bind(&p.description).bind(p.price_minor).bind(&p.currency).execute(&mut **tx).await?;
    Ok(result.rows_affected() != 0)
}
