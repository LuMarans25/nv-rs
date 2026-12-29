//! A static two-mask atlas. Only the positions and tints change during play.
use super::geometry::MAX_KEYS;
use super::keys;
use super::{buttons, layout, Action, Button, Control::*, Feedback, Layout, COUNT, SLOTS};

const TILE: u32 = 192;
const W: u32 = TILE * 5;
const H: u32 = TILE * 4;
const KNOB: usize = COUNT;
const CROSS: usize = KNOB + 1;
// Two layers per button, knobs and cross, plus labels for L3, R3 and the custom keys.
pub(crate) const MAX_QUADS: usize = 2 * (SLOTS + 3) + 2 + MAX_KEYS;

// L3, R3 and custom buttons share the same full-resolution outline and label renderer.
const LABEL_CELL: u32 = TILE / 2;
const LABEL_COLUMNS: u32 = W / LABEL_CELL;
const L3_CELL: usize = keys::KEYS.len();
const R3_CELL: usize = L3_CELL + 1;
const FALLBACK_CELL: usize = R3_CELL + 1;
const LABEL_TOTAL: usize = FALLBACK_CELL + 1;
const LABEL_ROWS: u32 = (LABEL_TOTAL as u32).div_ceil(LABEL_COLUMNS);
const LABEL_START: u32 = H * 2;
pub(crate) const ATLAS_HEIGHT: u32 = LABEL_START + LABEL_ROWS * LABEL_CELL;

// A small stroked alphabet: the same weight and rounded terminals as the icons.
// Each pair of digits is a point in a 6 x 8 cell. Spaces lift the pen.
fn glyph(ch: char) -> &'static str {
    match ch {
        'A' => "083068 1555",
        'B' => "08004061634404 4465674808",
        'C' => "6140200206284867",
        'D' => "08004062664808",
        'E' => "60000868 0454",
        'F' => "600008 0454",
        'G' => "61402002062848666434",
        'H' => "0008 0464 6068",
        'I' => "0060 3038 0868",
        'J' => "206066482806",
        'K' => "0008 600468",
        'L' => "000868",
        'M' => "0800346068",
        'N' => "08006860",
        'O' => "204062664828060220",
        'P' => "08004061634404",
        'Q' => "204062664828060220 4668",
        'R' => "08004061634404 3468",
        'S' => "614020020324446566482807",
        'T' => "0060 3038",
        'U' => "000628486660",
        'V' => "003860",
        'W' => "0018345860",
        'X' => "0068 6008",
        'Y' => "003460 3438",
        'Z' => "00600868",
        '0' => "204062664828060220 0662",
        '1' => "123038 0868",
        '2' => "01204062630868",
        '3' => "005061634465675808 2444",
        '4' => "500565 5058",
        '5' => "600004446566482807",
        '6' => "5020020628486665442405",
        '7' => "006028",
        '8' => "204061634424030120 244465674828070524",
        '9' => "1848666240200203244463",
        '-' => "1454",
        '=' => "1353 1555",
        '[' => "5020 2028 2858",
        ']' => "1040 4048 4818",
        '\\' => "0068",
        ';' => "3233 3527",
        '\'' => "3032",
        ',' => "3628",
        '.' => "3738",
        '/' => "0860",
        '`' => "2042",
        '?' => "022040626335 3738",
        _ => "",
    }
}

/// Icon line segments, in logical units from the button centre.
type Line = [f32; 4];

const GLYPH_ADVANCE: f32 = 9.5;

fn glyph_lines(label: &str, size: f32) -> Vec<Line> {
    let count = label.len() as f32;
    let mut out = Vec::new();
    for (i, ch) in label.chars().enumerate() {
        let origin = GLYPH_ADVANCE * (i as f32 - (count - 1.) * 0.5);
        for path in glyph(ch).split_whitespace() {
            for p in path.as_bytes().windows(4).step_by(2) {
                let x = |v: u8| (origin + (v - b'0') as f32 - 3.) * size;
                let y = |v: u8| ((v - b'0') as f32 - 4.) * size;
                out.push([x(p[0]), y(p[1]), x(p[2]), y(p[3])]);
            }
        }
    }
    out
}

fn label(cell: usize) -> &'static str {
    match cell {
        L3_CELL => "L3",
        R3_CELL => "R3",
        FALLBACK_CELL => keys::FALLBACK_LABEL,
        _ => keys::KEYS[cell].label,
    }
}

// Half a tile at half the button radius preserves the original L3/R3 pixel density.
fn label_radius(cell: usize) -> f32 {
    if label(cell).len() <= 2 {
        10.
    } else {
        17.
    }
}

fn label_lines(text: &str) -> (Vec<Line>, f32) {
    // Only shrink when the label would exceed the available width. Never enlarge short keys.
    let width = (text.len() - 1) as f32 * GLYPH_ADVANCE + 6.;
    let fit = (30. / (width * 1.1)).min(1.);
    (glyph_lines(text, 1.1 * fit), 0.9 * fit)
}

fn lines(b: Button) -> Vec<Line> {
    let Some(control) = b.control() else {
        return Vec::new();
    };
    let (label, size) = match control {
        A => ("A", 1.8),
        B => ("B", 1.6),
        X => ("X", 1.6),
        Y => ("Y", 1.6),
        LB => ("LB", 1.25),
        RB => ("RB", 1.25),
        LT => ("LT", 1.25),
        RT => ("RT", 1.25),
        L3 | R3 => return Vec::new(),
        Start => return vec![[-7., -5., 7., -5.], [-7., 0., 7., 0.], [-7., 5., 7., 5.]],
        Back => {
            return vec![
                [-8., -2., 3., -2.],
                [3., -2., 3., 6.],
                [3., 6., -8., 6.],
                [-8., 6., -8., -2.],
                [-3., -6., 8., -6.],
                [8., -6., 8., 2.],
            ]
        }
        Up | Down | Left | Right => {
            let (dx, dy) = match control {
                Up => (0., -1.),
                Down => (0., 1.),
                Left => (-1., 0.),
                _ => (1., 0.),
            };
            return [-5., 5.]
                .map(|s| [dx * 3., dy * 3., -dx * 2. + dy * s, -dy * 2. - dx * s])
                .to_vec();
        }
        Move | Look => return Vec::new(),
    };
    glyph_lines(label, size)
}

fn stroke(x: f32, y: f32, [a, b, c, d]: Line) -> f32 {
    let (dx, dy) = (c - a, d - b);
    let t = (((x - a) * dx + (y - b) * dy) / (dx * dx + dy * dy)).clamp(0., 1.);
    (x - a - t * dx).hypot(y - b - t * dy)
}

fn tile(i: usize) -> (u32, u32) {
    (i as u32 % 5 * TILE, i as u32 / 5 * TILE)
}

fn label_cell(i: usize) -> (u32, u32) {
    (
        i as u32 % LABEL_COLUMNS * LABEL_CELL,
        LABEL_START + i as u32 / LABEL_COLUMNS * LABEL_CELL,
    )
}
fn extent(b: Button) -> f32 {
    b.half_width.max(b.half_height) + 1.
}
fn knob() -> Button {
    Button {
        action: Action::Control(Move),
        x: 0.,
        y: 0.,
        half_width: 17.,
        half_height: 17.,
        corner: 17.,
        unit: 1.,
    }
}

fn cross() -> Button {
    Button {
        half_width: 43.,
        half_height: 14.,
        corner: 6.,
        ..knob()
    }
}

pub(crate) fn image() -> (u32, u32, Vec<u8>) {
    let mut pixels = vec![0; (W * ATLAS_HEIGHT * 4) as usize];
    let cover = |distance: f32, px: f32| (0.5 - distance / px).clamp(0., 1.);
    // Always rasterize at unit size. Custom sizes are applied to the quads only.
    for (i, b) in buttons(&Layout::default(), 480., 360.)
        .into_iter()
        .take(COUNT)
        .chain([knob(), cross()])
        .enumerate()
    {
        let (u, v) = tile(i);
        let px = 2. * extent(b) / TILE as f32;
        let icon = lines(b);
        let stick = i < 2;
        let weight = match b.control() {
            Some(A | B | X | Y) => 1.15,
            Some(Up | Down | Left | Right) => 1.4,
            _ => 0.9,
        };
        for row in 0..TILE {
            let y = (row as f32 + 0.5) * px - extent(b);
            for col in 0..TILE {
                let x = (col as f32 + 0.5) * px - extent(b);
                let d = if i == CROSS {
                    b.distance(x, y).min(b.distance(y, x))
                } else {
                    b.distance(x, y)
                };
                let base = ((v + row) * W + u + col) as usize * 4 + 3;
                let rim = cover(d, px) - cover(d + 1.0, px);
                let mut ink = rim
                    * match b.control() {
                        Some(Up | Down | Left | Right) => 0.,
                        _ if stick => 0.5,
                        _ => 0.72,
                    };
                if stick && d > -6. && d < -2. && x.abs().min(y.abs()) < 1. {
                    ink = 0.95;
                }
                if i == KNOB {
                    ink = ink.max(cover(d + 3., px) * 0.34);
                }
                for &line in &icon {
                    ink = ink.max(cover(stroke(x, y, line) - weight, px));
                }
                pixels[base] = (255. * cover(d, px)) as u8;
                pixels[base + (W * H * 4) as usize] = (255. * ink) as u8;
            }
        }
    }
    for cell in 0..LABEL_TOTAL {
        let (u, v) = label_cell(cell);
        let radius = label_radius(cell);
        let px = 2. * radius / LABEL_CELL as f32;
        let (lines, weight) = label_lines(label(cell));
        for row in 0..LABEL_CELL {
            let y = (row as f32 + 0.5) * px - radius;
            for col in 0..LABEL_CELL {
                let x = (col as f32 + 0.5) * px - radius;
                let mut alpha: f32 = 0.;
                for &line in &lines {
                    alpha = alpha.max(cover(stroke(x, y, line) - weight, px));
                }
                let at = (((v + row) * W + u + col) * 4 + 3) as usize;
                pixels[at] = (255. * alpha) as u8;
            }
        }
    }
    (W, ATLAS_HEIGHT, pixels)
}

/// Coordinates for the shared alpha-mask pipeline. Draw plates before their ink.
pub(crate) fn quads(size: (u32, u32), menu: bool, feedback: Feedback) -> Vec<u8> {
    let (w, h) = (size.0 as f32, size.1 as f32);
    let mut bytes = Vec::with_capacity(MAX_QUADS * 48);
    static STRENGTH: std::sync::LazyLock<f32> = std::sync::LazyLock::new(|| {
        std::env::var("NV_ANDROID_TOUCH_OPACITY")
            .ok()
            .and_then(|s| s.parse::<u8>().ok())
            .filter(|&n| n <= 100)
            .unwrap_or(100) as f32
            / 100.
    });
    let opacity = if menu { 0.58 } else { 0.85 };
    layers(
        &layout(w, h),
        (w, h),
        menu,
        opacity,
        feedback,
        |[u, v, source], x, y, radius, mut colour| {
            // Include the pressed highlights and stick bases, not just idle ink.
            colour[3] *= *STRENGTH;
            let rect = [
                2. * (x - radius) / w - 1.,
                1. - 2. * (y + radius) / h,
                4. * radius / w,
                4. * radius / h,
            ];
            let uv = [
                u as f32 / W as f32,
                v as f32 / ATLAS_HEIGHT as f32,
                source as f32 / W as f32,
                source as f32 / ATLAS_HEIGHT as f32,
            ];
            for f in rect.into_iter().chain(uv).chain(colour) {
                bytes.extend(f.to_le_bytes());
            }
        },
    );
    bytes
}

/// The launcher draws these same atlas tiles on a Canvas, without loading wgpu.
pub(crate) fn layers(
    buttons: &[Button; SLOTS],
    (w, h): (f32, f32),
    menu: bool,
    opacity: f32,
    feedback: Feedback,
    mut emit: impl FnMut([u32; 3], f32, f32, f32, [f32; 4]),
) {
    let draw_tile = |emit: &mut dyn FnMut([u32; 3], f32, f32, f32, [f32; 4]),
                     i: usize,
                     layer: u32,
                     x: f32,
                     y: f32,
                     radius: f32,
                     colour: [f32; 4]| {
        let (u, v) = tile(i);
        emit([u, v + H * layer, TILE], x, y, radius, colour);
    };
    for layer in 0..2 {
        let plate = [0.075, 0.052, 0.029, 0.46 * opacity];
        let amber = [1., 0.82, 0.49, opacity];
        draw_tile(
            &mut emit,
            CROSS,
            layer,
            buttons[Up as usize].x,
            buttons[Left as usize].y,
            extent(cross()) * buttons[Up as usize].unit,
            if layer == 0 { plate } else { amber },
        );
        for (i, b) in buttons.iter().enumerate() {
            // Custom keys use the actual L3 plate and rim, not a smaller copy.
            let control = match b.action {
                Action::None => continue,
                Action::Key(_) => L3,
                Action::Control(control) => control,
            };
            let s = b.unit;
            let active = feedback.pressed & (1 << i) != 0;
            if control == Look && !menu {
                continue;
            }
            let mut x = b.x;
            let mut y = b.y;
            let stick = matches!(control, Move | Look);
            let mut offset = [0., 0.];
            if stick {
                if let Some([cx, cy, dx, dy]) = feedback.sticks[i] {
                    x = cx * w;
                    y = cy * h;
                    let travel = b.half_width - 17. * s;
                    offset = [dx * travel, -dy * travel];
                }
            }
            let colour = match (layer, active) {
                (0, true) => [0.87, 0.49, 0.11, 0.72],
                (0, false) if matches!(control, Up | Down | Left | Right) => continue,
                (0, false) => plate,
                (_, true) => [1., 0.96, 0.78, 1.],
                (_, false) => amber,
            };
            let radius = b.half_width.max(b.half_height) + s;
            let base = if stick && layer == 0 {
                [0.075, 0.052, 0.029, 0.25]
            } else {
                colour
            };
            draw_tile(&mut emit, control as usize, layer, x, y, radius, base);
            if layer == 1 && matches!(control, L3 | R3) {
                let cell = match b.action {
                    Action::Key(code) => keys::index(code).unwrap_or(FALLBACK_CELL),
                    Action::Control(R3) => R3_CELL,
                    _ => L3_CELL,
                };
                let (u, v) = label_cell(cell);
                emit([u, v, LABEL_CELL], x, y, label_radius(cell) * s, colour);
            }
            if stick {
                draw_tile(
                    &mut emit,
                    KNOB,
                    layer,
                    x + offset[0],
                    y + offset[1],
                    extent(knob()) * s,
                    colour,
                );
            }
        }
    }
}

#[test]
fn full_key_layout_fits_the_overlay_buffers() {
    let saved = ";".repeat(super::geometry::GROUPS) + &"0.5,0.5,1,32;".repeat(MAX_KEYS);
    let buttons = super::buttons_of(&saved, 480., 360.);
    let mut draws = 0;
    layers(
        &buttons,
        (480., 360.),
        true,
        1.,
        Feedback {
            pressed: u32::MAX,
            ..Default::default()
        },
        |_, _, _, _, _| draws += 1,
    );
    assert_eq!(draws, MAX_QUADS);
}

#[test]
fn atlas_and_draws_fit_the_overlay_buffers() {
    let (w, h, bytes) = image();
    assert_eq!(bytes.len(), (w * h * 4) as usize);
    for i in 0..=CROSS {
        let (u, v) = tile(i);
        for layer in [0, H] {
            assert!((v..v + TILE).any(
                |y| (u..u + TILE).any(|x| bytes[(((y + layer) * w + x) * 4 + 3) as usize] > 0)
            ));
        }
    }
    for cell in 0..LABEL_TOTAL {
        let (u, v) = label_cell(cell);
        assert!((v..v + LABEL_CELL)
            .any(|y| (u..u + LABEL_CELL).any(|x| bytes[((y * w + x) * 4 + 3) as usize] > 0)));
    }
    // A single letter must have the same cap height and vertical alignment as L3/R3.
    let ink_rows = |cell| {
        let (u, v) = label_cell(cell);
        (0..LABEL_CELL)
            .filter(|&y| {
                (u..u + LABEL_CELL).any(|x| bytes[(((y + v) * w + x) * 4 + 3) as usize] > 0)
            })
            .collect::<Vec<_>>()
    };
    for (cell, key) in keys::KEYS.iter().enumerate() {
        if key.label.len() == 1 && key.label.as_bytes()[0].is_ascii_uppercase() {
            assert_eq!(label_radius(cell), label_radius(L3_CELL));
            assert_eq!(ink_rows(cell), ink_rows(L3_CELL), "{}", key.label);
        }
    }
    for menu in [true, false] {
        let data = quads(
            (2772, 1280),
            menu,
            Feedback {
                pressed: u32::MAX,
                ..Default::default()
            },
        );
        assert!(data.len() <= 48 * MAX_QUADS);
        assert_eq!(
            data.len(),
            48 * (2 * (COUNT + 3) + 2 - if menu { 0 } else { 4 })
        );
    }
}
