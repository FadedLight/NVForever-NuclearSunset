//! PlayStation pads read directly as HID devices (Windows) [design: Light, 2026-12-04,
//! "it's an SDL input issue because it works with DS4Windows"].
//!
//! The controller library (gilrs, through Windows.Gaming.Input) hands a DualShock 4 or
//! DualSense little or nothing: in Light's game the pad connected as "PS4 Controller" and
//! sent only its d-pad in one run and no input at all in the next [observed: his logs
//! nvforever-20261204-105231-7304.log, nvforever-20261204-234445-5524.log]. DS4Windows
//! works because it turns the pad into an Xbox one. Here a background thread opens Sony
//! pads (USB vendor 0x054C) with `hidapi` and reads their input reports; a system turns
//! each change into Bevy's raw gamepad messages for a gamepad of its own, so the rest of the
//! game (bindings, the input switch, the scripts' controller functions) sees an ordinary
//! pad. Other pads keep the library's path.
//!
//! The report layouts are [hypothesis] from public community descriptions of the DS4 and
//! DualSense HID reports, checked against a real pad by the first reports' log lines
//! ("ps pad report"):
//! - DS4, USB report 0x01 and Bluetooth's short report 0x01: sticks LX, LY, RX, RY at
//!   bytes 1-4; byte 5: d-pad hat in the low nibble (0 up, clockwise to 7, 8 none), then
//!   Square, Cross, Circle, Triangle in bits 4-7; byte 6: L1, R1, L2, R2, Share, Options,
//!   L3, R3 in bits 0-7; byte 7: PS bit 0, touchpad click bit 1; L2 and R2 at bytes 8, 9.
//!   Bluetooth's full report 0x11 is the same two bytes later.
//! - DualSense, USB report 0x01: sticks at 1-4, L2, R2 at 5, 6, the d-pad and face buttons
//!   at 8, the shoulder row at 9, PS and touchpad at 10; Bluetooth's full report 0x31 the
//!   same one byte later; its short report 0x01 is laid out as the DS4's.
//!
//! `NVF_PS_HID=0` turns this off.

use bevy::input::gamepad::{GamepadAxis, GamepadButton, GamepadConnection, GamepadConnectionEvent, RawGamepadAxisChangedEvent, RawGamepadButtonChangedEvent, RawGamepadEvent};
use bevy::prelude::*;
use std::sync::mpsc::{channel, Receiver};
use std::sync::Mutex;

/// Sony's USB vendor id.
pub const SONY: u16 = 0x054C;
/// DualShock 4 (both models).
const DS4: [u16; 2] = [0x05C4, 0x09CC];
/// DualSense and DualSense Edge.
const DUALSENSE: [u16; 2] = [0x0CE6, 0x0DF2];

/// What a pad's report says now.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PadState {
    /// Sticks, -1..1, up positive: LX, LY, RX, RY.
    pub sticks: [f32; 4],
    /// L2, R2, 0..1.
    pub triggers: [f32; 2],
    /// Buttons, in the order of [`BUTTONS`].
    pub buttons: [bool; 15],
}

/// The buttons [`PadState::buttons`] holds, as the game knows them.
pub const BUTTONS: [GamepadButton; 15] = [
    GamepadButton::South,         // Cross
    GamepadButton::East,          // Circle
    GamepadButton::West,          // Square
    GamepadButton::North,         // Triangle
    GamepadButton::LeftTrigger,   // L1
    GamepadButton::RightTrigger,  // R1
    GamepadButton::Select,        // Share / Create
    GamepadButton::Start,         // Options
    GamepadButton::LeftThumb,     // L3
    GamepadButton::RightThumb,    // R3
    GamepadButton::Mode,          // PS
    GamepadButton::DPadUp,
    GamepadButton::DPadDown,
    GamepadButton::DPadLeft,
    GamepadButton::DPadRight,
];

/// What the thread tells the game.
#[derive(Debug, Clone)]
pub enum PadMessage {
    Connected { name: String, product: u16 },
    State(PadState),
    Disconnected,
}

fn stick(b: u8) -> f32 {
    ((b as f32 - 128.0) / 127.0).clamp(-1.0, 1.0)
}

/// The d-pad hat (0 up, clockwise, 8 or more none) as up, down, left, right.
fn hat(h: u8) -> [bool; 4] {
    match h & 0x0F {
        0 => [true, false, false, false],
        1 => [true, false, false, true],
        2 => [false, false, false, true],
        3 => [false, true, false, true],
        4 => [false, true, false, false],
        5 => [false, true, true, false],
        6 => [false, false, true, false],
        7 => [true, false, true, false],
        _ => [false; 4],
    }
}

/// Fill a state from the DS4-style block: sticks at `s..s+4`, buttons at `s+4..s+7`,
/// triggers at `s+7`, `s+8` (the DS4's USB layout with `s` = 1).
fn ds4_block(r: &[u8], s: usize) -> Option<PadState> {
    let b = r.get(s..s + 9)?;
    let (face, row, ps) = (b[4], b[5], b[6]);
    let d = hat(face);
    Some(PadState {
        sticks: [stick(b[0]), -stick(b[1]), stick(b[2]), -stick(b[3])],
        triggers: [b[7] as f32 / 255.0, b[8] as f32 / 255.0],
        buttons: [
            face & 0x20 != 0,
            face & 0x40 != 0,
            face & 0x10 != 0,
            face & 0x80 != 0,
            row & 0x01 != 0,
            row & 0x02 != 0,
            row & 0x10 != 0,
            row & 0x20 != 0,
            row & 0x40 != 0,
            row & 0x80 != 0,
            ps & 0x01 != 0,
            d[0],
            d[1],
            d[2],
            d[3],
        ],
    })
}

/// The DualSense's full block: sticks at `s..s+4`, L2 and R2 at `s+4`, `s+5`, buttons at
/// `s+7..s+10`.
fn dualsense_block(r: &[u8], s: usize) -> Option<PadState> {
    let b = r.get(s..s + 10)?;
    let (face, row, ps) = (b[7], b[8], b[9]);
    let d = hat(face);
    Some(PadState {
        sticks: [stick(b[0]), -stick(b[1]), stick(b[2]), -stick(b[3])],
        triggers: [b[4] as f32 / 255.0, b[5] as f32 / 255.0],
        buttons: [
            face & 0x20 != 0,
            face & 0x40 != 0,
            face & 0x10 != 0,
            face & 0x80 != 0,
            row & 0x01 != 0,
            row & 0x02 != 0,
            row & 0x10 != 0,
            row & 0x20 != 0,
            row & 0x40 != 0,
            row & 0x80 != 0,
            ps & 0x01 != 0,
            d[0],
            d[1],
            d[2],
            d[3],
        ],
    })
}

/// One input report of `product` (with its report id first, as hidapi gives it).
pub fn parse(product: u16, r: &[u8]) -> Option<PadState> {
    let id = *r.first()?;
    if DUALSENSE.contains(&product) {
        return match (id, r.len()) {
            (0x01, n) if n >= 64 => dualsense_block(r, 1),
            (0x01, _) => ds4_block(r, 1),
            (0x31, _) => dualsense_block(r, 2),
            _ => None,
        };
    }
    match id {
        0x01 => ds4_block(r, 1),
        0x11 => ds4_block(r, 3),
        _ => None,
    }
}

/// The receiving end of the reader thread.
#[derive(Resource)]
pub struct PsHid {
    rx: Mutex<Receiver<PadMessage>>,
    pad: Option<Entity>,
    last: PadState,
    /// An Xbox pad was seen (DS4Windows' stand-in for this same pad) and this reader
    /// stood aside; logged once.
    stood_aside: bool,
}

/// Microsoft's USB vendor id: the Xbox 360 pad DS4Windows makes in the PlayStation pad's
/// place reports it [hypothesis: DS4Windows emulates an Xbox 360 controller through ViGEm].
const MICROSOFT: u16 = 0x045E;

pub struct PsHidPlugin;

impl Plugin for PsHidPlugin {
    fn build(&self, app: &mut App) {
        if std::env::var("NVF_PS_HID").is_ok_and(|v| v.trim() == "0") {
            info!("ps pad: direct reading off (NVF_PS_HID=0)");
            return;
        }
        let (tx, rx) = channel();
        if let Err(e) = std::thread::Builder::new().name("ps-pad".into()).spawn(move || reader(tx)) {
            warn!("ps pad: the reader thread did not start: {e}");
            return;
        }
        app.insert_resource(PsHid { rx: Mutex::new(rx), pad: None, last: PadState::default(), stood_aside: false })
            .add_systems(PreUpdate, forward.before(bevy::input::InputSystems));
    }
}

/// The reader: looks for a Sony pad every two seconds, reads its reports while it is
/// there, and tells each change.
fn reader(tx: std::sync::mpsc::Sender<PadMessage>) {
    let mut api = match hidapi::HidApi::new() {
        Ok(a) => a,
        Err(e) => {
            warn!("ps pad: HID not available: {e}");
            return;
        }
    };
    let mut logged = 0u32;
    loop {
        let _ = api.refresh_devices();
        let found = api
            .device_list()
            .find(|d| d.vendor_id() == SONY && (DS4.contains(&d.product_id()) || DUALSENSE.contains(&d.product_id())))
            .map(|d| (d.path().to_owned(), d.product_id(), d.product_string().unwrap_or("PlayStation pad").to_string()));
        let Some((path, product, name)) = found else {
            std::thread::sleep(std::time::Duration::from_secs(2));
            continue;
        };
        let dev = match api.open_path(&path) {
            Ok(d) => d,
            Err(e) => {
                warn!("ps pad: {name} found but not opened: {e}");
                std::thread::sleep(std::time::Duration::from_secs(5));
                continue;
            }
        };
        // A DS4 on Bluetooth sends its full report (0x11) once feature report 0x02 is read
        // [hypothesis: as the public descriptions say]; the short one works too.
        let mut feature = [0u8; 64];
        feature[0] = 0x02;
        let _ = dev.get_feature_report(&mut feature);
        info!("ps pad: {name} (054C:{product:04X}) read directly");
        if tx.send(PadMessage::Connected { name, product }).is_err() {
            return;
        }
        let mut buf = [0u8; 128];
        let mut last = None;
        loop {
            match dev.read_timeout(&mut buf, 50) {
                Ok(0) => continue,
                Ok(n) => {
                    if logged < 3 {
                        logged += 1;
                        info!("ps pad report ({n} bytes): {:02X?}", &buf[..n.min(16)]);
                    }
                    if let Some(s) = parse(product, &buf[..n]) {
                        if last != Some(s) {
                            last = Some(s);
                            if tx.send(PadMessage::State(s)).is_err() {
                                return;
                            }
                        }
                    }
                }
                Err(e) => {
                    info!("ps pad: lost ({e})");
                    let _ = tx.send(PadMessage::Disconnected);
                    break;
                }
            }
        }
    }
}

/// The thread's news as Bevy's raw gamepad messages, for a gamepad entity of its own.
fn forward(mut hid: ResMut<PsHid>, mut commands: Commands, mut raw: MessageWriter<RawGamepadEvent>, mut connections: MessageWriter<GamepadConnectionEvent>, pads: Query<(Entity, &Gamepad)>) {
    // With DS4Windows running the same pad also arrives as an Xbox pad: every press would
    // count twice (a tap of L3 toggling twice), so this reader stands aside.
    let own = hid.pad;
    let xbox = pads.iter().any(|(e, g)| Some(e) != own && g.vendor_id() == Some(MICROSOFT));
    if xbox && !hid.stood_aside {
        info!("ps pad: an Xbox pad is connected (DS4Windows?): the direct reader stands aside");
    }
    hid.stood_aside = xbox;
    let msgs: Vec<PadMessage> = match hid.rx.lock() {
        Ok(rx) => rx.try_iter().collect(),
        Err(_) => return,
    };
    for m in msgs {
        match m {
            PadMessage::Connected { name, product } => {
                let e = commands.spawn_empty().id();
                hid.pad = Some(e);
                hid.last = PadState::default();
                // Bevy makes the gamepad (its Gamepad component) from the connection
                // message of its own, as bevy_gilrs sends it beside the raw one; without
                // it every button and stick below was dropped [observed: Light's log
                // nvforever-20261205-032922-2416.log, reports read, no input seen].
                let event = GamepadConnectionEvent::new(e, GamepadConnection::Connected { name, vendor_id: Some(SONY), product_id: Some(product) });
                raw.write(RawGamepadEvent::Connection(event.clone()));
                connections.write(event);
                info!("ps pad: gamepad {e} made for it");
            }
            PadMessage::Disconnected => {
                if let Some(e) = hid.pad.take() {
                    let event = GamepadConnectionEvent::new(e, GamepadConnection::Disconnected);
                    raw.write(RawGamepadEvent::Connection(event.clone()));
                    connections.write(event);
                }
            }
            PadMessage::State(s) => {
                let Some(gamepad) = hid.pad else { continue };
                if xbox {
                    continue;
                }
                let last = hid.last;
                for (i, b) in BUTTONS.iter().enumerate() {
                    if s.buttons[i] != last.buttons[i] {
                        raw.write(RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(gamepad, *b, if s.buttons[i] { 1.0 } else { 0.0 })));
                    }
                }
                for (i, b) in [GamepadButton::LeftTrigger2, GamepadButton::RightTrigger2].iter().enumerate() {
                    if s.triggers[i] != last.triggers[i] {
                        raw.write(RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(gamepad, *b, s.triggers[i])));
                    }
                }
                for (i, a) in [GamepadAxis::LeftStickX, GamepadAxis::LeftStickY, GamepadAxis::RightStickX, GamepadAxis::RightStickY].iter().enumerate() {
                    if s.sticks[i] != last.sticks[i] {
                        raw.write(RawGamepadEvent::Axis(RawGamepadAxisChangedEvent::new(gamepad, *a, s.sticks[i])));
                    }
                }
                hid.last = s;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A DS4 USB report: Cross and L1 down, the d-pad on right, left stick full right.
    #[test]
    fn ds4_usb_report_reads_buttons_sticks_and_hat() {
        let mut r = [0u8; 64];
        r[0] = 0x01;
        r[1..5].copy_from_slice(&[255, 128, 128, 0]);
        r[5] = 0x20 | 2; // Cross, hat right
        r[6] = 0x01; // L1
        r[8] = 255; // L2 full
        let s = parse(0x09CC, &r).expect("parsed");
        assert!(s.buttons[0] && s.buttons[4], "Cross and L1: {:?}", s.buttons);
        assert!(s.buttons[14] && !s.buttons[11], "hat right only");
        assert!((s.sticks[0] - 1.0).abs() < 1e-3);
        assert!((s.sticks[3] - 1.0).abs() < 0.02, "RY 0 is full up");
        assert!((s.triggers[0] - 1.0).abs() < 1e-3);
    }

    /// The same buttons in a DS4 Bluetooth full report (0x11) sit two bytes later.
    #[test]
    fn ds4_bluetooth_report_is_two_bytes_later() {
        let mut r = [0u8; 78];
        r[0] = 0x11;
        r[3..7].copy_from_slice(&[128, 128, 128, 128]);
        r[7] = 0x80 | 8; // Triangle, hat none
        r[8] = 0x40; // L3
        let s = parse(0x05C4, &r).expect("parsed");
        assert!(s.buttons[3] && s.buttons[8]);
        assert_eq!(&s.buttons[11..], &[false; 4]);
    }

    #[test]
    fn other_reports_are_ignored() {
        assert!(parse(0x09CC, &[0x05, 0, 0]).is_none());
        assert!(parse(0x09CC, &[0x01, 0]).is_none(), "too short");
    }
}
