//! `menu_path`'s tests: every branch of `MCM.dll`'s `GetMenuPath` (`0x10004ff0`), the nominal
//! numbers, the `SubMenu` offset, and the setting kept as it is (the double slash the mod's ESP
//! produces — MCM.md §5.2).

use super::paths::menu_path;

/// The plain bases: `child` 2 and 4, and the `grandchild` 0 of 1, 3 and 5.
#[test]
fn the_plain_bases_end_with_a_slash() {
    let cases: [(i32, i32, &[u8], &[u8]); 6] = [
        (1, 0, b"visible", b"StartMenu/MCM/MCM_Options/visible"),
        (2, 7, b"scale", b"StartMenu/MCM/MCM_Scale/scale"),
        (3, 0, b"width", b"StartMenu/MCM/MCM_List/width"),
        (4, 3, b"trigger", b"StartMenu/MCM/MCM_Trigger/trigger"),
        (5, 0, b"index", b"StartMenu/MCM/MCM_ModList/index"),
        (9, 1, b"info", b"StartMenu/MCM/MCM_Info/info"),
    ];
    for (child, grandchild, setting, want) in cases {
        assert_eq!(&menu_path(child, grandchild, setting)[..], &want[..]);
    }
}

/// The children that take the setting alone: 9, 15, 17.
#[test]
fn the_setting_children() {
    assert_eq!(
        menu_path(15, 0, b"key"),
        b"StartMenu/MCM/MCM_Input/key".to_vec()
    );
    assert_eq!(
        menu_path(17, 4, b"image"),
        b"StartMenu/MCM/MCM_Images/image".to_vec()
    );
}

/// Any other child: the menu's own base.
#[test]
fn other_children_take_the_menu_base() {
    for child in [0, 6, 8, 99, -1] {
        assert_eq!(
            menu_path(child, 0, b"x"),
            format!("StartMenu/MCM/x").as_bytes(),
            "child {child}"
        );
    }
}

/// The nominal branches: the prefix, the number, `/`, the setting — `Option`, `Item`, `Mod` up
/// to 23, `SubMenu` from 24 (numbered from 1).
#[test]
fn the_nominal_branches() {
    let cases: [(i32, i32, &[u8], &[u8]); 8] = [
        (
            1,
            5,
            b"visible",
            b"StartMenu/MCM/MCM_Options/Option5/visible",
        ),
        (3, 2, b"width", b"StartMenu/MCM/MCM_List/Item2/width"),
        (5, 1, b"enable", b"StartMenu/MCM/MCM_ModList/Mod1/enable"),
        (5, 23, b"enable", b"StartMenu/MCM/MCM_ModList/Mod23/enable"),
        (5, 24, b"width", b"StartMenu/MCM/MCM_ModList/SubMenu1/width"),
        (
            5,
            46,
            b"width",
            b"StartMenu/MCM/MCM_ModList/SubMenu23/width",
        ),
        (
            5,
            47,
            b"width",
            b"StartMenu/MCM/MCM_ModList/SubMenu24/width",
        ),
        (1, -2, b"x", b"StartMenu/MCM/MCM_Options/Option-2/x"),
    ];
    for (child, grandchild, setting, want) in cases {
        assert_eq!(&menu_path(child, grandchild, setting)[..], &want[..]);
    }
}

/// The setting is kept as it is: a leading `/` yields the double slash the mod's ESP produces
/// (`GetMCMFloat 0 0 "/visible"` -> `StartMenu/MCM//visible`), as the DLL concatenates without
/// any slash handling (MCM.md §5.2).
#[test]
fn the_setting_is_kept_as_it_is() {
    assert_eq!(
        menu_path(0, 0, b"/visible"),
        b"StartMenu/MCM//visible".to_vec()
    );
    assert_eq!(
        menu_path(1, 0, b"/visible"),
        b"StartMenu/MCM/MCM_Options//visible".to_vec()
    );
}
