//! MCM's command slots in the script command table: the nine slots `MCM.dll` v1 registers with
//! xNVSE (`NVSEPlugin_Load` sets the opcode base `0x21C0`, then registers one command per slot)
//! from `0x21C0` to `0x21C8`, none empty. xNVSE's table grows to `0x21C9` for them
//! ([`nvse::table::grow_to`]).
//!
//! Each slot's record is what MCM registers: its names, no reference needed, its parameter list
//! (from the DLL's `.data` at `0x10028b28..0x10028c90`, verified byte by byte), no condition flag
//! and the default return type. Every command is an execute only (`parse = 0`, `eval = 0` in the
//! DLL): none is a condition command.

use crate::Mcm;
use engine_core::prelude::*;
use nvse::table::{add_plugin_record, execute_address, Param, PluginRecord, Returns};
use std::collections::HashMap;

/// The first and last opcodes of MCM's slots.
pub const FIRST_OPCODE: u32 = 0x21C0;
pub const LAST_OPCODE: u32 = 0x21C8;

/// The parameter types MCM's records use (xNVSE `kParamType_*`, `nvse/CommandTable.h`). `MCM.dll`
/// registers `Name Ref` as `0x15`: in xNVSE's list that is a form type (AnyForm proper is `0x3d`),
/// but the DLL works in the game with `0x15`, so the record keeps it for fidelity.
const STR: u32 = 0x00;
const INT: u32 = 0x01;
const FLOAT: u32 = 0x02;
const NAME_REF: u32 = 0x15;

/// One parameter as MCM lists it.
const fn p(name: &'static str, kind: u32, optional: bool) -> Param {
    Param { name, kind, optional }
}

/// One of the twenty optional variables of `SetMCMString` / `SetMCMStringMass` (kind 2, as the
/// DLL lists them: a float or a variable name).
const fn var() -> Param {
    p("variable", FLOAT, true)
}

/// The slot of `opcode`, if MCM has one there.
pub fn slot(opcode: u32) -> Option<&'static Slot> {
    SLOTS.iter().find(|s| s.opcode == opcode)
}

/// One slot as MCM registers it.
pub struct Slot {
    pub opcode: u32,
    pub name: &'static str,
    /// The alias (the record's short name); empty for none.
    pub alias: &'static str,
    pub params: &'static [Param],
}

/// The nine slots, in opcode order (MCM.md §3.3, verified against the DLL's records).
pub static SLOTS: &[Slot] = &[
    Slot {
        opcode: 0x21C0,
        name: "GetModINISetting",
        alias: "GetModINI",
        params: &[p("string", STR, false)],
    },
    Slot {
        opcode: 0x21C1,
        name: "SetModINISetting",
        alias: "SetModINI",
        params: &[p("string", STR, false), p("float", FLOAT, false)],
    },
    Slot {
        opcode: 0x21C2,
        name: "GetMCMFloat",
        alias: "",
        params: &[
            p("Child", INT, false),
            p("Grandchild", INT, false),
            p("Setting", STR, false),
        ],
    },
    Slot {
        opcode: 0x21C3,
        name: "SetMCMFloat",
        alias: "",
        params: &[
            p("Child", INT, false),
            p("Grandchild", INT, false),
            p("Setting", STR, false),
            p("Value", FLOAT, true),
        ],
    },
    Slot {
        opcode: 0x21C4,
        name: "SetMCMString",
        alias: "",
        params: &[
            p("Child", INT, false),
            p("Grandchild", INT, false),
            p("Setting", STR, false),
            p("format string", STR, false),
            var(), var(), var(), var(), var(), var(), var(), var(), var(), var(),
            var(), var(), var(), var(), var(), var(), var(), var(), var(), var(),
        ],
    },
    Slot {
        opcode: 0x21C5,
        name: "SetMCMFloatMass",
        alias: "",
        params: &[
            p("Child", INT, false),
            p("Min", INT, false),
            p("Max", INT, false),
            p("Setting", STR, false),
            p("Value", FLOAT, true),
        ],
    },
    Slot {
        opcode: 0x21C6,
        name: "SetMCMStringMass",
        alias: "",
        params: &[
            p("Child", INT, false),
            p("Min", INT, false),
            p("Max", INT, false),
            p("Setting", STR, false),
            p("format string", STR, false),
            var(), var(), var(), var(), var(), var(), var(), var(), var(), var(),
            var(), var(), var(), var(), var(), var(), var(), var(), var(), var(),
        ],
    },
    Slot {
        opcode: 0x21C7,
        name: "SetMCMModList",
        alias: "",
        // Verified in the DLL's `.data` (ParamInfo at `0x10028aec`): `Index` is required,
        // `Index2` and `Name Ref` optional.
        params: &[
            p("Mod Number", INT, false),
            p("Enable", INT, false),
            p("Index", INT, false),
            p("Index2", INT, true),
            p("Name Ref", NAME_REF, true),
        ],
    },
    Slot {
        opcode: 0x21C8,
        name: "GetMCMListWidth",
        alias: "",
        params: &[p("int", INT, false), p("int", INT, false)],
    },
];

/// What the table keeps on the engine: the parameter lists written so far, by name.
#[derive(Default)]
pub struct State {
    lists: HashMap<(&'static str, usize), u32>,
}

/// A parameter list in the built-ins' data (12 bytes a parameter: name, type, optional), written
/// once per list; 0 for `nullptr`.
fn guest_params(e: &mut Engine, params: &'static [Param]) -> u32 {
    if params.is_empty() {
        return 0;
    }
    let key = (params[0].name, params.len());
    if let Some(&at) = e.ext::<Mcm>().table.lists.get(&key) {
        return at;
    }
    let at = nvse::table::alloc(e, 12 * params.len() as u32);
    for (i, p) in params.iter().enumerate() {
        let name = nvse::table::guest_str(e, p.name.as_bytes());
        let slot = at + 12 * i as u32;
        e.mem.set_u32(slot, name);
        e.mem.set_u32(slot + 4, p.kind);
        e.mem.set_u32(slot + 8, u32::from(p.optional));
    }
    e.ext::<Mcm>().table.lists.insert(key, at);
    at
}

/// Grows xNVSE's table to MCM's last opcode and writes its nine records with their handlers'
/// addresses ([`execute_address`], registered by [`crate::commands::install`]).
pub fn install(e: &mut Engine) {
    nvse::table::grow_to(e, LAST_OPCODE + 1);
    for s in SLOTS.iter() {
        let record = PluginRecord {
            name: s.name,
            short: s.alias,
            needs_ref: false,
            param_count: s.params.len() as u16,
            params: guest_params(e, s.params),
            execute: execute_address(s.opcode),
            eval: 0,
            flags: 0,
            expression: false,
            returns: Returns::Default,
        };
        add_plugin_record(e, s.opcode, &record);
    }
}