# Hot tuning (Nuclear Sunset fork)

Ways to change the look while the game runs, without rebuilding or restarting.

## The tune file (every build)

Make `nvforever-tune.ini` beside the settings INI (`Documents\My Games\NVForever`), or point
`NVF_TUNE` at another file. While the game runs it is checked twice a second; saving it applies
the values at once (`engine/nvforever/src/hot_tune.rs`).

```ini
# Factors on the engine's own strength: 1 (or 100%) as tuned, 0 none, up to 2 (200%).
bloom = 1.0
sharpen = 120%
clarity = 0.8
local-contrast = 1.25
bump-detail = 0.5
```

The same values are the strength sliders in Settings (Display and Graphics), so what the file
sets shows there and is saved with the settings. A line the game cannot read is skipped with a
`tune:` line in the log; a name taken out of the file keeps its last value.

## Shaders (developer builds)

A build with the developer aids (`--features dev-aids`, as `nvf quick` makes) reads saved shaders
again while it runs, when `NVF_HOT_SHADERS` names the repository's `engine` folder
(`engine/nvforever/src/hot_shaders.rs`): the `.wesl` and `.wgsl` files of nvforever, nvf-assets
and nvf-play are looked at twice a second. A shader that does not compile logs the error and its
pass is not drawn until a good save; a new import needs a restart. No extra dependency.

## Rust code

Code changes rebuild with `nvf quick` (release-quick: incremental, rust-lld, sccache).
