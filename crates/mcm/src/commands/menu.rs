//! Resolve each access against the current StartMenu. A setter may invalidate a tile.

use engine_core::prelude::*;
use nvse::commands::ui::{legacy::value, set_float, set_string, value_num};

pub(super) fn number(e: &mut Engine, path: &[u8]) -> f64 {
    value(e, path).map_or(0.0, |v| f64::from(value_num(e, v)))
}

pub(super) fn write_number(e: &mut Engine, path: &[u8], n: f32) {
    if let Some(v) = value(e, path) {
        set_float(e, v, n);
    }
}

pub(super) fn write_text(e: &mut Engine, path: &[u8], text: &[u8]) {
    if let Some(v) = value(e, path) {
        set_string(e, v, text);
    }
}
