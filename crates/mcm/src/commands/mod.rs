//! MCM's commands built so far. Every command is an execute only (the DLL registers no parse and
//! no eval); the handlers built so far are stubs that answer 0.0 and success, replaced one by one
//! as each command is implemented (MCM.md steps 3–6).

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

use engine_core::prelude::*;
use nvse::{handled, CommandArgs};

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
    (GET_MCM_FLOAT, stub),
    (SET_MCM_FLOAT, stub),
    (SET_MCM_STRING, stub),
    (SET_MCM_FLOAT_MASS, stub),
    (SET_MCM_STRING_MASS, stub),
    (SET_MCM_MOD_LIST, mod_list::set),
    (GET_MCM_LIST_WIDTH, mod_list::width),
];

/// The stub every command built so far answers with: result 0.0, handled.
fn stub(e: &mut Engine, w: &[u32]) -> Ret {
    CommandArgs::new(w).set_result(e, 0.0);
    handled(true)
}

/// Every built command's handler at its execute address (the records already name it).
pub fn install(e: &mut Engine) {
    for &(opcode, execute) in COMMANDS.iter() {
        e.register(nvse::table::execute_address(opcode), execute);
    }
}
