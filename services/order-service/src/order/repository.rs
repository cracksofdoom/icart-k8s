use super::model::{Item, ReplicaProduct, View};
use sqlx::{PgPool, Postgres, Row, Transaction};
use uuid::Uuid;

pub struct ProductRow {
    pub name: String,
    pub price_minor: i64,
    pub currency: String,
}

pub async fn by_id(db: &PgPool, id: Uuid) -> Result<Option<View>, sqlx::Error> {
    let row = sqlx::query("SELECT id,user_id,state,total_minor,currency,COALESCE(phone,'') AS phone,COALESCE(email,'') AS email FROM orders WHERE id=$1").bind(id).fetch_optional(db).await?;
    let Some(row) = row else { return Ok(None) };
    let items = sqlx::query("SELECT product_id,name,price_minor,quantity FROM order_items WHERE order_id=$1 ORDER BY id").bind(id).fetch_all(db).await?
        .into_iter().map(|row|Item { product_id:row.get("product_id"),name:row.get("name"),price_minor:row.get("price_minor"),quantity:row.get("quantity") }).collect();
    Ok(Some(View {
        id: row.get("id"),
        user_id: row.get("user_id"),
        state: row.get("state"),
        total_minor: row.get("total_minor"),
        currency: row.get("currency"),
        items,
        phone: row.get("phone"),
        email: row.get("email"),
    }))
}

/// Returns the existing order id and request hash for an idempotency key.
pub async fn find_by_idempotency(
    tx: &mut Transaction<'_, Postgres>,
    user: Uuid,
    key: &str,
) -> Result<Option<(Uuid, Vec<u8>)>, sqlx::Error> {
    let row =
        sqlx::query("SELECT id,request_hash FROM orders WHERE user_id=$1 AND idempotency_key=$2")
            .bind(user)
            .bind(key)
            .fetch_optional(&mut **tx)
            .await?;
    Ok(row.map(|r| (r.get("id"), r.get("request_hash"))))
}

pub async fn product_snapshot(
    tx: &mut Transaction<'_, Postgres>,
    product_id: Uuid,
) -> Result<Option<ProductRow>, sqlx::Error> {
    let row =
        sqlx::query("SELECT name,price_minor,currency FROM product_replica WHERE product_id=$1")
            .bind(product_id)
            .fetch_optional(&mut **tx)
            .await?;
    Ok(row.map(|r| ProductRow {
        name: r.get("name"),
        price_minor: r.get("price_minor"),
        currency: r.get("currency"),
    }))
}

pub async fn insert_order(
    tx: &mut Transaction<'_, Postgres>,
    view: &View,
    key: &str,
    hash: &[u8],
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO orders(id,user_id,idempotency_key,request_hash,state,total_minor,currency,phone,email) VALUES($1,$2,$3,$4,'PENDING',$5,$6,$7,$8)")
        .bind(view.id).bind(view.user_id).bind(key).bind(hash).bind(view.total_minor).bind(&view.currency).bind(&view.phone).bind(&view.email).execute(&mut **tx).await?;
    Ok(())
}

pub async fn insert_item(
    tx: &mut Transaction<'_, Postgres>,
    order_id: Uuid,
    item: &Item,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO order_items(id,order_id,product_id,name,price_minor,quantity) VALUES($1,$2,$3,$4,$5,$6)")
        .bind(Uuid::now_v7()).bind(order_id).bind(item.product_id).bind(&item.name).bind(item.price_minor).bind(item.quantity).execute(&mut **tx).await?;
    Ok(())
}

pub async fn write_event(
    tx: &mut Transaction<'_, Postgres>,
    order_id: Uuid,
    event_type: &str,
    data: serde_json::Value,
) -> Result<(), sqlx::Error> {
    let id = Uuid::now_v7();
    let payload = serde_json::json!({"event_id":id,"event_type":event_type,"occurred_at":time::OffsetDateTime::now_utc().format(&time::format_description::well_known::Rfc3339).unwrap_or_default(),"producer":"order-service","correlation_id":order_id,"trace_context":null,"data":data});
    sqlx::query("INSERT INTO outbox(id,aggregate_id,event_type,payload) VALUES($1,$2,$3,$4)")
        .bind(id)
        .bind(order_id)
        .bind(event_type)
        .bind(payload)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

pub async fn audit(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    action: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO audit_log(id,order_id,action) VALUES($1,$2,$3)")
        .bind(Uuid::now_v7())
        .bind(id)
        .bind(action)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

pub async fn upsert_replica(db: &PgPool, product: &ReplicaProduct) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO product_replica(product_id,name,price_minor,currency) VALUES($1,$2,$3,$4) ON CONFLICT(product_id) DO UPDATE SET name=EXCLUDED.name,price_minor=EXCLUDED.price_minor,currency=EXCLUDED.currency,updated_at=now()")
        .bind(product.product_id).bind(&product.name).bind(product.price_minor).bind(product.currency.to_uppercase()).execute(db).await?;
    Ok(())
}
