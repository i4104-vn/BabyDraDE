use crate::{
    engine::InputEngine,
    model::{EngineId, EngineUpdate, KeyEvent, KeyState, Modifiers},
};

use super::engine::TelexEngine;

fn type_word(engine: &mut TelexEngine, word: &str) -> Vec<EngineUpdate> {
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
fn tone_keys_commit_immediately() {
    let cases = [
        ("as", "á"),
        ("af", "à"),
        ("ar", "ả"),
        ("ax", "ã"),
        ("aj", "ạ"),
    ];

    for (input, expected) in cases {
        let mut engine = TelexEngine::new();
        let updates = type_word(&mut engine, input);
        assert_eq!(text(&updates), expected, "input {input}");
        assert_eq!(updates[0].commit.as_deref(), Some("a"));
        assert_eq!(updates[1].delete_before, 1);
        assert!(!updates[1].forward);
    }
}

#[test]
fn w_commits_shape_immediately() {
    let cases = [
        ("aw", "ă"),
        ("aws", "ắ"),
        ("uw", "ư"),
        ("uws", "ứ"),
        ("ow", "ơ"),
        ("ows", "ớ"),
    ];

    for (input, expected) in cases {
        let mut engine = TelexEngine::new();
        let updates = type_word(&mut engine, input);
        assert_eq!(text(&updates), expected, "input {input}");
    }
}

#[test]
fn doubled_vowels_commit_shape_immediately() {
    let cases = [("ee", "ê"), ("aa", "â"), ("oo", "ô")];

    for (input, expected) in cases {
        let mut engine = TelexEngine::new();
        let updates = type_word(&mut engine, input);
        assert_eq!(text(&updates), expected, "input {input}");
        assert_eq!(updates[1].delete_before, 1);
    }
}

#[test]
fn tone_skips_trailing_i_or_y() {
    let mut engine = TelexEngine::new();
    assert_eq!(text(&type_word(&mut engine, "ais")), "ái");

    let mut engine = TelexEngine::new();
    assert_eq!(text(&type_word(&mut engine, "ois")), "ói");

    let mut engine = TelexEngine::new();
    assert_eq!(text(&type_word(&mut engine, "owis")), "ới");
}

#[test]
fn unikey_tone_placement() {
    let cases = [
        ("toans", "toán"),
        ("hoaf", "hoà"),
        ("hoir", "hỏi"),
        ("nghix", "nghĩ"),
        ("tieengs", "tiếng"),
        ("truowngf", "trường"),
        ("ddieenj", "điện"),
    ];

    for (input, expected) in cases {
        let mut engine = TelexEngine::new();
        assert_eq!(
            text(&type_word(&mut engine, input)),
            expected,
            "input {input}"
        );
    }
}

#[test]
fn z_and_repeated_tone_key_remove_the_tone() {
    let mut engine = TelexEngine::new();
    assert_eq!(text(&type_word(&mut engine, "quanrz")), "quan");

    let mut engine = TelexEngine::new();
    assert_eq!(text(&type_word(&mut engine, "ass")), "as");
}

#[test]
fn double_d_commits_stroke_d_immediately() {
    let mut engine = TelexEngine::new();
    let updates = type_word(&mut engine, "dd");
    assert_eq!(text(&updates), "đ");
    assert_eq!(updates[1].delete_before, 1);

    let mut engine = TelexEngine::new();
    assert_eq!(text(&type_word(&mut engine, "dda")), "đa");
}

#[test]
fn consonants_and_delimiter_commit_the_syllable() {
    let mut engine = TelexEngine::new();
    let updates = type_word(&mut engine, "nhaf ");

    assert_eq!(text(&updates), "nhà");
    assert_eq!(updates[3].commit.as_deref(), Some("nhà"));
    assert_eq!(updates[3].delete_before, 3);
    assert_eq!(updates[4], EngineUpdate::forward());
}

#[test]
fn uppercase_first_letter_is_preserved() {
    let mut engine = TelexEngine::new();
    let updates = type_word(&mut engine, "AS");

    assert_eq!(text(&updates), "Á");
    assert_eq!(updates[1].delete_before, 1);
}

#[test]
fn backspace_forwards_and_resets_the_syllable() {
    let mut engine = TelexEngine::new();
    type_word(&mut engine, "as");
    let backspace = engine.process(KeyEvent::pressed(0xff08));

    assert_eq!(backspace, EngineUpdate::forward());
    let next = type_word(&mut engine, "b");
    assert_eq!(next[0].commit.as_deref(), Some("b"));
    assert_eq!(next[0].delete_before, 0);
}

#[test]
fn escape_resets_the_syllable() {
    let mut engine = TelexEngine::new();
    type_word(&mut engine, "as");
    let escape = engine.process(KeyEvent::pressed(0xff1b));
    assert_eq!(escape, EngineUpdate::forward());

    let next = type_word(&mut engine, "b");
    assert_eq!(next[0].delete_before, 0);
}

#[test]
fn release_events_are_forwarded_unchanged() {
    let mut engine = TelexEngine::new();
    type_word(&mut engine, "a");
    let event = KeyEvent {
        sym: u32::from(b's'),
        state: KeyState::Release,
        modifiers: Modifiers::default(),
    };

    assert_eq!(engine.process(event), EngineUpdate::forward());
    assert_eq!(engine.id(), EngineId::new("telex"));
    assert_eq!(engine.display_name(), "Telex");
}

fn type_phrase(engine: &mut TelexEngine, phrase: &str) -> String {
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
        ("tieengs Vieetj", "tiếng Việt"),
        ("ddiaj chij", "địa chỉ"),
        ("thowif gian", "thời gian"),
        ("phuowng tieenj", "phương tiện"),
        ("con", "con"),
        ("nhaf", "nhà"),
        ("truowngf", "trường"),
        ("nuwowcs", "nước"),
    ];

    for (input, expected) in cases {
        let mut engine = TelexEngine::new();
        assert_eq!(type_phrase(&mut engine, input), expected, "input {input}");
    }
}

#[test]
fn tone_placement_in_ia_ua_ura_diphthongs() {
    let cases = [
        ("ddiaj", "địa"),
        ("muaf", "mùa"),
        ("curaf", "của"),
        ("thuwaf", "thừa"),
        ("quaf", "quá"),
        ("giaf", "giá"),
        ("nghiaf", "nghĩa"),
    ];

    for (input, expected) in cases {
        let mut engine = TelexEngine::new();
        assert_eq!(text(&type_word(&mut engine, input)), expected, "input {input}");
    }
}
