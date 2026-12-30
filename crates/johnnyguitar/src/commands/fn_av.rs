//! `JG/functions/fn_av.cpp` (JohnnyGuitar NVSE 5.28), the actor-value commands built so far: the
//! forwarding of the game's `GetActorValue` script function (`GetActorValueAlt`, its alias
//! `GetAVAlt`). The other commands of the file (`ModActorValueAlt`, `SetActorValueAlt`,
//! `ForceActorValueAlt`, `DamageActorValueAlt`, `RestoreActorValueAlt`, `GetThresholdedActorValue`)
//! are not built yet — none is used by Just Assorted Mods.

use super::Handlers;
use engine_core::prelude::*;
use nvse::handled;

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (GET_ACTOR_VALUE_ALT, get_actor_value_alt, None),
];

// The opcode (pinned to its slot's name by a test).
pub(crate) const GET_ACTOR_VALUE_ALT: u32 = 0x3174;

// The address `Cmd_GetActorValueAlt_Execute` forwards to (JohnnyGuitar's fn_av.cpp):
/// the game's `GetActorValue` script function (`005BD8A0`, translated in
/// `engine-fallout-script`, registered at its address).
const GET_ACTOR_VALUE: u32 = 0x005b_d8a0;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_av.cpp:
// Cmd_GetActorValueAlt_Execute.
/// A pure forward to the game's `GetActorValue` script function (`005BD8A0`): the call's eight
/// words go to it as they are — xNVSE's `COMMAND_ARGS` and the function's `ScriptArgs` are the
/// same eight words in the same order — and the result is its bool.
fn get_actor_value_alt(e: &mut Engine, w: &[u32]) -> Ret {
    handled(e.call(GET_ACTOR_VALUE, w).bool())
}

#[cfg(test)]
#[path = "fn_av_tests.rs"]
mod tests;
