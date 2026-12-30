//! The INI commands: `GetModINISetting` (`GetModINI`, `0x21C0`) and `SetModINISetting`
//! (`SetModINI`, `0x21C1`), over the mod's file in `Data\Config\<file>.ini`.
//!
//! Translated from `MCM.dll` (`0x10004eb0`'s parser, `0x10005980`'s get, `0x10005da0`'s set):
//! the string argument is split by `strtok` on `/`, `:` and `\` into file, section and key
//! (consecutive delimiters collapse, further tokens are ignored); the file lives at
//! `Data\Config\<file>.ini`; the get reads with a `"0"` default and `atof`, the set writes the
//! value as `"%.4f"`. Every error path (bad extraction, missing section or key) answers handled
//! with the result 0.0, printing one line naming what is missing.

use engine_core::prelude::*;
use nvse::{
    commands::{console_print, double_words, is_console_mode, Read},
    handled, CommandArgs,
};

/// The file the two commands work in: `Data\Config\<file>.ini`.
fn ini_name(file: &[u8]) -> Vec<u8> {
    let mut name = b"Data\\Config\\".to_vec();
    name.extend_from_slice(file);
    name.extend_from_slice(b".ini");
    name
}

/// What the parser is missing, with the parts it did find (for the error line).
enum Missing {
    Section,
    Key(Vec<u8>),
}

/// The argument as the DLL's parser splits it (`strtok` on `/:\\`): file, section, key.
/// `Err` with what is missing and the parts found so far, for the error line.
type Split<'a> = Result<(&'a [u8], &'a [u8], &'a [u8]), (Missing, &'a [u8])>;

fn split(text: &[u8]) -> Split<'_> {
    let mut tokens = text
        .split(|b| matches!(b, b'/' | b':' | b'\\'))
        .filter(|t| !t.is_empty());
    let file = tokens.next().ok_or((Missing::Section, &[] as &[u8]))?;
    match tokens.next() {
        None => Err((Missing::Section, file)),
        Some(section) => match tokens.next() {
            None => Err((Missing::Key(section.to_vec()), file)),
            Some(key) => Ok((file, section, key)),
        },
    }
}

/// CRT `atof`: skips leading spaces, takes the longest leading number (sign, digits, one dot,
/// an exponent), `0.0` when there is no number.
fn atof(text: &[u8]) -> f64 {
    let mut i = 0;
    while i < text.len() && text[i].is_ascii_whitespace() {
        i += 1;
    }
    let start = i;
    if i < text.len() && matches!(text[i], b'+' | b'-') {
        i += 1;
    }
    let mut digits = 0;
    while i < text.len() && text[i].is_ascii_digit() {
        i += 1;
        digits += 1;
    }
    if i < text.len() && text[i] == b'.' {
        i += 1;
        while i < text.len() && text[i].is_ascii_digit() {
            i += 1;
            digits += 1;
        }
    }
    if digits == 0 {
        return 0.0;
    }
    if i < text.len() && matches!(text[i], b'e' | b'E') {
        let mut j = i + 1;
        if j < text.len() && matches!(text[j], b'+' | b'-') {
            j += 1;
        }
        let mut exp = 0;
        while j < text.len() && text[j].is_ascii_digit() {
            j += 1;
            exp += 1;
        }
        if exp > 0 {
            i = j;
        }
    }
    String::from_utf8_lossy(&text[start..i]).parse().unwrap_or(0.0)
}

/// One line for the console, in console mode only (as every caller of `console_print` here).
fn note(e: &mut Engine, format: &str, words: &[u32]) {
    if is_console_mode(e) {
        console_print(e, format, words);
    }
}

/// The label of the running command in the DLL's lines: `"SetConfig"` for the set, else
/// `"GetConfig"`.
fn label(set: bool) -> &'static str {
    if set {
        "SetConfig"
    } else {
        "GetConfig"
    }
}

/// The parser's error line: `"%s ERROR: Missing apName for %s"` when the section is missing,
/// `"%s ERROR: Missing keyName for %s.ini [%s]"` when the key is.
fn missing_note(e: &mut Engine, set: bool, missing: Missing, file: &[u8]) {
    match missing {
        Missing::Section => {
            let format = format!(
                "{} ERROR: Missing apName for {}",
                label(set),
                String::from_utf8_lossy(file)
            );
            let words = [nvse::table::guest_str(e, file)];
            note(e, &format, &words);
        }
        Missing::Key(section) => {
            let format = format!(
                "{} ERROR: Missing keyName for {}.ini [{}]",
                label(set),
                String::from_utf8_lossy(file),
                String::from_utf8_lossy(&section)
            );
            let words = [nvse::table::guest_str(e, file), nvse::table::guest_str(e, &section)];
            note(e, &format, &words);
        }
    }
}

/// `GetModINISetting` (`GetModINI`), `0x21C0`: the setting as a float (the `"0"` default when
/// the file, the section or the key is not there), the echo
/// `"GetConfig %s.ini -> [%s] %s=%.4f"` in console mode; every error path answers handled
/// with 0.0.
pub fn get_mod_ini_setting(e: &mut Engine, w: &[u32]) -> Ret {
    let args = CommandArgs::new(w);
    let read = Read::of(e, &args);
    let mut value = 0.0;
    if read.ok {
        match split(&read.text(0)) {
            Ok((file, section, key)) => {
                let name = ini_name(file);
                let raw = engine_core::mod_files::profile_string(e, &name, section, key)
                    .unwrap_or_else(|| b"0".to_vec());
                value = atof(&raw);
                if is_console_mode(e) {
                    let format = "GetConfig %s.ini -> [%s] %s=%.4f".to_string();
                    let mut words = vec![
                        nvse::table::guest_str(e, file),
                        nvse::table::guest_str(e, section),
                        nvse::table::guest_str(e, key),
                    ];
                    words.extend_from_slice(&double_words(value));
                    note(e, &format, &words);
                }
            }
            Err((missing, file)) => {
                missing_note(e, false, missing, file);
            }
        }
    }
    args.set_result(e, value);
    handled(true)
}

/// `SetModINISetting` (`SetModINI`), `0x21C1`: the value written as `"%.4f"` into
/// `Data\Config\<file>.ini` (the file made empty when it is not there), the echo
/// `"SetConfig %s.ini -> [%s] %s=%.4f"` in console mode.
pub fn set_mod_ini_setting(e: &mut Engine, w: &[u32]) -> Ret {
    let args = CommandArgs::new(w);
    let read = Read::of(e, &args);
    let value = read.float(1, 0.0);
    if read.ok {
        match split(&read.text(0)) {
            Ok((file, section, key)) => {
                let name = ini_name(file);
                let text = format!("{:.4}", value);
                // The DLL does not check the write's answer: the echo comes either way.
                let _ = engine_core::mod_files::write_profile_string(
                    e,
                    &name,
                    section,
                    key,
                    text.as_bytes(),
                );
                if is_console_mode(e) {
                    let format = "SetConfig %s.ini -> [%s] %s=%.4f".to_string();
                    let mut words = vec![
                        nvse::table::guest_str(e, file),
                        nvse::table::guest_str(e, section),
                        nvse::table::guest_str(e, key),
                    ];
                    words.extend_from_slice(&double_words(f64::from(value)));
                    note(e, &format, &words);
                }
            }
            Err((missing, file)) => {
                missing_note(e, true, missing, file);
            }
        }
    }
    args.set_result(e, 0.0);
    handled(true)
}
