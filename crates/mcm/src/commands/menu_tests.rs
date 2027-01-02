//! Synthetic menu in guest memory. Exercise the compiled script ABI and the actual
//! path resolver; substitute only the game's trait dictionary and propagating setters.

use super::*;
use crate::test_support::*;
use nvse::table::guest_text;

const ARRAY: u32 = DATA + 0x3000;
const ROOT: u32 = DATA + 0x4000;
const KEYS: &[&[u8]] = &[
    b"_enable",
    b"_modIndex",
    b"_modIndex2",
    b"string",
    b"width",
    b"visible",
    b"_Value",
];

fn id(key: &[u8]) -> u32 {
    KEYS.iter()
        .position(|k| *k == key)
        .map_or(0xffff, |i| i as u32 + 1)
}

fn addr(tile: u32, key: u32) -> u32 {
    tile + 0x80 + key * 0x10
}

fn panel() -> Engine {
    let mut e = engine();
    e.map(0x011f_3000, 0x1000);
    e.mem.set_u32(0x011f_350c, ARRAY);
    e.mem.set_u16(0x011f_3512, 13);
    e.mem.set_u32(ARRAY + 12 * 4, ROOT);
    e.register(0x00a0_1860, |e, w| {
        let key = guest_text(e, w[0]);
        let eax = if key == b"&StartMenu;" {
            0x3f5
        } else {
            id(&key)
        };
        Ret {
            eax,
            ..Ret::default()
        }
    });
    e.register(0x00a0_12d0, |e, w| {
        assert_eq!(w[3], 1);
        let count = e.mem.u32(ARRAY + 0x100);
        e.mem.set_u32(ARRAY + 0x104 + 4 * count, w[0]);
        e.mem.set_u32(ARRAY + 0x100, count + 1);
        e.mem.set_u32(addr(w[0], w[1]) + 8, w[2]);
        Ret::default()
    });
    e.register(0x00a0_1350, |e, w| {
        assert_eq!(w[3], 1);
        assert_eq!(w[1], id(b"string"));
        let mut bytes = guest_text(e, w[2]);
        bytes.push(0);
        assert!(bytes.len() <= 256);
        e.mem.write(w[0] + 0x100, &bytes);
        Ret::default()
    });
    tile(&mut e, ROOT, "MCM");
    e
}

fn tile(e: &mut Engine, parent: u32, name: &str) -> u32 {
    let at = ROOT + 0x200 * (1 + e.mem.u32(ARRAY));
    e.mem.set_u32(ARRAY, (at - ROOT) / 0x200);
    let node = at + 0x30;
    let tail = e.mem.u32(parent + 8);
    e.mem.set_u32(node + 8, at);
    e.mem.set_u32(node + 4, tail);
    e.mem
        .set_u32(if tail == 0 { parent + 4 } else { tail }, node);
    e.mem.set_u32(parent + 8, node);
    e.mem.set_u32(at + 0x20, at + 0x40);
    e.mem.write(at + 0x40, name.as_bytes());
    e.mem.set_u32(at + 0x14, at + 0x60);
    e.mem.set_u32(at + 0x18, KEYS.len() as u32);
    for key in 1..=KEYS.len() as u32 {
        let v = addr(at, key);
        e.mem.set_u32(at + 0x60 + (key - 1) * 4, v);
        e.mem.set_u32(v, key);
        e.mem.set_u32(v + 4, at);
    }
    at
}

const MCM: u32 = ROOT + 0x200;

#[test]
fn pad_hotkey_stock_prompt_routes_only_its_own_script_and_tutorial() {
    use nvse::pad_hotkeys as pad;
    let mut e = panel();
    let prompt = tile(&mut e, MCM, "MCM_PressControl");
    let file = DATA + 0x7000;
    let msg = DATA + 0x8000;
    e.mem.set_u32(SCRIPT + 0xc, 0x0700_0add);
    e.mem.set_u32(SCRIPT + 0x10, file);
    e.mem.set_u32(msg + 0xc, 0x0700_0b05);
    let visible = |e: &mut Engine, n| {
        call(
            e,
            SET_MCM_FLOAT,
            &[int(0), int(0), s(b"MCM_PressControl/visible"), num(n)],
        );
    };
    let read = |e: &mut Engine| call(e, 0x145a, &[int(0)]).1;
    pad::install(&mut e);
    pad::poll(&e, true, 0x1000, 0, 0);
    e.mem.write(file + 0x20, b"Other.esp\0");
    visible(&mut e, 1.0);
    assert!(!pad::replaces_tutorial(&e, msg));
    e.mem
        .write(file + 0x20, b"The Mod Configuration Menu.esp\0");
    visible(&mut e, 1.0);
    assert!(pad::replaces_tutorial(&e, msg));
    assert!(guest_text(&e, prompt + 0x100).starts_with(b"Press a button"));
    assert_eq!(read(&mut e), -1.0, "opening A is ignored");
    pad::poll(&e, true, 0, 0, 0);
    assert_eq!(read(&mut e), -1.0);
    pad::poll(&e, true, 0x4000, 0, 0);
    assert_eq!(read(&mut e), 249.0);
    visible(&mut e, 0.0);
    assert!(!pad::replaces_tutorial(&e, msg));
    assert_eq!(read(&mut e), -1.0);
    pad::poll(&e, true, 0, 0, 0);
    visible(&mut e, 1.0);
    assert_eq!(read(&mut e), -1.0);
    pad::poll(&e, true, 0x20, 0, 0);
    let clear = read(&mut e);
    assert_eq!(clear, 255.0);
    visible(&mut e, 0.0);
    for expected in [0.0, 255.0] {
        call(
            &mut e,
            SET_MCM_FLOAT,
            &[int(0), int(0), s(b"_Value"), num(clear)],
        );
        assert_eq!(e.mem.f32(addr(MCM, id(b"_Value")) + 8), expected);
    }
}

#[test]
fn float_roundtrip_root_separator_and_optional_reset() {
    let mut e = panel();
    let mut args = vec![int(0), int(0), s(b"/width"), num(12.75)];
    call(&mut e, SET_MCM_FLOAT, &args);
    args.pop();
    assert_eq!(call(&mut e, GET_MCM_FLOAT, &args), (1, 12.75));
    call(&mut e, SET_MCM_FLOAT, &args);
    assert_eq!(call(&mut e, GET_MCM_FLOAT, &args), (1, 0.));
    args[2] = s(b"missing");
    assert_eq!(call(&mut e, GET_MCM_FLOAT, &args), (1, 0.));
}

#[test]
fn float_mass_descends_across_submenus_and_skips_reversed_ranges() {
    let mut e = panel();
    let list = tile(&mut e, MCM, "MCM_ModList");
    let a = tile(&mut e, list, "Mod23");
    let b = tile(&mut e, list, "SubMenu1");
    for (lo, hi) in [(24, 23), (23, 24), (i32::MIN, i32::MAX)] {
        call(
            &mut e,
            SET_MCM_FLOAT_MASS,
            &[int(5), int(lo), int(hi), s(b"width"), num(9.)],
        );
    }
    let writes: Vec<_> = (0..e.mem.u32(ARRAY + 0x100))
        .map(|i| e.mem.u32(ARRAY + 0x104 + 4 * i))
        .collect();
    assert_eq!(writes, [b, a, b, a, list]);
    assert_eq!(e.mem.f32(addr(a, id(b"width")) + 8), 9.);
}

#[test]
fn jam_weapon_wheel_help_text_keeps_identifiers_intact() {
    let mut e = panel();
    let file = DATA + 0x7000;
    e.mem.set_u32(SCRIPT + 0x10, file);
    e.mem.set_u32(SCRIPT + 0xc, 0x0500_6904);
    e.mem.write(file + 0x20, b"JustAssortedMods.esp\0");
    call(
        &mut e,
        SET_MCM_STRING,
        &[
            int(0),
            int(0),
            s(b"string"),
            s(b"Open Weapon Hweel or close Weapon Hweel. JustWeaponHweelForms"),
        ],
    );
    assert_eq!(
        guest_text(&e, MCM + 0x100),
        b"Open Weapon Wheel or close Weapon Wheel. JustWeaponHweelForms"
    );
}

#[test]
fn format_arguments_follow_the_setting_for_single_and_mass_writes() {
    let mut e = panel();
    let list = tile(&mut e, MCM, "MCM_List");
    let a = tile(&mut e, list, "Item1");
    let b = tile(&mut e, list, "Item2");
    call(
        &mut e,
        SET_MCM_STRING,
        &[int(3), int(1), s(b"string"), s(b"Item %g"), num(7.)],
    );
    assert_eq!(guest_text(&e, a + 0x100), b"Item 7");
    call(
        &mut e,
        SET_MCM_STRING_MASS,
        &[int(3), int(1), int(2), s(b"string"), s(b"%.0f%%"), num(65.)],
    );
    for item in [a, b] {
        assert_eq!(guest_text(&e, item + 0x100), b"65%");
    }
}

#[test]
fn width_uses_the_selected_list_and_live_text_tile() {
    let mut e = panel();
    let list = tile(&mut e, MCM, "MCM_ModList");
    for (name, width) in [("Mod2", 47.5), ("SubMenu2", 103.)] {
        let row = tile(&mut e, list, name);
        let text = tile(&mut e, row, "text");
        e.mem.set_f32(addr(text, id(b"width")) + 8, width);
    }
    for (kind, row, expected) in [(1, 65538, 47.5), (2, 2, 103.), (3, 2, 0.), (1, 5, 0.)] {
        assert_eq!(
            call(&mut e, GET_MCM_LIST_WIDTH, &[int(kind), int(row)]),
            (1, expected)
        );
    }
}

#[test]
fn form_binds_a_row_and_numbered_title_then_toggle_preserves_both() {
    let mut e = panel();
    let list = tile(&mut e, MCM, "MCM_ModList");
    let row = tile(&mut e, list, "Mod3");
    let text = tile(&mut e, row, "text");
    let titles = tile(&mut e, MCM, "MCM_ModTitle");
    let title = tile(&mut e, titles, "Title3");
    // Name Ref (0x15) goes through xNVSE's IsBoundObject virtual call.
    let form = DATA + 0xc000;
    e.mem.set_u32(SCRIPT + 0x44, form + 0x100);
    e.mem.set_u32(form + 0x108, form);
    e.mem.set_u32(form, form + 0x300);
    e.mem.set_u32(form + 0x3e8, 0x0080_1000);
    e.register(0x0080_1000, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.register(0x00ec_43fb, |_, w| Ret {
        eax: if w[3] == 0x0118_3158 { w[0] + 0x18 } else { 0 },
        ..Ret::default()
    });
    e.mem.set_u32(form + 0x1c, form + 0x200);
    e.mem.set_u16(form + 0x20, 6);
    e.mem.write(form + 0x200, b"Config\0");
    let bind = [int(3), int(1), int(65535), int(42), vec![b'r', 1, 0]];
    assert_eq!(call(&mut e, SET_MCM_MOD_LIST, &bind), (1, 0.));
    let field = |e: &Engine, key| e.mem.f32(addr(row, id(key)) + 8);
    assert_eq!(field(&e, b"_enable"), 1.);
    call(&mut e, SET_MCM_MOD_LIST, &[int(3), int(0), int(99)]);
    assert_eq!(field(&e, b"_enable"), 0.);
    assert_eq!(field(&e, b"_modIndex"), -1.);
    assert_eq!(field(&e, b"_modIndex2"), 42.);
    for label in [text, title] {
        assert_eq!(guest_text(&e, label + 0x100), b"Config");
    }
    e.mem.set_u16(form + 0x20, 0);
    call(&mut e, SET_MCM_MOD_LIST, &bind);
    assert_eq!(guest_text(&e, title + 0x100), b"<no name>");
}
