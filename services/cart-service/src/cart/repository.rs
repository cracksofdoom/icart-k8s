use deadpool_redis::{Pool, redis};
use std::collections::HashMap;

const TTL_SECONDS: usize = 7 * 24 * 60 * 60;

pub async fn get(pool: &Pool, key: &str) -> Result<HashMap<String, u32>, redis::RedisError> {
    let mut conn = pool
        .get()
        .await
        .map_err(|_| redis::RedisError::from((redis::ErrorKind::Io, "Redis pool unavailable")))?;
    redis::cmd("HGETALL").arg(key).query_async(&mut conn).await
}

pub async fn add(
    pool: &Pool,
    key: &str,
    product_id: &str,
    quantity: u32,
) -> Result<i64, redis::RedisError> {
    let mut conn = pool
        .get()
        .await
        .map_err(|_| redis::RedisError::from((redis::ErrorKind::Io, "Redis pool unavailable")))?;
    redis::Script::new(
        r#"
        local current=tonumber(redis.call('HGET',KEYS[1],ARGV[1]) or '0')
        local next=current+tonumber(ARGV[2])
        if next>100 then return -1 end
        redis.call('HSET',KEYS[1],ARGV[1],next)
        redis.call('EXPIRE',KEYS[1],ARGV[3])
        return next
    "#,
    )
    .key(key)
    .arg(product_id)
    .arg(quantity)
    .arg(TTL_SECONDS)
    .invoke_async(&mut conn)
    .await
}

pub async fn set(
    pool: &Pool,
    key: &str,
    product_id: &str,
    quantity: u32,
) -> Result<(), redis::RedisError> {
    let mut conn = pool
        .get()
        .await
        .map_err(|_| redis::RedisError::from((redis::ErrorKind::Io, "Redis pool unavailable")))?;
    let _: () = redis::pipe()
        .atomic()
        .cmd("HSET")
        .arg(key)
        .arg(product_id)
        .arg(quantity)
        .ignore()
        .cmd("EXPIRE")
        .arg(key)
        .arg(TTL_SECONDS)
        .ignore()
        .query_async(&mut conn)
        .await?;
    Ok(())
}

pub async fn remove(pool: &Pool, key: &str, product_id: &str) -> Result<(), redis::RedisError> {
    let mut conn = pool
        .get()
        .await
        .map_err(|_| redis::RedisError::from((redis::ErrorKind::Io, "Redis pool unavailable")))?;
    let _: () = redis::pipe()
        .atomic()
        .cmd("HDEL")
        .arg(key)
        .arg(product_id)
        .ignore()
        .cmd("EXPIRE")
        .arg(key)
        .arg(TTL_SECONDS)
        .ignore()
        .query_async(&mut conn)
        .await?;
    Ok(())
}

pub async fn clear(pool: &Pool, key: &str) -> Result<(), redis::RedisError> {
    let mut conn = pool
        .get()
        .await
        .map_err(|_| redis::RedisError::from((redis::ErrorKind::Io, "Redis pool unavailable")))?;
    redis::cmd("DEL")
        .arg(key)
        .query_async::<()>(&mut conn)
        .await
}

pub async fn merge(pool: &Pool, guest_key: &str, user_key: &str) -> Result<i64, redis::RedisError> {
    let mut conn = pool
        .get()
        .await
        .map_err(|_| redis::RedisError::from((redis::ErrorKind::Io, "Redis pool unavailable")))?;
    redis::Script::new(
        r#"
        local items=redis.call('HGETALL',KEYS[1])
        for i=1,#items,2 do
            local current=tonumber(redis.call('HGET',KEYS[2],items[i]) or '0')
            if current+tonumber(items[i+1])>100 then return -1 end
        end
        for i=1,#items,2 do redis.call('HINCRBY',KEYS[2],items[i],tonumber(items[i+1])) end
        if #items>0 then redis.call('EXPIRE',KEYS[2],ARGV[1]) end
        redis.call('DEL',KEYS[1])
        return #items/2
    "#,
    )
    .key(guest_key)
    .key(user_key)
    .arg(TTL_SECONDS)
    .invoke_async(&mut conn)
    .await
}
