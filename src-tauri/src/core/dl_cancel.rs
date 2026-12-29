use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tokio::sync::Notify;

pub const CANCELLED_ERR: &str = "下载已取消";

/// Lightweight cooperative + async-waking cancellation token (zero external deps).
/// Supports instant abort inside `tokio::select!` as well as synchronous loops (e.g. ZIP extraction).
#[derive(Default)]
pub struct CancelSignal {
    flag: AtomicBool,
    notify: Notify,
}

impl CancelSignal {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn cancel(&self) {
        self.flag.store(true, Ordering::SeqCst);
        self.notify.notify_waiters();
    }

    pub fn is_cancelled(&self) -> bool {
        self.flag.load(Ordering::SeqCst)
    }

    pub fn check(&self) -> Result<(), String> {
        if self.is_cancelled() {
            Err(CANCELLED_ERR.into())
        } else {
            Ok(())
        }
    }

    /// Resolves immediately if already cancelled, or as soon as `cancel()` is called.
    pub async fn cancelled(&self) {
        loop {
            let fut = self.notify.notified();
            if self.is_cancelled() {
                return;
            }
            fut.await;
        }
    }
}

pub fn is_cancelled_err(err: &str) -> bool {
    err.contains(CANCELLED_ERR)
}

/// Thread-safe registry mapping frontend `dl_id` -> active `CancelSignal`.
#[derive(Default)]
pub struct CancelRegistry {
    map: Arc<Mutex<HashMap<u32, Arc<CancelSignal>>>>,
}

/// RAII guard that unregisters `dl_id` automatically when the download task finishes or unwinds.
pub struct CancelGuard {
    map: Arc<Mutex<HashMap<u32, Arc<CancelSignal>>>>,
    dl_id: Option<u32>,
    token: Arc<CancelSignal>,
}

impl Drop for CancelGuard {
    fn drop(&mut self) {
        if let Some(id) = self.dl_id {
            if let Ok(mut g) = self.map.lock() {
                // Only remove if it still points to THIS token (prevents clobbering reused IDs)
                if let Some(cur) = g.get(&id) {
                    if Arc::ptr_eq(cur, &self.token) {
                        g.remove(&id);
                    }
                }
            }
        }
    }
}

impl CancelRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&self, dl_id: Option<u32>) -> (Arc<CancelSignal>, CancelGuard) {
        let token = CancelSignal::new();
        if let Some(id) = dl_id {
            if let Ok(mut g) = self.map.lock() {
                g.insert(id, Arc::clone(&token));
            }
        }
        let guard = CancelGuard {
            map: Arc::clone(&self.map),
            dl_id,
            token: Arc::clone(&token),
        };
        (token, guard)
    }

    pub fn cancel_one(&self, dl_id: u32) -> bool {
        let tok = self.map.lock().ok().and_then(|g| g.get(&dl_id).cloned());
        if let Some(t) = tok {
            t.cancel();
            true
        } else {
            false
        }
    }

    pub fn cancel_all(&self) -> usize {
        let tokens: Vec<Arc<CancelSignal>> = self
            .map
            .lock()
            .map(|g| g.values().cloned().collect())
            .unwrap_or_default();
        let n = tokens.len();
        for t in tokens {
            t.cancel();
        }
        n
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn cancel_signal_wakes_async_waiter_immediately() {
        let sig = CancelSignal::new();
        let sig2 = Arc::clone(&sig);
        let waiter = tokio::spawn(async move {
            tokio::select! {
                _ = sig2.cancelled() => "aborted",
                _ = tokio::time::sleep(std::time::Duration::from_secs(10)) => "timeout",
            }
        });
        tokio::time::sleep(std::time::Duration::from_millis(15)).await;
        sig.cancel();
        let res = waiter.await.unwrap();
        assert_eq!(res, "aborted");
        assert!(sig.check().is_err());
    }

    #[test]
    fn cancel_registry_guard_cleans_up_on_drop() {
        let reg = CancelRegistry::new();
        {
            let (tok, _guard) = reg.register(Some(42));
            assert!(!tok.is_cancelled());
            assert!(reg.cancel_one(42));
            assert!(tok.is_cancelled());
        }
        // After guard drop, entry is gone
        assert!(!reg.cancel_one(42));
    }

    #[test]
    fn cancel_registry_cancel_all_triggers_every_active_token() {
        let reg = CancelRegistry::new();
        let (t1, _g1) = reg.register(Some(1));
        let (t2, _g2) = reg.register(Some(2));
        let (t_none, _g3) = reg.register(None);
        assert_eq!(reg.cancel_all(), 2);
        assert!(t1.is_cancelled());
        assert!(t2.is_cancelled());
        assert!(!t_none.is_cancelled());
    }
}
