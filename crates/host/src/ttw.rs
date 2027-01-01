//! Enable ttw_nvse for installations containing the TTW master, including Android's mod overlay.

use std::path::Path;

pub(crate) fn detected(data: &Path) -> bool {
    let master = data.join("TaleOfTwoWastelands.esm");
    if super::is_game_file(&master) {
        return true;
    }
    #[cfg(not(windows))]
    if !engine_platform::game_io::routed(&master) {
        return engine_platform::host_paths::stored_name(&master)
            .is_some_and(|name| data.join(name).is_file());
    }
    false
}

/// The Android profile can enable all four plugins together. Verify that growing the
/// table and filling earlier gaps leaves JAM, MCM and TTW commands callable by name.
#[test]
fn johnnyguitar_coexists_with_mcm_showoff_and_ttw() {
    use engine::prelude::{Engine, Ret};
    use nvse::table;

    let mut e = Engine::new();
    e.map(0x0118_e000, 0x9000);
    e.map(0x011d_8000, 0x7000);
    for address in [0x0047_4cb0, 0x0048_3a00, 0x005e_23f0] {
        e.register(address, |_, _| Ret::default());
    }
    table::install(&mut e);
    johnnyguitar::set_answers_installed(&mut e, true);
    johnnyguitar::install(&mut e);
    mcm::set_on(&mut e, true);
    mcm::install(&mut e);
    showoff::set_answers_installed(&mut e, true);
    showoff::install(&mut e);
    ttw_nvse::set_answers_installed(&mut e, true);
    ttw_nvse::install(&mut e);

    for opcode in (johnnyguitar::table::FIRST_OPCODE..=johnnyguitar::table::LAST_OPCODE)
        .chain(mcm::table::FIRST_OPCODE..=mcm::table::LAST_OPCODE)
        .chain([0x3806, 0x3808, 0x3ce0])
    {
        let record = table::Record::read(&e, table::record_of(&e, opcode));
        let name = table::guest_text(&e, record.long_name);
        assert_eq!(
            table::opcode_by_name(&e, &name),
            Some(opcode),
            "{opcode:04x}"
        );
        assert_ne!(record.execute, 0, "{opcode:04x}");
        assert!(e.is_registered(record.execute), "{opcode:04x}");
    }
}

#[test]
fn vault_exit_opcode_calls_the_full_editor() {
    use engine::prelude::{Engine, Ret};
    use nvse::table;

    let mut e = Engine::new();
    e.map(0x0118_e000, 0x9000);
    e.map(0x011d_8000, 0x7000);
    e.set_global(0x011d_ea3c, 1u32); // Player singleton present; console echo off.
    for (address, handler) in engine::units::fallout_shared::tesscriptfunctions_p5::funcs() {
        e.register(address, handler);
    }
    table::install(&mut e);
    // Stand in for the executable's command table, using the real translated handler.
    let at = table::record_of(&e, 0x10a0);
    let mut game = table::Record::read(&e, at);
    game.opcode = 0x10a0;
    game.long_name = table::guest_str(&mut e, b"ShowRaceMenu");
    game.execute = 0x005c_edf0;
    game.write(&mut e, at);
    // Match startup order: TTW fills slots below ShowOff's block, without replacing it.
    let choice = super::fixes::Choice::vanilla().with_ttw_defaults();
    showoff::set_answers_installed(&mut e, choice.is_on(&super::fixes::SHOWOFF_INSTALLED));
    showoff::install(&mut e);
    ttw_nvse::set_answers_installed(&mut e, true);
    ttw_nvse::install(&mut e);
    // Pivot and TTW query this exact name and require 184 and 180 respectively.
    let (_, version) = nvse::plugins::listed(&e, b"ShowOffNVSE Plugin").unwrap();
    assert!(version >= 184);
    let flag = table::Record::read(&e, table::record_of(&e, 0x3ce0));
    assert_ne!(flag.execute, 0);
    assert_ne!(flag.eval, 0);
    let command = table::Record::read(&e, table::record_of(&e, 0x3800));
    // Use the real interface queue. A deferred TTW open and an immediate vanilla open
    // must keep their own presentations, even if they overlap.
    use engine_core::extend::GeneProjectorRequest;
    const PENDING_MENU_KIND: u32 = 0x011d_8950;
    const PENDING_ARGUMENT: u32 = 0x011d_8960;
    const COUNTER: u32 = 0x011d_8000;
    for (address, handler) in engine::units::fallout_interface::interface::funcs() {
        e.register(address, handler);
    }
    e.register(0x0043_d4d0, |_, _| Ret {
        eax: COUNTER,
        ..Ret::default()
    });
    e.set_global(COUNTER, 2u32);
    assert!(e.call(command.execute, &[0; 8]).bool());
    assert_eq!(e.global::<u32>(PENDING_MENU_KIND), 5);
    assert_eq!(
        e.global::<u32>(PENDING_ARGUMENT),
        GeneProjectorRequest::TAG | 1
    );
    e.register(0x007a_c730, |_, args| {
        assert_eq!(args, &[1]);
        Ret::default()
    });
    assert!(e.call(game.execute, &[0; 8]).bool());
    assert_eq!(
        e.global::<u32>(PENDING_ARGUMENT),
        GeneProjectorRequest::TAG | 1
    );
    // A failed request (no player) must not affect a subsequent ordinary script.
    e.set_global(PENDING_MENU_KIND, 0u32);
    e.set_global(0x011d_ea3c, 0u32);
    assert!(e.call(command.execute, &[0; 8]).bool());
    assert_eq!(e.global::<u32>(PENDING_MENU_KIND), 0);
    e.set_global(0x011d_ea3c, 1u32);
    assert!(e.call(game.execute, &[0; 8]).bool());
    assert_eq!(e.global::<u32>(PENDING_ARGUMENT), 1);
}
