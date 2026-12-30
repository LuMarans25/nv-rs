//! The INI commands' tests: a fake platform layer keeping the mod's files in this thread's
//! memory (the model of `crates/jip`'s test support), then Set/Get over `Data\Config\MCM.ini`,
//! the defaults and the error paths (all answering handled with 0.0), the delimiters and the
//! `"%.4f"` formatting.

use super::*;
use crate::test_support;
use engine_core::mod_files::{self as mf, ModFileCalls};
use std::cell::RefCell;
use std::collections::HashMap;

thread_local! {
    /// The files of this thread: the upper-case name's key to the bytes.
    static FILES: RefCell<HashMap<Vec<u8>, Vec<u8>>> = RefCell::new(HashMap::new());
}

fn key(name: &[u8]) -> Vec<u8> {
    name.iter().map(|b| b.to_ascii_uppercase()).collect()
}

fn read(_: &Engine, name: &[u8]) -> Result<Vec<u8>, u32> {
    FILES
        .with(|f| f.borrow().get(&key(name)).cloned())
        .ok_or(mf::ERROR_FILE_NOT_FOUND)
}

fn exists(_: &Engine, name: &[u8]) -> bool {
    FILES.with(|f| f.borrow().contains_key(&key(name)))
}

fn directory_exists(_: &Engine, _: &[u8]) -> bool {
    true
}

fn create_directory(_: &mut Engine, _: &[u8]) -> Result<(), u32> {
    Ok(())
}

fn write(_: &mut Engine, name: &[u8], bytes: &[u8]) -> Result<(), u32> {
    FILES.with(|f| f.borrow_mut().insert(key(name), bytes.to_vec()));
    Ok(())
}

fn append(_: &mut Engine, name: &[u8], bytes: &[u8]) -> Result<(), u32> {
    FILES.with(|f| {
        let mut entry = f.borrow_mut();
        entry.entry(key(name)).or_default().extend_from_slice(bytes);
    });
    Ok(())
}

fn read_head(_: &Engine, name: &[u8], max: usize) -> Result<Vec<u8>, u32> {
    let mut bytes = FILES
        .with(|f| f.borrow().get(&key(name)).cloned())
        .ok_or(mf::ERROR_FILE_NOT_FOUND)?;
    bytes.truncate(max);
    Ok(bytes)
}

fn list(_: &Engine, _: &[u8]) -> Vec<mf::Listed> {
    Vec::new()
}

fn name_key(name: &[u8]) -> Vec<u16> {
    name.iter()
        .map(|b| u16::from(b.to_ascii_uppercase()))
        .collect()
}

static CALLS: ModFileCalls = ModFileCalls {
    read,
    exists,
    directory_exists,
    create_directory,
    write,
    append,
    read_head,
    list,
    name_key,
};

/// Installs the calls (once a run) and empties this thread's files.
fn fresh() {
    engine_core::mod_files::install(&CALLS);
    FILES.with(|f| f.borrow_mut().clear());
}

/// Set then Get over `Data\Config\MCM.ini`: the value written comes back.
#[test]
fn set_then_get_round_trip() {
    let mut e = test_support::engine();
    fresh();
    let (ok, _) = test_support::call(
        &mut e,
        super::SET_MOD_INI_SETTING,
        &[
            test_support::s(b"MCM/Messages/Initial"),
            test_support::num(1.5),
        ],
    );
    assert_eq!(ok, 1);
    let (ok, value) = test_support::call(
        &mut e,
        super::GET_MOD_INI_SETTING,
        &[test_support::s(b"MCM/Messages/Initial")],
    );
    assert_eq!((ok, value), (1, 1.5));
    // The file is where the DLL puts it.
    assert!(mf::exists(&e, b"Data\\Config\\MCM.ini"));
}

#[test]
fn a_fresh_engine_reads_the_written_value_without_losing_other_sections() {
    fresh();
    let mut e = test_support::engine();
    let path = br"Data\Config\MCM.ini";
    write(&mut e, path, b"[Other]\r\nMode=3\r\n").unwrap();
    test_support::call(
        &mut e,
        SET_MOD_INI_SETTING,
        &[test_support::s(b"MCM//UI:Scale"), test_support::num(1.25)],
    );
    drop(e);
    let mut e = test_support::engine();
    assert_eq!(
        test_support::call(
            &mut e,
            GET_MOD_INI_SETTING,
            &[test_support::s(br"mcm\UI\Scale")]
        ),
        (1, 1.25)
    );
    assert_eq!(
        mf::profile_string(&e, path, b"Other", b"Mode"),
        Some(b"3".to_vec())
    );
}

#[test]
fn malformed_writes_never_create_a_file() {
    fresh();
    let mut e = test_support::engine();
    for key in [
        b"MCM/UI/Key\nNext".to_vec(),
        [b"MCM/UI/".as_slice(), &[b'x'; 100]].concat(),
    ] {
        test_support::call(
            &mut e,
            SET_MOD_INI_SETTING,
            &[test_support::s(&key), test_support::num(2.)],
        );
    }
    test_support::call(
        &mut e,
        SET_MOD_INI_SETTING,
        &[test_support::s(b"MCM/UI/Scale")],
    );
    FILES.with(|files| assert!(files.borrow().is_empty()));
}

#[test]
fn console_diagnostics_pass_percent_characters_as_data() {
    let mut e = test_support::engine();
    let tls = e.tls();
    e.mem.set_u8(tls + 0x268, 1);
    e.mem.set_u8(0x011d_ea2e, 1);
    e.register(0x0071_b160, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.register(0x0071_d0a0, |e, w| {
        assert_eq!(
            nvse::table::guest_text(e, w[1]),
            b"%s ERROR: Missing apName for %s"
        );
        assert_eq!(nvse::table::guest_text(e, e.mem.u32(w[2] + 4)), b"100%s");
        e.mem.set_u8(test_support::DATA + 0x9000, 1);
        Ret::default()
    });
    test_support::call(&mut e, GET_MOD_INI_SETTING, &[test_support::s(b"100%s")]);
    assert_eq!(e.mem.u8(test_support::DATA + 0x9000), 1);
}

/// A file that is not there reads as the `"0"` default.
#[test]
fn a_missing_file_reads_zero() {
    let mut e = test_support::engine();
    fresh();
    let (ok, value) = test_support::call(
        &mut e,
        super::GET_MOD_INI_SETTING,
        &[test_support::s(b"MCM/Messages/Nope")],
    );
    assert_eq!((ok, value), (1, 0.0));
}

/// A missing section or key answers handled with 0.0 (every error path of the DLL).
#[test]
fn missing_parts_answer_handled_zero() {
    let mut e = test_support::engine();
    fresh();
    for text in [&b"MCM"[..], &b"MCM/Messages"[..], &b""[..]] {
        let (ok, value) =
            test_support::call(&mut e, super::GET_MOD_INI_SETTING, &[test_support::s(text)]);
        assert_eq!((ok, value), (1, 0.0), "{:?}", String::from_utf8_lossy(text));
        let (ok, _) = test_support::call(
            &mut e,
            super::SET_MOD_INI_SETTING,
            &[test_support::s(text), test_support::num(1.0)],
        );
        assert_eq!(ok, 1, "{:?}", String::from_utf8_lossy(text));
    }
}

/// The delimiters `:`, `\` and `/` split the same way, and consecutive ones collapse.
#[test]
fn the_delimiters_split_alike() {
    let mut e = test_support::engine();
    fresh();
    for text in [
        &b"MCM/Messages/Initial"[..],
        &b"MCM:Messages:Initial"[..],
        &b"MCM\\Messages\\Initial"[..],
        &b"MCM//Messages//Initial"[..],
    ] {
        let (ok, value) =
            test_support::call(&mut e, super::GET_MOD_INI_SETTING, &[test_support::s(text)]);
        assert_eq!((ok, value), (1, 0.0), "{:?}", String::from_utf8_lossy(text));
    }
    // A written key comes back through the other delimiters.
    let (ok, _) = test_support::call(
        &mut e,
        super::SET_MOD_INI_SETTING,
        &[
            test_support::s(b"MCM\\Messages\\Initial"),
            test_support::num(2.0),
        ],
    );
    assert_eq!(ok, 1);
    let (_, value) = test_support::call(
        &mut e,
        super::GET_MOD_INI_SETTING,
        &[test_support::s(b"MCM:Messages:Initial")],
    );
    assert_eq!(value, 2.0);
}

/// The value is written with four decimals (`"%.4f"`): 1 lands as `1.0000`.
#[test]
fn the_value_is_written_with_four_decimals() {
    let mut e = test_support::engine();
    fresh();
    let (ok, _) = test_support::call(
        &mut e,
        super::SET_MOD_INI_SETTING,
        &[
            test_support::s(b"MCM/Messages/Initial"),
            test_support::num(1.0),
        ],
    );
    assert_eq!(ok, 1);
    let stored = mf::profile_string(&e, b"Data\\Config\\MCM.ini", b"Messages", b"Initial");
    assert_eq!(stored.as_deref(), Some(&b"1.0000"[..]));
}

/// A value that is not a number reads as 0.0 (`atof`); a leading number is taken, the rest
/// ignored.
#[test]
fn atof_takes_the_leading_number() {
    let mut e = test_support::engine();
    fresh();
    for (raw, want) in [
        ("[A]\r\nB=abc", 0.0),
        ("[A]\r\nB= 2.5x", 2.5),
        ("[A]\r\nB=-1e2", -100.0),
        ("[A]\r\nB=3.25abc", 3.25),
    ] {
        assert!(mf::write(&mut e, b"Data\\Config\\MCM.ini", raw.as_bytes()));
        let (_, value) = test_support::call(
            &mut e,
            super::GET_MOD_INI_SETTING,
            &[test_support::s(b"MCM/A/B")],
        );
        assert_eq!(value, want, "{raw}");
    }
}
