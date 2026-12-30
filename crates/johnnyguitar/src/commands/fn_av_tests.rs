//! Tests of `fn_av`'s commands, called through their records.

use std::cell::RefCell;
use std::rc::Rc;

use super::*;
use crate::test_support::{line, num};

/// The opcode is its slot's command.
#[test]
fn get_actor_value_alt_opcode_is_its_slot() {
    let slot = crate::table::slot(GET_ACTOR_VALUE_ALT).unwrap();
    assert_eq!(slot.name, "GetActorValueAlt");
}

/// GetActorValueAlt forwards the call's eight words to the game's `GetActorValue` (`005BD8A0`) as
/// they are and answers its bool: the words it records are the call's words, and the handler's
/// `al` follows the function's answer.
#[test]
fn get_actor_value_alt_forwards_to_the_game_function() {
    let (mut e, _) = crate::systems::test_forms::engine(true);
    let forwarded = Rc::new(RefCell::new(Vec::new()));
    let answer = Rc::new(RefCell::new(1u32));
    let (f, a) = (forwarded.clone(), answer.clone());
    e.register_double(GET_ACTOR_VALUE, move |_, w| {
        f.borrow_mut().extend_from_slice(w);
        (*a.borrow()).into_ret()
    });
    let mut words = line(&mut e, GET_ACTOR_VALUE_ALT, &[num(9.0)]);
    words[2] = 0x0010_0000;
    let record = nvse::table::record_of(&e, GET_ACTOR_VALUE_ALT);
    let execute = e.mem.u32(record + 0x18);
    let ok = e.call(execute, &words).eax & 0xff;
    assert_eq!(ok, 1);
    assert_eq!(*forwarded.borrow(), words.to_vec());
    *answer.borrow_mut() = 0;
    let ok = e.call(execute, &words).eax & 0xff;
    assert_eq!(ok, 0);
    let mut expected = words.to_vec();
    expected.extend_from_slice(&words);
    assert_eq!(*forwarded.borrow(), expected);
}
