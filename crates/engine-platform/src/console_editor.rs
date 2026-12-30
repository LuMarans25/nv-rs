//! Android's native console editor. The game owns visibility and consumes requests; the Java
//! UI thread owns the dialog and IME. Neither thread waits for the other to handle a request.

use crate::android_activity;
use engine_core::units::platform::{ConsoleEditor, ConsoleEditorInput, CONSOLE_LINE_LIMIT};
use jni::{jni_sig, jni_str, JValue};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use winit::platform::android::activity::AndroidApp;

static COMMANDS: OnceLock<String> = OnceLock::new();
static GESTURE_ENABLED: AtomicBool = AtomicBool::new(false);
static OPEN: AtomicBool = AtomicBool::new(false);
// At most one command waiting for the game. Closing the editor discards any unconsumed command.
static INPUT: Mutex<Option<ConsoleEditorInput>> = Mutex::new(None);

pub(crate) const BRIDGE: ConsoleEditor = ConsoleEditor {
    take_toggle: crate::d3d9real::take_console_toggle,
    is_open,
    set_open,
    take_input,
};

/// Snapshot names on the game thread after command registration, not on each keystroke.
pub fn configure(e: &crate::Engine, enabled: bool) {
    if enabled {
        COMMANDS.get_or_init(|| crate::console_commands::catalog(e));
    }
    GESTURE_ENABLED.store(enabled, Ordering::Relaxed);
}

pub(crate) fn gesture_enabled() -> bool {
    GESTURE_ENABLED.load(Ordering::Relaxed)
}

pub(crate) fn is_open() -> bool {
    OPEN.load(Ordering::Acquire)
}

/// Invoked by the activity only for an explicitly submitted line, never during IME composition.
pub fn submit(line: String) -> bool {
    if line.trim().is_empty()
        || line.len() > CONSOLE_LINE_LIMIT
        || !line.bytes().all(|b| (b' '..=b'~').contains(&b))
    {
        return false;
    }
    let mut pending = INPUT.lock().unwrap();
    if !is_open() || pending.is_some() || d3d9_wgpu::is_suspended() {
        return false;
    }
    *pending = Some(ConsoleEditorInput::Submit(line.into_bytes()));
    true
}

/// A user dismissal or a real activity pause closes the game console too.
pub fn request_close() {
    let mut pending = INPUT.lock().unwrap();
    if is_open() {
        *pending = Some(ConsoleEditorInput::Close);
    }
}

fn take_input(accepts_command: bool) -> Option<ConsoleEditorInput> {
    ConsoleEditorInput::take_ready(
        &mut INPUT.lock().unwrap(),
        accepts_command && !d3d9_wgpu::is_suspended(),
    )
}

fn set_open(open: bool) {
    {
        let mut pending = INPUT.lock().unwrap();
        if OPEN.swap(open, Ordering::AcqRel) == open {
            return;
        }
        *pending = None;
    }
    crate::xinput::android::console_visibility_changed();
    android_activity::post(update_java);
}

fn update_java(app: &AndroidApp) {
    let result = android_activity::call(app, |env, activity| {
        // Read the latest state here: a close may have overtaken a show that was still queued.
        let open = is_open();
        let names = COMMANDS.get().filter(|_| open).map_or("", String::as_str);
        let names = env.new_string(names)?;
        env.call_method(
            activity,
            jni_str!("setConsoleEditor"),
            jni_sig!("(ZILjava/lang/String;)V"),
            &[
                JValue::Bool(open),
                JValue::Int(CONSOLE_LINE_LIMIT as i32),
                JValue::Object(&names),
            ],
        )?;
        Ok(())
    });
    if let Err(error) = result {
        eprintln!("Android console editor: {error}");
        request_close();
    }
}
