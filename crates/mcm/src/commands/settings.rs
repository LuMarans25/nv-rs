//! Numeric and formatted settings share the same target selection. Format once per
//! script invocation, but resolve the live trait for each write.
use super::{menu, paths::menu_path};
use engine_core::prelude::*;
use nvse::commands::{string::format_string_args_at, ui::legacy, Read};
use nvse::{handled, CommandArgs};

pub(super) fn get(e: &mut Engine, w: &[u32]) -> Ret {
    let args = CommandArgs::new(w);
    let input = Read::of(e, &args);
    let result = if input.ok && input.args.len() >= 3 {
        let path = menu_path(
            input.int(0, 0) as i32,
            input.int(1, 0) as i32,
            &input.text(2),
        );
        menu::number(e, &path)
    } else {
        0.0
    };
    args.set_result(e, result);
    handled(true)
}

/// Avoid enumerating billions of absent rows for an extreme signed range. Zero
/// addresses the group itself; submenu numbering starts again at one after Mod23.
fn sparse_index(group: i32, name: &[u8]) -> Option<i32> {
    let prefix = match group {
        1 => "Option",
        3 => "Item",
        5 if name.get(..3)?.eq_ignore_ascii_case(b"Mod") => "Mod",
        5 => "SubMenu",
        _ => return None,
    };
    if !name
        .get(..prefix.len())?
        .eq_ignore_ascii_case(prefix.as_bytes())
    {
        return None;
    }
    let digits = std::str::from_utf8(&name[prefix.len()..]).ok()?;
    let n: i32 = digits.parse().ok()?;
    if n == 0 || n.to_string() != digits {
        return None;
    }
    match prefix {
        "Mod" if n > 23 => None,
        "SubMenu" => n.checked_add(23).filter(|_| n > 0),
        _ => Some(n),
    }
}

fn visit(e: &mut Engine, group: i32, low: i32, high: i32, mut write: impl FnMut(&mut Engine, i32)) {
    if high < low {
        return;
    }
    if high.abs_diff(low) < 1024 {
        for row in (low..=high).rev() {
            write(e, row);
        }
    } else if matches!(group, 1 | 3 | 5) {
        let names = legacy::child_names(e, &menu_path(group, 0, b""));
        let mut rows = vec![0];
        rows.extend(names.iter().filter_map(|name| sparse_index(group, name)));
        rows.sort_unstable();
        rows.dedup();
        for row in rows.into_iter().rev().filter(|n| (low..=high).contains(n)) {
            write(e, row);
        }
    } else {
        // Every index targets the same trait for an unnumbered group.
        write(e, high);
    }
}

pub(super) fn set<const MASS: bool, const TEXT: bool>(e: &mut Engine, w: &[u32]) -> Ret {
    let args = CommandArgs::new(w);
    args.set_result(e, 0.0);
    let pos = if MASS { 4 } else { 3 };
    let (input, label) = if TEXT {
        let fmt = format_string_args_at(e, &args, pos as u32, pos as u32 + 21);
        (
            Read {
                ok: fmt.ok,
                args: fmt.leading,
            },
            Some(fmt.text),
        )
    } else {
        (Read::of(e, &args), None)
    };
    if !input.ok || input.args.len() < pos {
        return handled(true);
    }
    let group = input.int(0, 0) as i32;
    let low = input.int(1, 0) as i32;
    let high = if MASS { input.int(2, 0) as i32 } else { low };
    let key = input.text(pos - 1);
    visit(e, group, low, high, |e, row| {
        let path = menu_path(group, row, &key);
        match &label {
            Some(text) => menu::write_text(e, &path, text),
            None => menu::write_number(e, &path, input.float(pos, 0.0)),
        }
    });
    handled(true)
}
