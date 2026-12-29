//! Read-only snapshot for Android completion. Only names cross to the UI thread.

use engine_core::{extend::ScriptTables, Engine};

// The console table searched by ScriptCompiler::GetFunction (005b19ba). The script
// table can move and grow as extenders register commands, so use the engine's bounds.
const CONSOLE: u32 = 0x0118_e8e0;
const CONSOLE_COUNT: u32 = 0xcd;

/// One identifier per line. A leading dot marks a command that needs a reference.
pub(super) fn catalog(e: &Engine) -> String {
    let mut out = String::new();
    let scripts = e.script_tables();
    let console = (0..CONSOLE_COUNT).map(|i| CONSOLE + i * ScriptTables::RECORD);
    let functions = (ScriptTables::FIRST_OPCODE..scripts.max_opcode).map(|i| scripts.record(i));
    for at in console.chain(functions) {
        if !e.mem.is_mapped(at) || !e.mem.is_mapped(at + 0x11) {
            continue;
        }
        let reference = e.mem.u16(at + 0x10) != 0;
        for ptr in [e.mem.u32(at), e.mem.u32(at + 4)] {
            if ptr == 0 || !e.mem.is_mapped(ptr) {
                continue;
            }
            let name = e.mem.cstr(ptr);
            if name.is_empty() || !name.iter().all(|c| c.is_ascii_alphanumeric() || *c == b'_') {
                continue;
            }
            if reference {
                out.push('.');
            }
            out.extend(name.into_iter().map(char::from));
            out.push('\n');
        }
    }
    out
}

#[test]
fn includes_console_aliases_and_the_active_script_table() {
    let mut e = Engine::new();
    e.map(CONSOLE, CONSOLE_COUNT * ScriptTables::RECORD);
    let start = e.mem.alloc(2 * ScriptTables::RECORD);
    e.set_script_tables(ScriptTables {
        start,
        end: start + 2 * ScriptTables::RECORD,
        max_opcode: ScriptTables::FIRST_OPCODE + 2,
    });
    for (field, name) in [
        (CONSOLE, "ToggleGodMode"),
        (CONSOLE + 4, "tgm"),
        (start, "AddItem"),
        (start + ScriptTables::RECORD, ""),
    ] {
        let ptr = e.mem.alloc(32);
        e.mem.set_cstr(ptr, name.as_bytes());
        e.mem.set_u32(field, ptr);
    }
    e.mem.set_u16(start + 0x10, 1);
    assert_eq!(catalog(&e), "ToggleGodMode\ntgm\n.AddItem\n");
}
