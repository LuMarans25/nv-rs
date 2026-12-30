//! List row numbers here are signed words, not GetMenuPath's combined Mod/SubMenu index.

use super::menu::{number, write_number, write_text};
use engine_core::prelude::*;
use nvse::commands::{string::full_name, Read};
use nvse::{handled, CommandArgs};

const LIST: &str = "StartMenu/MCM/MCM_ModList";

pub(super) fn width(e: &mut Engine, w: &[u32]) -> Ret {
    let args = CommandArgs::new(w);
    let input = Read::of(e, &args);
    let prefix = match input.int(0, 0) as i16 {
        1 => Some("Mod"),
        2 => Some("SubMenu"),
        _ => None,
    };
    let result = if let Some(prefix) = prefix.filter(|_| input.ok && input.args.len() >= 2) {
        let row = input.int(1, 0) as i16;
        number(e, format!("{LIST}/{prefix}{row}/text/width").as_bytes())
    } else {
        0.0
    };
    args.set_result(e, result);
    handled(true)
}

pub(super) fn set(e: &mut Engine, w: &[u32]) -> Ret {
    let args = CommandArgs::new(w);
    let input = Read::of(e, &args);
    args.set_result(e, 0.0);
    if !input.ok || input.args.len() < 2 {
        return handled(true);
    }
    let word = |i| input.int(i, 0) as i16;
    let row = word(0);
    let path = |suffix: &str| format!("{LIST}/Mod{row}/{suffix}").into_bytes();
    write_number(e, &path("_enable"), f32::from(word(1)));
    // Toggling a row without a form must preserve its existing binding and labels.
    let form = input.form(4);
    if form != 0 {
        let label = full_name(e, form);
        write_number(e, &path("_modIndex"), f32::from(word(2)));
        write_number(e, &path("_modIndex2"), f32::from(word(3)));
        write_text(e, &path("text/string"), &label);
        let title = format!("StartMenu/MCM/MCM_ModTitle/Title{row}/string");
        write_text(e, title.as_bytes(), &label);
    }
    handled(true)
}
