use tokio::time::{sleep, Duration};

#[derive(Debug, Clone)]
pub struct Backoff {
    current: Duration,
    max: Duration,
}

impl Backoff {
    pub fn new(start_secs: u64, max_secs: u64) -> Self {
        Self {
            current: Duration::from_secs(start_secs),
            max: Duration::from_secs(max_secs),
        }
    }

    pub async fn wait(&mut self) {
        sleep(self.current).await;
        let next = self.current.as_secs().saturating_mul(2);
        self.current = Duration::from_secs(next).min(self.max);
    }

    pub fn current_secs(&self) -> u64 {
        self.current.as_secs()
    }
}

