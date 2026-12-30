//! Older NVSE path semantics for built-ins such as MCM 1.5. Keep these out of the
//! current xNVSE opcodes: e.g. `//` is a separator here and `*text` is literal.

use super::*;

fn trait_id(e: &mut Engine, name: &[u8]) -> u32 {
    with_text(e, name, |e, ptr| {
        e.call(TRAIT_NAME_TO_ID, &args![ptr]).u32()
    })
}

fn root(e: &mut Engine, name: &[u8]) -> Option<u32> {
    let symbol = [b"&", name, b";"].concat();
    let index = trait_id(e, &symbol).checked_sub(MENU_MIN)?;
    let count = u32::from(e.mem.u16(TILE_MENU_ARRAY + 6));
    let array = e.mem.u32(TILE_MENU_ARRAY);
    if index >= count || index >= 84 || array == 0 {
        return None;
    }
    let tile = e.mem.u32(array + index * 4);
    (tile != 0).then_some(tile)
}

fn child(e: &mut Engine, tile: u32, spec: &[u8]) -> Option<u32> {
    let (name, index) = child_spec(spec)?;
    let mut skip = u32::try_from(index).ok()?;
    let found = find_old_child(e, tile, |e, candidate| {
        if name != b"*" && !tile_name(e, candidate).eq_ignore_ascii_case(name) {
            return false;
        }
        if skip == 0 {
            return true;
        }
        skip -= 1;
        false
    });
    (found != 0).then_some(found)
}

/// Snapshot names, not guest pointers, for plugins that apply a change to a sparse list.
pub fn child_names(e: &mut Engine, path: &[u8]) -> Vec<Vec<u8>> {
    let mut names = Vec::new();
    if path.len() >= 16 * 1024 || path.contains(&0) {
        return names;
    }
    let mut parts = path
        .split(|b| matches!(b, b'/' | b'\\'))
        .filter(|part| !part.is_empty());
    let Some(mut tile) = parts.next().and_then(|name| root(e, name)) else {
        return names;
    };
    for spec in parts {
        let Some(next) = child(e, tile, spec) else {
            return names;
        };
        tile = next;
    }
    find_old_child(e, tile, |e, candidate| {
        names.push(tile_name(e, candidate));
        false
    });
    names
}

/// Resolve an existing trait, never a tile. The result is a guest value address;
/// resolve again after a menu closes or a setter propagates a change.
pub fn value(e: &mut Engine, path: &[u8]) -> Option<u32> {
    if path.len() >= 16 * 1024 || path.contains(&0) {
        return None;
    }
    let mut parts = path
        .split(|b| matches!(b, b'/' | b'\\'))
        .filter(|part| !part.is_empty());
    let mut tile = root(e, parts.next()?)?;
    let key = parts.next_back()?;
    for spec in parts {
        tile = child(e, tile, spec)?;
    }
    if child(e, tile, key).is_some() {
        return None;
    }
    // Legacy lookup accepts unsorted arrays and takes the first matching trait.
    let data = e.mem.u32(tile + VALUES);
    if data == 0 {
        return None;
    }
    let id = trait_id(e, key);
    let count = e.mem.u32(tile + VALUE_COUNT).min(MAX_CHILDREN);
    (0..count)
        .map(|i| e.mem.u32(data + i * 4))
        .find(|&v| v != 0 && e.mem.u32(v) == id)
}
