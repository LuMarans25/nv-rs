//! `JG/functions/fn_gameplay.cpp` (JohnnyGuitar NVSE 5.28), the gameplay setters built so far: an
//! extra accuracy multiplier for an actor, an actor base, a combat style or a faction
//! (`SetExtraAccuracyPenaltyMult`, [`crate::systems::npc_accuracy`]) and the per-mod save
//! blocking (`ToggleDisableSaves`, [`crate::systems::disabled_saves`]), the crime-or-enemy
//! test of a reference (`IsCrimeOrEnemy`), the stealing alarm of a container (`SendStealingAlarm`),
//! the Pip-Boy toggle (`TogglePipBoy`) and the two highlight forwarders of the game's
//! `HighlightBodyPart`/`DeactivateAllHighlights` script functions (`HighlightBodyPartAlt`,
//! `DeactivateAllHighlightsAlt`).

use super::{console_echo, Handlers};
use crate::systems::{disabled_saves, npc_accuracy};
use engine_core::prelude::*;
use nvse::commands::Read;
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (SET_EXTRA_ACCURACY_PENALTY_MULT, set_extra_accuracy_penalty_mult, None),
    (TOGGLE_DISABLE_SAVES, toggle_disable_saves, None),
    (IS_CRIME_OR_ENEMY, is_crime_or_enemy, None),
    (SEND_STEALING_ALARM, send_stealing_alarm, None),
    (TOGGLE_PIP_BOY, toggle_pip_boy, None),
    (HIGHLIGHT_BODY_PART_ALT, highlight_body_part_alt, None),
    (DEACTIVATE_ALL_HIGHLIGHTS_ALT, deactivate_all_highlights_alt, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const SET_EXTRA_ACCURACY_PENALTY_MULT: u32 = 0x320f;
pub(crate) const TOGGLE_DISABLE_SAVES: u32 = 0x319e;
pub(crate) const IS_CRIME_OR_ENEMY: u32 = 0x31a5;
pub(crate) const SEND_STEALING_ALARM: u32 = 0x3199;
pub(crate) const TOGGLE_PIP_BOY: u32 = 0x3109;
pub(crate) const HIGHLIGHT_BODY_PART_ALT: u32 = 0x317a;
pub(crate) const DEACTIVATE_ALL_HIGHLIGHTS_ALT: u32 = 0x317b;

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

// The addresses and offsets `Cmd_IsCrimeOrEnemy_Execute` reads (JohnnyGuitar's class headers and
// the exe, checked in FalloutNV.exe 1.4.0.525 and in the 5.28 DLL's own code).
/// `PlayerCharacter::GetSingleton` (`*011DEA3C`).
const PLAYER: u32 = 0x011d_ea3c;
/// The stealing test, `ThisCall<bool>(0x579690, thisObj)`.
const IS_STEALING: u32 = 0x0057_9690;
/// `TESObjectREFR::IsActor` (vtable `+0x100`).
const IS_ACTOR_SLOT: u32 = 0x100;
/// `Actor::isTeammate`.
const IS_TEAMMATE: u32 = 0x18d;
/// `Actor::isInCombat`.
const IN_COMBAT: u32 = 0x104;
/// `Actor::combatTargets` (JohnnyGuitar's name for the actor's `+0x12C`, a `BSSimpleArray` of
/// actors: its buffer at `+0x04`, its size at `+0x08`).
const COMBAT_TARGETS: u32 = 0x12c;
/// `PlayerCharacter::compassTargets` (the player's `+0xD48`, a `BSSimpleList` whose entries hold
/// the target at `+0` and its hostility at `+4`).
const COMPASS_TARGETS: u32 = 0xd48;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_IsCrimeOrEnemy_Execute.
/// Whether the calling reference is a crime or an enemy of the player: the stealing test
/// (`00579690`) answers true and the reference is no actor or no teammate of the player, or the
/// reference is an actor the player fights (`IsCombatTarget`) or stands hostile on the player's
/// compass (`IsHostileCompassTarget`); the result 1, and 0 otherwise, echoed
/// `IsCrimeOrEnemy >> %.f` in the console. A referenceless call answers 0 (JohnnyGuitar would
/// read through a null pointer).
fn is_crime_or_enemy(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let result = if a.this_obj != 0 {
        let player = e.mem.u32(PLAYER);
        let stealing = e.call(IS_STEALING, &args![a.this_obj]).bool();
        let is_actor = e.vcall(a.this_obj, IS_ACTOR_SLOT, &[]).bool();
        let crime_or_enemy = (stealing && (!is_actor || e.mem.u8(a.this_obj + IS_TEAMMATE) == 0))
            || (is_actor
                && (combat_target(e, a.this_obj, player)
                    || hostile_compass_target(e, a.this_obj, player)));
        f64::from(crime_or_enemy)
    } else {
        0.0
    };
    a.set_result(e, result);
    console_echo(e, "IsCrimeOrEnemy >> %.f", &args![result]);
    handled(true)
}

/// `IsCombatTarget` (JohnnyGuitar's helper): the source is in combat and one of its combat
/// targets is `to_search`.
fn combat_target(e: &mut Engine, source: u32, to_search: u32) -> bool {
    if e.mem.u8(source + IN_COMBAT) == 0 {
        return false;
    }
    let targets = e.mem.u32(source + COMBAT_TARGETS);
    if targets == 0 {
        return false;
    }
    let mut buffer = e.mem.u32(targets + 0x04);
    let mut count = e.mem.u32(targets + 0x08);
    if buffer == 0 {
        return false;
    }
    while count != 0 {
        if e.mem.u32(buffer) == to_search {
            return true;
        }
        buffer += 4;
        count -= 1;
    }
    false
}

/// `IsHostileCompassTarget` (JohnnyGuitar's helper): `to_search` stands hostile among the
/// player's compass targets.
fn hostile_compass_target(e: &mut Engine, to_search: u32, player: u32) -> bool {
    let mut node = e.mem.u32(player + COMPASS_TARGETS);
    while node != 0 {
        let entry = e.mem.u32(node);
        if entry != 0 && e.mem.u8(entry + 4) != 0 && e.mem.u32(entry) == to_search {
            return true;
        }
        node = e.mem.u32(node + 4);
    }
    false
}

// The addresses and offsets `Cmd_SendStealingAlarm_Execute` reads (JohnnyGuitar's class headers
// and the exe; the extra-data offsets as the engine's translations of the Xbox PDB have them).
/// `TESObjectREFR::GetOwner` (thiscall on the reference).
const GET_OWNER: u32 = 0x0056_7790;
/// `Actor::StealAlarm` (thiscall: the actor, the container, two null words, 1, the owner).
const ACTOR_STEAL_ALARM: u32 = 0x008b_fa40;
/// `BaseExtraList::GetExtraData` (thiscall: the list, the extra data's type).
const EXTRA_GET_BY_TYPE: u32 = 0x0041_0220;
/// The reference's embedded `ExtraDataList` (as `npc_accuracy` reads it).
const REFR_EXTRA: u32 = 0x44;
/// The extra data types: `ExtraContainerChanges`, `ExtraOwnership`.
const EXTRA_CONTAINER_CHANGES: u32 = 0x15;
const EXTRA_OWNERSHIP: u32 = 0x21;
/// `ExtraContainerChanges::pChanges` (the `InventoryChanges`).
const CHANGES_PCHANGES: u32 = 0x0c;
/// `InventoryChanges::pListofChanges` (the `ItemChange`s).
const INV_CHANGES_PITEMS: u32 = 0x00;
/// `ItemChange::pExtraObjectList` (JohnnyGuitar's `pExtraLists`) and `pContainerObj` (its
/// `pObject`).
const ITEM_PEXTRA_LISTS: u32 = 0x00;
const ITEM_POBJECT: u32 = 0x08;
/// `ExtraOwnership::pOwner`.
const OWNERSHIP_POWNER: u32 = 0x0c;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_SendStealingAlarm_Execute.
/// The calling actor raises the stealing alarm on `container` (the result 1). Without the check
/// flag the alarm goes to the container's owner (null included); with it, JohnnyGuitar walks the
/// actor's `ExtraContainerChanges` and alarms only when one of its items carries an
/// `ExtraOwnership` of the container's owner (no owner of the container: nothing, the result 0;
/// no matching item either). A non-actor reference, no container or a failed read: the result 0.
fn send_stealing_alarm(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    if a.this_obj == 0 || !e.vcall(a.this_obj, IS_ACTOR_SLOT, &[]).bool() {
        return handled(true);
    }
    let read = Read::of(e, &a);
    let container = read.form(0);
    let check_items = read.int(1, 0);
    if !read.ok || container == 0 {
        return handled(true);
    }
    let owner = e.call(GET_OWNER, &args![container]).u32();
    if check_items == 0 {
        e.call(
            ACTOR_STEAL_ALARM,
            &args![a.this_obj, container, 0, 0, 1, owner],
        );
        a.set_result(e, 1.0);
        return handled(true);
    }
    if owner == 0 {
        return handled(true);
    }
    let owner_id = crate::systems::form_id(e, owner);
    let changes = e
        .call(
            EXTRA_GET_BY_TYPE,
            &args![a.this_obj + REFR_EXTRA, EXTRA_CONTAINER_CHANGES],
        )
        .u32();
    if changes == 0 {
        return handled(true);
    }
    let inv_changes = e.mem.u32(changes + CHANGES_PCHANGES);
    if inv_changes == 0 {
        return handled(true);
    }
    for entry in crate::systems::list_items(e, e.mem.u32(inv_changes + INV_CHANGES_PITEMS)) {
        if entry == 0 {
            continue;
        }
        let extra_lists = e.mem.u32(entry + ITEM_PEXTRA_LISTS);
        let object = e.mem.u32(entry + ITEM_POBJECT);
        if extra_lists == 0 || object == 0 {
            continue;
        }
        for xdl in crate::systems::list_items(e, extra_lists) {
            if xdl == 0 {
                continue;
            }
            let own = e
                .call(EXTRA_GET_BY_TYPE, &args![xdl, EXTRA_OWNERSHIP])
                .u32();
            if own == 0 {
                continue;
            }
            let powner = e.mem.u32(own + OWNERSHIP_POWNER);
            if powner != 0 && crate::systems::form_id(e, powner) == owner_id {
                e.call(
                    ACTOR_STEAL_ALARM,
                    &args![a.this_obj, container, 0, 0, 1, owner],
                );
                a.set_result(e, 1.0);
                return handled(true);
            }
        }
    }
    handled(true)
}

// The addresses and offsets `Cmd_TogglePipBoy_Execute` reads (JohnnyGuitar's class headers and
// the exe; the interface manager's as `fn_utility` has them).
/// `InterfaceManager::GetSingleton` (`*011D8A80`) and its `pipBoyMode` (+0x4BC).
const INTERFACE_MANAGER: u32 = 0x011d_8a80;
const PIP_BOY_MODE: u32 = 0x4bc;
/// The interface manager's thiscalls for the Pip-Boy (translated in `engine-fallout-interface`):
/// open or change the page (`ThisCall(manager, 0, tab)`) and close (`ThisCall(manager, 0)`).
const OPEN_PIP_BOY: u32 = 0x0070_f4e0;
const CLOSE_PIP_BOY: u32 = 0x0070_f690;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_TogglePipBoy_Execute.
/// Opens the Pip-Boy on the read tab (0, the default, when not read or a failed read) with the
/// manager idle (`pipBoyMode` 0), and closes it with its map open (mode 3); the result 1. Another
/// tab, or no interface manager, leaves the result 0. No console echo (JohnnyGuitar has none).
fn toggle_pip_boy(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let tab = read.int(0, 0);
    if tab != 0 && tab != 1002 && tab != 1003 && tab != 1023 {
        return handled(true);
    }
    let manager = e.mem.u32(INTERFACE_MANAGER);
    if manager == 0 {
        return handled(true);
    }
    let mode = e.mem.u32(manager + PIP_BOY_MODE);
    if mode == 0 {
        e.call(OPEN_PIP_BOY, &args![manager, 0, tab]);
    } else if mode == 3 {
        e.call(CLOSE_PIP_BOY, &args![manager, 0]);
    }
    a.set_result(e, 1.0);
    handled(true)
}

// The address `Cmd_HighLightBodyPartAlt_Execute` forwards to (JohnnyGuitar's fn_gameplay.cpp):
/// the game's `HighlightBodyPart` script function (`005BB570`, translated in
/// `engine-fallout-script`, registered at its address).
const HIGHLIGHT_BODY_PART: u32 = 0x005b_b570;
/// The game's `DeactivateAllHighlights` script function (`005BB6C0`, translated in
/// `engine-fallout-script`, registered at its address).
const DEACTIVATE_ALL_HIGHLIGHTS: u32 = 0x005b_b6c0;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_HighLightBodyPartAlt_Execute.
/// A pure forward to the game's `HighlightBodyPart` script function (`005BB570`): the call's eight
/// words go to it as they are — xNVSE's `COMMAND_ARGS` and the function's `ScriptArgs` are the
/// same eight words in the same order — and the result is its bool.
fn highlight_body_part_alt(e: &mut Engine, w: &[u32]) -> Ret {
    handled(e.call(HIGHLIGHT_BODY_PART, w).bool())
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_DeactivateAllHighlightsAlt_Execute.
/// The same forward to the game's `DeactivateAllHighlights` script function (`005BB6C0`), with the
/// same eight words and the same bool result.
fn deactivate_all_highlights_alt(e: &mut Engine, w: &[u32]) -> Ret {
    handled(e.call(DEACTIVATE_ALL_HIGHLIGHTS, w).bool())
}

#[cfg(test)]
#[path = "fn_gameplay_tests.rs"]
mod tests;
