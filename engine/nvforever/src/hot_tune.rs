//! The live tune file (Nuclear Sunset fork, docs/hot-tune.md): values changed in a text file
//! while the game runs take effect within half a second, with no rebuild and no restart
//! [design: Light 2026-12-02, "hotfix these so it doesn't need to rebuild over and over"].
//!
//! The file is `nvforever-tune.ini` beside the settings INI (`nvf_play::settings::SettingsFile`,
//! `Documents\My Games\NVForever`), or the file `NVF_TUNE` names. It holds `name = value`
//! lines; `#` and `;` start comments. The game looks at it at most every [`POLL_EVERY`] and
//! reads it again when its modification time or length changed. Without the file nothing is
//! read and nothing changes.
//!
//! Names (values are factors on the engine's own strength, `1` or `100%` as tuned, `0` none,
//! up to `2` or `200%`; post.rs `PostStrength`, the same values as the strength sliders):
//! `bloom`, `sharpen`, `clarity`, `local-contrast`, `bump-detail`, `ambient-light`, `clarity-wide`,
//! `depth-cues`. A line that cannot be read
//! (no `=`, an unknown name, a value out of form) is skipped with one log line; a name taken out
//! of the file keeps the value it last had (the slider's).

use crate::post::{PostStrength, STRENGTH_MAX};
use bevy::prelude::*;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime};

/// The tune file's name beside the settings INI.
pub const FILE_NAME: &str = "nvforever-tune.ini";
/// The variable that names another tune file.
pub const VAR: &str = "NVF_TUNE";
/// The file is looked at no more often than this, in real time (a stat of one small file).
pub const POLL_EVERY: Duration = Duration::from_millis(500);

pub struct HotTunePlugin;

impl Plugin for HotTunePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TuneFile>().add_systems(Update, poll);
    }
}

/// Where the file is and what was read last.
#[derive(Resource, Default)]
struct TuneFile {
    path: Option<PathBuf>,
    looked: Option<Instant>,
    stamp: Option<(SystemTime, u64)>,
}

/// What a tune file sets: each strength it names.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tune {
    pub bloom: Option<f32>,
    pub sharpen: Option<f32>,
    pub clarity: Option<f32>,
    pub local_contrast: Option<f32>,
    pub bump_detail: Option<f32>,
    pub ambient_light: Option<f32>,
    pub clarity_wide: Option<f32>,
    pub depth_cues: Option<f32>,
}

impl Tune {
    /// `s` with the strengths this tune names.
    pub fn over(&self, mut s: PostStrength) -> PostStrength {
        s.bloom = self.bloom.unwrap_or(s.bloom);
        s.sharpen = self.sharpen.unwrap_or(s.sharpen);
        s.clarity = self.clarity.unwrap_or(s.clarity);
        s.local_contrast = self.local_contrast.unwrap_or(s.local_contrast);
        s.bump_detail = self.bump_detail.unwrap_or(s.bump_detail);
        s.ambient_light = self.ambient_light.unwrap_or(s.ambient_light);
        s.clarity_wide = self.clarity_wide.unwrap_or(s.clarity_wide);
        s.depth_cues = self.depth_cues.unwrap_or(s.depth_cues);
        s
    }
}

/// A strength value: a factor (`1.2`) or a percentage (`120%`), in `0..=STRENGTH_MAX`.
fn strength(v: &str) -> Option<f32> {
    let v = v.trim();
    let f = match v.strip_suffix('%') {
        Some(p) => p.trim().parse::<f32>().ok()? / 100.0,
        None => v.parse::<f32>().ok()?,
    };
    (f.is_finite() && (0.0..=STRENGTH_MAX).contains(&f)).then_some(f)
}

/// Read a tune file's text: the tune and a note for each line that could not be read.
pub fn parse(text: &str) -> (Tune, Vec<String>) {
    let mut t = Tune::default();
    let mut bad = Vec::new();
    for (n, raw) in text.lines().enumerate() {
        let line = raw.split(['#', ';']).next().unwrap_or("").trim();
        if line.is_empty() || line.starts_with('[') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            bad.push(format!("line {}: no `=`: {raw}", n + 1));
            continue;
        };
        let key = k.trim().to_ascii_lowercase().replace('_', "-");
        let slot = match key.as_str() {
            "bloom" => &mut t.bloom,
            "sharpen" | "sharpening" => &mut t.sharpen,
            "clarity" => &mut t.clarity,
            "local-contrast" => &mut t.local_contrast,
            "bump-detail" => &mut t.bump_detail,
            "ambient-light" => &mut t.ambient_light,
            "clarity-wide" | "clarity-2" | "clarity2" => &mut t.clarity_wide,
            "depth-cues" => &mut t.depth_cues,
            _ => {
                bad.push(format!("line {}: unknown name `{}`", n + 1, k.trim()));
                continue;
            }
        };
        match strength(v) {
            Some(f) => *slot = Some(f),
            None => bad.push(format!("line {}: `{}` is not 0 to {STRENGTH_MAX} (or 0% to {}%)", n + 1, v.trim(), STRENGTH_MAX * 100.0)),
        }
    }
    (t, bad)
}

/// The tune file of this run: `NVF_TUNE`, else beside the settings INI.
fn tune_path(world_ini: Option<&nvf_play::settings::SettingsFile>) -> Option<PathBuf> {
    if let Some(p) = std::env::var_os(VAR) {
        return Some(PathBuf::from(p));
    }
    world_ini.and_then(|f| f.0.as_ref()).and_then(|ini| ini.parent()).map(|d| d.join(FILE_NAME))
}

fn poll(mut file: ResMut<TuneFile>, ini: Option<Res<nvf_play::settings::SettingsFile>>, mut strength: ResMut<PostStrength>) {
    let now = Instant::now();
    if file.looked.is_some_and(|t| now.duration_since(t) < POLL_EVERY) {
        return;
    }
    file.looked = Some(now);
    if file.path.is_none() {
        file.path = tune_path(ini.as_deref());
    }
    let Some(path) = file.path.clone() else { return };
    let Ok(meta) = std::fs::metadata(&path) else { return };
    let stamp = (meta.modified().unwrap_or(SystemTime::UNIX_EPOCH), meta.len());
    if file.stamp == Some(stamp) {
        return;
    }
    file.stamp = Some(stamp);
    let Ok(text) = std::fs::read_to_string(&path) else {
        warn!("tune: {} could not be read; values kept", path.display());
        return;
    };
    let (tune, bad) = parse(&text);
    for b in &bad {
        warn!("tune: {}: {b}", path.display());
    }
    let next = tune.over(*strength);
    if strength.set_if_neq(next) {
        info!("tune: {} read: post strengths now {next:?}", path.display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tune_file_reads_factors_and_percentages_and_skips_bad_lines() {
        let (t, bad) = parse("# look\n[Tune]\nbloom = 1.5\nclarity=50% ; half\nLocal_Contrast = 0\nsharpen = 3\nfog = 1\nnothing\n");
        assert_eq!(t, Tune { bloom: Some(1.5), clarity: Some(0.5), local_contrast: Some(0.0), ..Tune::default() });
        assert_eq!(bad.len(), 3, "{bad:?}");
        let s = t.over(PostStrength { bump_detail: 0.25, ..PostStrength::default() });
        assert_eq!((s.bloom, s.sharpen, s.clarity, s.local_contrast, s.bump_detail), (1.5, 1.0, 0.5, 0.0, 0.25));
    }

    #[test]
    fn a_changed_file_changes_the_strengths_within_a_poll() {
        let dir = std::env::temp_dir().join(format!("nvf-hot-tune-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(FILE_NAME);
        std::fs::write(&path, "clarity = 2\n").unwrap();
        let mut app = App::new();
        app.init_resource::<PostStrength>().insert_resource(TuneFile { path: Some(path.clone()), ..TuneFile::default() }).add_systems(Update, poll);
        app.update();
        assert_eq!(app.world().resource::<PostStrength>().clarity, 2.0);
        std::fs::write(&path, "clarity = 25%\nbloom = 0\n").unwrap();
        app.world_mut().resource_mut::<TuneFile>().looked = None;
        app.world_mut().resource_mut::<TuneFile>().stamp = None;
        app.update();
        let s = *app.world().resource::<PostStrength>();
        assert_eq!((s.clarity, s.bloom), (0.25, 0.0));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
