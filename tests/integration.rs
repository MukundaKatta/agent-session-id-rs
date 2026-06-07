//! Integration tests exercising the public API as an external consumer would.

use agent_session_id::{new_session_id, Session, SessionRegistry, SESSION_ID_LEN};

#[test]
fn end_to_end_session_lifecycle() {
    let mut session = Session::new();
    assert_eq!(session.id().len(), SESSION_ID_LEN);
    assert!(!session.is_active());

    // Advance several turns.
    for expected in 1..=3 {
        assert_eq!(session.next_turn(), expected);
    }
    assert!(session.is_active());
    assert_eq!(session.turn_count(), 3);

    // Tagging is set-like.
    assert!(session.tag("prod"));
    assert!(!session.tag("prod"));
    assert!(session.has_tag("prod"));
    assert!(session.remove_tag("prod"));
    assert!(!session.has_tag("prod"));

    // Display contains the id and the current turn count.
    let rendered = session.to_string();
    assert!(rendered.contains(session.id()));
    assert!(rendered.contains("turns=3"));
}

#[test]
fn generated_ids_are_unique_in_bulk() {
    let ids: std::collections::HashSet<String> = (0..1000).map(|_| new_session_id()).collect();
    assert_eq!(ids.len(), 1000, "expected 1000 distinct ids");
}

#[test]
fn generated_ids_are_lowercase_hex() {
    let id = new_session_id();
    assert_eq!(id.len(), SESSION_ID_LEN);
    assert!(
        id.chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()),
        "id should be lowercase hex: {id}"
    );
}

#[test]
fn registry_round_trip() {
    let mut registry = SessionRegistry::new();
    assert!(registry.is_empty());

    let id = registry.create().id().to_string();
    assert_eq!(registry.len(), 1);
    assert!(registry.contains(&id));

    registry.get_mut(&id).unwrap().next_turn();
    assert_eq!(registry.get(&id).unwrap().turn_count(), 1);

    let removed = registry.remove(&id).expect("session should exist");
    assert_eq!(removed.id(), id);
    assert!(registry.is_empty());
}

#[test]
fn registry_all_ids_is_sorted() {
    let mut registry = SessionRegistry::new();
    registry.insert(Session::with_id("ccc"));
    registry.insert(Session::with_id("aaa"));
    registry.insert(Session::with_id("bbb"));

    assert_eq!(registry.all_ids(), vec!["aaa", "bbb", "ccc"]);
}

#[test]
fn registry_insert_replaces_existing() {
    let mut registry = SessionRegistry::new();

    let mut original = Session::with_id("shared");
    original.next_turn();
    registry.insert(original);

    // Insert a fresh session under the same id and confirm we get the old one back.
    let previous = registry.insert(Session::with_id("shared"));
    assert_eq!(previous.expect("previous session").turn_count(), 1);
    assert_eq!(registry.get("shared").unwrap().turn_count(), 0);
    assert_eq!(registry.len(), 1);
}
