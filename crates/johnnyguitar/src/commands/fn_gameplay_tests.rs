//! Tests of `fn_gameplay`'s commands, called through their records.

use super::*;
use crate::systems::test_forms::*;
use crate::test_support::{call, int, line, num, RESULT, SCRIPT};
use disabled_saves::{ALL, NORMAL};
use npc_accuracy::{ACTOR_BASE, ACTOR_REF, COMBAT_STYLE, FACTION};

/// The opcode is its slot's command.
#[test]
fn the_opcode_is_its_slot() {
    let slot = crate::table::slot(SET_EXTRA_ACCURACY_PENALTY_MULT).unwrap();
    assert_eq!(slot.name, "SetExtraAccuracyPenaltyMult");
}

/// SetExtraAccuracyPenaltyMult on a form: an NPC's, a faction's or a combat style's multiplier by
/// its form type, one of 0 made `f32::EPSILON`; a reference (an actor too) or another form sets
/// nothing; the result 0.
#[test]
fn a_form_takes_its_multiplier() {
    let (mut e, _) = engine(true);
    let other = class(&mut e, false, false);
    let faction = form(&mut e, other, 0x08, 0x0010_0001);
    let style = form(&mut e, other, 0x4a, 0x0010_0002);
    let npc = form(&mut e, other, 0x2a, 0x0010_0003);
    let actor_class = class(&mut e, true, true);
    let actor = form(&mut e, actor_class, 0x3b, 0x0010_0004);
    let weapon = form(&mut e, other, 0x28, 0x0010_0005);
    refs(&mut e, &[faction, style, npc, actor, weapon]);
    let (_, result) = call(&mut e, SET_EXTRA_ACCURACY_PENALTY_MULT, &[num(0.5), r(1)]);
    assert_eq!(result, 0.0);
    assert_eq!(npc_accuracy::get(&e, FACTION, 0x0010_0001), Some(0.5));
    call(&mut e, SET_EXTRA_ACCURACY_PENALTY_MULT, &[num(0.0), r(2)]);
    assert_eq!(
        npc_accuracy::get(&e, COMBAT_STYLE, 0x0010_0002),
        Some(f32::EPSILON)
    );
    call(&mut e, SET_EXTRA_ACCURACY_PENALTY_MULT, &[num(3.0), r(3)]);
    assert_eq!(npc_accuracy::get(&e, ACTOR_BASE, 0x0010_0003), Some(3.0));
    for (index, id) in [(4, 0x0010_0004), (5, 0x0010_0005)] {
        call(
            &mut e,
            SET_EXTRA_ACCURACY_PENALTY_MULT,
            &[num(2.0), r(index)],
        );
        for table in [ACTOR_REF, ACTOR_BASE, COMBAT_STYLE, FACTION] {
            assert_eq!(npc_accuracy::get(&e, table, id), None, "{id:08x}");
        }
    }
}

/// SetExtraAccuracyPenaltyMult without a form: the calling reference's, a 0 kept as it is; the
/// result 0 over what was there.
#[test]
fn without_a_form_the_calling_actor_takes_it() {
    let (mut e, _) = engine(true);
    let vtable = class(&mut e, true, true);
    let actor = form(&mut e, vtable, 0x3b, 0x0010_0003);
    let record = nvse::table::record_of(&e, SET_EXTRA_ACCURACY_PENALTY_MULT);
    let execute = e.mem.u32(record + 0x18);
    for (value, kept) in [(2.0, 2.0f32), (0.0, 0.0)] {
        let mut words = line(&mut e, SET_EXTRA_ACCURACY_PENALTY_MULT, &[num(value)]);
        words[2] = actor;
        e.mem.set_f64(RESULT, 9.0);
        e.call(execute, &words);
        assert_eq!(npc_accuracy::get(&e, ACTOR_REF, 0x0010_0003), Some(kept));
        assert_eq!(e.mem.f64(RESULT), 0.0);
    }
}

/// The opcode is its slot's command.
#[test]
fn toggle_disable_saves_opcode_is_its_slot() {
    let slot = crate::table::slot(TOGGLE_DISABLE_SAVES).unwrap();
    assert_eq!(slot.name, "ToggleDisableSaves");
}

/// The calling script's mod (index 2) blocks all five save types by default, the flags of its
/// choice when given, and stops blocking when disabled; the result 1.
#[test]
fn a_mod_toggles_its_save_block() {
    let (mut e, _) = engine(true);
    e.mem.set_u32(SCRIPT + 0xc, 0x0200_0000);
    let (_, result) = call(&mut e, TOGGLE_DISABLE_SAVES, &[int(1)]);
    assert_eq!(result, 1.0);
    assert_eq!(disabled_saves::get(&e, 2), Some(ALL));
    let (_, result) = call(&mut e, TOGGLE_DISABLE_SAVES, &[int(1), int(NORMAL as i32)]);
    assert_eq!(result, 1.0);
    assert_eq!(disabled_saves::get(&e, 2), Some(NORMAL));
    let (_, result) = call(&mut e, TOGGLE_DISABLE_SAVES, &[int(0)]);
    assert_eq!(result, 1.0);
    assert_eq!(disabled_saves::get(&e, 2), None);
    assert!(!disabled_saves::blocked(&e, ALL));
}

/// No arguments: blocking on, with all five types (JohnnyGuitar's defaults).
#[test]
fn without_arguments_the_mod_blocks_all_types() {
    let (mut e, _) = engine(true);
    e.mem.set_u32(SCRIPT + 0xc, 0x0300_0000);
    let (_, result) = call(&mut e, TOGGLE_DISABLE_SAVES, &[]);
    assert_eq!(result, 1.0);
    assert_eq!(disabled_saves::get(&e, 3), Some(ALL));
}

/// The console's and text-run scripts (mod index `0xFF`): nothing toggled, the result 0.
#[test]
fn a_console_script_blocks_nothing() {
    let (mut e, _) = engine(true);
    e.mem.set_u32(SCRIPT + 0xc, 0xff00_0000);
    let (_, result) = call(&mut e, TOGGLE_DISABLE_SAVES, &[int(1)]);
    assert_eq!(result, 0.0);
    assert_eq!(disabled_saves::get(&e, 0xff), None);
}

/// The opcode is its slot's command.
#[test]
fn is_crime_or_enemy_opcode_is_its_slot() {
    let slot = crate::table::slot(IS_CRIME_OR_ENEMY).unwrap();
    assert_eq!(slot.name, "IsCrimeOrEnemy");
}

/// [`engine`] with the player's global mapped and set, and the stealing test (`00579690`)
/// answered from the reference's byte at `+0x18F` (the test's thief flag); returns the engine
/// and the player.
fn crime_engine() -> (Engine, u32) {
    let (mut e, _) = engine(true);
    if !e.mem.is_mapped(0x011d_e000) {
        e.map(0x011d_e000, 0x1000);
    }
    e.register(0x0057_9690, |e, w| {
        u32::from(e.mem.u8(w[0] + 0x18f) != 0).into_ret()
    });
    let vtable = class(&mut e, true, true);
    let player = e.mem.alloc(0xe00);
    e.mem.set_u32(player, vtable);
    e.mem.set_u32(PLAYER, player);
    (e, player)
}

/// An actor reference (type `0x3B`) of `vtable`, roomy enough for its combat fields.
fn actor(e: &mut Engine, vtable: u32, id: u32) -> u32 {
    let actor = e.mem.alloc(0x200);
    e.mem.set_u32(actor, vtable);
    e.mem.set_u8(actor + 4, 0x3b);
    e.mem.set_u32(actor + 0xc, id);
    actor
}

/// `IsCrimeOrEnemy` with `this` as the calling reference; the result.
fn crime_or_enemy(e: &mut Engine, this: u32) -> f64 {
    let mut words = line(e, IS_CRIME_OR_ENEMY, &[]);
    words[2] = this;
    let record = nvse::table::record_of(e, IS_CRIME_OR_ENEMY);
    let execute = e.mem.u32(record + 0x18);
    e.call(execute, &words);
    e.mem.f64(RESULT)
}

/// A combat-target array of `targets` (the actor's `+0x12C`).
fn combat_targets(e: &mut Engine, targets: &[u32]) -> u32 {
    let array = e.mem.alloc(0x10);
    let buffer = e.mem.alloc((4 * targets.len().max(1)) as u32);
    for (i, &target) in targets.iter().enumerate() {
        e.mem.set_u32(buffer + 4 * i as u32, target);
    }
    e.mem.set_u32(array + 0x04, buffer);
    e.mem.set_u32(array + 0x08, targets.len() as u32);
    array
}

/// A compass entry: `target` at `+0`, its hostility at `+4`.
fn compass_entry(e: &mut Engine, target: u32, hostile: bool) -> u32 {
    let entry = e.mem.alloc(8);
    e.mem.set_u32(entry, target);
    e.mem.set_u8(entry + 4, u8::from(hostile));
    entry
}

/// The thief that is no teammate: a crime (the result 1), and a non-actor reference too.
#[test]
fn a_thief_that_is_no_teammate_is_a_crime() {
    let (mut e, _) = crime_engine();
    let vtable = class(&mut e, true, true);
    let thief = actor(&mut e, vtable, 0x0010_0001);
    e.mem.set_u8(thief + 0x18f, 1);
    assert_eq!(crime_or_enemy(&mut e, thief), 1.0);
    let other_vtable = class(&mut e, true, false);
    let non_actor = actor(&mut e, other_vtable, 0x0010_0002);
    e.mem.set_u8(non_actor + 0x18f, 1);
    assert_eq!(crime_or_enemy(&mut e, non_actor), 1.0);
}

/// The thief that is the player's teammate: no crime unless it is a target — in combat with the
/// player among its targets, a crime (the result 1).
#[test]
fn a_teammate_thief_is_no_enemy_unless_a_target() {
    let (mut e, player) = crime_engine();
    let vtable = class(&mut e, true, true);
    let teammate = actor(&mut e, vtable, 0x0010_0001);
    e.mem.set_u8(teammate + 0x18f, 1);
    e.mem.set_u8(teammate + IS_TEAMMATE, 1);
    assert_eq!(crime_or_enemy(&mut e, teammate), 0.0);
    e.mem.set_u8(teammate + IN_COMBAT, 1);
    let targets = combat_targets(&mut e, &[player]);
    e.mem.set_u32(teammate + COMBAT_TARGETS, targets);
    assert_eq!(crime_or_enemy(&mut e, teammate), 1.0);
}

/// The combat targets count only in combat, and only the player among them: not in combat or
/// another actor among the targets, no crime (the result 0).
#[test]
fn combat_targets_count_only_in_combat() {
    let (mut e, player) = crime_engine();
    let vtable = class(&mut e, true, true);
    let other = actor(&mut e, vtable, 0x0010_0002);
    let actor_ref = actor(&mut e, vtable, 0x0010_0001);
    let targets = combat_targets(&mut e, &[player]);
    e.mem.set_u32(actor_ref + COMBAT_TARGETS, targets);
    assert_eq!(crime_or_enemy(&mut e, actor_ref), 0.0);
    e.mem.set_u8(actor_ref + IN_COMBAT, 1);
    assert_eq!(crime_or_enemy(&mut e, actor_ref), 1.0);
    let others = combat_targets(&mut e, &[other]);
    e.mem.set_u32(actor_ref + COMBAT_TARGETS, others);
    assert_eq!(crime_or_enemy(&mut e, actor_ref), 0.0);
}

/// The hostile compass target: the actor stands hostile on the player's compass (the result 1);
/// not hostile, or another actor, no crime.
#[test]
fn a_hostile_compass_target_is_an_enemy() {
    let (mut e, player) = crime_engine();
    let vtable = class(&mut e, true, true);
    let actor_ref = actor(&mut e, vtable, 0x0010_0001);
    let other = actor(&mut e, vtable, 0x0010_0002);
    let hostile = compass_entry(&mut e, actor_ref, true);
    let quiet = compass_entry(&mut e, other, false);
    let entries = list(&mut e, &[hostile, quiet]);
    e.mem.set_u32(player + COMPASS_TARGETS, entries);
    assert_eq!(crime_or_enemy(&mut e, actor_ref), 1.0);
    assert_eq!(crime_or_enemy(&mut e, other), 0.0);
    assert_eq!(crime_or_enemy(&mut e, player), 0.0);
}

/// No reference (the console's or a form-less call): the result 0, nothing read.
#[test]
fn without_a_reference_nothing_is_a_crime() {
    let (mut e, _) = crime_engine();
    assert_eq!(crime_or_enemy(&mut e, 0), 0.0);
}
