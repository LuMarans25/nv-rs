//! The skeleton's tests: MCM's metadata in xNVSE's list, the nine records in the table exactly as
//! `MCM.dll` registers them, and the stubs answering 0.0 and success.

use super::*;

/// The plugin is listed with its name, version and opcode base; no listener, no co-save.
#[test]
fn the_plugin_is_listed_with_its_metadata() {
    let e = test_support::engine();
    assert_eq!(nvse::plugins::listed(&e, b"mcm extensions"), Some((NAME, VERSION)));
    let plugin = nvse::plugins::by_opcode_base(&e, OPCODE_BASE).unwrap();
    assert_eq!((plugin.file, plugin.name, plugin.version), (FILE, NAME, VERSION));
    assert!(plugin.listener.is_none() && plugin.save.is_none() && plugin.load.is_none());
    assert!(crate::on(&e));
}

/// The nine records: names, aliases, parameter counts, no reference, no eval, the default return.
#[test]
fn the_records_match_mcms_dll() {
    let e = test_support::engine();
    let expected: [(u32, &str, &str, u16); 9] = [
        (0x21C0, "GetModINISetting", "GetModINI", 1),
        (0x21C1, "SetModINISetting", "SetModINI", 2),
        (0x21C2, "GetMCMFloat", "", 3),
        (0x21C3, "SetMCMFloat", "", 4),
        (0x21C4, "SetMCMString", "", 24),
        (0x21C5, "SetMCMFloatMass", "", 5),
        (0x21C6, "SetMCMStringMass", "", 25),
        (0x21C7, "SetMCMModList", "", 5),
        (0x21C8, "GetMCMListWidth", "", 2),
    ];
    for (opcode, name, alias, count) in expected {
        let record = nvse::table::record_of(&e, opcode);
        assert_eq!(nvse::table::guest_text(&e, e.mem.u32(record)), name.as_bytes());
        assert_eq!(nvse::table::guest_text(&e, e.mem.u32(record + 4)), alias.as_bytes());
        assert_eq!(e.mem.u16(record + 0x10), 0, "{name}: needs a reference");
        assert_eq!(e.mem.u16(record + 0x12), count, "{name}: parameter count");
        assert_eq!(e.mem.u32(record + 0x20), 0, "{name}: has an eval");
        assert_ne!(e.mem.u32(record + 0x18), 0, "{name}: has no execute");
        assert_eq!(nvse::table::return_type(&e, opcode), nvse::table::Returns::Default);
    }
    // Nothing past the last opcode: the table ends there.
    assert_eq!(e.script_tables().max_opcode, 0x21C9);
}

/// `SetMCMModList`'s parameters, as the DLL's ParamInfo array (`0x10028aec`) lists them:
/// `Index` required, `Index2` and `Name Ref` optional, `Name Ref`'s type `0x15`.
#[test]
fn the_mod_list_parameters_match_the_dll() {
    let e = test_support::engine();
    let slot = table::slot(0x21C7).unwrap();
    let kinds: [(u32, bool); 5] = [(1, false), (1, false), (1, false), (1, true), (0x15, true)];
    for (p, (kind, optional)) in slot.params.iter().zip(kinds) {
        assert_eq!(p.kind, kind, "{}: type", p.name);
        assert_eq!(p.optional, optional, "{}: optional", p.name);
    }
    assert_eq!(slot.params[2].name, "Index");
    assert_eq!(slot.params[4].name, "Name Ref");
}

/// Every stub answers success with the result 0.0.
#[test]
fn the_stubs_answer_zero_and_success() {
    let mut e = test_support::engine();
    for &(opcode, _) in commands::COMMANDS.iter() {
        let (ok, result) = test_support::call(&mut e, opcode, &[]);
        assert_eq!((ok, result), (1, 0.0), "{opcode:04x}");
    }
}