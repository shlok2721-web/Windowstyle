//! Four-finger touchpad click.
//!
//! Wayland and X11 never tell an application how many fingers are on a touchpad: libinput
//! folds them into ordinary button events. The kernel's evdev nodes do report it
//! (`BTN_TOOL_QUADTAP`), so this module passively reads (never grabs) the touchpad's
//! `/dev/input/event*` node in a background thread and times how long a four-finger press
//! is held:
//!
//! - shorter than `HOLD_MIN` (1.2 s): ignored. A brief, accidental brush of four fingers
//!   must not do anything.
//! - `HOLD_MIN` (1.2 s) of an uninterrupted press of exactly four fingers: a delete. This always asks for confirmation first (the
//!   file list's normal delete-confirmation dialog), so nothing is destroyed just by
//!   crossing the threshold. The hold's length only changes what the confirmed delete
//!   applies to once the user confirms it:
//!   - shorter than `MULTI_HOLD` (2 s): just the one file under the fingers.
//!   - `MULTI_HOLD` (2 s) or longer, and that file is already part of a multi-selection:
//!     the whole selection.
//!
//! The confirmation fires the moment the hold reaches `HOLD_MIN`, while the fingers are
//! still down -- releasing early still cancels it (see `read_node`'s `value == 1` arm,
//! which starts a timer thread for exactly this), but the user never has to lift their
//! fingers to see the dialog. `ACTIVE_FIRED` makes sure a single continuous press can only
//! ever queue one pending delete, however long it is then held for afterwards.
//!
//! Reading `/dev/input/event*` needs permission: the user must be in the `input` group
//! (`sudo usermod -aG input $USER`, then log out and in). Without it this silently does
//! nothing except print one line to stderr.

use std::fs::File;
use std::io::Read;
use std::sync::Once;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const EV_KEY: u16 = 0x01;
const BTN_TOOL_QUADTAP: u16 = 0x14f;

/// Below this, a four-finger press is too short to be deliberate and is ignored entirely.
const HOLD_MIN: Duration = Duration::from_millis(1200);
/// At or above this, a confirmed delete applies to the whole current multi-selection
/// instead of just the one file under the fingers.
pub const MULTI_HOLD: Duration = Duration::from_millis(2000);
/// How long a recorded delete stays valid for the UI to pick up.
const VALID_MS: u64 = 700;

/// Wall-clock milliseconds when the last qualifying four-finger press was released, 0 when
/// none is waiting. The hold length is packed into `LAST_DELETE_HELD_MS` alongside it.
static LAST_DELETE_MS: AtomicU64 = AtomicU64::new(0);
/// How long that press was held, in milliseconds.
static LAST_DELETE_HELD_MS: AtomicU64 = AtomicU64::new(0);
/// Wall-clock milliseconds when the current four-finger press began, 0 when fingers are up.
static ACTIVE_SINCE_MS: AtomicU64 = AtomicU64::new(0);
/// Whether the current press (the one timestamped by `ACTIVE_SINCE_MS`) has already queued
/// its pending delete, so it cannot queue a second one if the fingers stay down past
/// `MULTI_HOLD` or get released afterwards. Cleared when a new press begins.
static ACTIVE_FIRED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static START: Once = Once::new();

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(1, |d| d.as_millis() as u64)
        .max(1)
}

/// Whether a four-finger delete-hold fired recently and has not been used yet.
pub fn pending_delete() -> bool {
    let at = LAST_DELETE_MS.load(Ordering::Relaxed);
    at != 0 && now_ms().saturating_sub(at) < VALID_MS
}

/// Use up the waiting delete, returning how long it was held. `Some` for exactly one caller.
pub fn consume_delete() -> Option<Duration> {
    if LAST_DELETE_MS.swap(0, Ordering::Relaxed) == 0 {
        return None;
    }
    Some(Duration::from_millis(
        LAST_DELETE_HELD_MS.swap(0, Ordering::Relaxed),
    ))
}

/// Queue a pending delete held for `held_ms`, unless the current press already queued one.
/// Shared by the `HOLD_MIN` timer thread (fires while the fingers are still down) and the
/// release handler (a fallback in case the timer thread got scheduled late). Returns whether
/// it actually queued one.
fn fire_once(held_ms: u64, ctx: &egui::Context) -> bool {
    if ACTIVE_FIRED
        .compare_exchange(false, true, Ordering::Relaxed, Ordering::Relaxed)
        .is_err()
    {
        return false; // this press already queued its one delete.
    }
    LAST_DELETE_HELD_MS.store(held_ms, Ordering::Relaxed);
    LAST_DELETE_MS.store(now_ms(), Ordering::Relaxed);
    ctx.request_repaint();
    true
}

/// Start the reader threads once (cheap to call every frame).
pub fn ensure_started(ctx: &egui::Context) {
    START.call_once(|| {
        let nodes = touchpad_nodes();
        for node in nodes {
            let ctx = ctx.clone();
            let _ = std::thread::Builder::new()
                .name("touchpad-quadtap".into())
                .spawn(move || read_node(&node, &ctx));
        }
    });
}

/// `/dev/input/eventN` nodes whose capability bitmap contains `BTN_TOOL_QUADTAP`.
fn touchpad_nodes() -> Vec<String> {
    let Ok(text) = std::fs::read_to_string("/proc/bus/input/devices") else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for block in text.split("\n\n") {
        let mut event = None;
        let mut has_quad = false;
        for line in block.lines() {
            if let Some(h) = line.strip_prefix("H: Handlers=") {
                event = h
                    .split_whitespace()
                    .find(|w| w.starts_with("event"))
                    .map(str::to_owned);
            } else if let Some(k) = line.strip_prefix("B: KEY=") {
                // Hex words, most significant first, 64 bits each.
                let words: Vec<u64> = k
                    .split_whitespace()
                    .filter_map(|w| u64::from_str_radix(w, 16).ok())
                    .collect();
                let bit = BTN_TOOL_QUADTAP as usize;
                let from_right = bit / 64;
                if let Some(idx) = words.len().checked_sub(from_right + 1) {
                    has_quad |= words[idx] >> (bit % 64) & 1 == 1;
                }
            }
        }
        if has_quad && let Some(ev) = event {
            out.push(format!("/dev/input/{ev}"));
        }
    }
    out
}

fn read_node(path: &str, ctx: &egui::Context) {
    let mut file = match File::open(path) {
        Ok(f) => f,
        Err(error) => {
            eprintln!(
                "Four-finger click: cannot read {path} ({error}). Add your user to the \
                 'input' group and log in again to enable it."
            );
            return;
        }
    };
    // struct input_event: timeval (2 words), u16 type, u16 code, i32 value.
    let size = if cfg!(target_pointer_width = "64") { 24 } else { 16 };
    let mut buf = vec![0u8; size];
    while file.read_exact(&mut buf).is_ok() {
        let ty = u16::from_ne_bytes([buf[size - 8], buf[size - 7]]);
        let code = u16::from_ne_bytes([buf[size - 6], buf[size - 5]]);
        let value = i32::from_ne_bytes([buf[size - 4], buf[size - 3], buf[size - 2], buf[size - 1]]);
        if ty != EV_KEY || code != BTN_TOOL_QUADTAP {
            continue;
        }
        match value {
            1 => {
                // Fingers landed: start timing this press, and arm a timer that fires the
                // instant it's held long enough -- the user should see the confirmation
                // dialog without having to lift their fingers first.
                let since = now_ms();
                ACTIVE_SINCE_MS.store(since, Ordering::Relaxed);
                ACTIVE_FIRED.store(false, Ordering::Relaxed);
                let ctx = ctx.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(HOLD_MIN);
                    // Only if this very press is still going: lifting any finger (four
                    // becomes three, two, ...) or lifting all of them clears
                    // `ACTIVE_SINCE_MS`, which abandons the delete.
                    if ACTIVE_SINCE_MS.load(Ordering::Relaxed) == since {
                        fire_once(HOLD_MIN.as_millis() as u64, &ctx);
                    }
                });
            }
            0 => {
                let since = ACTIVE_SINCE_MS.swap(0, Ordering::Relaxed);
                if since != 0 {
                    // Fingers came off (all of them, or down to three/two): the press is
                    // over. Released before HOLD_MIN it was an accidental touch and does
                    // nothing; a delete that already fired stays valid for the dialog.
                    ACTIVE_FIRED.store(false, Ordering::Relaxed);
                }
            }
            _ => {}
        }
    }
}
