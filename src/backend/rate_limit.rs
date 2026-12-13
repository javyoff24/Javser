//! Per-client fixed-window request rate limiting.
use std::{collections::HashMap, net::IpAddr, sync::Mutex, time::{Duration, Instant}};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RateLimitConfig {
    pub max_requests: u32,
    pub window: Duration,
}
impl RateLimitConfig {
    pub fn new(max_requests: u32, window: Duration) -> Result<Self, String> {
        if max_requests == 0 { return Err("rate limit must allow at least one request".into()); }
        if window.is_zero() { return Err("rate-limit window must be greater than zero".into()); }
        if window > Duration::from_secs(86_400) { return Err("rate-limit window cannot exceed 24 hours".into()); }
        Ok(Self { max_requests, window })
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RateLimitDecision {
    pub allowed: bool,
    pub remaining: u32,
    pub retry_after: Duration,
}
#[derive(Debug)]
struct ClientWindow { started: Instant, count: u32 }
#[derive(Debug)]
pub struct RateLimiter {
    config: RateLimitConfig,
    clients: Mutex<HashMap<IpAddr, ClientWindow>>,
}
impl RateLimiter {
    pub fn new(config: RateLimitConfig) -> Self { Self { config, clients: Mutex::new(HashMap::new()) } }
    pub fn config(&self) -> RateLimitConfig { self.config }
    pub fn check(&self, client: IpAddr) -> RateLimitDecision {
        let now = Instant::now();
        let mut clients = self.clients.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        // Opportunistically remove expired entries to bound stale state.
        clients.retain(|_, window| now.duration_since(window.started) < self.config.window);
        let entry = clients.entry(client).or_insert(ClientWindow { started: now, count: 0 });
        if now.duration_since(entry.started) >= self.config.window {
            entry.started = now;
            entry.count = 0;
        }
        let elapsed = now.duration_since(entry.started);
        let retry_after = self.config.window.saturating_sub(elapsed);
        if entry.count >= self.config.max_requests {
            RateLimitDecision { allowed: false, remaining: 0, retry_after }
        } else {
            entry.count += 1;
            RateLimitDecision { allowed: true, remaining: self.config.max_requests - entry.count, retry_after }
        }
    }
    pub fn tracked_clients(&self) -> usize {
        self.clients.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).len()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::net::{IpAddr, Ipv4Addr};
    #[test] fn blocks_client_after_limit() {
        let limiter=RateLimiter::new(RateLimitConfig::new(2,Duration::from_secs(60)).unwrap());
        let ip=IpAddr::V4(Ipv4Addr::LOCALHOST);
        assert!(limiter.check(ip).allowed);
        assert_eq!(limiter.check(ip).remaining,0);
        let denied=limiter.check(ip); assert!(!denied.allowed); assert!(denied.retry_after.as_secs()>0);
    }
    #[test] fn tracks_clients_independently() {
        let limiter=RateLimiter::new(RateLimitConfig::new(1,Duration::from_secs(60)).unwrap());
        let a=IpAddr::V4(Ipv4Addr::new(127,0,0,1));
        let b=IpAddr::V4(Ipv4Addr::new(127,0,0,2));
        assert!(limiter.check(a).allowed); assert!(!limiter.check(a).allowed);
        assert!(limiter.check(b).allowed);
    }
    #[test] fn validates_limits() {
        assert!(RateLimitConfig::new(0,Duration::from_secs(1)).is_err());
        assert!(RateLimitConfig::new(1,Duration::ZERO).is_err());
        assert!(RateLimitConfig::new(1,Duration::from_secs(86_401)).is_err());
    }
}
