/*!
agent-session-id: generate and track session IDs for LLM conversations.

```rust
use agent_session_id::Session;

let s = Session::new();
assert!(!s.id().is_empty());
assert_eq!(s.turn_count(), 0);
```
*/

use std::sync::atomic::{AtomicU64, Ordering};
use std::fmt;

static COUNTER: AtomicU64 = AtomicU64::new(1);

/// Generate a pseudo-random u64 using xorshift64.
fn xorshift64(state: u64) -> u64 {
    let mut x = state;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    x
}

/// Generate a new unique hex session ID.
pub fn new_session_id() -> String {
    let counter = COUNTER.fetch_add(1, Ordering::Relaxed);
    // Mix counter with some fixed constants to get variability
    let a = xorshift64(counter.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407));
    let b = xorshift64(a ^ 0xdeadbeef_cafebabe);
    format!("{:016x}{:016x}", a, b)
}

/// A conversation session with an ID, turn counter, and optional metadata.
#[derive(Debug, Clone)]
pub struct Session {
    id: String,
    turn_count: usize,
    tags: Vec<String>,
}

impl Session {
    /// Create a new session with a generated ID.
    pub fn new() -> Self {
        Self { id: new_session_id(), turn_count: 0, tags: Vec::new() }
    }

    /// Create a session with a specific ID.
    pub fn with_id(id: &str) -> Self {
        Self { id: id.to_string(), turn_count: 0, tags: Vec::new() }
    }

    pub fn id(&self) -> &str { &self.id }
    pub fn turn_count(&self) -> usize { self.turn_count }

    /// Increment the turn counter.
    pub fn next_turn(&mut self) -> usize {
        self.turn_count += 1;
        self.turn_count
    }

    /// Add a tag.
    pub fn tag(&mut self, t: &str) { self.tags.push(t.to_string()); }

    pub fn tags(&self) -> &[String] { &self.tags }

    pub fn has_tag(&self, t: &str) -> bool { self.tags.iter().any(|x| x == t) }

    /// True if at least one turn has happened.
    pub fn is_active(&self) -> bool { self.turn_count > 0 }
}

impl Default for Session {
    fn default() -> Self { Self::new() }
}

impl fmt::Display for Session {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Session(id={}, turns={})", self.id, self.turn_count)
    }
}

/// A registry of active sessions.
#[derive(Default)]
pub struct SessionRegistry {
    sessions: std::collections::HashMap<String, Session>,
}

impl SessionRegistry {
    pub fn new() -> Self { Self::default() }

    /// Create and register a new session.
    pub fn create(&mut self) -> &Session {
        let s = Session::new();
        let id = s.id().to_string();
        self.sessions.insert(id.clone(), s);
        self.sessions.get(&id).unwrap()
    }

    pub fn get(&self, id: &str) -> Option<&Session> { self.sessions.get(id) }
    pub fn get_mut(&mut self, id: &str) -> Option<&mut Session> { self.sessions.get_mut(id) }

    pub fn remove(&mut self, id: &str) -> Option<Session> { self.sessions.remove(id) }
    pub fn len(&self) -> usize { self.sessions.len() }
    pub fn is_empty(&self) -> bool { self.sessions.is_empty() }

    pub fn all_ids(&self) -> Vec<&str> {
        let mut v: Vec<&str> = self.sessions.keys().map(|s| s.as_str()).collect();
        v.sort();
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_session_has_non_empty_id() {
        let s = Session::new();
        assert!(!s.id().is_empty());
    }

    #[test]
    fn two_sessions_have_different_ids() {
        let a = Session::new();
        let b = Session::new();
        assert_ne!(a.id(), b.id());
    }

    #[test]
    fn turn_count_starts_zero() {
        let s = Session::new();
        assert_eq!(s.turn_count(), 0);
    }

    #[test]
    fn next_turn_increments() {
        let mut s = Session::new();
        assert_eq!(s.next_turn(), 1);
        assert_eq!(s.next_turn(), 2);
        assert_eq!(s.turn_count(), 2);
    }

    #[test]
    fn is_active_after_turn() {
        let mut s = Session::new();
        assert!(!s.is_active());
        s.next_turn();
        assert!(s.is_active());
    }

    #[test]
    fn tags() {
        let mut s = Session::new();
        s.tag("debug");
        s.tag("prod");
        assert!(s.has_tag("debug"));
        assert!(!s.has_tag("staging"));
        assert_eq!(s.tags().len(), 2);
    }

    #[test]
    fn with_id() {
        let s = Session::with_id("my-session-123");
        assert_eq!(s.id(), "my-session-123");
    }

    #[test]
    fn display() {
        let s = Session::with_id("abc");
        let d = s.to_string();
        assert!(d.contains("abc"));
        assert!(d.contains("turns=0"));
    }

    #[test]
    fn registry_create_and_get() {
        let mut reg = SessionRegistry::new();
        let id = reg.create().id().to_string();
        assert!(reg.get(&id).is_some());
    }

    #[test]
    fn registry_remove() {
        let mut reg = SessionRegistry::new();
        let id = reg.create().id().to_string();
        assert!(reg.remove(&id).is_some());
        assert!(reg.get(&id).is_none());
    }

    #[test]
    fn registry_len() {
        let mut reg = SessionRegistry::new();
        assert_eq!(reg.len(), 0);
        reg.create();
        reg.create();
        assert_eq!(reg.len(), 2);
    }

    #[test]
    fn registry_get_mut() {
        let mut reg = SessionRegistry::new();
        let id = reg.create().id().to_string();
        reg.get_mut(&id).unwrap().next_turn();
        assert_eq!(reg.get(&id).unwrap().turn_count(), 1);
    }

    #[test]
    fn new_session_id_unique() {
        let ids: Vec<String> = (0..10).map(|_| new_session_id()).collect();
        let unique: std::collections::HashSet<_> = ids.iter().collect();
        assert_eq!(unique.len(), 10);
    }
}
