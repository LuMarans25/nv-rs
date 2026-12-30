//! JohnnyGuitar's per-mod save blocking (`JG/internal/JG/DisabledSaves.{hpp,cpp}`):
//! `ToggleDisableSaves` ([`crate::commands::fn_gameplay`]) records which save types a mod blocks,
//! keyed by the calling script's mod. Nothing is saved; the block is only read while the game
//! saves, at the three seams below (step 4b): the game's save checks ask whether any mod blocks
//! the save's type, and the translations act on the answer.

use engine_core::extend::{Owner, SiteSlot};
use engine_core::prelude::*;
use std::collections::HashMap;
use std::sync::Mutex;

pub use engine_core::extend::save_flags::{ALL, AUTO, FORCED, NORMAL, QUICK, SYSTEM};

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

/// `DisabledSaves`'s three detours, while the game saves:
/// - [`SAVE_GAME_SITE`]: the CanSaveNow check (00850fe0) in `BGSSaveLoadManager::SaveGame` 008503b0,
///   the save's type bits ([`NORMAL`]/[`AUTO`]/[`QUICK`]/[`SYSTEM`]/[`FORCED`], from the translation's
///   own flags); a blocked type refuses the save.
/// - [`MENU_SAVE_SITE`]: the CanSaveNow call the main menu's Save option asks in `StartMenu::_Create`
///   007cbaf0 (`NORMAL`); a blocked type grays the option out.
/// - [`QUICK_SAVE_SITE`]: the announcement in the quick save 008509a0 (`QUICK`); a block replaces
///   the message with "cannot save". The save itself is still checked at [`SAVE_GAME_SITE`].
pub const SAVE_GAME_SITE: SiteSlot = SiteSlot::new(Owner::JohnnyGuitar, 0x0085_0442);
pub const MENU_SAVE_SITE: SiteSlot = SiteSlot::new(Owner::JohnnyGuitar, 0x007C_BDC7);
pub const QUICK_SAVE_SITE: SiteSlot = SiteSlot::new(Owner::JohnnyGuitar, 0x0085_09C7);

/// The state and the seams' handlers, made at JohnnyGuitar's install.
pub fn install(e: &mut Engine) {
    e.ext_free::<DisabledSaves>();
    e.on_site(SAVE_GAME_SITE, save_site);
    e.on_site(MENU_SAVE_SITE, save_site);
    e.on_site(QUICK_SAVE_SITE, save_site);
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/DisabledSaves.cpp: the hooks.
/// Answer 1 when any mod blocks one of the supplied save types, otherwise none.
fn save_site(e: &mut Engine, w: &[u32]) -> Option<u32> {
    blocked(e, w[0]).then_some(1)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/DisabledSaves.cpp: Reset.
/// Forget all mods' save blocks on a new game or before a load, if installed.
pub fn reset(e: &mut Engine) {
    if let Some(state) = e.ext_get::<DisabledSaves>() {
        state.0.lock().unwrap_or_else(|p| p.into_inner()).clear();
    }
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
