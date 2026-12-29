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
