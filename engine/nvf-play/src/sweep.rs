//! The sweep (Nuclear Sunset fork, docs/debug-tools.md): the game plays through an area by
//! itself at superhuman speed and checks it, for a run that is watched [design: Light
//! 2026-12-02: drive the game like a player with the debug tools instead of standing still].
//!
//! `NVF_PLAY_TEST_SWEEP=<columns>x<rows>[:<spacing>[:<speed>]]` (game units; spacing
//! [`SPACING`], speed [`SPEED`] unless given). From where the run starts the player flies
//! (ToggleCollision, with the stick held forward through [`MoveIntent`]) to each spot of a grid
//! round it, row by row, is set down on the ground, walks forward with collision on while the
//! view turns round, and runs the bug hunter there. Exteriors only. A line on screen shows the
//! spot, what is being done and the findings so far; the findings are drawn as boxes.
//!
//! Findings beyond the bug hunter's: a spot whose cells were not loaded within [`LOAD_WAIT`], no
//! ground under a spot, a fall while walking, a walk that went nowhere, and every frame over
//! [`HITCH`] with the phase it fell in. The report is `<home>\bug-hunt\sweep-<unix>.md`; then the
//! game closes. A menu or loading screen that stays up longer than [`STUCK`] ends the sweep.

use crate::bug_hunt::{Ask, BugHunt, Finding};
use crate::phys::PhysState;
use crate::player::{MoveIntent, MoveSpeeds, NoClip, Player};
use crate::{Location, PlaySet, PlayState};
use bevy::prelude::*;
use std::collections::BTreeMap;

pub const VAR: &str = "NVF_PLAY_TEST_SWEEP";
/// Between spots, game units: half a cell.
pub const SPACING: f32 = 2048.0;
/// Flying, game units a second (running is 344).
pub const SPEED: f32 = 12000.0;
/// Over the next spot's ground while flying.
const ALTITUDE: f32 = 900.0;
/// Seconds at each spot on foot.
const DWELL: f32 = 1.2;
/// Seconds the cells round a spot may take.
pub const LOAD_WAIT: f32 = 15.0;
/// A frame longer than this is a hitch, seconds.
pub const HITCH: f32 = 0.05;
/// Seconds not playing before the sweep gives up.
pub const STUCK: f32 = 30.0;
/// Round each spot the bug hunter checks.
const HUNT_RADIUS: f32 = SPACING * 0.75;

pub struct SweepPlugin;

impl Plugin for SweepPlugin {
    fn build(&self, app: &mut App) {
        let Ok(v) = std::env::var(VAR) else { return };
        match Plan::parse(&v) {
            Ok(plan) => {
                info!("sweep: {plan:?}");
                app.insert_resource(Sweep::new(plan)).add_systems(Startup, spawn_line).add_systems(Update, (drive.after(PlaySet::Input).before(PlaySet::Physics), show.after(PlaySet::Ui)));
            }
            Err(e) => warn!("sweep: {VAR}: {e}"),
        }
    }
}

/// What the variable asks for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    pub columns: u32,
    pub rows: u32,
    pub spacing: f32,
    pub speed: f32,
}

impl Plan {
    pub fn parse(v: &str) -> Result<Plan, String> {
        let mut parts = v.trim().split(':');
        let (c, r) = parts.next().and_then(|s| s.split_once('x')).ok_or("expected <columns>x<rows>")?;
        let side = |s: &str| s.trim().parse::<u32>().ok().filter(|n| (1..=64).contains(n)).ok_or_else(|| format!("{s:?} is not 1 to 64"));
        let mut number = |default: f32| match parts.next() {
            None => Ok(default),
            Some(s) => s.trim().parse::<f32>().ok().filter(|n| n.is_finite() && *n >= 100.0).ok_or_else(|| format!("{s:?} is not a number of 100 or more")),
        };
        let (spacing, speed) = (number(SPACING)?, number(SPEED)?);
        Ok(Plan { columns: side(c)?, rows: side(r)?, spacing, speed })
    }

    /// The grid's spots round `start`, row by row, every other row backwards.
    pub fn spots(&self, start: [f32; 3]) -> Vec<[f32; 2]> {
        let at = |i: u32, n: u32| (i as f32 - (n - 1) as f32 * 0.5) * self.spacing;
        (0..self.rows)
            .flat_map(|row| (0..self.columns).map(move |k| (row, if row % 2 == 0 { k } else { self.columns - 1 - k })))
            .map(|(row, col)| [start[0] + at(col, self.columns), start[1] + at(row, self.rows)])
            .collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Wait,
    Fly,
    Load,
    Walk,
    Hunt,
    Done,
}

#[derive(Resource)]
struct Sweep {
    plan: Plan,
    phase: Phase,
    /// Seconds in the phase, and seconds not playing.
    since: f32,
    idle: f32,
    spots: Vec<[f32; 2]>,
    next: usize,
    /// The flight's height; the place and the walk's start on foot.
    altitude: f32,
    walk_from: [f32; 3],
    speeds: Option<MoveSpeeds>,
    findings: BTreeMap<(String, String), Finding>,
    notes: Vec<String>,
    hitches: Vec<(usize, Phase, f32)>,
}

impl Sweep {
    fn new(plan: Plan) -> Sweep {
        Sweep { plan, phase: Phase::Wait, since: 0.0, idle: 0.0, spots: Vec::new(), next: 0, altitude: 0.0, walk_from: [0.0; 3], speeds: None, findings: BTreeMap::new(), notes: Vec::new(), hitches: Vec::new() }
    }

    fn go(&mut self, phase: Phase) {
        (self.phase, self.since) = (phase, 0.0);
    }

    fn note(&mut self, text: String) {
        let text = format!("spot {}: {text}", self.next + 1);
        warn!("sweep: {text}");
        self.notes.push(text);
    }

    fn report(&self, place: &str) -> String {
        let mut s = format!("# Sweep, {place}\n\n{} of {} spots; {} findings, {} notes, {} frames over {:.0} ms.\n", self.next, self.spots.len(), self.findings.len(), self.notes.len(), self.hitches.len(), HITCH * 1000.0);
        s += "\n## Notes\n\n";
        for n in &self.notes {
            s += &format!("- {n}\n");
        }
        s += "\n## Slow frames\n\n";
        for (spot, phase, dt) in &self.hitches {
            s += &format!("- spot {}, {phase:?}: {:.0} ms\n", spot + 1, dt * 1000.0);
        }
        s += "\n## Findings\n\n| Kind | Ref | Type | Editor ID | At (x, y, z) | Detail | Model |\n|---|---|---|---|---|---|---|\n";
        for f in self.findings.values() {
            s += &format!("| {:?} | {} | {} | {} | {:.0}, {:.0}, {:.0} | {} | {} |\n", f.kind, f.form_id, f.base_type, f.edid, f.at[0], f.at[1], f.at[2], f.detail, f.model);
        }
        s
    }
}

/// Heading and pitch from `from` to `to`, and the distance.
fn aim(from: [f32; 3], to: [f32; 3]) -> (f32, f32, f32) {
    let d = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
    let flat = d[0].hypot(d[1]);
    (d[0].atan2(d[1]), d[2].atan2(flat), flat.hypot(d[2]))
}

#[allow(clippy::too_many_arguments)]
fn drive(
    mut s: ResMut<Sweep>,
    time: Res<Time<Real>>,
    state: Res<State<PlayState>>,
    loc: Option<Res<Location>>,
    mut phys: ResMut<PhysState>,
    mut player: ResMut<Player>,
    mut intent: ResMut<MoveIntent>,
    mut speeds: ResMut<MoveSpeeds>,
    mut noclip: ResMut<NoClip>,
    mut hunt: ResMut<BugHunt>,
    mut exit: MessageWriter<AppExit>,
) {
    let dt = time.delta_secs();
    s.since += dt;
    if !matches!(s.phase, Phase::Wait | Phase::Done) && dt > HITCH {
        let at = (s.next, s.phase, dt);
        s.hitches.push(at);
    }
    let playing = *state.get() == PlayState::Playing && phys.player.is_some();
    s.idle = if playing { 0.0 } else { s.idle + dt };
    if s.phase != Phase::Done && s.idle > STUCK {
        s.note(format!("not playing for {STUCK:.0} s ({:?}): the sweep ends", state.get()));
        s.go(Phase::Done);
    } else if s.phase != Phase::Done && !playing {
        return;
    }
    let feet = phys.player.as_ref().map_or(player.feet, |c| c.feet);
    match s.phase {
        Phase::Wait => {
            if s.since < 6.0 || !phys.ready_around(feet) {
                return;
            }
            if loc.as_deref().is_none_or(|l| l.interior.is_some()) {
                s.note("the sweep is for exteriors".into());
                s.go(Phase::Done);
                return;
            }
            let plan = s.plan;
            s.spots = plan.spots(feet);
            s.altitude = feet[2] + ALTITUDE;
            s.speeds = Some(*speeds);
            s.go(Phase::Fly);
        }
        Phase::Fly => {
            let Some(&[x, y]) = s.spots.get(s.next) else {
                s.go(Phase::Done);
                return;
            };
            noclip.0 = true;
            let (heading, pitch, far) = aim(feet, [x, y, s.altitude]);
            (player.heading, player.pitch) = (heading, pitch);
            // The stick is let off over the last stretch, so a fast frame does not overshoot.
            let v = s.plan.speed.min(far / 0.1);
            *speeds = MoveSpeeds { walk: v, run: v };
            *intent = MoveIntent { forward: 1.0, ..default() };
            if far < 64.0 || s.since > 20.0 {
                if far >= 64.0 {
                    s.note(format!("not reached: {far:.0} units off after 20 s"));
                }
                *intent = MoveIntent::default();
                s.go(Phase::Load);
            }
        }
        Phase::Load => {
            *intent = MoveIntent::default();
            let ready = phys.ready_around(feet);
            if !ready && s.since < LOAD_WAIT {
                return;
            }
            if !ready {
                s.note(format!("cells not loaded within {LOAD_WAIT:.0} s"));
            } else if s.since > 2.0 {
                let t = s.since;
                s.note(format!("cells took {t:.1} s to load"));
            }
            noclip.0 = false;
            if let Some(v) = s.speeds {
                *speeds = v;
            }
            if phys.place_player(feet, 200.0, 20000.0).is_none() {
                s.note(format!("no ground under ({:.0}, {:.0})", feet[0], feet[1]));
                s.next += 1;
                s.go(Phase::Fly);
                return;
            }
            s.walk_from = phys.player.as_ref().map_or(feet, |c| c.feet);
            s.altitude = s.walk_from[2] + ALTITUDE;
            player.pitch = 0.0;
            s.go(Phase::Walk);
        }
        Phase::Walk => {
            *intent = MoveIntent { forward: 1.0, ..default() };
            player.heading += dt * std::f32::consts::TAU / DWELL;
            let from = s.walk_from;
            let fell = from[2] - feet[2];
            if fell > 600.0 {
                s.note(format!("fell {fell:.0} units from ({:.0}, {:.0}, {:.0})", from[0], from[1], from[2]));
            }
            if s.since >= DWELL || fell > 600.0 {
                *intent = MoveIntent::default();
                hunt.asked.push(Ask::Around(Some(HUNT_RADIUS)));
                s.go(Phase::Hunt);
            }
        }
        Phase::Hunt => {
            *intent = MoveIntent::default();
            // The hunt runs in this frame's or the next frame's Update.
            if !hunt.asked.is_empty() || s.since < 0.2 {
                return;
            }
            for f in &hunt.findings {
                s.findings.insert((format!("{:?}", f.kind), f.form_id.clone()), f.clone());
            }
            s.next += 1;
            info!("sweep: spot {} of {} at ({:.0}, {:.0}, {:.0}): {} findings so far, {} slow frames", s.next, s.spots.len(), feet[0], feet[1], feet[2], s.findings.len(), s.hitches.len());
            s.go(Phase::Fly);
        }
        Phase::Done => {
            if s.since > 1.0 {
                return;
            }
            noclip.0 = false;
            if let Some(v) = s.speeds.take() {
                *speeds = v;
            }
            *intent = MoveIntent::default();
            let place = loc.as_deref().map_or("?".to_string(), |l| format!("worldspace {:08X}", l.world));
            match write(&s.report(&place)) {
                Ok(p) => info!("sweep: done: {} of {} spots, {} findings, {} notes, {} slow frames; report {}", s.next, s.spots.len(), s.findings.len(), s.notes.len(), s.hitches.len(), p.display()),
                Err(e) => warn!("sweep: report not written: {e}"),
            }
            s.since = 2.0;
            exit.write(AppExit::Success);
        }
    }
}

fn write(text: &str) -> Result<std::path::PathBuf, String> {
    let dir = crate::bug_log::path().and_then(|p| p.parent().map(|d| d.join("bug-hunt"))).ok_or("no home folder")?;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs();
    let path = dir.join(format!("sweep-{now}.md"));
    fnv_install::guard_write(&path, None).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    std::fs::write(&path, text).map_err(|e| e.to_string())?;
    Ok(path)
}

/// The line on screen.
#[derive(Component)]
struct SweepLine;

fn spawn_line(mut commands: Commands) {
    commands.spawn((
        SweepLine,
        Text::new("sweep: waiting for the world"),
        TextFont::from_font_size(22.0),
        TextColor(Color::srgb(1.0, 0.9, 0.3)),
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
        Node { position_type: PositionType::Absolute, left: Val::Px(12.0), top: Val::Px(12.0), padding: UiRect::all(Val::Px(6.0)), ..default() },
        GlobalZIndex(1000),
    ));
}

fn show(s: Res<Sweep>, mut line: Query<&mut Text, With<SweepLine>>) {
    let doing = match s.phase {
        Phase::Wait => "waiting for the world",
        Phase::Fly => "flying",
        Phase::Load => "waiting for cells",
        Phase::Walk => "walking, looking round",
        Phase::Hunt => "checking collision and clipping",
        Phase::Done => "done",
    };
    let mut kinds: BTreeMap<&str, u32> = BTreeMap::new();
    for (kind, _) in s.findings.keys() {
        *kinds.entry(kind.as_str()).or_default() += 1;
    }
    let found: Vec<String> = kinds.iter().map(|(k, n)| format!("{k} {n}")).collect();
    let text = format!("SWEEP spot {} of {}: {doing}\nfindings {}: {}\nnotes {}, slow frames {}", (s.next + 1).min(s.spots.len().max(1)), s.spots.len(), s.findings.len(), found.join(", "), s.notes.len(), s.hitches.len());
    for mut t in &mut line {
        if t.0 != text {
            t.0.clone_from(&text);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plan_is_read_and_its_spots_go_row_by_row() {
        assert_eq!(Plan::parse("3x2").unwrap(), Plan { columns: 3, rows: 2, spacing: SPACING, speed: SPEED });
        let p = Plan::parse("2x2:1000:5000").unwrap();
        assert_eq!((p.spacing, p.speed), (1000.0, 5000.0));
        assert_eq!(p.spots([0.0, 0.0, 50.0]), vec![[-500.0, -500.0], [500.0, -500.0], [500.0, 500.0], [-500.0, 500.0]]);
        for bad in ["", "3", "0x2", "3x99", "3x3:10", "3x3:1000:x"] {
            assert!(Plan::parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn the_stick_is_aimed_at_the_spot() {
        let (h, p, d) = aim([0.0; 3], [100.0, 0.0, 0.0]);
        assert!((h - std::f32::consts::FRAC_PI_2).abs() < 1e-5 && p.abs() < 1e-5 && (d - 100.0).abs() < 1e-3);
        let (h, p, _) = aim([0.0; 3], [0.0, 100.0, 100.0]);
        assert!(h.abs() < 1e-5 && (p - std::f32::consts::FRAC_PI_4).abs() < 1e-5);
    }

    #[test]
    fn the_report_lists_what_was_found() {
        let mut s = Sweep::new(Plan::parse("1x1").unwrap());
        s.spots = vec![[0.0, 0.0]];
        s.note("fell 900 units".into());
        s.hitches.push((0, Phase::Load, 0.2));
        let text = s.report("worldspace 000DA726");
        assert!(text.contains("fell 900 units") && text.contains("spot 1, Load: 200 ms"), "{text}");
    }
}
