//! `JG/functions/fn_gameplay.cpp` (JohnnyGuitar NVSE 5.28), the gameplay setters built so far: an
//! extra accuracy multiplier for an actor, an actor base, a combat style or a faction
//! (`SetExtraAccuracyPenaltyMult`, [`crate::systems::npc_accuracy`]) and the per-mod save
//! blocking (`ToggleDisableSaves`, [`crate::systems::disabled_saves`]).

use super::Handlers;
use crate::systems::{disabled_saves, npc_accuracy};
use engine_core::prelude::*;
use nvse::commands::Read;
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (SET_EXTRA_ACCURACY_PENALTY_MULT, set_extra_accuracy_penalty_mult, None),
    (TOGGLE_DISABLE_SAVES, toggle_disable_saves, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const SET_EXTRA_ACCURACY_PENALTY_MULT: u32 = 0x320f;
pub(crate) const TOGGLE_DISABLE_SAVES: u32 = 0x319e;

/// The form types (`TESForm +4`) the command sorts a form by: `TESNPC`, `TESCreature`,
/// `TESCombatStyle`, `TESFaction`.
const TES_NPC: u8 = 0x2a;
const TES_CREATURE: u8 = 0x2b;
const TES_COMBAT_STYLE: u8 = 0x4a;
const TES_FACTION: u8 = 0x08;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_SetExtraAccuracyPenaltyMult_Execute.
/// With a form read: an NPC's or creature's, a combat style's or a faction's multiplier (one below
/// `f32::EPSILON` in size becomes `f32::EPSILON`, JohnnyGuitar's `FLT_EPSILON + DBL_EPSILON` as a
/// float); any other form, a reference included, sets nothing. Without one (or a failed read): the
/// calling reference's multiplier, as read (1 when not), unclamped. The result 0.
fn set_extra_accuracy_penalty_mult(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let mut multiplier = read.float(0, 1.0);
    let form = read.form(1);
    if read.ok && form != 0 {
        if multiplier.abs() < f32::EPSILON {
            multiplier = f32::EPSILON;
        }
        let table = match e.mem.u8(form + 4) {
            TES_NPC | TES_CREATURE => Some(npc_accuracy::ACTOR_BASE),
            TES_COMBAT_STYLE => Some(npc_accuracy::COMBAT_STYLE),
            TES_FACTION => Some(npc_accuracy::FACTION),
            _ => None,
        };
        if let Some(table) = table {
            let id = crate::systems::form_id(e, form);
            npc_accuracy::set(e, table, id, multiplier);
        }
    } else if a.this_obj != 0 {
        let id = crate::systems::form_id(e, a.this_obj);
        npc_accuracy::set(e, npc_accuracy::ACTOR_REF, id, multiplier);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_ToggleDisableSaves_Execute.
/// The calling script's mod blocks the save types (all five by default) when the flag is above
/// 0, and stops blocking at 0 or below; the result 1. The console's and text-run scripts (mod
/// index `0xFF`) block nothing, the result 0. JohnnyGuitar keys the block by the script's
/// compile index, which here is its mod index ([`disabled_saves::SCRIPT_MOD_INDEX`]).
fn toggle_disable_saves(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let disable = read.int(0, 1) as i32 > 0;
    let flags = read.int(1, disabled_saves::ALL);
    if !read.ok || a.script == 0 {
        return handled(true);
    }
    let index = e.mem.u32(a.script + disabled_saves::SCRIPT_MOD_INDEX) >> 24;
    if index < 0xff {
        disabled_saves::toggle(e, index as u8, disable, flags);
        a.set_result(e, 1.0);
    }
    handled(true)
}

#[cfg(test)]
#[path = "fn_gameplay_tests.rs"]
mod tests;
