use inventory_service_domain::{ReserveItem, StockView};
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

pub async fn stock(pool: &PgPool, product_id: Uuid) -> Result<Option<StockView>, sqlx::Error> {
    let row: Option<(i64, i64)> =
        sqlx::query_as("SELECT on_hand,reserved FROM stock WHERE product_id=$1")
            .bind(product_id)
            .fetch_optional(pool)
            .await?;
    Ok(row.map(|(on_hand, reserved)| StockView {
        product_id,
        on_hand,
        reserved,
        available: on_hand - reserved,
    }))
}

pub async fn set_stock(pool: &PgPool, product_id: Uuid, on_hand: i64) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("INSERT INTO stock(product_id,on_hand) VALUES($1,$2) ON CONFLICT(product_id) DO UPDATE SET on_hand=EXCLUDED.on_hand,updated_at=now() WHERE stock.reserved<=EXCLUDED.on_hand")
        .bind(product_id).bind(on_hand).execute(pool).await?;
    Ok(result.rows_affected() == 1)
}

pub async fn create_batch(
    tx: &mut Transaction<'_, Postgres>,
    order_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("INSERT INTO reservation_batches(order_id,status) VALUES($1,'reserved') ON CONFLICT DO NOTHING")
        .bind(order_id).execute(&mut **tx).await?;
    Ok(result.rows_affected() == 1)
}

pub async fn batch_status(
    tx: &mut Transaction<'_, Postgres>,
    order_id: Uuid,
) -> Result<Option<String>, sqlx::Error> {
    let row: Option<(String,)> =
        sqlx::query_as("SELECT status FROM reservation_batches WHERE order_id=$1 FOR UPDATE")
            .bind(order_id)
            .fetch_optional(&mut **tx)
            .await?;
    Ok(row.map(|(status,)| status))
}

pub async fn lock_stock(
    tx: &mut Transaction<'_, Postgres>,
    product_id: Uuid,
) -> Result<Option<(i64, i64)>, sqlx::Error> {
    sqlx::query_as("SELECT on_hand,reserved FROM stock WHERE product_id=$1 FOR UPDATE")
        .bind(product_id)
        .fetch_optional(&mut **tx)
        .await
}

pub async fn reserve_item(
    tx: &mut Transaction<'_, Postgres>,
    order_id: Uuid,
    item: &ReserveItem,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE stock SET reserved=reserved+$2,updated_at=now() WHERE product_id=$1")
        .bind(item.product_id)
        .bind(item.quantity)
        .execute(&mut **tx)
        .await?;
    sqlx::query("INSERT INTO reservations(id,order_id,product_id,quantity) VALUES($1,$2,$3,$4)")
        .bind(Uuid::now_v7())
        .bind(order_id)
        .bind(item.product_id)
        .bind(item.quantity)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

pub async fn batch_items(
    tx: &mut Transaction<'_, Postgres>,
    order_id: Uuid,
) -> Result<Vec<(Uuid, i64)>, sqlx::Error> {
    sqlx::query_as("SELECT product_id,quantity FROM reservations WHERE order_id=$1 ORDER BY product_id FOR UPDATE")
        .bind(order_id).fetch_all(&mut **tx).await
}

pub async fn finish_item(
    tx: &mut Transaction<'_, Postgres>,
    product_id: Uuid,
    quantity: i64,
    commit: bool,
) -> Result<(), sqlx::Error> {
    if commit {
        sqlx::query("UPDATE stock SET on_hand=on_hand-$2,reserved=reserved-$2,updated_at=now() WHERE product_id=$1")
            .bind(product_id).bind(quantity).execute(&mut **tx).await?;
    } else {
        sqlx::query("UPDATE stock SET reserved=reserved-$2,updated_at=now() WHERE product_id=$1")
            .bind(product_id)
            .bind(quantity)
            .execute(&mut **tx)
            .await?;
    }
    Ok(())
}

pub async fn set_batch_status(
    tx: &mut Transaction<'_, Postgres>,
    order_id: Uuid,
    status: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE reservation_batches SET status=$2,updated_at=now() WHERE order_id=$1")
        .bind(order_id)
        .bind(status)
        .execute(&mut **tx)
        .await?;
    Ok(())
}
