//! MCM Extensions (`MCM.dll` v1), the NVSE plugin of The Mod Configuration Menu 1.5
//! (`The Mod Configuration Menu-42507-1-5`), built in. The DLL is simple: no listener (no
//! xNVSE messages to hear), no co-save serialization, no hooks, detours or game patches — only
//! its nine commands at the opcode base `0x21C0` ([`table`]) over the menu UI values
//! (`StartMenu/MCM/...`) and the mod's INI (`Data\Config\MCM.ini`).
//!
//! The host installs it (between JohnnyGuitar's and UI Organizer's, as xNVSE loads plugins in
//! the order of their DLL names: `jip_nvse.dll` < `johnnyguitarnvse.dll` < `MCM.dll` <
//! `ui_organizer.dll`) behind a row (`NV_MCM_INSTALLED`): then the plugin answers "installed" in
//! xNVSE's list (version 1) and its nine command slots are in the table at their real opcodes
//! with the built commands answering. Otherwise the mod's scripts find it absent and the
//! opcodes stay empty, as without the DLL.

pub mod commands;
pub mod table;

#[cfg(test)]
mod test_support;

// The unit tests' own program: no other crate's functions are linked in.
#[cfg(test)]
engine_core::assemble!();

#[cfg(test)]
mod tests;

use engine_core::prelude::*;

/// `PluginInfo::name` and `::version` (`NVSEPlugin_Query`), the opcode base
/// (`NVSEPlugin_Load`'s `SetOpcodeBase(0x21C0)`) and the DLL's file name.
pub const NAME: &str = "MCM Extensions";
pub const VERSION: u32 = 1;
pub const OPCODE_BASE: u32 = 0x21C0;
pub const FILE: &str = "MCM.dll";

/// MCM on this engine: the host's row and what [`install`] ran.
#[derive(Default)]
pub struct Mcm {
    /// The host's row switched MCM on ([`set_on`]).
    pub on: bool,
    /// Controller bridge for the original ESP's keyboard-only capture dialog.
    pub controller_hotkeys: bool,
    /// [`install`] ran.
    pub installed: bool,
}

/// The host's row: MCM for this run (before [`install`]).
pub fn set_on(e: &mut Engine, on: bool) {
    e.ext::<Mcm>().on = on;
}

/// Whether MCM is installed (its commands answer).
pub fn on(e: &Engine) -> bool {
    e.ext_get::<Mcm>().is_some_and(|m| m.installed)
}

/// xNVSE's record of MCM: no listener, no co-save callbacks (the DLL registers none).
fn plugin() -> nvse::plugins::BuiltIn {
    nvse::plugins::BuiltIn {
        file: FILE,
        name: NAME,
        version: VERSION,
        opcode_base: OPCODE_BASE,
        listed: true,
        listener: None,
        save: None,
        load: None,
        pre_load: None,
        new_game: None,
    }
}

/// With the row on: the nine command slots in the table ([`table`]) with the built commands
/// answering ([`commands`]), and MCM's record in xNVSE's list.
pub fn install(e: &mut Engine) {
    // The row off, or already installed: nothing goes in, as without the DLL.
    if !e.ext_get::<Mcm>().is_some_and(|m| m.on && !m.installed) {
        return;
    }
    if e.ext::<Mcm>().controller_hotkeys && nvse::plugins::listed(e, b"JIP LN NVSE").is_some() {
        nvse::pad_hotkeys::install(e);
    }
    table::install(e);
    commands::install(e);
    nvse::plugins::register(e, plugin());
    e.ext::<Mcm>().installed = true;
    // The game's state, not one engine's: real threads' engines share it.
    e.share_ext::<Mcm>();
}
