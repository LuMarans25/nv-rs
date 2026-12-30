//! Tests of `fn_form`'s commands, called through their records, on forms built in the test's
//! memory (their class's vtable first, their type byte at +4).

use super::*;
use crate::test_support::*;
use std::cell::RefCell;
use std::rc::Rc;

/// A form argument: script reference `index` (`r`).
fn form(index: u16) -> Vec<u8> {
    let mut b = vec![b'r'];
    b.extend_from_slice(&index.to_le_bytes());
    b
}

/// A form of `size` bytes with the class's vtable and the type byte.
fn new_form(e: &mut Engine, size: u32, vtable: u32, kind: u8) -> u32 {
    let f = e.mem.alloc(size);
    e.mem.set_u32(f, vtable);
    e.mem.set_u8(f + 4, kind);
    f
}

const WEAP: u8 = 0x28;
const STAT: u8 = 0x20;
const ARMO: u8 = 0x18;
const CELL: u8 = 0x39;
const REFR: u8 = 0x3a;
const EFSH: u8 = 0x4f;
const DEBR: u8 = 0x52;
const ESCE: u8 = 0x10;

/// Each opcode is its `fn_form` slot's.
#[test]
fn the_opcodes_are_their_slots() {
    for (opcode, name) in [
        (GET_BASE_EFFECT_AV, "GetBaseEffectAV"),
        (GET_BASE_EFFECT_ARCHETYPE, "GetBaseEffectArchetype"),
        (
            SET_INTERIOR_LIGHTING_TRAIT_NUMERIC,
            "SetInteriorLightingTraitNumeric",
        ),
        (SET_WEAPON_1ST_PERSON_MODEL, "SetWeapon1stPersonModel"),
        (SET_EQUIP_TYPE, "SetEquipType"),
        (SET_WEAPON_WORLD_MODEL_PATH, "SetWeaponWorldModelPath"),
        (
            SET_EFFECT_SHADER_TRAIT_NUMERIC,
            "SetEffectShaderTraitNumeric",
        ),
        (CLEAR_ARMOR_ALT_TEXTURE, "ClearArmorAltTexture"),
        (GET_CALCULATED_WEAPON_DPS, "GetCalculatedWeaponDPS"),
    ] {
        let slot = crate::table::slot(opcode).unwrap();
        assert_eq!((slot.name, slot.file), (name, "fn_form"));
    }
}

/// SetWeapon1stPersonModel: type 0 the first-person object (+0x250), 1 to 7 the mod objects in
/// JohnnyGuitar's order (mod 1, 2, 12, 3, 13, 23, 123 of the array at +0x254); no static clears.
/// Not a weapon, a non-static or type 8: the result 0, nothing written.
#[test]
fn weapon_1st_person_model_maps_the_types() {
    let mut e = engine(true);
    let weapon = new_form(&mut e, 0x388, VTBL_WEAPON, WEAP);
    let stat = new_form(&mut e, 0x50, VTBL_STATIC, STAT);
    script_ref(&mut e, 1, weapon);
    script_ref(&mut e, 2, stat);
    for (kind, field) in [
        (0, 0x250),
        (1, 0x254),
        (2, 0x258),
        (3, 0x260),
        (4, 0x25c),
        (5, 0x268),
        (6, 0x264),
        (7, 0x26c),
    ] {
        let r = call(
            &mut e,
            SET_WEAPON_1ST_PERSON_MODEL,
            &[form(1), int(kind), form(2)],
        );
        assert_eq!(r, (1, 1.0), "type {kind}");
        assert_eq!(e.mem.u32(weapon + field), stat, "type {kind}");
    }
    let (_, r) = call(&mut e, SET_WEAPON_1ST_PERSON_MODEL, &[form(1), int(3)]);
    assert_eq!(r, 1.0);
    assert_eq!(e.mem.u32(weapon + 0x260), 0, "no static clears");

    let armor = new_form(&mut e, 0x190, VTBL_ARMOR, ARMO);
    script_ref(&mut e, 3, armor);
    let before = e.mem.u32(weapon + 0x250);
    for args in [
        vec![form(2), int(0), form(2)],
        vec![form(1), int(0), form(3)],
        vec![form(1), int(8), form(2)],
    ] {
        let (_, r) = call(&mut e, SET_WEAPON_1ST_PERSON_MODEL, &args);
        assert_eq!(r, 0.0);
    }
    assert_eq!(e.mem.u32(weapon + 0x250), before);
}

/// SetWeaponWorldModelPath: the path through the world model's (+0x200) `SetModel` (vtable
/// +0x18), here a stand-in that takes the text into the model's string; not a weapon: 0.
#[test]
fn weapon_world_model_path_goes_through_set_model() {
    let mut e = engine(true);
    let weapon = new_form(&mut e, 0x388, VTBL_WEAPON, WEAP);
    let model_vtable = e.mem.alloc(0x20);
    const SET_MODEL_STAND_IN: u32 = 0x0fff_0010;
    e.mem.set_u32(model_vtable + 0x18, SET_MODEL_STAND_IN);
    e.mem.set_u32(weapon + 0x200, model_vtable);
    e.register(SET_MODEL_STAND_IN, |e, a| {
        let text = e.mem.cstr(a[1]);
        let buffer = e.mem.alloc(text.len() as u32 + 1);
        e.mem.write(buffer, &text);
        e.mem.set_u32(a[0] + 4, buffer);
        e.mem.set_u16(a[0] + 8, text.len() as u16);
        Ret::default()
    });
    script_ref(&mut e, 1, weapon);
    let (_, r) = call(
        &mut e,
        SET_WEAPON_WORLD_MODEL_PATH,
        &[form(1), s(b"Weapons\\2HandRifle\\Varmint.nif")],
    );
    assert_eq!(r, 1.0);
    let at = e.mem.u32(weapon + 0x204);
    assert_eq!(e.mem.cstr(at), b"Weapons\\2HandRifle\\Varmint.nif");

    let stat = new_form(&mut e, 0x50, VTBL_STATIC, STAT);
    script_ref(&mut e, 2, stat);
    let (_, r) = call(&mut e, SET_WEAPON_WORLD_MODEL_PATH, &[form(2), s(b"x.nif")]);
    assert_eq!(r, 0.0);

    // A path longer than JohnnyGuitar's `MAX_PATH` buffer, read whole (`NV_NVSE_LIST_GUARD`):
    // handed on whole, and the caller's frame above the command's own is left as it was.
    nvse::commands::array::set_fix(&mut e, nvse::commands::array::LIST_GUARD, true);
    let long: Vec<u8> = (0..1000).map(|i| b'a' + (i % 26) as u8).collect();
    e.with_stack(0x800, |e, caller| {
        for i in 0..0x800 {
            e.mem.set_u8(caller.addr() + i, 0xcc);
        }
        let (_, r) = call(e, SET_WEAPON_WORLD_MODEL_PATH, &[form(1), s(&long)]);
        assert_eq!(r, 1.0);
        assert!((0..0x800).all(|i| e.mem.u8(caller.addr() + i) == 0xcc));
    });
    let at = e.mem.u32(weapon + 0x204);
    assert_eq!(e.mem.cstr(at), long);
}

/// SetEquipType: the type (0 to 13) into the `BGSEquipType` the cast finds on the object (a
/// reference's base object); a form without one, or a type out of range: 0.
#[test]
fn equip_type_is_set_on_the_object() {
    let mut e = engine(true);
    const YES: u32 = 0x0fff_0020;
    const NO: u32 = 0x0fff_0024;
    e.register(YES, |_, _| 1u32.into_ret());
    e.register(NO, |_, _| 0u32.into_ret());
    // A weapon-like object, a reference and another form (each answering `IsReference`).
    let object_vtable = e.mem.alloc(0x200);
    e.mem.set_u32(object_vtable + 0xf0, NO);
    let reference_vtable = e.mem.alloc(0x200);
    e.mem.set_u32(reference_vtable + 0xf0, YES);
    let other_vtable = e.mem.alloc(0x200);
    e.mem.set_u32(other_vtable + 0xf0, NO);
    // The cast: the object's equip type at +0xC4 for the weapon class, none for others.
    e.register_double(0x00ec_43fb, move |e, a| {
        assert_eq!(
            (a[2], a[3]),
            (
                nvse::commands::rtti::TES_FORM,
                nvse::commands::rtti::BGS_EQUIP_TYPE
            )
        );
        let cast = if a[0] != 0 && e.mem.u32(a[0]) == object_vtable {
            a[0] + 0xc4
        } else {
            0
        };
        cast.into_ret()
    });
    let weapon = new_form(&mut e, 0x388, object_vtable, WEAP);
    let reference = new_form(&mut e, 0x100, reference_vtable, REFR);
    e.mem.set_u32(reference + 0x20, weapon);
    let other = new_form(&mut e, 0x100, other_vtable, STAT);
    script_ref(&mut e, 1, weapon);
    script_ref(&mut e, 2, reference);
    script_ref(&mut e, 3, other);

    assert_eq!(call(&mut e, SET_EQUIP_TYPE, &[form(1), int(3)]).1, 1.0);
    assert_eq!(e.mem.u32(weapon + 0xc8), 3);
    assert_eq!(call(&mut e, SET_EQUIP_TYPE, &[form(2), int(13)]).1, 1.0);
    assert_eq!(e.mem.u32(weapon + 0xc8), 13, "set on the reference's base");
    assert_eq!(call(&mut e, SET_EQUIP_TYPE, &[form(3), int(2)]).1, 0.0);
    for out in [14, -1] {
        assert_eq!(call(&mut e, SET_EQUIP_TYPE, &[form(1), int(out)]).1, 0.0);
    }
    assert_eq!(e.mem.u32(weapon + 0xc8), 13);
}

/// A texture swap of `index` in a node of the game's heap list.
fn swap(e: &mut Engine, index: i32) -> u32 {
    let s = e.mem.alloc(0x88);
    e.mem.set_u32(s + 4, index as u32);
    s
}

/// The items of the list whose head node is at `head`.
fn items(e: &Engine, head: u32) -> Vec<u32> {
    let mut out = Vec::new();
    let mut node = head;
    while node != 0 {
        out.push(e.mem.u32(node));
        node = e.mem.u32(node + 4);
    }
    out
}

/// ClearArmorAltTexture: -1 empties the model's list (the head node's item and link cleared, the
/// other nodes freed, not the swaps); an index takes the swap of that index out of the list as
/// the release's `tList::Remove` does (a node behind the head is unlinked from the node before it
/// and freed; the head takes its next node's item and link and that node is freed), not freeing
/// the swap; the result 1, or 0 for an index no swap has.
/// Models 1 to 4 are the biped and world ones at +0x7C, +0x9C, +0xBC, +0xDC.
#[test]
fn armor_alt_texture_clears_or_removes() {
    let mut e = engine(true);
    let freed = Rc::new(RefCell::new(Vec::new()));
    let f = freed.clone();
    e.register_double(0x00aa_4060, move |_, a| {
        assert_eq!(a[0], engine_core::units::platform::MEMORY_MANAGER);
        f.borrow_mut().push(a[1]);
        Ret::default()
    });
    let armor = new_form(&mut e, 0x190, VTBL_ARMOR, ARMO);
    script_ref(&mut e, 1, armor);

    // -1: the male world model's list of two emptied.
    let world = armor + 0xbc;
    let (w0, w1) = (swap(&mut e, 4), swap(&mut e, 5));
    let wn = e.mem.alloc(8);
    e.mem.set_u32(world + 0x18, w0);
    e.mem.set_u32(world + 0x1c, wn);
    e.mem.set_u32(wn, w1);
    let r = call(&mut e, CLEAR_ARMOR_ALT_TEXTURE, &[form(1), int(3), int(-1)]);
    assert_eq!(r.1, 1.0);
    assert_eq!(items(&e, world + 0x18), [0]);
    assert_eq!(*freed.borrow(), [wn]);

    // An index: the female biped model's list of three.
    let biped = armor + 0x9c;
    let (s0, s1, s2) = (swap(&mut e, 0), swap(&mut e, 1), swap(&mut e, 2));
    let (n1, n2) = (e.mem.alloc(8), e.mem.alloc(8));
    e.mem.set_u32(biped + 0x18, s0);
    e.mem.set_u32(biped + 0x1c, n1);
    e.mem.set_u32(n1, s1);
    e.mem.set_u32(n1 + 4, n2);
    e.mem.set_u32(n2, s2);
    assert_eq!(
        call(&mut e, CLEAR_ARMOR_ALT_TEXTURE, &[form(1), int(2), int(1)]).1,
        1.0
    );
    // The middle node, behind the head: unlinked and freed.
    assert_eq!(items(&e, biped + 0x18), [s0, s2]);
    assert_eq!(*freed.borrow(), [wn, n1]);
    // The last node, behind the head: unlinked and freed.
    assert_eq!(
        call(&mut e, CLEAR_ARMOR_ALT_TEXTURE, &[form(1), int(2), int(2)]).1,
        1.0
    );
    assert_eq!(items(&e, biped + 0x18), [s0]);
    assert_eq!(*freed.borrow(), [wn, n1, n2]);
    // No such index: the result 0, nothing freed.
    assert_eq!(
        call(&mut e, CLEAR_ARMOR_ALT_TEXTURE, &[form(1), int(2), int(9)]).1,
        0.0
    );
    assert_eq!(freed.borrow().len(), 3);
    // The head's own swap, alone: the head loses its item.
    assert_eq!(
        call(&mut e, CLEAR_ARMOR_ALT_TEXTURE, &[form(1), int(2), int(0)]).1,
        1.0
    );
    assert_eq!(items(&e, biped + 0x18), [0]);
    assert_eq!(freed.borrow().len(), 3);
    // Another model or not an armor: 0.
    assert_eq!(
        call(&mut e, CLEAR_ARMOR_ALT_TEXTURE, &[form(1), int(5), int(-1)]).1,
        0.0
    );
    let weapon = new_form(&mut e, 0x388, VTBL_WEAPON, WEAP);
    script_ref(&mut e, 2, weapon);
    assert_eq!(
        call(&mut e, CLEAR_ARMOR_ALT_TEXTURE, &[form(2), int(1), int(-1)]).1,
        0.0
    );
}

/// SetInteriorLightingTraitNumeric: traits 0 to 15 into an interior cell's lighting data (colour
/// bytes, integers, floats), echoed in console mode with the trait and the value
/// (`ConsoleManager::Print`); an exterior, a trait out of range or not a cell: 0, no echo.
#[test]
fn interior_lighting_traits_are_written() {
    let mut e = engine(true);
    let console = e.mem.alloc(0x10);
    e.register(0x005e_23f0, |_, _| 1u32.into_ret());
    e.register_double(0x0071_b160, move |_, _| console.into_ret());
    let printed = Rc::new(RefCell::new(Vec::new()));
    let p = printed.clone();
    e.register_double(0x0071_d0a0, move |e, a| {
        let list = a[2];
        let value =
            f64::from_bits(u64::from(e.mem.u32(list + 4)) | (u64::from(e.mem.u32(list + 8)) << 32));
        p.borrow_mut()
            .push((e.mem.cstr(a[1]), e.mem.u32(list), value));
        Ret::default()
    });
    let cell = new_form(&mut e, 0xe0, VTBL_CELL, CELL);
    e.mem.set_u8(cell + 0x24, 1);
    let data = e.mem.alloc(0x2c);
    e.mem.set_u32(cell + 0x48, data);
    script_ref(&mut e, 1, cell);

    let set = |e: &mut Engine, which: i32, v: f64| {
        call(
            e,
            SET_INTERIOR_LIGHTING_TRAIT_NUMERIC,
            &[form(1), int(which), num(v)],
        )
        .1
    };
    assert_eq!(set(&mut e, 0, 200.0), 1.0);
    assert_eq!(set(&mut e, 4, 300.9), 1.0);
    assert_eq!(set(&mut e, 11, 7.0), 1.0);
    assert_eq!(set(&mut e, 6, -45.7), 1.0);
    assert_eq!(set(&mut e, 12, 64.5), 1.0);
    assert_eq!(set(&mut e, 14, 2.0), 1.0);
    assert_eq!(set(&mut e, 15, 9000.0), 1.0);
    assert_eq!(e.mem.u8(data), 200);
    assert_eq!(
        e.mem.u8(data + 5),
        (300 & 0xff) as u8,
        "truncated, low byte"
    );
    assert_eq!(e.mem.u8(data + 0xa), 7);
    assert_eq!(e.mem.u32(data + 0x14) as i32, -45);
    assert_eq!(e.mem.f32(data + 0xc), 64.5);
    assert_eq!(e.mem.f32(data + 0x24), 2.0);
    assert_eq!(e.mem.f32(data + 0x20), 9000.0);
    assert_eq!(
        printed.borrow()[0],
        (
            b"SetInteriorLightingTraitNumeric %d >> %.2f".to_vec(),
            0,
            200.0
        )
    );
    assert_eq!(printed.borrow().len(), 7);

    for out in [16, -1] {
        assert_eq!(set(&mut e, out, 1.0), 0.0);
    }
    assert_eq!(printed.borrow().len(), 7);
    e.mem.set_u8(cell + 0x24, 0);
    assert_eq!(set(&mut e, 0, 1.0), 0.0);
    assert_eq!(e.mem.u8(data), 200, "an exterior: nothing written");
    assert_eq!(printed.borrow().len(), 7);
    let weapon = new_form(&mut e, 0x388, VTBL_WEAPON, WEAP);
    script_ref(&mut e, 1, weapon);
    assert_eq!(set(&mut e, 0, 1.0), 0.0);
    assert_eq!(printed.borrow().len(), 7);
}

/// SetEffectShaderTraitNumeric: the data word (+0x18 + 4 * trait) by the trait's kind: the
/// flags byte, a colour swapped from `0xRRGGBB`, a whole number, a float, or (61) the debris the
/// form id names; a form id of another form leaves it but answers 1. Not a shader or trait 77:
/// 0.
#[test]
fn effect_shader_traits_by_kind() {
    let mut e = engine(true);
    let shader = new_form(&mut e, 0x170, VTBL_EFFECT_SHADER, EFSH);
    let debris = new_form(&mut e, 0x24, VTBL_DEBRIS, DEBR);
    let stat = new_form(&mut e, 0x50, VTBL_STATIC, STAT);
    let forms = [(0x0001_0a01u32, debris), (0x0001_0a02, stat)];
    e.register_double(0x0048_39c0, move |_, a| {
        let found = forms.iter().find(|(id, _)| *id == a[0]).map_or(0, |f| f.1);
        found.into_ret()
    });
    script_ref(&mut e, 1, shader);
    let set = |e: &mut Engine, which: i32, v: f64| {
        call(
            e,
            SET_EFFECT_SHADER_TRAIT_NUMERIC,
            &[form(1), int(which), num(v)],
        )
        .1
    };
    let word = |e: &Engine, which: u32| e.mem.u32(shader + 0x18 + 4 * which);

    assert_eq!(set(&mut e, 4, f64::from(0x0012_3456)), 1.0);
    assert_eq!(word(&e, 4), 0x0056_3412);
    assert_eq!(set(&mut e, 48, f64::from(0x00ff_0000)), 1.0);
    assert_eq!(word(&e, 48), 0x0000_00ff);
    assert_eq!(set(&mut e, 26, 5.9), 1.0);
    assert_eq!(word(&e, 26), 5);
    assert_eq!(set(&mut e, 5, 2.5), 1.0);
    assert_eq!(e.mem.f32(shader + 0x18 + 4 * 5), 2.5);
    assert_eq!(set(&mut e, 0, 300.0), 1.0);
    assert_eq!(e.mem.u8(shader + 0x18), (300 & 0xff) as u8);

    assert_eq!(set(&mut e, 61, f64::from(0x0001_0a01)), 1.0);
    assert_eq!(word(&e, 61), debris);
    assert_eq!(set(&mut e, 61, f64::from(0x0001_0a02)), 1.0);
    assert_eq!(word(&e, 61), debris, "not a debris: left");

    assert_eq!(set(&mut e, 77, 1.0), 0.0);
    script_ref(&mut e, 1, stat);
    assert_eq!(set(&mut e, 5, 9.0), 0.0);
    assert_eq!(e.mem.f32(shader + 0x18 + 4 * 5), 2.5);
}

/// GetBaseEffectAV / GetBaseEffectArchetype: the effect setting's bytes at +0x98 (archetype) and
/// +0x9C (actor value); the actor value only when the archetype is 0 and the value is not 0, else
/// -1; not an effect setting, -1 for both.
#[test]
fn base_effect_bytes_by_their_kinds() {
    let mut e = engine(true);
    let effect = new_form(&mut e, 0xb0, VTBL_EFFECT_SETTING, ESCE);
    script_ref(&mut e, 1, effect);

    // Archetype 0, actor value 12: both answer their byte; the bytes are read alone (padding above
    // each is not: high bytes 0x123456 / 0x9abcdef).
    e.mem.set_u32(effect + 0x98, 0x0012_3400);
    e.mem.set_u32(effect + 0x9c, (0x09ab_cdef & !0xff) | 12);
    assert_eq!(call(&mut e, GET_BASE_EFFECT_AV, &[form(1)]).1, 12.0);
    assert_eq!(
        call(&mut e, GET_BASE_EFFECT_ARCHETYPE, &[form(1)]).1,
        0.0,
        "archetype byte 0, not the padded word"
    );

    // Archetype 1: the actor value withholds (-1), the archetype answers.
    e.mem.set_u32(effect + 0x98, 1);
    assert_eq!(call(&mut e, GET_BASE_EFFECT_AV, &[form(1)]).1, -1.0);
    assert_eq!(call(&mut e, GET_BASE_EFFECT_ARCHETYPE, &[form(1)]).1, 1.0);

    // Archetype 0, actor value 0: -1 (JohnnyGuitar's truthiness test).
    e.mem.set_u32(effect + 0x9c, 0);
    assert_eq!(call(&mut e, GET_BASE_EFFECT_AV, &[form(1)]).1, -1.0);

    // Not an effect setting: -1 for both.
    let weapon = new_form(&mut e, 0x388, VTBL_WEAPON, WEAP);
    script_ref(&mut e, 2, weapon);
    assert_eq!(call(&mut e, GET_BASE_EFFECT_AV, &[form(2)]).1, -1.0);
    assert_eq!(call(&mut e, GET_BASE_EFFECT_ARCHETYPE, &[form(2)]).1, -1.0);
}

/// The engine, the player, the process and the records of `GetCalculatedWeaponDPS`'s engine: the
/// player's global mapped and set, its process at `+0x68` (`weaponInfo` at `+0x114`, `ammoInfo`
/// at `+0x118`), and the four natives the command calls recorded — the DPS (its thirteen words,
/// with the process's `weaponInfo` as it is during the call), the reference's health (50), the
/// item's health (75) and the weapon's ammo.
struct DpsEngine {
    player: u32,
    process: u32,
    calls: Rc<RefCell<Vec<Vec<u32>>>>,
    weapon_info_during: Rc<RefCell<u32>>,
}

fn dps_engine() -> (Engine, DpsEngine) {
    let mut e = engine(true);
    if !e.mem.is_mapped(0x011d_e000) {
        e.map(0x011d_e000, 0x1000);
    }
    let player = e.mem.alloc(0x600);
    e.mem.set_u32(PLAYER, player);
    let process = e.mem.alloc(0x200);
    e.mem.set_u32(player + BASE_PROCESS, process);
    let calls = Rc::new(RefCell::new(Vec::new()));
    let during = Rc::new(RefCell::new(0u32));
    let (c, d, p) = (calls.clone(), during.clone(), process);
    e.register_double(GET_WEAPON_DPS, move |e, a| {
        *d.borrow_mut() = e.mem.u32(p + WEAPON_INFO);
        c.borrow_mut().push(a.to_vec());
        3.5f32.into_ret()
    });
    e.register(REFERENCE_HEALTH, |_, _| 50.0f32.into_ret());
    e.register(ITEM_HEALTH, |_, _| 75.0f32.into_ret());
    e.register(WEAPON_AMMO, |_, _| 0x0020_0001u32.into_ret());
    (
        e,
        DpsEngine {
            player,
            process,
            calls,
            weapon_info_during: during,
        },
    )
}

/// `GetCalculatedWeaponDPS` with `this` as the calling reference and `args`; the result.
fn dps(e: &mut Engine, this: u32, args: &[Vec<u8>]) -> f64 {
    let mut words = line(e, GET_CALCULATED_WEAPON_DPS, args);
    words[2] = this;
    let record = nvse::table::record_of(e, GET_CALCULATED_WEAPON_DPS);
    let execute = e.mem.u32(record + 0x18);
    e.call(execute, &words);
    e.mem.f64(RESULT)
}

/// A weapon argument: the game's DPS of it (the result), the ammo from the process's ammo entry
/// when the held item is its, else the weapon's own; `weaponInfo` cleared during the call and put
/// back; not a weapon: the result 0, no call.
#[test]
fn the_weapon_argument_is_asked_for() {
    let (mut e, s) = dps_engine();
    let weapon = new_form(&mut e, 0x388, VTBL_WEAPON, WEAP);
    script_ref(&mut e, 1, weapon);
    // The held item is the weapon's: the ammo comes from the process's ammo entry.
    let ammo_info = e.mem.alloc(0x10);
    e.mem.set_u32(ammo_info + ITEM_POBJECT, 0x0020_0002);
    e.mem.set_u32(s.process + AMMO_INFO, ammo_info);
    let held = e.mem.alloc(0x10);
    e.mem.set_u32(held + ITEM_POBJECT, weapon);
    e.mem.set_u32(s.process + WEAPON_INFO, held);
    assert_eq!(dps(&mut e, 0, &[form(1)]), 3.5);
    let words = s.calls.borrow()[0].clone();
    assert_eq!(words[0], s.player + AV_OWNER);
    assert_eq!(words[1], weapon);
    assert_eq!(words[2], 1.0f32.to_bits());
    assert_eq!(words[3], 1);
    assert_eq!(words[4], held);
    assert_eq!(words[7], u32::MAX, "the skill override -1");
    assert_eq!(words[12], 0x0020_0002);
    assert_eq!(*s.weapon_info_during.borrow(), 0, "cleared during the call");
    assert_eq!(e.mem.u32(s.process + WEAPON_INFO), held, "put back");
    // Another weapon held: the weapon's own ammo.
    let other = new_form(&mut e, 0x10, VTBL_WEAPON, WEAP);
    e.mem.set_u32(held + ITEM_POBJECT, other);
    assert_eq!(dps(&mut e, 0, &[form(1)]), 3.5);
    assert_eq!(s.calls.borrow()[1][12], 0x0020_0001);
    // Not a weapon: nothing called.
    let armor = new_form(&mut e, 0x190, VTBL_ARMOR, ARMO);
    script_ref(&mut e, 2, armor);
    assert_eq!(dps(&mut e, 0, &[form(2)]), 0.0);
    assert_eq!(s.calls.borrow().len(), 2);
    // No argument and no reference: nothing called.
    assert_eq!(dps(&mut e, 0, &[]), 0.0);
    assert_eq!(s.calls.borrow().len(), 2);
}

/// Without an argument the calling reference: its base form's weapon with the reference's health
/// as its condition (no inventory reference).
#[test]
fn the_calling_reference_takes_its_base_weapon() {
    let (mut e, s) = dps_engine();
    let weapon = new_form(&mut e, 0x388, VTBL_WEAPON, WEAP);
    let reference = e.mem.alloc(0x100);
    let vtable = e.mem.alloc(0x200);
    e.mem.set_u32(reference, vtable);
    e.mem.set_u8(reference + 4, REFR);
    e.mem.set_u32(reference + 0x20, weapon);
    assert_eq!(dps(&mut e, reference, &[]), 3.5);
    let words = &s.calls.borrow()[0];
    assert_eq!(words[1], weapon);
    assert_eq!(words[2], 50.0f32.to_bits(), "the reference's health");
    assert_eq!(words[12], 0x0020_0001, "the weapon's own ammo");
    // A base that is no weapon: nothing called.
    let armor = new_form(&mut e, 0x190, VTBL_ARMOR, ARMO);
    e.mem.set_u32(reference + 0x20, armor);
    assert_eq!(dps(&mut e, reference, &[]), 0.0);
    assert_eq!(s.calls.borrow().len(), 1);
}

#[test]
fn a_stale_inventory_stack_uses_reference_health() {
    let (mut e, s) = dps_engine();
    let weapon = new_form(&mut e, 0x388, VTBL_WEAPON, WEAP);
    e.register_double(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register_double(0x0055_a2f0, |e, a| {
        e.mem.set_u32(a[0] + 0xc, 0x0010_0001);
        Ret::default()
    });
    e.register(0x0041_0220, |_, _| 0u32.into_ret());
    let container = e.mem.alloc(0x100);
    let xdata = e.mem.alloc(0x20);
    let entry = nvse::invref::create_temp_entry(&mut e, weapon, 1, xdata);
    let reference = nvse::invref::create(
        &mut e,
        container,
        nvse::invref::Data {
            item: weapon,
            entry,
            xdata,
        },
        true,
    );
    assert!(!nvse::invref::for_ref_id(&mut e, 0x0010_0001));
    assert_eq!(dps(&mut e, reference, &[]), 3.5);
    assert_eq!(
        f32::from_bits(s.calls.borrow()[0][2]),
        50.0,
        "invalid stack must use reference health"
    );
}

#[test]
fn a_stopped_dps_call_restores_the_held_item() {
    let (mut e, s) = dps_engine();
    let weapon = new_form(&mut e, 0x388, VTBL_WEAPON, WEAP);
    script_ref(&mut e, 1, weapon);
    let held = e.mem.alloc(0x10);
    e.mem.set_u32(s.process + WEAPON_INFO, held);
    e.register(GET_WEAPON_DPS, |_, _| panic!("interrupted calculation"));
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| dps(&mut e, 0, &[form(1)])))
            .is_err()
    );
    assert_eq!(e.mem.u32(s.process + WEAPON_INFO), held);
}

/// The calling reference with an inventory reference: its item is the weapon, its health over
/// 100 the condition, and its extra data blocks the process's ammo entry (the weapon's own ammo).
#[test]
fn an_inventory_reference_takes_its_item() {
    let (mut e, s) = dps_engine();
    let weapon = new_form(&mut e, 0x388, VTBL_WEAPON, WEAP);
    // The inventory reference's heap stand-ins: an allocation and a constructor that gives the
    // temporary reference its id.
    e.register_double(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register_double(0x0055_a2f0, |e, a| {
        e.mem.set_u32(a[0] + 0xc, 0x0010_0001);
        Ret::default()
    });
    let xdata = e.mem.alloc(0x10);
    let reference = nvse::invref::create_entry(&mut e, 0, weapon, 1, xdata);
    // The process holds the weapon's item and an ammo entry: the extra data blocks them.
    let ammo_info = e.mem.alloc(0x10);
    e.mem.set_u32(ammo_info + ITEM_POBJECT, 0x0020_0002);
    e.mem.set_u32(s.process + AMMO_INFO, ammo_info);
    let held = e.mem.alloc(0x10);
    e.mem.set_u32(held + ITEM_POBJECT, weapon);
    e.mem.set_u32(s.process + WEAPON_INFO, held);
    assert_eq!(dps(&mut e, reference, &[]), 3.5);
    let words = &s.calls.borrow()[0];
    assert_eq!(words[1], weapon);
    assert_eq!(words[2], 0.75f32.to_bits(), "the item's health over 100");
    assert_eq!(
        words[12], 0x0020_0001,
        "the weapon's own ammo, the extra data blocking"
    );
}
