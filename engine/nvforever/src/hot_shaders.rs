//! Live shader reload for developer builds (Nuclear Sunset fork, docs/hot-tune.md): a shader
//! saved in the source tree replaces the one the game was built with, no rebuild and no restart
//! [design: Light 2026-12-02].
//!
//! `NVF_HOT_SHADERS=<the repository's engine folder>` turns it on (dev_aids.rs: a release build
//! has none of it). A thread of its own looks at the shader files of [`CRATES`]
//! every [`POLL_EVERY`] (on the main thread each look held a frame); a changed one is read again into every loaded [`Shader`] of that path, and
//! Bevy rebuilds the pipelines that use it. The start's files are taken as what the game was
//! built with. A shader that does not compile logs Bevy's error and its pass is not drawn until
//! a good save. A shader that gains an import the game has not loaded needs a restart.

use bevy::prelude::*;
use bevy::shader::Shader;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, sync_channel};
use std::time::{Duration, SystemTime};

/// The variable that names the engine folder.
pub const VAR: &str = "NVF_HOT_SHADERS";
/// The real time between two looks at the files (a stat of each).
pub const POLL_EVERY: Duration = Duration::from_millis(500);
/// The crates whose shaders are embedded: folder and crate name.
const CRATES: [(&str, &str); 3] = [("nvforever", "nvforever"), ("nvf-assets", "nvf_assets"), ("nvf-play", "nvf_play")];

pub struct HotShadersPlugin;

impl Plugin for HotShadersPlugin {
    fn build(&self, app: &mut App) {
        let Some(engine) = crate::dev_aids::var_os(VAR).map(PathBuf::from) else { return };
        let files = scan(&engine);
        info!("hot shaders: {} files under {}", files.len(), engine.display());
        let (send, scans) = sync_channel(1);
        let folder = engine.clone();
        // Ends with the game: the send fails once the resource is gone.
        let watcher = std::thread::Builder::new().name("hot shaders".into()).spawn(move || {
            loop {
                std::thread::sleep(POLL_EVERY);
                if send.send(scan(&folder)).is_err() {
                    return;
                }
            }
        });
        if let Err(e) = watcher {
            warn!("hot shaders: no thread to look at the files: {e}");
            return;
        }
        app.insert_resource(HotShaders { engine, files, scans: Mutex::new(scans) }).add_systems(Update, poll);
    }
}

type Stamp = (SystemTime, u64);

#[derive(Resource)]
struct HotShaders {
    engine: PathBuf,
    files: HashMap<PathBuf, Stamp>,
    /// The watcher thread's looks.
    scans: Mutex<Receiver<HashMap<PathBuf, Stamp>>>,
}

/// The shader files of [`CRATES`] under `engine`, with their stamps.
fn scan(engine: &Path) -> HashMap<PathBuf, Stamp> {
    let mut out = HashMap::new();
    let mut dirs: Vec<PathBuf> = CRATES.iter().map(|(folder, _)| engine.join(folder).join("src")).collect();
    while let Some(dir) = dirs.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for path in entries.flatten().map(|e| e.path()) {
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|e| e == "wesl" || e == "wgsl") {
                if let Ok(m) = path.metadata() {
                    out.insert(path, (m.modified().unwrap_or(SystemTime::UNIX_EPOCH), m.len()));
                }
            }
        }
    }
    out
}

/// The path a shader file is embedded under (`embedded://nvforever/post.wesl`).
fn embedded_path(engine: &Path, file: &Path) -> Option<String> {
    CRATES.iter().find_map(|(folder, name)| {
        let rel = file.strip_prefix(engine.join(folder).join("src")).ok()?;
        let rel: Vec<_> = rel.components().map(|c| c.as_os_str().to_string_lossy()).collect();
        Some(format!("embedded://{name}/{}", rel.join("/")))
    })
}

/// `old` with the source `text`: what the loader or the registration set on it stays.
fn replaced(old: &Shader, text: String) -> Shader {
    let path = old.path.clone();
    let mut new = if path.ends_with(".wgsl") { Shader::from_wgsl(text, path) } else { Shader::from_wesl(text, path) };
    new.shader_defs.clone_from(&old.shader_defs);
    new.file_dependencies.clone_from(&old.file_dependencies);
    new.validate_shader = old.validate_shader.clone();
    new
}

fn poll(mut hot: ResMut<HotShaders>, mut shaders: ResMut<Assets<Shader>>) {
    let Some(now) = hot.scans.lock().ok().and_then(|s| s.try_recv().ok()) else { return };
    let changed: Vec<PathBuf> = now.iter().filter(|(p, s)| hot.files.get(*p) != Some(*s)).map(|(p, _)| p.clone()).collect();
    hot.files = now;
    for file in changed {
        let Some(path) = embedded_path(&hot.engine, &file) else { continue };
        let Ok(text) = std::fs::read_to_string(&file) else {
            warn!("hot shaders: {} could not be read", file.display());
            continue;
        };
        let ids: Vec<_> = shaders.iter().filter(|(_, s)| s.path == path).map(|(id, _)| id).collect();
        for &id in &ids {
            if let Some(new) = shaders.get(id).map(|old| replaced(old, text.clone())) {
                let _ = shaders.insert(id, new);
            }
        }
        info!("hot shaders: {path} read again ({} loaded)", ids.len());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saved_shader_replaces_the_loaded_one() {
        let engine = std::env::temp_dir().join(format!("nvf-hot-shaders-{}", std::process::id()));
        let src = engine.join("nvforever").join("src");
        std::fs::create_dir_all(src.join("sub")).unwrap();
        let file = src.join("sub").join("a.wesl");
        std::fs::write(&file, "const A = 1;").unwrap();
        assert_eq!(embedded_path(&engine, &file).as_deref(), Some("embedded://nvforever/sub/a.wesl"));
        let mut app = App::new();
        app.insert_resource(Assets::<Shader>::default());
        let handle = app.world_mut().resource_mut::<Assets<Shader>>().add(Shader::from_wesl("const A = 1;", "embedded://nvforever/sub/a.wesl"));
        let (send, scans) = sync_channel(1);
        app.insert_resource(HotShaders { files: scan(&engine), engine: engine.clone(), scans: Mutex::new(scans) }).add_systems(Update, poll);
        std::fs::write(&file, "const A = 1; const B = 2;").unwrap();
        send.send(scan(&engine)).unwrap();
        app.update();
        let shader = app.world().resource::<Assets<Shader>>().get(&handle).unwrap().clone();
        assert!(format!("{:?}", shader.source).contains("const B = 2"), "{:?}", shader.source);
        assert_eq!(shader.path, "embedded://nvforever/sub/a.wesl");
        let _ = std::fs::remove_dir_all(&engine);
    }
}
