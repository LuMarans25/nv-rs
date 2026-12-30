//! `GetMenuPath` (`MCM.dll`, `0x10004ff0`): the menu path a command builds from its
//! `child`, `grandchild` and `setting`.
//!
//! Translated from the DLL's own strings (`.rdata`) and branches: each `child` picks a base, and
//! the base meets the setting as the DLL concatenates it — **as it is**, with no slash handling
//! of its own. The plain bases end with `/`; the nominal ones (`Option{n}`, `Item{n}`, `Mod{n}`,
//! `SubMenu{n}`, for a `grandchild` other than 0) are the prefix, the number, `/`, then the
//! setting. So a setting that begins with `/` yields a double slash (the mod's ESP passes
//! `"/visible"`); the resolver's answer to that is the command handlers' business (MCM.md §5.2).

/// The menu path for `child`, `grandchild` and `setting` (`MCM.dll`'s `GetMenuPath`).
pub fn menu_path(child: i32, grandchild: i32, setting: &[u8]) -> Vec<u8> {
    match child {
        1 => {
            if grandchild == 0 {
                joined(b"StartMenu/MCM/MCM_Options/", setting)
            } else {
                nominal(b"StartMenu/MCM/MCM_Options/Option", grandchild, setting)
            }
        }
        2 => joined(b"StartMenu/MCM/MCM_Scale/", setting),
        3 => {
            if grandchild == 0 {
                joined(b"StartMenu/MCM/MCM_List/", setting)
            } else {
                nominal(b"StartMenu/MCM/MCM_List/Item", grandchild, setting)
            }
        }
        4 => joined(b"StartMenu/MCM/MCM_Trigger/", setting),
        5 => {
            if grandchild == 0 {
                joined(b"StartMenu/MCM/MCM_ModList/", setting)
            } else if grandchild <= 23 {
                nominal(b"StartMenu/MCM/MCM_ModList/Mod", grandchild, setting)
            } else {
                nominal(
                    b"StartMenu/MCM/MCM_ModList/SubMenu",
                    grandchild - 23,
                    setting,
                )
            }
        }
        9 => joined(b"StartMenu/MCM/MCM_Info/", setting),
        15 => joined(b"StartMenu/MCM/MCM_Input/", setting),
        17 => joined(b"StartMenu/MCM/MCM_Images/", setting),
        _ => joined(b"StartMenu/MCM/", setting),
    }
}

/// The plain bases meet the setting as they are (they end with `/`).
fn joined(base: &[u8], setting: &[u8]) -> Vec<u8> {
    let mut path = base.to_vec();
    path.extend_from_slice(setting);
    path
}

/// The nominal prefix, the number as `itoa`, `/`, then the setting.
fn nominal(prefix: &[u8], number: i32, setting: &[u8]) -> Vec<u8> {
    let mut path = prefix.to_vec();
    path.extend_from_slice(number.to_string().as_bytes());
    path.push(b'/');
    path.extend_from_slice(setting);
    path
}
