//! JohnnyGuitar's per-mod save blocking (`JG/internal/JG/DisabledSaves.{hpp,cpp}`):
//! `ToggleDisableSaves` ([`crate::commands::fn_gameplay`]) records which save types a mod blocks,
//! keyed by the calling script's mod. Nothing is saved; the block is only read while the game
//! saves (the enforcement seams are the later piece, step 4b).

use engine_core::prelude::*;
use std::collections::HashMap;
use std::sync::Mutex;

/// `DisabledSaves::SaveTypeBits` (the save types a mod blocks) and
/// `DisabledSaves::SaveTypeFlags::ALL` (all five, the command's default).
pub const NORMAL: u32 = 1;
pub const AUTO: u32 = 1 << 1;
pub const SYSTEM: u32 = 1 << 2;
pub const FORCED: u32 = 1 << 3;
pub const QUICK: u32 = 1 << 4;
pub const ALL: u32 = NORMAL | AUTO | SYSTEM | FORCED | QUICK;

/// The calling script's mod index: a script's `+0xC`, its top byte (`0xFF` for a script of the
/// console or run from text, as `nvse::errors::mod_name` reads it). JohnnyGuitar keys its save
/// blockers by the script's compile index, which identifies its mod the same way.
pub(crate) const SCRIPT_MOD_INDEX: u32 = 0xc;

/// `DisabledSaves::kSaveBlockers`: per mod index, the bits of the save types it blocks.
#[derive(Default)]
pub struct DisabledSaves(Mutex<HashMap<u8, u32>>);

fn blockers(e: &Engine) -> std::sync::MutexGuard<'_, HashMap<u8, u32>> {
    e.ext_get::<DisabledSaves>()
        .expect("JohnnyGuitar's save blockers, made at its install")
        .0
        .lock()
        .unwrap_or_else(|p| p.into_inner())
}

/// The state, made at JohnnyGuitar's install.
pub fn install(e: &mut Engine) {
    e.ext_free::<DisabledSaves>();
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/DisabledSaves.cpp: Toggle.
/// Mod `index` blocks the save types of `flags` when `on`, and blocks nothing when off (its entry
/// removed).
pub fn toggle(e: &mut Engine, index: u8, on: bool, flags: u32) {
    let mut m = blockers(e);
    if on {
        m.insert(index, flags);
    } else {
        m.remove(&index);
    }
}

/// Whether any mod blocks a save type in `flags` (for the game's save seams, step 4b).
pub fn blocked(e: &Engine, flags: u32) -> bool {
    blockers(e).values().any(|bits| bits & flags != 0)
}

/// Mod `index`'s blocked save types, none when it blocks none.
#[cfg(test)]
pub fn get(e: &Engine, index: u8) -> Option<u32> {
    blockers(e).get(&index).copied()
}