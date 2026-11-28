use anyhow::{Context, Result};
use redis::aio::ConnectionManager;
use std::{sync::LazyLock, time::Duration};
use tokio::{sync::OnceCell, time::timeout};

const TIMEOUT: Duration = Duration::from_secs(2);

static BUCKET: LazyLock<redis::Script> = LazyLock::new(|| {
    redis::Script::new(
        r#"
	local key=KEYS[1]
	local now=tonumber(ARGV[1])
	local capacity=tonumber(ARGV[2])
	local refill=tonumber(ARGV[3])
	local data=redis.call('HMGET',key,'tokens','updated')
	local tokens=tonumber(data[1]) or capacity
	local updated=tonumber(data[2]) or now
	tokens=math.min(capacity,tokens+math.max(0,now-updated)*refill)
	local allowed=0
	if tokens>=1 then tokens=tokens-1 allowed=1 end
	redis.call('HSET',key,'tokens',tokens,'updated',now)
	redis.call('EXPIRE',key,120)
	return allowed
"#,
    )
});

/// Lazily connected Redis handle. A failed connect is retried on the next call,
/// so the gateway starts even when Redis is down.
pub struct Redis {
    client: redis::Client,
    conn: OnceCell<ConnectionManager>,
}

impl Redis {
    pub fn new(addr: &str) -> Result<Self> {
        let url = if addr.contains("://") {
            addr.to_owned()
        } else {
            format!("redis://{addr}")
        };
        Ok(Self {
            client: redis::Client::open(url)?,
            conn: OnceCell::new(),
        })
    }

    async fn connection(&self) -> Result<ConnectionManager> {
        let manager = timeout(
            TIMEOUT,
            self.conn
                .get_or_try_init(|| ConnectionManager::new(self.client.clone())),
        )
        .await
        .context("redis connect timed out")??;
        Ok(manager.clone())
    }

    pub async fn ping(&self) -> Result<()> {
        let mut conn = self.connection().await?;
        let _pong: String = timeout(TIMEOUT, redis::cmd("PING").query_async(&mut conn))
            .await
            .context("redis ping timed out")??;
        Ok(())
    }

    /// Takes one token from the bucket. Returns false when the bucket is empty.
    pub async fn take_token(
        &self,
        key: &str,
        now: f64,
        capacity: u32,
        refill: f64,
    ) -> Result<bool> {
        let mut conn = self.connection().await?;
        let mut invocation = BUCKET.key(key);
        invocation.arg(now).arg(capacity).arg(refill);
        let allowed: i64 = timeout(TIMEOUT, invocation.invoke_async(&mut conn))
            .await
            .context("redis script timed out")??;
        Ok(allowed != 0)
    }
}
