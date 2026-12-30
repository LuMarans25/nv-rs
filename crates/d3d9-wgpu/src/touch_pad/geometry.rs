//! Shared with the lightweight Android settings library. A D-pad is one editable group.

pub const GROUPS: usize = 15;
pub const MAX_KEYS: usize = 12;
pub const HIT_PADDING: f32 = 6.;
// L3, R3 and custom keys use the same plate, in logical units at 100%.
const fn key_plate(x: f32, y: f32) -> (f32, f32, f32, f32, f32) {
    (x, y, 19., 14., 10.)
}

/// The double-tap gesture is handled before pad input. Reserve its entire rectangle.
pub fn console_zone(width: f32, height: f32) -> [f32; 4] {
    let s = scale(width, height);
    let centre = width * 0.5;
    [centre - 24. * s, 12. * s, centre + 24. * s, 56. * s]
}

#[derive(Clone, Copy, Debug)]
pub struct Group {
    pub x: f32,
    pub y: f32,
    pub half_width: f32,
    pub half_height: f32,
    pub corner: f32,
    pub unit: f32,
}

pub fn scale(width: f32, height: f32) -> f32 {
    (height / 360.0).min(width / 480.0)
}

/// v1: one optional normalized centre and size multiplier per group. Empty entries
/// retain the preset's edge anchors, even when the surface aspect ratio changes.
/// Extra semicolon entries are custom key buttons: x, y, scale, DirectInput key code.
#[derive(Default)]
pub struct Layout {
    groups: [Option<[f32; 3]>; GROUPS],
    keys: [Option<KeyEdit>; MAX_KEYS],
}

#[derive(Clone, Copy, Debug)]
struct KeyEdit {
    x: f32,
    y: f32,
    scale: f32,
    code: u8,
}

#[derive(Clone, Copy, Debug)]
pub struct PlacedKey {
    pub group: Group,
    pub code: u8,
}

impl Layout {
    pub fn parse(text: &str) -> Self {
        let mut layout = Self::default();
        let mut entries = text.split(';');
        for slot in &mut layout.groups {
            let mut fields = entries
                .next()
                .unwrap_or("")
                .split(',')
                .map(str::parse::<f32>);
            if let (Some(Ok(x)), Some(Ok(y)), Some(Ok(k)), None) =
                (fields.next(), fields.next(), fields.next(), fields.next())
            {
                if (0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y) && (0.6..=1.8).contains(&k)
                {
                    *slot = Some([x, y, k]);
                }
            }
        }
        for slot in &mut layout.keys {
            *slot = entries.next().and_then(parse_key);
        }
        layout
    }

    pub fn groups(&self, width: f32, height: f32) -> [Group; GROUPS] {
        let s = scale(width, height);
        let w = width / s;
        let h = height / s;
        // Order is the saved layout format and TouchLayoutActivity's preview order.
        let preset = [
            (81., h - 75., 43., 43., 43.),       // Move
            (w - 143., h - 67., 40., 40., 40.),  // Look (menu only)
            (w - 69., h - 89., 21., 21., 21.),   // A
            (w - 30., h - 129., 18., 18., 18.),  // B
            (w - 108., h - 129., 18., 18., 18.), // X
            (w - 69., h - 169., 18., 18., 18.),  // Y
            (68., h - 178., 43., 43., 6.),       // D-pad
            (51., 77., 26., 15., 8.),            // LB
            (w - 51., 77., 26., 15., 8.),        // RB
            (119., 55., 26., 15., 8.),           // LT
            (w - 119., 55., 26., 15., 8.),       // RT
            key_plate(157., h - 35.),            // L3
            key_plate(w - 49., h - 35.),         // R3
            (w * 0.5 - 60., 34., 21., 13., 7.),  // Back
            (w * 0.5 + 60., 34., 21., 13., 7.),  // Start
        ];
        std::array::from_fn(|i| placed(self.groups[i], preset[i], width, height))
    }

    pub fn keys(&self, width: f32, height: f32) -> [Option<PlacedKey>; MAX_KEYS] {
        std::array::from_fn(|i| {
            self.keys[i].map(|key| PlacedKey {
                group: placed(
                    Some([key.x, key.y, key.scale]),
                    key_plate(0., 0.),
                    width,
                    height,
                ),
                code: key.code,
            })
        })
    }
}

fn parse_key(text: &str) -> Option<KeyEdit> {
    let mut fields = text.split(',');
    let mut coordinate = || fields.next()?.parse::<f32>().ok();
    let x = coordinate()?;
    let y = coordinate()?;
    let scale = coordinate()?;
    let code = fields.next()?.parse::<u16>().ok()?;
    if fields.next().is_some()
        || !(0.0..=1.0).contains(&x)
        || !(0.0..=1.0).contains(&y)
        || !(0.6..=1.8).contains(&scale)
        || code > 255
    {
        return None;
    }
    Some(KeyEdit {
        x,
        y,
        scale,
        code: code as u8,
    })
}

fn placed(
    edit: Option<[f32; 3]>,
    (preset_x, preset_y, a, b, r): (f32, f32, f32, f32, f32),
    width: f32,
    height: f32,
) -> Group {
    let s = scale(width, height);
    let (x, y, unit) = match edit {
        None => (preset_x * s, preset_y * s, s),
        Some([x, y, k]) => {
            let u = k * s;
            let inset = |v: f32, span: f32, radius: f32| {
                let edge = radius * u + 4. * s;
                (v * span).clamp(edge, span - edge)
            };
            let mut x = inset(x, width, a);
            let mut y = inset(y, height, b);
            // Snap the full button (including its touch padding) clear of the
            // console even for old layouts or when the aspect ratio changes.
            let [left, _, right, bottom] = console_zone(width, height);
            let gap = (HIT_PADDING + 4.) * s;
            let left = left - a * u - gap;
            let right = right + a * u + gap;
            let below = bottom + b * u + gap;
            if x > left && x < right && y < below {
                let side = if x < width * 0.5 { left } else { right };
                if (side - x).abs() < below - y {
                    x = side;
                } else {
                    y = below;
                }
            }
            (x, y, u)
        }
    };
    Group {
        x,
        y,
        half_width: a * unit,
        half_height: b * unit,
        corner: r * unit,
        unit,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preset_and_custom_controls_leave_the_console_clear_including_hit_padding() {
        let saved = ["0.49,0.07,1.8", "0.51,0.07,1.8", "0.5,0.15,1.5"];
        for (w, h) in [(480., 360.), (2772., 1280.), (1920., 1080.)] {
            let [left, _, right, bottom] = console_zone(w, h);
            let pad = HIT_PADDING * scale(w, h);
            let preset = Layout::default().groups(w, h);
            assert!(preset[13].x + preset[13].half_width + pad < left);
            assert!(preset[14].x - preset[14].half_width - pad > right);
            for entry in saved {
                for g in Layout::parse(&[entry; GROUPS].join(";")).groups(w, h) {
                    assert!(
                        g.x + g.half_width + pad < left
                            || g.x - g.half_width - pad > right
                            || g.y - g.half_height - pad > bottom
                    );
                }
            }
        }
    }

    #[test]
    fn custom_key_entries_parse_and_stay_on_screen_and_clear_the_console() {
        let saved = format!(
            "{};0.5,0.07,1.8,49;0.4,0.5,2,48;0.3,0.4,0.5,59;0.7,0.6,1,300",
            ";".repeat(14)
        );
        let layout = Layout::parse(&saved);
        let keys = layout.keys(480., 360.);
        let first = keys[0].expect("N key");
        assert_eq!(first.code, 49);
        assert!(keys[1].is_none());
        assert!(keys[2].is_none());
        assert!(keys[3].is_none());
        for size in [(480., 360.), (2772., 1280.), (1920., 1080.)] {
            let (w, h) = size;
            let [left, _, right, bottom] = console_zone(w, h);
            let pad = HIT_PADDING * scale(w, h);
            for key in Layout::parse(&saved).keys(w, h).into_iter().flatten() {
                let g = key.group;
                assert!(g.x - g.half_width >= 0. && g.x + g.half_width <= w);
                assert!(g.y - g.half_height >= 0. && g.y + g.half_height <= h);
                assert!(
                    g.x + g.half_width + pad < left
                        || g.x - g.half_width - pad > right
                        || g.y - g.half_height - pad > bottom
                );
            }
        }
    }

    #[test]
    fn edits_scale_and_clamp_without_moving_untouched_controls() {
        let custom = Layout::parse("NaN,0,1;0,1,1.8;0.4,0.4,1.5;0,1,100");
        for (w, h) in [(780., 360.), (1920., 1080.), (480., 360.)] {
            let groups = custom.groups(w, h);
            let stock = Layout::default().groups(w, h);
            assert_eq!(groups[0].x, stock[0].x);
            assert!(groups[1].x > groups[1].half_width);
            assert!(groups[1].y + groups[1].half_height < h);
            assert_eq!(groups[2].x, w * 0.4);
            assert_eq!(groups[2].unit, stock[2].unit * 1.5);
            assert_eq!(groups[2].corner, groups[2].half_width);
            assert_eq!(groups[2].half_width, stock[2].half_width * 1.5);
            assert_eq!(groups[3].x, stock[3].x);
        }
    }
}
