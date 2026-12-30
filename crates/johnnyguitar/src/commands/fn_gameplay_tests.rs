//! Tests of `fn_gameplay`'s commands, called through their records.

use std::cell::RefCell;
use std::rc::Rc;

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

#[test]
fn selective_save_blocks_reach_only_matching_sites() {
    let (mut e, _) = engine(true);
    e.mem.set_u32(SCRIPT + 0xc, 0x0200_0000);
    for mask in [1, 2, 4, 8, 16] {
        call(&mut e, TOGGLE_DISABLE_SAVES, &[int(1), int(mask)]);
        for flags in [1, 2, 4, 8, 16, 2 | 8] {
            assert_eq!(
                e.site(0x0085_0442, &[flags]),
                (flags & mask as u32 != 0).then_some(1)
            );
        }
        assert_eq!(e.site(0x007c_bdc7, &[NORMAL]), (mask == 1).then_some(1));
        assert_eq!(
            e.site(0x0085_09c7, &[disabled_saves::QUICK]),
            (mask == 16).then_some(1)
        );
    }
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

/// [`engine`] with an actor reference as the caller, the stealing alarm (`008bfa40`) recorded
/// (its six words); returns the engine, the caller and the recorded calls.
fn alarm_engine() -> (Engine, u32, Rc<RefCell<Vec<u32>>>) {
    let (mut e, _) = engine(true);
    let vtable = class(&mut e, true, true);
    let caller = e.mem.alloc(0x100);
    e.mem.set_u32(caller, vtable);
    e.mem.set_u8(caller + 4, 0x3b);
    e.mem.set_u32(caller + 0xc, 0x0010_0000);
    let alarms = Rc::new(RefCell::new(Vec::new()));
    let record = alarms.clone();
    e.register_double(ACTOR_STEAL_ALARM, move |_, w| {
        record.borrow_mut().extend_from_slice(w);
        0u32.into_ret()
    });
    (e, caller, alarms)
}

/// `SendStealingAlarm` with `this` as the calling reference; the result.
fn stealing(e: &mut Engine, this: u32, args: &[Vec<u8>]) -> f64 {
    let mut words = line(e, SEND_STEALING_ALARM, args);
    words[2] = this;
    let record = nvse::table::record_of(e, SEND_STEALING_ALARM);
    let execute = e.mem.u32(record + 0x18);
    e.call(execute, &words);
    e.mem.f64(RESULT)
}

/// The opcode is its slot's command.
#[test]
fn send_stealing_alarm_opcode_is_its_slot() {
    let slot = crate::table::slot(SEND_STEALING_ALARM).unwrap();
    assert_eq!(slot.name, "SendStealingAlarm");
}

/// Only an actor with a container read: no reference, a non-actor caller or no container leave the
/// result 0 and raise no alarm; with the check flag and no owner of the container, nothing too.
#[test]
fn only_an_actor_with_a_container_alarms() {
    let (mut e, caller, alarms) = alarm_engine();
    let vtable = class(&mut e, false, false);
    let container = form(&mut e, vtable, 0x3a, 0x0010_0002);
    refs(&mut e, &[container]);
    let owner_at = Rc::new(RefCell::new(0u32));
    let at = owner_at.clone();
    e.register_double(GET_OWNER, move |_, _| at.borrow().into_ret());
    // No reference.
    assert_eq!(stealing(&mut e, 0, &[r(1)]), 0.0);
    // A non-actor caller.
    let non_actor = e.mem.alloc(0x100);
    e.mem.set_u32(non_actor, vtable);
    assert_eq!(stealing(&mut e, non_actor, &[r(1)]), 0.0);
    // No container.
    assert_eq!(stealing(&mut e, caller, &[]), 0.0);
    // The check flag with no owner of the container: JohnnyGuitar returns before the walk.
    assert_eq!(stealing(&mut e, caller, &[r(1), int(1)]), 0.0);
    assert!(alarms.borrow().is_empty());
}

/// Without the check flag the alarm goes to the container's owner, null included (the result 1).
#[test]
fn without_the_check_flag_the_alarm_goes_to_the_owner() {
    let (mut e, caller, alarms) = alarm_engine();
    let vtable = class(&mut e, false, false);
    let container = form(&mut e, vtable, 0x3a, 0x0010_0002);
    refs(&mut e, &[container]);
    let owner = Rc::new(RefCell::new(0u32));
    let at = owner.clone();
    e.register_double(GET_OWNER, move |_, _| at.borrow().into_ret());
    // No owner: the alarm still goes, with the null owner.
    assert_eq!(stealing(&mut e, caller, &[r(1)]), 1.0);
    assert_eq!(*alarms.borrow(), vec![caller, container, 0, 0, 1, 0]);
    // An owner: the alarm names it.
    let owner_form = form(&mut e, vtable, 0x23, 0x0010_0003);
    *owner.borrow_mut() = owner_form;
    alarms.borrow_mut().clear();
    assert_eq!(stealing(&mut e, caller, &[r(1), int(0)]), 1.0);
    assert_eq!(
        *alarms.borrow(),
        vec![caller, container, 0, 0, 1, owner_form]
    );
}

/// The check flag walks the caller's `ExtraContainerChanges`: an item whose `ExtraOwnership`
/// names the container's owner raises the alarm (the result 1); no owner of the container, no
/// changes or no matching item raise nothing.
#[test]
fn with_the_check_flag_only_the_containers_owner_alarms() {
    let (mut e, caller, alarms) = alarm_engine();
    let vtable = class(&mut e, false, false);
    let container = form(&mut e, vtable, 0x3a, 0x0010_0002);
    let owner = form(&mut e, vtable, 0x23, 0x0010_0003);
    let other_owner = form(&mut e, vtable, 0x23, 0x0010_0004);
    let object = form(&mut e, vtable, 0x23, 0x0010_0005);
    refs(&mut e, &[container]);
    let owner_at = Rc::new(RefCell::new(owner));
    let at = owner_at.clone();
    e.register_double(GET_OWNER, move |_, _| at.borrow().into_ret());
    // The container without an owner: nothing (JohnnyGuitar returns before the walk).
    *owner_at.borrow_mut() = 0;
    assert_eq!(stealing(&mut e, caller, &[r(1), int(1)]), 0.0);
    *owner_at.borrow_mut() = owner;
    // No ExtraContainerChanges: nothing.
    let changes_at = Rc::new(RefCell::new(0u32));
    let ownership_at = Rc::new(RefCell::new(0u32));
    let (c, o) = (changes_at.clone(), ownership_at.clone());
    e.register_double(EXTRA_GET_BY_TYPE, move |_, w| match w[1] {
        EXTRA_CONTAINER_CHANGES => c.borrow().into_ret(),
        EXTRA_OWNERSHIP => o.borrow().into_ret(),
        other => panic!("unexpected extra type {other:#x}"),
    });
    assert_eq!(stealing(&mut e, caller, &[r(1), int(1)]), 0.0);
    // The changes: one item with one extra list owning an item of another owner, and one item
    // without an object (skipped): nothing.
    let xchanges = e.mem.alloc(0x10);
    let inv_changes = e.mem.alloc(0x14);
    let item = e.mem.alloc(0x0c);
    let xdl = e.mem.alloc(0x10);
    e.mem.set_u32(xchanges + CHANGES_PCHANGES, inv_changes);
    let items = list(&mut e, &[item]);
    e.mem.set_u32(inv_changes + INV_CHANGES_PITEMS, items);
    let xdl_list = list(&mut e, &[xdl]);
    e.mem.set_u32(item + ITEM_PEXTRA_LISTS, xdl_list);
    e.mem.set_u32(item + ITEM_POBJECT, object);
    let own = e.mem.alloc(0x10);
    e.mem.set_u32(own + OWNERSHIP_POWNER, other_owner);
    *changes_at.borrow_mut() = xchanges;
    *ownership_at.borrow_mut() = own;
    assert_eq!(stealing(&mut e, caller, &[r(1), int(1)]), 0.0);
    assert!(alarms.borrow().is_empty());
    // The item's ownership names the container's owner: the alarm.
    e.mem.set_u32(own + OWNERSHIP_POWNER, owner);
    assert_eq!(stealing(&mut e, caller, &[r(1), int(1)]), 1.0);
    assert_eq!(*alarms.borrow(), vec![caller, container, 0, 0, 1, owner]);
}

/// The opcode is its slot's command.
#[test]
fn toggle_pip_boy_opcode_is_its_slot() {
    let slot = crate::table::slot(TOGGLE_PIP_BOY).unwrap();
    assert_eq!(slot.name, "TogglePipBoy");
}

/// [`engine`] with an interface manager mapped and set (`pipBoyMode` as given), and the two
/// Pip-Boy thiscalls (`0070f4e0` open, `0070f690` close) recorded; the manager and the two
/// records of the calls' words.
struct PipBoy {
    manager: u32,
    opened: Rc<RefCell<Vec<u32>>>,
    closed: Rc<RefCell<Vec<u32>>>,
}

fn pipboy_engine(mode: u32) -> (Engine, PipBoy) {
    let (mut e, _) = engine(true);
    if !e.mem.is_mapped(0x011d_8000) {
        e.map(0x011d_8000, 0x1000);
    }
    let manager = e.mem.alloc(0x600);
    e.mem.set_u32(manager + PIP_BOY_MODE, mode);
    e.mem.set_u32(INTERFACE_MANAGER, manager);
    let opened = Rc::new(RefCell::new(Vec::new()));
    let closed = Rc::new(RefCell::new(Vec::new()));
    let (o, c) = (opened.clone(), closed.clone());
    e.register_double(OPEN_PIP_BOY, move |_, w| {
        o.borrow_mut().extend_from_slice(w);
        0u32.into_ret()
    });
    e.register_double(CLOSE_PIP_BOY, move |_, w| {
        c.borrow_mut().extend_from_slice(w);
        0u32.into_ret()
    });
    (
        e,
        PipBoy {
            manager,
            opened,
            closed,
        },
    )
}

/// The idle manager opens the Pip-Boy on the read tab (0 without one): the result 1 and the open
/// call `(manager, 0, tab)`; a tab outside {0, 1002, 1003, 1023} opens nothing, the result 0.
#[test]
fn the_idle_mode_opens_the_tab() {
    let (mut e, p) = pipboy_engine(0);
    let (_, result) = call(&mut e, TOGGLE_PIP_BOY, &[]);
    assert_eq!(result, 1.0);
    assert_eq!(*p.opened.borrow(), vec![p.manager, 0, 0]);
    assert!(p.closed.borrow().is_empty());
    let (_, result) = call(&mut e, TOGGLE_PIP_BOY, &[int(1003)]);
    assert_eq!(result, 1.0);
    assert_eq!(
        *p.opened.borrow(),
        vec![p.manager, 0, 0, p.manager, 0, 1003]
    );
    let (_, result) = call(&mut e, TOGGLE_PIP_BOY, &[int(7)]);
    assert_eq!(result, 0.0);
    assert_eq!(p.opened.borrow().len(), 6);
}

/// The map-open manager closes the Pip-Boy: the result 1 and the close call `(manager, 0)`.
#[test]
fn the_map_mode_closes_the_pip_boy() {
    let (mut e, p) = pipboy_engine(3);
    let (_, result) = call(&mut e, TOGGLE_PIP_BOY, &[]);
    assert_eq!(result, 1.0);
    assert_eq!(*p.closed.borrow(), vec![p.manager, 0]);
    assert!(p.opened.borrow().is_empty());
}

/// Another mode (neither idle nor map-open): the result 1, no call. No interface manager: the
/// result 0.
#[test]
fn another_mode_or_no_manager_does_nothing() {
    let (mut e, p) = pipboy_engine(1);
    let (_, result) = call(&mut e, TOGGLE_PIP_BOY, &[]);
    assert_eq!(result, 1.0);
    assert!(p.opened.borrow().is_empty() && p.closed.borrow().is_empty());
    e.mem.set_u32(INTERFACE_MANAGER, 0);
    let (_, result) = call(&mut e, TOGGLE_PIP_BOY, &[]);
    assert_eq!(result, 0.0);
}

/// The opcode is its slot's command.
#[test]
fn highlight_body_part_alt_opcode_is_its_slot() {
    let slot = crate::table::slot(HIGHLIGHT_BODY_PART_ALT).unwrap();
    assert_eq!(slot.name, "HighlightBodyPartAlt");
}

/// HighlightBodyPartAlt forwards the call's eight words to the game's `HighlightBodyPart`
/// (`005BB570`) as they are and answers its bool: the words it records are the call's words,
/// and the handler's `al` follows the function's answer.
#[test]
fn highlight_body_part_alt_forwards_to_the_game_function() {
    let (mut e, _) = engine(true);
    let forwarded = Rc::new(RefCell::new(Vec::new()));
    let answer = Rc::new(RefCell::new(1u32));
    let (f, a) = (forwarded.clone(), answer.clone());
    e.register_double(HIGHLIGHT_BODY_PART, move |_, w| {
        f.borrow_mut().extend_from_slice(w);
        (*a.borrow()).into_ret()
    });
    let mut words = line(&mut e, HIGHLIGHT_BODY_PART_ALT, &[num(1.5)]);
    words[2] = 0x0010_0000;
    let record = nvse::table::record_of(&e, HIGHLIGHT_BODY_PART_ALT);
    let execute = e.mem.u32(record + 0x18);
    let ok = e.call(execute, &words).eax & 0xff;
    assert_eq!(ok, 1);
    assert_eq!(*forwarded.borrow(), words.to_vec());
    *answer.borrow_mut() = 0;
    let ok = e.call(execute, &words).eax & 0xff;
    assert_eq!(ok, 0);
    let mut expected = words.to_vec();
    expected.extend_from_slice(&words);
    assert_eq!(*forwarded.borrow(), expected);
}

/// The opcode is its slot's command.
#[test]
fn deactivate_all_highlights_alt_opcode_is_its_slot() {
    let slot = crate::table::slot(DEACTIVATE_ALL_HIGHLIGHTS_ALT).unwrap();
    assert_eq!(slot.name, "DeactivateAllHighlightsAlt");
}

/// DeactivateAllHighlightsAlt forwards the call's eight words to the game's
/// `DeactivateAllHighlights` (`005BB6C0`) as they are and answers its bool, like
/// HighlightBodyPartAlt.
#[test]
fn deactivate_all_highlights_alt_forwards_to_the_game_function() {
    let (mut e, _) = engine(true);
    let forwarded = Rc::new(RefCell::new(Vec::new()));
    let answer = Rc::new(RefCell::new(1u32));
    let (f, a) = (forwarded.clone(), answer.clone());
    e.register_double(DEACTIVATE_ALL_HIGHLIGHTS, move |_, w| {
        f.borrow_mut().extend_from_slice(w);
        (*a.borrow()).into_ret()
    });
    let mut words = line(&mut e, DEACTIVATE_ALL_HIGHLIGHTS_ALT, &[num(1.5)]);
    words[2] = 0x0010_0000;
    let record = nvse::table::record_of(&e, DEACTIVATE_ALL_HIGHLIGHTS_ALT);
    let execute = e.mem.u32(record + 0x18);
    let ok = e.call(execute, &words).eax & 0xff;
    assert_eq!(ok, 1);
    assert_eq!(*forwarded.borrow(), words.to_vec());
    *answer.borrow_mut() = 0;
    let ok = e.call(execute, &words).eax & 0xff;
    assert_eq!(ok, 0);
    let mut expected = words.to_vec();
    expected.extend_from_slice(&words);
    assert_eq!(*forwarded.borrow(), expected);
}
