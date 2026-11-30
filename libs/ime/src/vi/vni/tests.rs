use crate::{
    engine::InputEngine,
    model::{EngineId, EngineUpdate, KeyEvent, KeyState, Modifiers},
};

use super::engine::VniEngine;

fn type_word(engine: &mut VniEngine, word: &str) -> Vec<EngineUpdate> {
    word.bytes()
        .map(|byte| engine.process(KeyEvent::pressed(u32::from(byte))))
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
fn digit_tones_commit_immediately() {
    let cases = [
        ("a1", "á"),
        ("a2", "à"),
        ("a3", "ả"),
        ("a4", "ã"),
        ("a5", "ạ"),
    ];

    for (input, expected) in cases {
        let mut engine = VniEngine::new();
        let updates = type_word(&mut engine, input);
        assert_eq!(text(&updates), expected, "input {input}");
        assert_eq!(updates[1].delete_before, 1);
        assert!(!updates[1].forward);
    }
}

#[test]
fn digit_shapes_commit_immediately() {
    let cases = [
        ("a6", "â"),
        ("e6", "ê"),
        ("o6", "ô"),
        ("o7", "ơ"),
        ("u7", "ư"),
        ("a68", "ă"),
        ("a0", "a"),
    ];

    for (input, expected) in cases {
        let mut engine = VniEngine::new();
        let updates = type_word(&mut engine, input);
        assert_eq!(text(&updates), expected, "input {input}");
    }
}

#[test]
fn double_d_commits_stroke_d_immediately() {
    let mut engine = VniEngine::new();
    let updates = type_word(&mut engine, "dd");

    assert_eq!(text(&updates), "đ");
    assert_eq!(updates[1].delete_before, 1);
}

#[test]
fn d9_commits_stroke_d_immediately() {
    let mut engine = VniEngine::new();
    let updates = type_word(&mut engine, "d9");

    assert_eq!(text(&updates), "đ");
    assert_eq!(updates[1].delete_before, 1);
}

#[test]
fn unikey_vni_words() {
    let cases = [
        ("toan1", "toán"),
        ("nha2", "nhà"),
        ("hoi3", "hỏi"),
        ("nghi4", "nghĩ"),
        ("hoc5", "học"),
        ("ca6u2", "cầu"),
        ("nu7o7c1", "nước"),
    ];

    for (input, expected) in cases {
        let mut engine = VniEngine::new();
        assert_eq!(
            text(&type_word(&mut engine, input)),
            expected,
            "input {input}"
        );
    }
}

#[test]
fn consonant_and_delimiter_commit_the_syllable() {
    let mut engine = VniEngine::new();
    let updates = type_word(&mut engine, "nha2 ");

    assert_eq!(text(&updates), "nhà");
    assert_eq!(updates[3].commit.as_deref(), Some("nhà"));
    assert_eq!(updates[4], EngineUpdate::forward());
}

#[test]
fn uppercase_first_letter_is_preserved() {
    let mut engine = VniEngine::new();
    let updates = type_word(&mut engine, "A1");

    assert_eq!(text(&updates), "Á");
    assert_eq!(updates[1].delete_before, 1);
}

#[test]
fn backspace_forwards_and_resets_the_syllable() {
    let mut engine = VniEngine::new();
    type_word(&mut engine, "a4");
    let backspace = engine.process(KeyEvent::pressed(0xff08));

    assert_eq!(backspace, EngineUpdate::forward());
    let next = type_word(&mut engine, "b");
    assert_eq!(next[0].commit.as_deref(), Some("b"));
    assert_eq!(next[0].delete_before, 0);
}

#[test]
fn escape_resets_the_syllable() {
    let mut engine = VniEngine::new();
    type_word(&mut engine, "a4");
    let escape = engine.process(KeyEvent::pressed(0xff1b));
    assert_eq!(escape, EngineUpdate::forward());

    let next = type_word(&mut engine, "b");
    assert_eq!(next[0].delete_before, 0);
}

#[test]
fn release_events_are_forwarded_unchanged() {
    let mut engine = VniEngine::new();
    type_word(&mut engine, "a");
    let event = KeyEvent {
        sym: u32::from(b'4'),
        state: KeyState::Release,
        modifiers: Modifiers::default(),
    };

    assert_eq!(engine.process(event), EngineUpdate::forward());
    assert_eq!(engine.id(), EngineId::new("vni"));
    assert_eq!(engine.display_name(), "VNI");
}

fn type_phrase(engine: &mut VniEngine, phrase: &str) -> String {
    let mut result = String::new();
    for byte in phrase.bytes() {
        let update = engine.process(KeyEvent::pressed(u32::from(byte)));
        if byte == b' ' {
            result.push(' ');
            continue;
        }
        if let Some(commit) = &update.commit {
            let keep = result.len().saturating_sub(update.delete_before as usize);
            result.truncate(keep);
            result.push_str(commit);
        }
    }
    result
}

#[test]
fn common_vietnamese_phrases() {
    let cases = [
        ("tie6ng1 Vie6t5", "tiếng Việt"),
        ("ddia5 chi3", "địa chỉ"),
        ("tho7i2 gian", "thời gian"),
        ("phu7o7ng ti6en5", "phương tiện"),
        ("con", "con"),
        ("nha2", "nhà"),
        ("tru7o7ng2", "trường"),
        ("nu7o7c1", "nước"),
    ];

    for (input, expected) in cases {
        let mut engine = VniEngine::new();
        assert_eq!(type_phrase(&mut engine, input), expected, "input {input}");
    }
}

#[test]
fn tone_placement_in_ia_ua_ura_diphthongs() {
    let cases = [
        ("ddia5", "địa"),
        ("mua2", "mùa"),
        ("cua3", "của"),
        ("thua3", "thừa"),
        ("qua1", "quá"),
        ("gia1", "giá"),
        ("nghia4", "nghĩa"),
    ];

    for (input, expected) in cases {
        let mut engine = VniEngine::new();
        assert_eq!(text(&type_word(&mut engine, input)), expected, "input {input}");
    }
}
