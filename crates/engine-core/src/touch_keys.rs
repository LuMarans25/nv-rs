//! Source of the keyboard bytes in the game's current and previous control polls.
//! The player reads the preceding poll, so the latest window events alone aren't enough.

use crate::Engine;

#[cfg(any(target_os = "android", feature = "test-support"))]
#[derive(Default)]
pub struct TouchKeys {
    pending: [u64; 4],
    current: [u64; 4],
    previous: [u64; 4],
}

#[cfg(any(target_os = "android", feature = "test-support"))]
impl TouchKeys {
    /// Stage the touch subset of the same keys supplied to DirectInput this frame.
    pub fn stage(&mut self, keys: &[bool; 256]) {
        self.pending = [0; 4];
        for (code, &down) in keys.iter().enumerate() {
            if down {
                self.pending[code / 64] |= 1 << (code % 64);
            }
        }
    }

    pub fn poll(&mut self) {
        self.previous = self.current;
        self.current = self.pending;
    }
}

impl Engine {
    /// While a pad is selected, also query a keyboard binding if it came from a touch
    /// button. Keep releases visible, but leave the actual state test to the game's keyboard
    /// query so clearing actions, remapping keys and suppressing inputs still work.
    #[inline]
    pub fn touch_binding(&self, control: i32, binding: impl FnOnce() -> u8) -> Option<u8> {
        #[cfg(any(target_os = "android", feature = "test-support"))]
        {
            let keys = &self.touch_keys;
            if keys.current == [0; 4] && keys.previous == [0; 4] {
                return None;
            }
            let code = match control {
                0..=0x1b => binding(),
                0x1c => 1,    // Escape
                0x1d => 0x29, // Console
                _ => return None,
            };
            let word = usize::from(code) / 64;
            let mask = 1u64 << (code % 64);
            (code != 0xff && (keys.current[word] | keys.previous[word]) & mask != 0).then_some(code)
        }
        #[cfg(not(any(target_os = "android", feature = "test-support")))]
        {
            let _ = (control, binding);
            None
        }
    }
}
