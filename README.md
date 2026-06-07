# agent-session-id

Generate and track session IDs for LLM agent conversations.

`agent-session-id` is a small, **zero-dependency** Rust library for assigning
stable identifiers to LLM/agent conversations, counting turns within a session,
attaching lightweight tags, and keeping an in-memory registry of active
sessions.

## Features

- **Unique session IDs** — [`new_session_id`] produces a 32-character lowercase
  hex string derived from a process-wide atomic counter mixed through an
  `xorshift64` generator. No external randomness or dependencies required.
- **Session state** — the `Session` type tracks an id, a turn counter, and a set
  of string tags. It implements `Debug`, `Clone`, `PartialEq`, `Eq`, `Default`,
  and `Display`.
- **Turn tracking** — `next_turn()` increments and returns the current turn, and
  `is_active()` reports whether any turn has occurred.
- **Set-like tagging** — `tag()` is idempotent and reports whether the tag was
  newly added; `remove_tag()` / `has_tag()` / `tags()` round it out.
- **Session registry** — `SessionRegistry` creates, inserts, looks up, mutates,
  iterates, and removes sessions by id.

## Installation

While the crate is unpublished, depend on it directly from git:

```toml
[dependencies]
agent-session-id = { git = "https://github.com/MukundaKatta/agent-session-id-rs" }
```

## Usage

### Create and advance a session

```rust
use agent_session_id::Session;

let mut session = Session::new();
println!("session id: {}", session.id());
assert_eq!(session.turn_count(), 0);

session.next_turn();
session.next_turn();
assert_eq!(session.turn_count(), 2);
assert!(session.is_active());

// Display formatting: "Session(id=..., turns=2)"
println!("{session}");
```

### Use a known id and tags

```rust
use agent_session_id::Session;

let mut session = Session::with_id("my-session-123");
assert!(session.tag("debug"));
assert!(!session.tag("debug")); // idempotent: not added twice

assert!(session.has_tag("debug"));
assert!(session.remove_tag("debug"));
assert!(!session.has_tag("debug"));
```

### Track many sessions with the registry

```rust
use agent_session_id::SessionRegistry;

let mut registry = SessionRegistry::new();
let id = registry.create().id().to_string();

assert!(registry.contains(&id));
registry.get_mut(&id).unwrap().next_turn();
assert_eq!(registry.get(&id).unwrap().turn_count(), 1);

for session in registry.iter() {
    println!("{session}");
}

registry.remove(&id);
assert!(registry.is_empty());
```

### Generate a bare id

```rust
use agent_session_id::{new_session_id, SESSION_ID_LEN};

let id = new_session_id();
assert_eq!(id.len(), SESSION_ID_LEN); // 32 lowercase hex chars
```

## API overview

| Item | Description |
| --- | --- |
| `new_session_id() -> String` | Generate a unique 32-char hex id. |
| `SESSION_ID_LEN` | Length (32) of a generated id. |
| `Session::new()` | New session with a generated id. |
| `Session::with_id(&str)` | New session reusing a known id. |
| `Session::id()` / `turn_count()` | Read accessors. |
| `Session::next_turn()` | Increment and return the turn counter. |
| `Session::is_active()` | True once at least one turn has happened. |
| `Session::tag()` / `remove_tag()` / `has_tag()` / `tags()` | Set-like tagging. |
| `SessionRegistry::create()` / `insert()` | Register sessions. |
| `SessionRegistry::get()` / `get_mut()` / `contains()` | Look up sessions. |
| `SessionRegistry::remove()` / `clear()` | Remove sessions. |
| `SessionRegistry::len()` / `is_empty()` / `iter()` / `all_ids()` | Inspect the registry. |

## ID generation notes

IDs are derived deterministically from an atomic counter, not from a
cryptographic RNG. They are unique within a single process run and are intended
for **correlation and tracing**, not as security tokens or for cross-process
uniqueness guarantees.

## Development

```sh
cargo build
cargo test            # unit, integration, and doc tests
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
```

CI runs all of the above on every push and pull request
(see [`.github/workflows/ci.yml`](.github/workflows/ci.yml)).

## License

Licensed under the [MIT License](LICENSE).

[`new_session_id`]: https://github.com/MukundaKatta/agent-session-id-rs/blob/main/src/lib.rs
