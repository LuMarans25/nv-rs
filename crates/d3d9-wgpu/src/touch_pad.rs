//! Android touch controls. The renderer and hit test use the same landscape coordinates.

#[path = "touch_pad/geometry.rs"]
pub(crate) mod geometry;
#[cfg(any(target_os = "android", test))]
#[path = "touch_pad/keys.rs"]
pub(crate) mod keys;
pub use geometry::{console_zone, scale, MAX_KEYS};
use geometry::{Group, Layout};
use std::sync::atomic::{AtomicBool, Ordering};

#[cfg(target_os = "android")]
static VISIBLE: AtomicBool = AtomicBool::new(false);
// Until the interface manager exists, leave the screen available for taps.
static MENU: AtomicBool = AtomicBool::new(true);

#[cfg(target_os = "android")]
pub fn set_visible(on: bool) {
    VISIBLE.store(on, Ordering::Relaxed);
}

#[cfg(target_os = "android")]
pub(crate) fn visible() -> bool {
    VISIBLE.load(Ordering::Relaxed)
}

pub fn set_menu(menu: bool) {
    MENU.store(menu, Ordering::Relaxed);
}

pub fn menu() -> bool {
    MENU.load(Ordering::Relaxed)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum Control {
    Move,
    Look,
    A,
    B,
    X,
    Y,
    Up,
    Down,
    Left,
    Right,
    LB,
    RB,
    LT,
    RT,
    L3,
    R3,
    Back,
    Start,
}

pub const COUNT: usize = Control::Start as usize + 1;
pub const SLOTS: usize = COUNT + MAX_KEYS;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Control(Control),
    Key(u8),
    None,
}

#[derive(Clone, Copy, Debug)]
pub struct Button {
    pub action: Action,
    pub x: f32,
    pub y: f32,
    pub half_width: f32,
    pub half_height: f32,
    corner: f32,
    unit: f32,
}

impl Button {
    // Signed distance to a rounded rectangle (including a circle).
    fn distance(self, x: f32, y: f32) -> f32 {
        let dx = x.abs() - self.half_width + self.corner;
        let dy = y.abs() - self.half_height + self.corner;
        dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - self.corner
    }

    pub fn control(self) -> Option<Control> {
        match self.action {
            Action::Control(control) => Some(control),
            _ => None,
        }
    }

    pub fn key(self) -> Option<u8> {
        match self.action {
            Action::Key(code) => Some(code),
            _ => None,
        }
    }
}

pub(crate) fn buttons(from: &Layout, width: f32, height: f32) -> [Button; SLOTS] {
    use Control::*;
    let [mv, look, a, b, x, y, d, lb, rb, lt, rt, l3, r3, back, start] = from.groups(width, height);
    let button = |control, g: Group| Button {
        action: Action::Control(control),
        x: g.x,
        y: g.y,
        half_width: g.half_width,
        half_height: g.half_height,
        corner: g.corner,
        unit: g.unit,
    };
    let arm = |control, dx: f32, dy: f32| Button {
        action: Action::Control(control),
        x: d.x + dx * d.unit,
        y: d.y + dy * d.unit,
        half_width: 13.5 * d.unit,
        half_height: 13.5 * d.unit,
        corner: 4. * d.unit,
        unit: d.unit,
    };
    let base = [
        button(Move, mv),
        button(Look, look),
        button(A, a),
        button(B, b),
        button(X, x),
        button(Y, y),
        arm(Up, 0., -29.),
        arm(Down, 0., 29.),
        arm(Left, -29., 0.),
        arm(Right, 29., 0.),
        button(LB, lb),
        button(RB, rb),
        button(LT, lt),
        button(RT, rt),
        button(L3, l3),
        button(R3, r3),
        button(Back, back),
        button(Start, start),
    ];
    let keys = from.keys(width, height);
    std::array::from_fn(|i| {
        if i < COUNT {
            return base[i];
        }
        match keys[i - COUNT] {
            Some(key) => Button {
                action: Action::Key(key.code),
                x: key.group.x,
                y: key.group.y,
                half_width: key.group.half_width,
                half_height: key.group.half_height,
                corner: key.group.corner,
                unit: key.group.unit,
            },
            None => Button {
                action: Action::None,
                x: 0.,
                y: 0.,
                half_width: 0.,
                half_height: 0.,
                corner: 0.,
                unit: 0.,
            },
        }
    })
}

/// Builds the buttons for a saved layout string (used by layout tests and preview).
pub fn buttons_of(text: &str, width: f32, height: f32) -> [Button; SLOTS] {
    buttons(&Layout::parse(text), width, height)
}

pub fn layout(width: f32, height: f32) -> [Button; SLOTS] {
    static CONFIG: std::sync::LazyLock<Layout> = std::sync::LazyLock::new(|| {
        #[cfg(target_os = "android")]
        if let Ok(saved) = std::env::var("NV_ANDROID_TOUCH_LAYOUT") {
            return Layout::parse(&saved);
        }
        Layout::default()
    });
    buttons(&CONFIG, width, height)
}

/// The nearest padded button wins over a gesture, even at the edge of its artwork.
/// Returns the slot in [`layout`] (built-in controls first, then custom key buttons).
pub fn hit(size: (u32, u32), x: f32, y: f32, menu: bool) -> Option<usize> {
    let (w, h) = (size.0 as f32, size.1 as f32);
    hit_buttons(&layout(w, h), w, h, x, y, menu)
}

pub fn hit_buttons(
    buttons: &[Button; SLOTS],
    w: f32,
    h: f32,
    x: f32,
    y: f32,
    menu: bool,
) -> Option<usize> {
    use Control::*;
    let s = scale(w, h);
    // A sliding thumb can change direction through the cross without lifting.
    let up = buttons[Up as usize];
    let dx = (x - up.x) / up.unit;
    let dy = (y - buttons[Left as usize].y) / up.unit;
    if (3.0..=16.0).contains(&dx.abs().max(dy.abs())) {
        return Some(if dx.abs() > dy.abs() {
            if dx < 0. {
                Left as usize
            } else {
                Right as usize
            }
        } else if dy < 0. {
            Up as usize
        } else {
            Down as usize
        });
    }
    let mut closest = None;
    let mut best = geometry::HIT_PADDING * s;
    for (i, b) in buttons.iter().enumerate() {
        if b.action == Action::None || (!menu && matches!(b.control(), Some(Move | Look))) {
            continue;
        }
        let d = b.distance(x - b.x, y - b.y);
        if d < best {
            best = d;
            closest = Some(i);
        }
    }
    if menu || closest.is_some() {
        return closest;
    }
    let stick = buttons[Move as usize];
    if (x < w * 0.42 && y > h - 143.0 * s) || stick.distance(x - stick.x, y - stick.y) <= 0. {
        Some(Move as usize)
    } else if x >= w * 0.5 {
        Some(Look as usize)
    } else {
        None
    }
}

/// One small snapshot shared between the Android event thread and presentation.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Feedback {
    pub pressed: u32,
    /// Normalized centre and stick deflection, so render and input resolutions can differ.
    pub sticks: [Option<[f32; 4]>; 2],
}

#[cfg(target_os = "android")]
pub(crate) static FEEDBACK: std::sync::Mutex<Feedback> = std::sync::Mutex::new(Feedback {
    pressed: 0,
    sticks: [None; 2],
});

#[cfg(target_os = "android")]
pub fn update(feedback: Feedback) {
    *FEEDBACK.lock().unwrap() = feedback;
}

#[cfg(any(target_os = "android", test))]
#[path = "touch_pad/artwork.rs"]
pub(crate) mod artwork;
#[cfg(target_os = "android")]
pub(crate) use artwork::{image, quads, MAX_QUADS};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moved_controls_and_cross_use_their_drawn_positions() {
        let layout = Layout::parse("0.6,0.6,1;;;;;;0.3,0.4,1.5;;;;;0.8,0.5,1.5");
        let buttons = buttons(&layout, 800., 360.);
        for menu in [true, false] {
            let hit = |x, y| hit_buttons(&buttons, 800., 360., x, y, menu);
            assert_eq!(hit(480., 216.), Some(Control::Move as usize));
            assert_eq!(hit(640., 180.), Some(Control::L3 as usize));
            assert_eq!(hit(666., 180.), Some(Control::L3 as usize));
            assert_eq!(hit(240., 134.), Some(Control::Up as usize));
            assert_eq!(hit(283., 144.), Some(Control::Right as usize));
            assert_ne!(hit(157., 325.), Some(Control::L3 as usize));
            assert_ne!(hit(68., 172.), Some(Control::Up as usize));
        }
    }

    #[test]
    fn targets_match_their_art_and_leave_menu_centre_free() {
        for size in [
            (2772, 1280),
            (1920, 1080),
            (700, 500),
            (480, 360),
            (500, 700),
        ] {
            let (w, h) = (size.0 as f32, size.1 as f32);
            let buttons = layout(w, h);
            for (i, b) in buttons.iter().enumerate() {
                if b.action == Action::None {
                    continue;
                }
                if let Action::Control(control) = b.action {
                    assert_eq!(i, control as usize);
                }
                assert!(b.x >= b.half_width && b.x + b.half_width <= w);
                assert!(b.y >= b.half_height && b.y + b.half_height <= h);
                for other in &buttons[..i] {
                    if other.action == Action::None {
                        continue;
                    }
                    assert!(
                        (b.x - other.x).abs() >= b.half_width + other.half_width
                            || (b.y - other.y).abs() >= b.half_height + other.half_height,
                        "{:?} {:?}",
                        b.action,
                        other.action
                    );
                }
                for menu in [true, false] {
                    assert_eq!(hit(size, b.x, b.y, menu), Some(i));
                }
            }
            assert_eq!(hit(size, w * 0.5, h * 0.5, true), None);
            assert_eq!(
                hit(size, w * 0.65, h * 0.5, false),
                Some(Control::Look as usize)
            );
        }
    }

    #[test]
    fn custom_key_buttons_hit_in_game_and_menu_and_ignore_empty_slots() {
        let layout = Layout::parse(";;;;;;;;;;;;;;;0.5,0.5,1,49;0.4,0.5,1,0x");
        let buttons = buttons(&layout, 480., 360.);
        assert_eq!(buttons[COUNT + 1].action, Action::None);
        let key = buttons[COUNT];
        assert_eq!(key.action, Action::Key(0x31));
        assert_eq!(
            hit_buttons(&buttons, 480., 360., key.x, key.y, false),
            Some(COUNT)
        );
        assert_eq!(
            hit_buttons(&buttons, 480., 360., key.x, key.y, true),
            Some(COUNT)
        );
    }
}
