/*!
`agent-session-id`: generate and track session IDs for LLM agent conversations.

This crate is a small, zero-dependency helper for assigning stable identifiers
to LLM/agent conversations, counting turns within a session, attaching
lightweight tags, and keeping a registry of active sessions.

# Quick start

```rust
use agent_session_id::Session;

let mut s = Session::new();
assert!(!s.id().is_empty());
assert_eq!(s.turn_count(), 0);

s.next_turn();
assert!(s.is_active());
```
*/

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};

/// Number of hexadecimal characters in an id produced by [`new_session_id`].
pub const SESSION_ID_LEN: usize = 32;

static COUNTER: AtomicU64 = AtomicU64::new(1);

/// Apply one round of the `xorshift64` pseudo-random transform.
///
/// `xorshift64` is undefined for a zero state (it maps `0` to `0`), so callers
/// must never feed it a zero seed. The mixing performed in [`new_session_id`]
/// guarantees a non-zero input.
fn xorshift64(state: u64) -> u64 {
    let mut x = state;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    x
}

/// Generate a new, unique 32-character hexadecimal session ID.
///
/// IDs are derived from a process-wide atomic counter mixed through an
/// `xorshift64` generator, so successive calls return distinct values without
/// any external randomness source. The returned string is always
/// [`SESSION_ID_LEN`] characters long.
///
/// # Examples
///
/// ```
/// use agent_session_id::{new_session_id, SESSION_ID_LEN};
///
/// let id = new_session_id();
/// assert_eq!(id.len(), SESSION_ID_LEN);
/// assert_ne!(new_session_id(), new_session_id());
/// ```
pub fn new_session_id() -> String {
    let counter = COUNTER.fetch_add(1, Ordering::Relaxed);
    // Mix the counter with fixed constants so the input is never zero and the
    // output looks well distributed.
    let a = xorshift64(
        counter
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407),
    );
    let b = xorshift64(a ^ 0xdeadbeef_cafebabe);
    format!("{:016x}{:016x}", a, b)
}

/// A conversation session with an ID, a turn counter, and optional tags.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    id: String,
    turn_count: usize,
    tags: Vec<String>,
}

impl Session {
    /// Create a new session with a freshly generated ID.
    pub fn new() -> Self {
        Self {
            id: new_session_id(),
            turn_count: 0,
            tags: Vec::new(),
        }
    }

    /// Create a session that reuses a specific, caller-supplied ID.
    ///
    /// This is useful when resuming a session whose ID was persisted
    /// elsewhere.
    pub fn with_id(id: &str) -> Self {
        Self {
            id: id.to_string(),
            turn_count: 0,
            tags: Vec::new(),
        }
    }

    /// Return this session's ID.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Return the number of turns recorded so far.
    pub fn turn_count(&self) -> usize {
        self.turn_count
    }

    /// Increment the turn counter and return the new value.
    pub fn next_turn(&mut self) -> usize {
        self.turn_count += 1;
        self.turn_count
    }

    /// Attach a tag to the session.
    ///
    /// Tags behave as a set: adding a tag that is already present is a no-op.
    /// Returns `true` if the tag was newly added and `false` if it was already
    /// present.
    ///
    /// # Examples
    ///
    /// ```
    /// use agent_session_id::Session;
    ///
    /// let mut s = Session::new();
    /// assert!(s.tag("debug"));
    /// assert!(!s.tag("debug")); // duplicate, not added again
    /// assert_eq!(s.tags().len(), 1);
    /// ```
    pub fn tag(&mut self, t: &str) -> bool {
        if self.has_tag(t) {
            false
        } else {
            self.tags.push(t.to_string());
            true
        }
    }

    /// Remove a tag, returning `true` if it was present.
    pub fn remove_tag(&mut self, t: &str) -> bool {
        if let Some(pos) = self.tags.iter().position(|x| x == t) {
            self.tags.remove(pos);
            true
        } else {
            false
        }
    }

    /// Return the session's tags in insertion order.
    pub fn tags(&self) -> &[String] {
        &self.tags
    }

    /// Return `true` if the session carries the given tag.
    pub fn has_tag(&self, t: &str) -> bool {
        self.tags.iter().any(|x| x == t)
    }

    /// Return `true` once at least one turn has happened.
    pub fn is_active(&self) -> bool {
        self.turn_count > 0
    }
}

impl Default for Session {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for Session {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Session(id={}, turns={})", self.id, self.turn_count)
    }
}

/// An in-memory registry of active [`Session`]s keyed by ID.
#[derive(Debug, Default)]
pub struct SessionRegistry {
    sessions: std::collections::HashMap<String, Session>,
}

impl SessionRegistry {
    /// Create an empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Create a new session, register it, and return a reference to it.
    pub fn create(&mut self) -> &Session {
        let s = Session::new();
        let id = s.id().to_string();
        self.sessions.entry(id.clone()).or_insert(s);
        // The entry was just inserted, so this lookup always succeeds.
        self.sessions
            .get(&id)
            .expect("session was just inserted into the registry")
    }

    /// Insert (or replace) a session built elsewhere, returning the previous
    /// session registered under the same ID, if any.
    pub fn insert(&mut self, session: Session) -> Option<Session> {
        self.sessions.insert(session.id().to_string(), session)
    }

    /// Return a shared reference to the session with the given ID.
    pub fn get(&self, id: &str) -> Option<&Session> {
        self.sessions.get(id)
    }

    /// Return a mutable reference to the session with the given ID.
    pub fn get_mut(&mut self, id: &str) -> Option<&mut Session> {
        self.sessions.get_mut(id)
    }

    /// Return `true` if a session with the given ID is registered.
    pub fn contains(&self, id: &str) -> bool {
        self.sessions.contains_key(id)
    }

    /// Remove and return the session with the given ID, if present.
    pub fn remove(&mut self, id: &str) -> Option<Session> {
        self.sessions.remove(id)
    }

    /// Remove every session from the registry.
    pub fn clear(&mut self) {
        self.sessions.clear();
    }

    /// Return the number of registered sessions.
    pub fn len(&self) -> usize {
        self.sessions.len()
    }

    /// Return `true` if no sessions are registered.
    pub fn is_empty(&self) -> bool {
        self.sessions.is_empty()
    }

    /// Iterate over the registered sessions in unspecified order.
    pub fn iter(&self) -> impl Iterator<Item = &Session> {
        self.sessions.values()
    }

    /// Return all registered session IDs, sorted lexicographically.
    pub fn all_ids(&self) -> Vec<&str> {
        let mut v: Vec<&str> = self.sessions.keys().map(|s| s.as_str()).collect();
        v.sort_unstable();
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
    fn tag_is_idempotent() {
        let mut s = Session::new();
        assert!(s.tag("debug"));
        assert!(!s.tag("debug"));
        assert_eq!(s.tags().len(), 1);
    }

    #[test]
    fn remove_tag() {
        let mut s = Session::new();
        s.tag("debug");
        assert!(s.remove_tag("debug"));
        assert!(!s.remove_tag("debug"));
        assert!(!s.has_tag("debug"));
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
        assert!(reg.contains(&id));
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
    fn registry_insert_and_clear() {
        let mut reg = SessionRegistry::new();
        let s = Session::with_id("known");
        assert!(reg.insert(s).is_none());
        assert!(reg.contains("known"));

        // Inserting again under the same id returns the previous session.
        let prev = reg.insert(Session::with_id("known"));
        assert_eq!(prev.unwrap().id(), "known");

        reg.clear();
        assert!(reg.is_empty());
    }

    #[test]
    fn registry_iter_counts_all() {
        let mut reg = SessionRegistry::new();
        reg.create();
        reg.create();
        assert_eq!(reg.iter().count(), 2);
    }

    #[test]
    fn new_session_id_unique() {
        let ids: Vec<String> = (0..10).map(|_| new_session_id()).collect();
        let unique: std::collections::HashSet<_> = ids.iter().collect();
        assert_eq!(unique.len(), 10);
    }

    #[test]
    fn new_session_id_has_expected_length() {
        assert_eq!(new_session_id().len(), SESSION_ID_LEN);
    }
}
