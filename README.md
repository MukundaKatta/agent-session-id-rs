# agent-session-id

Generate and track session IDs for LLM agent conversations.

`agent-session-id` is a small, zero-dependency Rust library for assigning stable
identifiers to LLM/agent conversations, counting turns within a session,
attaching lightweight tags, and keeping a registry of active sessions.

## Features

- **Unique session IDs** — `new_session_id()` produces a 32-character hex string
  derived from an atomic counter mixed through an xorshift64 generator. No
  external dependencies required.
- **Session state** — the `Session` type tracks an id, a turn counter, and a set
  of string tags. It implements `Debug`, `Clone`, `Default`, and `Display`.
- **Turn tracking** — `next_turn()` increments and returns the current turn, and
  `is_active()` reports whether any turn has occurred.
- **Tagging** — attach arbitrary labels with `tag()` and query them with
  `has_tag()` / `tags()`.
- **Session registry** — `SessionRegistry` creates, looks up, mutates, and
  removes sessions by id.

## Installation

Add the crate to your `Cargo.toml`:

```toml
[dependencies]
agent-session-id = "0.1"
```

Or, while it is unpublished, depend on it directly from git:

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
println!("{}", session);
```

### Use a known id and tags

```rust
use agent_session_id::Session;

let mut session = Session::with_id("my-session-123");
session.tag("debug");
session.tag("prod");

assert!(session.has_tag("debug"));
assert!(!session.has_tag("staging"));
assert_eq!(session.tags().len(), 2);
```

### Track many sessions with the registry

```rust
use agent_session_id::SessionRegistry;

let mut registry = SessionRegistry::new();
let id = registry.create().id().to_string();

assert!(registry.get(&id).is_some());
registry.get_mut(&id).unwrap().next_turn();
assert_eq!(registry.get(&id).unwrap().turn_count(), 1);

registry.remove(&id);
assert!(registry.is_empty());
```

### Generate a bare id

```rust
use agent_session_id::new_session_id;

let id = new_session_id();
assert_eq!(id.len(), 32); // two 16-char hex halves
```

## API overview

| Item | Description |
| --- | --- |
| `new_session_id() -> String` | Generate a fresh 32-char hex session id. |
| `Session::new()` | Create a session with a generated id. |
| `Session::with_id(id)` | Create a session with a caller-supplied id. |
| `Session::id()` / `turn_count()` | Read the id and current turn count. |
| `Session::next_turn()` | Increment and return the turn count. |
| `Session::is_active()` | `true` once at least one turn has occurred. |
| `Session::tag()` / `has_tag()` / `tags()` | Manage tags on a session. |
| `SessionRegistry` | Create, get, mutate, and remove sessions by id. |

## Tech stack

- Language: Rust (edition 2021)
- Dependencies: none (standard library only)

## Development

```bash
cargo build
cargo test
```

The crate ships with a suite of unit tests covering id uniqueness, turn
tracking, tagging, and registry operations.

## License

Licensed under the MIT License.
