//! Shortcut data has no window handles. A binding can only refer to a catalog target.
use std::fmt;
#[cfg(test)]
use std::sync::Arc;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Chord {
    pub modifiers: u32,
    pub key: u16,
}

pub const WINDOWS: Chord = Chord {
    modifiers: 0,
    key: 0,
};
pub const PRESETS: [Chord; 6] = [
    WINDOWS,
    Chord {
        modifiers: MOD_CONTROL | MOD_ALT,
        key: VK_SPACE,
    },
    Chord {
        modifiers: MOD_CONTROL | MOD_SHIFT,
        key: VK_SPACE,
    },
    Chord {
        modifiers: MOD_ALT,
        key: VK_SPACE,
    },
    Chord {
        modifiers: MOD_CONTROL,
        key: VK_SPACE,
    },
    Chord {
        modifiers: MOD_CONTROL | MOD_ALT,
        key: VK_K,
    },
];

impl Chord {
    pub fn new(modifiers: u32, key: u16) -> Result<Self, &'static str> {
        if modifiers & !(MOD_CONTROL | MOD_ALT | MOD_SHIFT) != 0 {
            return Err("Windows key combinations stay with Windows");
        }
        if modifiers & (MOD_CONTROL | MOD_ALT) == 0 {
            return Err("Hold Ctrl or Alt with another key");
        }
        if !matches!(key, VK_0..=VK_9 | VK_A..=VK_Z | VK_SPACE | VK_F1..=VK_F24) {
            return Err("Choose a letter, digit, Space or function key");
        }
        if key == VK_F12 || (modifiers == MOD_ALT && key == VK_F4) {
            return Err("That combination is reserved by Windows");
        }
        if (modifiers == MOD_CONTROL
            && matches!(
                key,
                VK_A | VK_C | VK_E | VK_F | VK_H | VK_K | VK_O | VK_P | VK_V | VK_X | VK_Y | VK_Z
            ))
            || (modifiers == MOD_CONTROL | MOD_SHIFT && matches!(key, VK_C | VK_H))
        {
            return Err("Kite uses that shortcut. Try adding Alt");
        }
        Ok(Self { modifiers, key })
    }

    // Windows app hotkey IDs are in 0..=0xbfff. The permitted chords use
    // bits 0..10, leaving ID 1 for Kite's existing Windows-tap signal.
    pub fn id(self) -> usize {
        if self == WINDOWS {
            1
        } else {
            (self.modifiers as usize) << 8 | self.key as usize
        }
    }

    pub fn decode(id: &str) -> Option<Self> {
        let packed = id.parse::<u16>().ok()?;
        Self::new((packed >> 8) as u32, packed & 255).ok()
    }
}

impl fmt::Display for Chord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if *self == WINDOWS {
            return f.write_str("Windows key");
        }
        for (flag, name) in [
            (MOD_CONTROL, "Ctrl"),
            (MOD_ALT, "Alt"),
            (MOD_SHIFT, "Shift"),
        ] {
            if self.modifiers & flag != 0 {
                write!(f, "{name} + ")?;
            }
        }
        match self.key {
            VK_SPACE => f.write_str("Space"),
            VK_F1..=VK_F24 => write!(f, "F{}", self.key - VK_F1 + 1),
            key => write!(f, "{}", key as u8 as char),
        }
    }
}

#[path = "aliases.rs"]
mod aliases;
pub use aliases::{Binding, Bindings};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chords_validate_and_roundtrip() {
        for key in PRESETS
            .into_iter()
            .skip(1)
            .chain([Chord::new(MOD_ALT | MOD_SHIFT, VK_F24).unwrap()])
        {
            assert_eq!(Chord::decode(&key.id().to_string()), Some(key));
        }
        assert_eq!(PRESETS[1].to_string(), "Ctrl + Alt + Space");
        assert_eq!(
            Chord::new(MOD_CONTROL | MOD_ALT, VK_G).unwrap().to_string(),
            "Ctrl + Alt + G"
        );
        for (mods, key) in [
            (0, VK_B),
            (MOD_SHIFT, VK_M),
            (MOD_WIN | MOD_CONTROL, VK_E),
            (MOD_CONTROL, VK_K),
            (MOD_ALT, VK_F4),
            (MOD_ALT, VK_TAB),
            (MOD_CONTROL, VK_F12),
        ] {
            assert!(Chord::new(mods, key).is_err());
        }
        assert_eq!(Chord::decode("1"), None);
    }

    #[test]
    fn normalize_and_check_conflicts() {
        let a = Binding::parse("  CÓDE, códe, launch editor, ", Some(PRESETS[5])).unwrap();
        assert_eq!(a.aliases, ["códe", "launch editor"]);
        let saved = Bindings::from([("editor".into(), Arc::new(a))]);
        for b in [
            Binding::parse("CÓDE", None).unwrap(),
            Binding::parse("", Some(PRESETS[5])).unwrap(),
        ] {
            assert_eq!(b.conflict(&saved, "other"), Some("editor"));
            assert_eq!(b.conflict(&saved, "editor"), None);
        }
        assert!(Binding::parse("one,two,a,b,c,d,e,f,g", None).is_err());
        assert!(Binding::parse("test\t2", None).is_err());
        assert!(Binding::parse(" , ", None).unwrap().empty());
    }
}
