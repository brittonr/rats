//! Key strings and chords are inverse: every spelling parses, formats, and parses back to itself.

use rat_keymap::combo::format;
use rat_keymap::parse_key_string;

const KEYS: &[&str] = &[
    "a",
    "b",
    "z",
    "A",
    "Z",
    "0",
    "1",
    "9",
    "f1",
    "f12",
    "F5",
    "enter",
    "tab",
    "esc",
    "escape",
    "space",
    "backspace",
    "delete",
    "insert",
    "home",
    "end",
    "pageup",
    "pagedown",
    "up",
    "down",
    "left",
    "right",
    "-",
    "=",
    "[",
    "]",
    ";",
    "'",
    ",",
    ".",
    "/",
    "\\",
    "`",
    "+",
    "中",
];
const MODIFIERS: &[&str] = &[
    "",
    "ctrl+",
    "alt+",
    "shift+",
    "super+",
    "ctrl+shift+",
    "ctrl+alt+",
    "ctrl+alt+shift+super+",
];

#[test]
fn every_key_and_modifier_set_survives_format_then_parse() {
    for modifier in MODIFIERS {
        for key in KEYS {
            let text = format!("{modifier}{key}");
            let chord = parse_key_string(&text).unwrap_or_else(|| panic!("{text:?} parses"));
            let formatted = format(&chord);
            assert_eq!(
                parse_key_string(&formatted),
                Some(chord),
                "{text:?} formatted as {formatted:?}"
            );
        }
    }
}

#[test]
fn an_uppercase_letter_is_shift_plus_that_letter() {
    // Documented behaviour: the spelling carries the modifier, so Ctrl+K is Ctrl+Shift+K.
    let plain = parse_key_string("ctrl+k").expect("lowercase parses");
    let shifted = parse_key_string("Ctrl+K").expect("uppercase parses");
    assert_eq!(
        parse_key_string("ctrl+shift+k"),
        Some(shifted.clone()),
        "Ctrl+K equals ctrl+shift+k"
    );
    assert_ne!(plain, shifted, "the two spellings are different chords");
}
