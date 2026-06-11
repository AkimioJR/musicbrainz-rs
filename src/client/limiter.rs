use std::time::{Duration, Instant};

use tokio::time::sleep;

/// 异步请求限流器。
#[derive(Debug)]
pub(crate) struct RateLimiter {
    min_interval: Duration,
    last_request_at: Option<Instant>,
}

impl RateLimiter {
    /// 创建限流器。
    pub(crate) fn new(min_interval: Duration) -> Self {
        Self {
            min_interval,
            last_request_at: None,
        }
    }

    /// 等待到下一次请求允许发送。
    pub(crate) async fn wait(&mut self) {
        if let Some(last_request_at) = self.last_request_at {
            let elapsed = last_request_at.elapsed();

            if elapsed < self.min_interval {
                sleep(self.min_interval - elapsed).await;
            }
        }

        self.last_request_at = Some(Instant::now());
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;

    /// 验证限流器会在连续请求之间等待。
    #[tokio::test]
    async fn waits_between_requests() {
        let mut limiter = RateLimiter::new(Duration::from_millis(20));

        limiter.wait().await;
        let started_at = Instant::now();
        limiter.wait().await;

        assert!(started_at.elapsed() >= Duration::from_millis(20));
    }
}
