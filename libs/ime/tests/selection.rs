use ime::{builtin_registry, EngineId, EngineRegistry, EngineUpdate, ImeError, KeyEvent, MethodId};

fn type_word(registry: &mut EngineRegistry, word: &str) -> Vec<EngineUpdate> {
    word.bytes()
        .map(|byte| registry.process(KeyEvent::pressed(u32::from(byte))))
        .collect()
}

fn text(updates: &[EngineUpdate]) -> String {
    let mut text = String::new();
    for update in updates {
        if let Some(commit) = &update.commit {
            let keep = text.len().saturating_sub(update.delete_before as usize);
            text.truncate(keep);
            text.push_str(commit);
        }
    }
    text
}

#[test]
fn english_forwards_every_key() {
    let mut registry = builtin_registry();

    assert_eq!(registry.active_id(), Some(EngineId::EN));
    assert_eq!(
        type_word(&mut registry, "abc"),
        vec![EngineUpdate::forward(); 3]
    );
}

#[test]
fn vietnamese_commits_immediately() {
    let mut registry = builtin_registry();
    registry.activate(EngineId::VI).expect("vi exists");

    let updates = type_word(&mut registry, "as");

    assert_eq!(text(&updates), "á");
    assert_eq!(updates[0].commit.as_deref(), Some("a"));
    assert_eq!(updates[1].delete_before, 1);
    assert_eq!(updates[1].commit.as_deref(), Some("á"));
}

#[test]
fn telex_treats_digits_as_delimiters() {
    let mut registry = builtin_registry();
    registry.activate(EngineId::VI).expect("vi exists");

    let updates = type_word(&mut registry, "a6");

    assert_eq!(text(&updates), "a");
    assert_eq!(updates[1], EngineUpdate::forward());
}

#[test]
fn switching_to_vni_changes_composition() {
    let mut registry = builtin_registry();
    registry.activate(EngineId::VI).expect("vi exists");
    registry
        .select_method(EngineId::VI, MethodId::VNI)
        .expect("vni exists");

    assert_eq!(text(&type_word(&mut registry, "a6")), "â");
}

#[test]
fn switching_back_to_english_forwards_keys() {
    let mut registry = builtin_registry();
    registry.activate(EngineId::VI).expect("vi exists");
    type_word(&mut registry, "as");
    registry.activate(EngineId::EN).expect("en exists");

    assert_eq!(
        type_word(&mut registry, "xyz"),
        vec![EngineUpdate::forward(); 3]
    );
}

#[test]
fn method_selection_on_unknown_language_is_rejected() {
    let mut registry = builtin_registry();

    assert_eq!(
        registry.select_method(EngineId::new("de"), MethodId::VNI),
        Err(ImeError::UnknownEngine(EngineId::new("de")))
    );
}
