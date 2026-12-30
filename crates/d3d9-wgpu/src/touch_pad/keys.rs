//! Keys an on-screen button can send to the game's DirectInput keyboard.
//! Codes are set-1 scan codes (the same ones `d3d9real::input::dik_of_code` gives the game).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyInfo {
    pub code: u8,
    pub label: &'static str,
}

pub const KEYS: &[KeyInfo] = &[
    KeyInfo {
        code: 0x1e,
        label: "A",
    },
    KeyInfo {
        code: 0x30,
        label: "B",
    },
    KeyInfo {
        code: 0x2e,
        label: "C",
    },
    KeyInfo {
        code: 0x20,
        label: "D",
    },
    KeyInfo {
        code: 0x12,
        label: "E",
    },
    KeyInfo {
        code: 0x21,
        label: "F",
    },
    KeyInfo {
        code: 0x22,
        label: "G",
    },
    KeyInfo {
        code: 0x23,
        label: "H",
    },
    KeyInfo {
        code: 0x17,
        label: "I",
    },
    KeyInfo {
        code: 0x24,
        label: "J",
    },
    KeyInfo {
        code: 0x25,
        label: "K",
    },
    KeyInfo {
        code: 0x26,
        label: "L",
    },
    KeyInfo {
        code: 0x32,
        label: "M",
    },
    KeyInfo {
        code: 0x31,
        label: "N",
    },
    KeyInfo {
        code: 0x18,
        label: "O",
    },
    KeyInfo {
        code: 0x19,
        label: "P",
    },
    KeyInfo {
        code: 0x10,
        label: "Q",
    },
    KeyInfo {
        code: 0x13,
        label: "R",
    },
    KeyInfo {
        code: 0x1f,
        label: "S",
    },
    KeyInfo {
        code: 0x14,
        label: "T",
    },
    KeyInfo {
        code: 0x16,
        label: "U",
    },
    KeyInfo {
        code: 0x2f,
        label: "V",
    },
    KeyInfo {
        code: 0x11,
        label: "W",
    },
    KeyInfo {
        code: 0x2d,
        label: "X",
    },
    KeyInfo {
        code: 0x15,
        label: "Y",
    },
    KeyInfo {
        code: 0x2c,
        label: "Z",
    },
    KeyInfo {
        code: 0x0b,
        label: "0",
    },
    KeyInfo {
        code: 0x02,
        label: "1",
    },
    KeyInfo {
        code: 0x03,
        label: "2",
    },
    KeyInfo {
        code: 0x04,
        label: "3",
    },
    KeyInfo {
        code: 0x05,
        label: "4",
    },
    KeyInfo {
        code: 0x06,
        label: "5",
    },
    KeyInfo {
        code: 0x07,
        label: "6",
    },
    KeyInfo {
        code: 0x08,
        label: "7",
    },
    KeyInfo {
        code: 0x09,
        label: "8",
    },
    KeyInfo {
        code: 0x0a,
        label: "9",
    },
    KeyInfo {
        code: 0x3b,
        label: "F1",
    },
    KeyInfo {
        code: 0x3c,
        label: "F2",
    },
    KeyInfo {
        code: 0x3d,
        label: "F3",
    },
    KeyInfo {
        code: 0x3e,
        label: "F4",
    },
    KeyInfo {
        code: 0x3f,
        label: "F5",
    },
    KeyInfo {
        code: 0x40,
        label: "F6",
    },
    KeyInfo {
        code: 0x41,
        label: "F7",
    },
    KeyInfo {
        code: 0x42,
        label: "F8",
    },
    KeyInfo {
        code: 0x43,
        label: "F9",
    },
    KeyInfo {
        code: 0x44,
        label: "F10",
    },
    KeyInfo {
        code: 0x57,
        label: "F11",
    },
    KeyInfo {
        code: 0x58,
        label: "F12",
    },
    KeyInfo {
        code: 0x01,
        label: "ESC",
    },
    KeyInfo {
        code: 0x0f,
        label: "TAB",
    },
    KeyInfo {
        code: 0x39,
        label: "SPC",
    },
    KeyInfo {
        code: 0x1c,
        label: "ENT",
    },
    KeyInfo {
        code: 0x0e,
        label: "BKSP",
    },
    KeyInfo {
        code: 0xd2,
        label: "INS",
    },
    KeyInfo {
        code: 0xd3,
        label: "DEL",
    },
    KeyInfo {
        code: 0xc7,
        label: "HOME",
    },
    KeyInfo {
        code: 0xcf,
        label: "END",
    },
    KeyInfo {
        code: 0xc9,
        label: "PGUP",
    },
    KeyInfo {
        code: 0xd1,
        label: "PGDN",
    },
    KeyInfo {
        code: 0xc8,
        label: "UP",
    },
    KeyInfo {
        code: 0xd0,
        label: "DN",
    },
    KeyInfo {
        code: 0xcb,
        label: "LT",
    },
    KeyInfo {
        code: 0xcd,
        label: "RT",
    },
    KeyInfo {
        code: 0x1d,
        label: "CTRL",
    },
    KeyInfo {
        code: 0x2a,
        label: "SHIFT",
    },
    KeyInfo {
        code: 0x38,
        label: "ALT",
    },
    KeyInfo {
        code: 0x0c,
        label: "-",
    },
    KeyInfo {
        code: 0x0d,
        label: "=",
    },
    KeyInfo {
        code: 0x1a,
        label: "[",
    },
    KeyInfo {
        code: 0x1b,
        label: "]",
    },
    KeyInfo {
        code: 0x2b,
        label: "\\",
    },
    KeyInfo {
        code: 0x27,
        label: ";",
    },
    KeyInfo {
        code: 0x28,
        label: "'",
    },
    KeyInfo {
        code: 0x33,
        label: ",",
    },
    KeyInfo {
        code: 0x34,
        label: ".",
    },
    KeyInfo {
        code: 0x35,
        label: "/",
    },
    KeyInfo {
        code: 0x29,
        label: "`",
    },
];

pub const FALLBACK_LABEL: &str = "?";

#[test]
fn android_picker_matches_overlay_scan_codes() {
    let java =
        include_str!("../../../../android/app/src/main/java/org/nvrs/android/TouchSettings.java");
    let codes: Vec<_> = java
        .split("new Key(")
        .skip(1)
        .map(|entry| {
            let (code, _) = entry.split_once(',').unwrap();
            code.trim().parse::<u8>().unwrap()
        })
        .collect();
    assert_eq!(codes, KEYS.iter().map(|key| key.code).collect::<Vec<_>>());
}

pub fn index(code: u8) -> Option<usize> {
    KEYS.iter().position(|key| key.code == code)
}
