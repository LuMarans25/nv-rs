//! Plugin metadata, registration and handling of missing script arguments.

use super::*;

/// The plugin is listed with its name, version and opcode base; no listener, no co-save.
#[test]
fn the_plugin_is_listed_with_its_metadata() {
    let e = test_support::engine();
    assert_eq!(
        nvse::plugins::listed(&e, b"mcm extensions"),
        Some((NAME, VERSION))
    );
    let plugin = nvse::plugins::by_opcode_base(&e, OPCODE_BASE).unwrap();
    assert_eq!(
        (plugin.file, plugin.name, plugin.version),
        (FILE, NAME, VERSION)
    );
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
        assert_eq!(
            nvse::table::guest_text(&e, e.mem.u32(record)),
            name.as_bytes()
        );
        assert_eq!(
            nvse::table::guest_text(&e, e.mem.u32(record + 4)),
            alias.as_bytes()
        );
        assert_eq!(e.mem.u16(record + 0x10), 0, "{name}: needs a reference");
        assert_eq!(e.mem.u16(record + 0x12), count, "{name}: parameter count");
        assert_eq!(e.mem.u32(record + 0x20), 0, "{name}: has an eval");
        assert_ne!(e.mem.u32(record + 0x18), 0, "{name}: has no execute");
        assert_eq!(
            nvse::table::return_type(&e, opcode),
            nvse::table::Returns::Default
        );
    }
    // Nothing past the last opcode: the table ends there.
    assert_eq!(e.script_tables().max_opcode, 0x21C9);
}

/// `SetMCMModList`'s parameters, as the DLL's ParamInfo array (`0x10028aec`) lists them:
/// `Index` required, `Index2` and `Name Ref` optional, `Name Ref`'s type `0x15`.
#[test]
fn the_mod_list_parameters_match_the_dll() {
    let e = test_support::engine();
    let record = nvse::table::record_of(&e, 0x21C7);
    let params = e.mem.u32(record + 0x14);
    let slot = table::slot(0x21C7).unwrap();
    let kinds: [(u32, bool); 5] = [(1, false), (1, false), (1, false), (1, true), (0x15, true)];
    for (i, (p, (kind, optional))) in slot.params.iter().zip(kinds).enumerate() {
        let at = params + 12 * i as u32;
        assert_eq!(e.mem.u32(at + 4), kind);
        assert_eq!(e.mem.u32(at + 8), u32::from(optional));
        assert_eq!(p.kind, kind, "{}: type", p.name);
        assert_eq!(p.optional, optional, "{}: optional", p.name);
    }
    assert_eq!(slot.params[2].name, "Index");
    assert_eq!(slot.params[4].name, "Name Ref");
}

#[test]
fn installation_is_opt_in_and_idempotent() {
    let mut e = engine_core::prelude::Engine::new();
    install(&mut e);
    assert!(!on(&e));
    assert!(nvse::plugins::listed(&e, NAME.as_bytes()).is_none());
    let mut e = test_support::engine();
    let first = nvse::table::record_of(&e, OPCODE_BASE);
    install(&mut e);
    assert_eq!(nvse::table::record_of(&e, OPCODE_BASE), first);
}

#[test]
fn missing_arguments_do_not_stop_the_script() {
    let mut e = test_support::engine();
    for &(opcode, _) in commands::COMMANDS.iter() {
        let (ok, result) = test_support::call(&mut e, opcode, &[]);
        assert_eq!((ok, result), (1, 0.0), "{opcode:04x}");
    }
}
