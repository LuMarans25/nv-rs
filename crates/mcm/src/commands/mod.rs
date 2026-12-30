//! MCM 1.5 execute handlers. None of these commands is a condition.

pub mod ini;
#[cfg(test)]
mod ini_tests;
mod menu;
#[cfg(test)]
mod menu_tests;
mod mod_list;
pub mod paths;
#[cfg(test)]
mod paths_tests;

mod settings;

use engine_core::prelude::*;

/// `GetModINISetting` (`GetModINI`), `0x21C0`.
pub const GET_MOD_INI_SETTING: u32 = 0x21C0;
/// `SetModINISetting` (`SetModINI`), `0x21C1`.
pub const SET_MOD_INI_SETTING: u32 = 0x21C1;
/// `GetMCMFloat`, `0x21C2`.
pub const GET_MCM_FLOAT: u32 = 0x21C2;
/// `SetMCMFloat`, `0x21C3`.
pub const SET_MCM_FLOAT: u32 = 0x21C3;
/// `SetMCMString`, `0x21C4`.
pub const SET_MCM_STRING: u32 = 0x21C4;
/// `SetMCMFloatMass`, `0x21C5`.
pub const SET_MCM_FLOAT_MASS: u32 = 0x21C5;
/// `SetMCMStringMass`, `0x21C6`.
pub const SET_MCM_STRING_MASS: u32 = 0x21C6;
/// `SetMCMModList`, `0x21C7`.
pub const SET_MCM_MOD_LIST: u32 = 0x21C7;
/// `GetMCMListWidth`, `0x21C8`.
pub const GET_MCM_LIST_WIDTH: u32 = 0x21C8;

/// A built command's handler: opcode and execute (MCM has no condition commands, so no eval).
pub type Handlers = &'static [(u32, AbiFn)];

/// Every built command, in opcode order.
pub static COMMANDS: Handlers = &[
    (GET_MOD_INI_SETTING, ini::get_mod_ini_setting),
    (SET_MOD_INI_SETTING, ini::set_mod_ini_setting),
    (GET_MCM_FLOAT, settings::get),
    (SET_MCM_FLOAT, settings::set::<false, false>),
    (SET_MCM_STRING, settings::set::<false, true>),
    (SET_MCM_FLOAT_MASS, settings::set::<true, false>),
    (SET_MCM_STRING_MASS, settings::set::<true, true>),
    (SET_MCM_MOD_LIST, mod_list::set),
    (GET_MCM_LIST_WIDTH, mod_list::width),
];

/// Every built command's handler at its execute address (the records already name it).
pub fn install(e: &mut Engine) {
    for &(opcode, execute) in COMMANDS.iter() {
        e.register(nvse::table::execute_address(opcode), execute);
    }
}
