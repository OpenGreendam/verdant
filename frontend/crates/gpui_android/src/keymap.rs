//! Hardware and soft-keyboard keycode mapping from Android NDK key events to GPUI.

use gpui::{Capslock, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, ModifiersChangedEvent, PlatformInput};

// Android NDK key action constants (`AKEY_EVENT_ACTION_*`).
pub(crate) const ACTION_DOWN: u32 = 0;
pub(crate) const ACTION_UP: u32 = 1;
pub(crate) const ACTION_MULTIPLE: u32 = 2;

// Android NDK meta state bitmasks (`AMETA_*`).
pub(crate) const AMETA_ALT_ON: u32 = 0x02;
pub(crate) const AMETA_SHIFT_ON: u32 = 0x01;
pub(crate) const AMETA_FUNCTION_ON: u32 = 0x08;
pub(crate) const AMETA_CTRL_ON: u32 = 0x1000;
pub(crate) const AMETA_META_ON: u32 = 0x10000;
pub(crate) const AMETA_CAPS_LOCK_ON: u32 = 0x100000;

// Android NDK keycodes (`AKEYCODE_*`).
pub(crate) mod keycode {
    pub const HOME: u32 = 3;
    pub const BACK: u32 = 4;
    pub const NUM_0: u32 = 7;
    pub const NUM_9: u32 = 16;
    pub const STAR: u32 = 17;
    pub const POUND: u32 = 18;
    pub const DPAD_UP: u32 = 19;
    pub const DPAD_DOWN: u32 = 20;
    pub const DPAD_LEFT: u32 = 21;
    pub const DPAD_RIGHT: u32 = 22;
    pub const A: u32 = 29;
    pub const Z: u32 = 54;
    pub const COMMA: u32 = 55;
    pub const PERIOD: u32 = 56;
    pub const ALT_LEFT: u32 = 57;
    pub const ALT_RIGHT: u32 = 58;
    pub const SHIFT_LEFT: u32 = 59;
    pub const SHIFT_RIGHT: u32 = 60;
    pub const TAB: u32 = 61;
    pub const SPACE: u32 = 62;
    pub const ENTER: u32 = 66;
    pub const DEL: u32 = 67;
    pub const GRAVE: u32 = 68;
    pub const MINUS: u32 = 69;
    pub const EQUALS: u32 = 70;
    pub const LEFT_BRACKET: u32 = 71;
    pub const RIGHT_BRACKET: u32 = 72;
    pub const BACKSLASH: u32 = 73;
    pub const SEMICOLON: u32 = 74;
    pub const APOSTROPHE: u32 = 75;
    pub const SLASH: u32 = 76;
    pub const AT: u32 = 77;
    pub const PLUS: u32 = 81;
    pub const PAGE_UP: u32 = 92;
    pub const PAGE_DOWN: u32 = 93;
    pub const ESCAPE: u32 = 111;
    pub const FORWARD_DEL: u32 = 112;
    pub const CTRL_LEFT: u32 = 113;
    pub const CTRL_RIGHT: u32 = 114;
    pub const CAPS_LOCK: u32 = 115;
    pub const META_LEFT: u32 = 117;
    pub const META_RIGHT: u32 = 118;
    pub const FUNCTION: u32 = 119;
    pub const MOVE_HOME: u32 = 122;
    pub const MOVE_END: u32 = 123;
    pub const INSERT: u32 = 124;
    pub const FORWARD: u32 = 125;
    pub const F1: u32 = 131;
    pub const F12: u32 = 142;
    pub const NUMPAD_0: u32 = 144;
    pub const NUMPAD_9: u32 = 153;
    pub const NUMPAD_DIVIDE: u32 = 154;
    pub const NUMPAD_MULTIPLY: u32 = 155;
    pub const NUMPAD_SUBTRACT: u32 = 156;
    pub const NUMPAD_ADD: u32 = 157;
    pub const NUMPAD_DOT: u32 = 158;
    pub const NUMPAD_COMMA: u32 = 159;
    pub const NUMPAD_ENTER: u32 = 160;
    pub const NUMPAD_EQUALS: u32 = 161;
    pub const NUMPAD_LEFT_PAREN: u32 = 162;
    pub const NUMPAD_RIGHT_PAREN: u32 = 163;
    pub const CUT: u32 = 277;
    pub const COPY: u32 = 278;
    pub const PASTE: u32 = 279;
}

/// Converts Android `AMETA_*` flags into GPUI [`Modifiers`] and [`Capslock`].
pub(crate) fn modifiers_from_meta(meta_state: u32) -> (Modifiers, Capslock) {
    let modifiers = Modifiers {
        control: (meta_state & AMETA_CTRL_ON) != 0,
        alt: (meta_state & AMETA_ALT_ON) != 0,
        shift: (meta_state & AMETA_SHIFT_ON) != 0,
        platform: (meta_state & AMETA_META_ON) != 0,
        function: (meta_state & AMETA_FUNCTION_ON) != 0,
    };
    let capslock = Capslock { on: (meta_state & AMETA_CAPS_LOCK_ON) != 0 };
    (modifiers, capslock)
}

/// Returns whether `keycode` is a standalone modifier key.
pub(crate) fn is_modifier_keycode(keycode: u32) -> bool {
    matches!(
        keycode,
        keycode::SHIFT_LEFT
            | keycode::SHIFT_RIGHT
            | keycode::ALT_LEFT
            | keycode::ALT_RIGHT
            | keycode::CTRL_LEFT
            | keycode::CTRL_RIGHT
            | keycode::META_LEFT
            | keycode::META_RIGHT
            | keycode::CAPS_LOCK
            | keycode::FUNCTION
    )
}

/// Adjusts modifier state when a modifier key itself is pressed or released, in case the
/// platform event's `meta_state` has not yet toggled the bit for that key.
pub(crate) fn apply_modifier_key_edge(keycode: u32, is_down: bool, modifiers: &mut Modifiers, capslock: &mut Capslock) {
    match keycode {
        keycode::SHIFT_LEFT | keycode::SHIFT_RIGHT => modifiers.shift = is_down,
        keycode::ALT_LEFT | keycode::ALT_RIGHT => modifiers.alt = is_down,
        keycode::CTRL_LEFT | keycode::CTRL_RIGHT => modifiers.control = is_down,
        keycode::META_LEFT | keycode::META_RIGHT => modifiers.platform = is_down,
        keycode::FUNCTION => modifiers.function = is_down,
        keycode::CAPS_LOCK if is_down => capslock.on = !capslock.on,
        _ => {}
    }
}

/// Maps an Android keycode to its canonical GPUI key name.
pub(crate) fn gpui_key_name(keycode: u32) -> Option<String> {
    if (keycode::A..=keycode::Z).contains(&keycode) {
        let ch = (b'a' + (keycode - keycode::A) as u8) as char;
        return Some(ch.to_string());
    }
    if (keycode::NUM_0..=keycode::NUM_9).contains(&keycode) {
        let ch = (b'0' + (keycode - keycode::NUM_0) as u8) as char;
        return Some(ch.to_string());
    }
    if (keycode::NUMPAD_0..=keycode::NUMPAD_9).contains(&keycode) {
        let ch = (b'0' + (keycode - keycode::NUMPAD_0) as u8) as char;
        return Some(ch.to_string());
    }
    if (keycode::F1..=keycode::F12).contains(&keycode) {
        let num = 1 + (keycode - keycode::F1);
        return Some(format!("f{num}"));
    }

    let static_name = match keycode {
        keycode::SPACE => "space",
        keycode::ENTER | keycode::NUMPAD_ENTER => "enter",
        keycode::DEL => "backspace",
        keycode::FORWARD_DEL => "delete",
        keycode::TAB => "tab",
        keycode::ESCAPE => "escape",
        keycode::DPAD_UP => "up",
        keycode::DPAD_DOWN => "down",
        keycode::DPAD_LEFT => "left",
        keycode::DPAD_RIGHT => "right",
        keycode::MOVE_HOME => "home",
        keycode::MOVE_END => "end",
        keycode::PAGE_UP => "pageup",
        keycode::PAGE_DOWN => "pagedown",
        keycode::INSERT => "insert",
        keycode::BACK => "back",
        keycode::FORWARD => "forward",
        keycode::CUT => "cut",
        keycode::COPY => "copy",
        keycode::PASTE => "paste",
        keycode::COMMA | keycode::NUMPAD_COMMA => ",",
        keycode::PERIOD | keycode::NUMPAD_DOT => ".",
        keycode::GRAVE => "`",
        keycode::MINUS | keycode::NUMPAD_SUBTRACT => "-",
        keycode::EQUALS | keycode::NUMPAD_EQUALS => "=",
        keycode::LEFT_BRACKET => "[",
        keycode::RIGHT_BRACKET => "]",
        keycode::BACKSLASH => "\\",
        keycode::SEMICOLON => ";",
        keycode::APOSTROPHE => "'",
        keycode::SLASH | keycode::NUMPAD_DIVIDE => "/",
        keycode::AT => "@",
        keycode::PLUS | keycode::NUMPAD_ADD => "+",
        keycode::STAR | keycode::NUMPAD_MULTIPLY => "*",
        keycode::POUND => "#",
        keycode::NUMPAD_LEFT_PAREN => "(",
        keycode::NUMPAD_RIGHT_PAREN => ")",
        _ => return None,
    };
    Some(static_name.to_owned())
}

/// US-layout fallback character for a printable Android keycode when `KeyCharacterMap`
/// is unavailable (for example `device_id == 0` or host unit tests).
pub(crate) fn fallback_unicode_char(keycode: u32, shift: bool, caps_lock: bool) -> Option<char> {
    if (keycode::A..=keycode::Z).contains(&keycode) {
        let upper = shift ^ caps_lock;
        let base = if upper { b'A' } else { b'a' };
        return Some((base + (keycode - keycode::A) as u8) as char);
    }
    if (keycode::NUM_0..=keycode::NUM_9).contains(&keycode) {
        let index = (keycode - keycode::NUM_0) as usize;
        const UNSHIFTED: [char; 10] = ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9'];
        const SHIFTED: [char; 10] = [')', '!', '@', '#', '$', '%', '^', '&', '*', '('];
        return Some(if shift { SHIFTED[index] } else { UNSHIFTED[index] });
    }
    if (keycode::NUMPAD_0..=keycode::NUMPAD_9).contains(&keycode) {
        return Some((b'0' + (keycode - keycode::NUMPAD_0) as u8) as char);
    }

    let ch = match (keycode, shift) {
        (keycode::SPACE, _) => ' ',
        (keycode::COMMA, false) | (keycode::NUMPAD_COMMA, _) => ',',
        (keycode::COMMA, true) => '<',
        (keycode::PERIOD, false) | (keycode::NUMPAD_DOT, _) => '.',
        (keycode::PERIOD, true) => '>',
        (keycode::GRAVE, false) => '`',
        (keycode::GRAVE, true) => '~',
        (keycode::MINUS, false) | (keycode::NUMPAD_SUBTRACT, _) => '-',
        (keycode::MINUS, true) => '_',
        (keycode::EQUALS, false) | (keycode::NUMPAD_EQUALS, _) => '=',
        (keycode::EQUALS, true) => '+',
        (keycode::LEFT_BRACKET, false) => '[',
        (keycode::LEFT_BRACKET, true) => '{',
        (keycode::RIGHT_BRACKET, false) => ']',
        (keycode::RIGHT_BRACKET, true) => '}',
        (keycode::BACKSLASH, false) => '\\',
        (keycode::BACKSLASH, true) => '|',
        (keycode::SEMICOLON, false) => ';',
        (keycode::SEMICOLON, true) => ':',
        (keycode::APOSTROPHE, false) => '\'',
        (keycode::APOSTROPHE, true) => '"',
        (keycode::SLASH, false) | (keycode::NUMPAD_DIVIDE, _) => '/',
        (keycode::SLASH, true) => '?',
        (keycode::AT, _) => '@',
        (keycode::PLUS, _) | (keycode::NUMPAD_ADD, _) => '+',
        (keycode::STAR, _) | (keycode::NUMPAD_MULTIPLY, _) => '*',
        (keycode::POUND, _) => '#',
        (keycode::NUMPAD_LEFT_PAREN, _) => '(',
        (keycode::NUMPAD_RIGHT_PAREN, _) => ')',
        _ => return None,
    };
    Some(ch)
}

fn printable_key_char(
    keycode: u32,
    modifiers: Modifiers,
    capslock: Capslock,
    resolved_unicode: Option<char>,
) -> Option<String> {
    if modifiers.control || modifiers.alt || modifiers.platform || modifiers.function {
        return None;
    }
    let ch = resolved_unicode
        .filter(|&c| !c.is_control() && c != '\u{7f}')
        .or_else(|| fallback_unicode_char(keycode, modifiers.shift, capslock.on))?;
    Some(ch.to_string())
}

/// Maps an Android key event to a GPUI [`PlatformInput`], returning `None` for keys that
/// should remain unhandled by the app (such as system `HOME` or volume keys).
pub(crate) fn map_key_event(
    action: u32,
    keycode: u32,
    meta_state: u32,
    repeat_count: i32,
    resolved_unicode: Option<char>,
) -> Option<PlatformInput> {
    if keycode == keycode::HOME {
        return None;
    }

    let (mut modifiers, mut capslock) = modifiers_from_meta(meta_state);

    if is_modifier_keycode(keycode) {
        let is_down = match action {
            ACTION_DOWN => true,
            ACTION_UP => false,
            _ => return None,
        };
        apply_modifier_key_edge(keycode, is_down, &mut modifiers, &mut capslock);
        return Some(PlatformInput::ModifiersChanged(ModifiersChangedEvent { modifiers, capslock }));
    }

    let key = gpui_key_name(keycode).or_else(|| {
        resolved_unicode
            .filter(|&c| !c.is_control() && c != '\u{7f}')
            .map(|c| c.to_lowercase().to_string())
    })?;

    let key_char = printable_key_char(keycode, modifiers, capslock, resolved_unicode);
    let keystroke = Keystroke { modifiers, key, key_char };

    match action {
        ACTION_DOWN | ACTION_MULTIPLE => Some(PlatformInput::KeyDown(KeyDownEvent {
            keystroke,
            is_held: repeat_count > 0,
            prefer_character_input: false,
        })),
        ACTION_UP => Some(PlatformInput::KeyUp(KeyUpEvent { keystroke })),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_letters_and_modifiers() {
        let input = map_key_event(ACTION_DOWN, keycode::A, AMETA_SHIFT_ON, 0, Some('A')).unwrap();
        let PlatformInput::KeyDown(ev) = input else {
            panic!("expected KeyDown");
        };
        assert_eq!(ev.keystroke.key, "a");
        assert_eq!(ev.keystroke.key_char.as_deref(), Some("A"));
        assert!(ev.keystroke.modifiers.shift);
        assert!(!ev.is_held);

        let ctrl_s = map_key_event(ACTION_DOWN, keycode::A + 18, AMETA_CTRL_ON, 0, None).unwrap();
        let PlatformInput::KeyDown(ev) = ctrl_s else {
            panic!("expected KeyDown");
        };
        assert_eq!(ev.keystroke.key, "s");
        assert!(ev.keystroke.modifiers.control);
        assert_eq!(ev.keystroke.key_char, None);
    }

    #[test]
    fn maps_digits_navigation_and_editing_keys() {
        let cases = [
            (keycode::NUM_0, "0", Some("0")),
            (keycode::NUM_9, "9", Some("9")),
            (keycode::SPACE, "space", Some(" ")),
            (keycode::ENTER, "enter", None),
            (keycode::DEL, "backspace", None),
            (keycode::FORWARD_DEL, "delete", None),
            (keycode::TAB, "tab", None),
            (keycode::ESCAPE, "escape", None),
            (keycode::DPAD_UP, "up", None),
            (keycode::DPAD_DOWN, "down", None),
            (keycode::DPAD_LEFT, "left", None),
            (keycode::DPAD_RIGHT, "right", None),
            (keycode::MOVE_HOME, "home", None),
            (keycode::MOVE_END, "end", None),
            (keycode::F1, "f1", None),
            (keycode::F12, "f12", None),
        ];

        for (code, expected_key, expected_char) in cases {
            let down = map_key_event(ACTION_DOWN, code, 0, 0, None).expect("down mapped");
            let PlatformInput::KeyDown(ev) = down else {
                panic!("expected KeyDown for {expected_key}");
            };
            assert_eq!(ev.keystroke.key, expected_key);
            assert_eq!(ev.keystroke.key_char.as_deref(), expected_char);

            let up = map_key_event(ACTION_UP, code, 0, 0, None).expect("up mapped");
            assert!(matches!(up, PlatformInput::KeyUp(_)));
        }
    }

    #[test]
    fn maps_modifier_keys_and_ignores_android_home_button() {
        let mod_ev = map_key_event(ACTION_DOWN, keycode::CTRL_LEFT, 0, 0, None).unwrap();
        let PlatformInput::ModifiersChanged(ev) = mod_ev else {
            panic!("expected ModifiersChanged");
        };
        assert!(ev.modifiers.control);

        assert!(map_key_event(ACTION_DOWN, keycode::HOME, 0, 0, None).is_none());
    }

    #[test]
    fn maps_alt_and_meta_modifiers() {
        let ev = map_key_event(ACTION_DOWN, keycode::Z, AMETA_ALT_ON | AMETA_META_ON, 2, Some('z'))
            .unwrap();
        let PlatformInput::KeyDown(ev) = ev else {
            panic!("expected KeyDown");
        };
        assert_eq!(ev.keystroke.key, "z");
        assert!(ev.keystroke.modifiers.alt);
        assert!(ev.keystroke.modifiers.platform);
        assert!(ev.is_held);
        assert_eq!(ev.keystroke.key_char, None);
    }
}
