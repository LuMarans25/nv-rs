//! Just Assorted Mods keeps separate copies of the two shared MCM switches in
//! each feature quest. Its click handler saves the INI and player aux variable,
//! then immediately redraws from the old locals until GameMode runs again.
use crate::commands::jip_fn_script_vars::{event_variable, variable_by_name};
use crate::cosave::{lookup_form, script_and_event_list};
use crate::Jip;
use engine_core::extend::Hook;
use engine_core::prelude::*;

// JDC, JHM, JHI, JVO, JLM, JWH, JVS, JHB and JBT. Each MCM quest's
// attached script is the next form. The high byte depends on load order.
const QUESTS: [u32; 9] = [
    0x1900, 0x2900, 0x3900, 0x4900, 0x5900, 0x6900, 0x8900, 0x9900, 0xa900,
];
const AUTO: &[u8] = b"iAutoINI";
const PAD: &[u8] = b"iControllerMode";

fn local(e: &mut Engine, id: u32, name: &[u8]) -> Option<(u32, u32)> {
    let quest = lookup_form(e, id);
    if quest == 0 || e.mem.u8(quest + 4) != 0x47 {
        return None;
    }
    let (script, events) = script_and_event_list(e, quest)?;
    if e.mem.u32(script + 0xc) != id + 1 {
        return None;
    }
    let info = variable_by_name(e, script, name);
    if info == 0 {
        return None;
    }
    let var = event_variable(e, events, e.mem.u32(info));
    (var != 0).then_some((events, var + 8))
}

pub(crate) fn saved(e: &mut Engine, script: u32, key: &[u8], value: f64) {
    let auto = key.eq_ignore_ascii_case(AUTO);
    if script == 0 || (!auto && !key.eq_ignore_ascii_case(PAD)) || !matches!(value, 0.0 | 1.0) {
        return;
    }
    let id = e.mem.u32(script + 0xc);
    if !QUESTS.contains(&(id.wrapping_sub(1) & 0x00ff_ffff))
        || !nvse::errors::mod_name(e, script).eq_ignore_ascii_case(b"JustAssortedMods.esp")
    {
        return;
    }
    for base in QUESTS {
        let quest = (id & 0xff00_0000) | base;
        let Some((events, at)) = local(e, quest, key) else {
            continue;
        };
        let old = e.mem.f64(at);
        if old == value {
            continue;
        }
        if auto {
            // GameMode compares the old flag with the aux variable to decide
            // whether to reload/save settings. Preserve that transition even
            // if the user toggles more than once before leaving StartMenu.
            if e.ext::<Jip>().ui_hooks.jam_auto.is_empty() {
                e.add_hook_user(Hook::MenuState, true);
            }
            e.ext::<Jip>()
                .ui_hooks
                .jam_auto
                .entry(quest)
                .or_insert((events, old));
        }
        e.mem.set_f64(at, value);
    }
}

pub(crate) fn close(e: &mut Engine) {
    let prior = std::mem::take(&mut e.ext::<Jip>().ui_hooks.jam_auto);
    if prior.is_empty() {
        return;
    }
    e.add_hook_user(Hook::MenuState, false);
    for (quest, (original, old)) in prior {
        // Never write through a cached pointer after a menu transition/load.
        if let Some((events, at)) = local(e, quest, AUTO) {
            if events == original {
                e.mem.set_f64(at, old);
            }
        }
    }
}
