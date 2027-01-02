//! Script-only controller keys for MCM. MCM saves an ordinary number; the mapping
//! must stay stable across loads. No injected keyboard events, control rebinding,
//! or controller values in ordinary GetKeyPress enumeration.
use engine_core::prelude::*;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};

// Above DirectInput's last defined DIK (0xed), below the unbound byte (0xff).
// B cancels, Back clears, Start remains the game's pause button.
const FIRST: u32 = 240;
const KEYS: &[(u32, &[u8])] = &[
    (1, b"Pad Up"),
    (2, b"Pad Down"),
    (4, b"Pad Left"),
    (8, b"Pad Right"),
    (0x40, b"Pad LS"),
    (0x80, b"Pad RS"),
    (0x100, b"Pad LB"),
    (0x200, b"Pad RB"),
    (0x1000, b"Pad A"),
    (0x4000, b"Pad X"),
    (0x8000, b"Pad Y"),
    (1 << 16, b"Pad LT"),
    (1 << 17, b"Pad RT"),
];
const BACK: u32 = 0x20;
const B: u32 = 0x2000;
const OFFLINE: u32 = 1 << 31;
/// MCM's script accepts only positive GetKeyPress results. Its setter converts
/// this private result to zero (no key) before an option owner sees it.
pub const CLEAR: u32 = 255;

// JIP conditions can run on AI threads. Never borrow shared Nvse state there.
#[derive(Default)]
struct Keys {
    current: AtomicU32,
    owner: AtomicU32,
    tutorial: AtomicU32,
    armed: AtomicBool,
    blocked: AtomicU32,
    clear_owner: AtomicU32,
}

pub fn install(e: &mut Engine) {
    e.ext_free::<Keys>().current.store(OFFLINE, Relaxed);
    e.set_hook(engine_core::extend::Hook::MessageDisabled, true);
}

/// The physical poll, before JIP applies simulated presses. A failed poll releases all keys.
pub fn poll(e: &Engine, connected: bool, buttons: u16, lt: u8, rt: u8) {
    let Some(keys) = e.ext_get::<Keys>() else {
        return;
    };
    let down = if connected {
        u32::from(buttons) | (u32::from(lt > 30) << 16) | (u32::from(rt > 30) << 17)
    } else {
        OFFLINE
    };
    keys.current.store(down, Relaxed);
    keys.blocked.fetch_and(down, Relaxed);
    if !connected {
        keys.armed.store(false, Relaxed);
    }
}

pub fn name(e: &Engine, scan: u32) -> Option<&'static [u8]> {
    let key = KEYS.get(scan.wrapping_sub(FIRST) as usize)?;
    e.ext_get::<Keys>().map(|_| key.1)
}

pub fn down(e: &Engine, scan: u32) -> bool {
    let Some(&(bit, _)) = KEYS.get(scan.wrapping_sub(FIRST) as usize) else {
        return false;
    };
    e.ext_get::<Keys>()
        .is_some_and(|keys| keys.current.load(Relaxed) & !keys.blocked.load(Relaxed) & bit != 0)
}

/// The caller has verified the ESP, script and live prompt. Do not bind the
/// button that opened the picker: require a neutral sample before accepting one.
pub fn prompt(e: &Engine, script: u32, tutorial: u32, visible: bool) -> bool {
    let Some(keys) = e.ext_get::<Keys>() else {
        return false;
    };
    let open = visible && keys.current.load(Relaxed) != OFFLINE;
    if visible {
        keys.clear_owner.store(0, Relaxed);
    }
    keys.owner.store(if open { script } else { 0 }, Relaxed);
    keys.tutorial
        .store(if open { tutorial } else { 0 }, Relaxed);
    keys.armed.store(false, Relaxed);
    open
}

pub fn enabled(e: &Engine) -> bool {
    e.ext_get::<Keys>().is_some()
}

/// MCM closes the prompt before writing `_Value`. Only consume our own clear.
pub fn take_clear(e: &Engine, script: u32) -> bool {
    script != 0
        && e.ext_get::<Keys>().is_some_and(|keys| {
            keys.clear_owner
                .compare_exchange(script, 0, Relaxed, Relaxed)
                .is_ok()
        })
}

pub fn replaces_tutorial(e: &Engine, form: u32) -> bool {
    e.ext_get::<Keys>().is_some_and(|keys| {
        let id = keys.tutorial.load(Relaxed);
        id != 0 && form != 0 && e.mem.u32(form + 0xc) == id
    })
}

pub(crate) fn capture(e: &Engine, script: u32) -> Option<u32> {
    let keys = e.ext_get::<Keys>()?;
    if script == 0 || keys.owner.load(Relaxed) != script {
        return None;
    }
    let down = keys.current.load(Relaxed);
    if down == 0 {
        keys.armed.store(true, Relaxed);
        return None;
    }
    if !keys.armed.swap(false, Relaxed) || down.count_ones() != 1 || down == B {
        return None;
    }
    if down == BACK {
        keys.clear_owner.store(script, Relaxed);
        return Some(CLEAR);
    }
    let index = KEYS.iter().position(|&(bit, _)| down == bit)?;
    keys.blocked.store(down, Relaxed);
    Some(FIRST + index as u32)
}
