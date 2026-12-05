# NVForever for Nuclear Sunset (FNV + TTW)

This branch is NVForever upstream `v0.9.0` (2026-12-02, commit `a7f5fb5`; first built on
`v0.8.0`, `6cb47ad`) with local fixes that make the Nuclear Sunset modlist (Fallout: New Vegas + Tale of Two Wastelands, 251 plugins,
Mod Organizer 2) start and play. The charter in `CLAUDE.md` still holds: clean room, every claim
tagged `[documented]`, `[observed]` or `[hypothesis]`, no game data in the repository.

- Full notes for every change, with its evidence: [`docs/nuclear-sunset/LOCAL-CHANGES.md`](docs/nuclear-sunset/LOCAL-CHANGES.md)
  (numbered 1–38; the numbers below are the same).
- Problem → cause → fix → how to check, plus what was tried and taken back out:
  [`docs/nuclear-sunset/FIXES.md`](docs/nuclear-sunset/FIXES.md).
- Debug tools (Bug Log, `bughunt`): [`docs/debug-tools.md`](docs/debug-tools.md).

## Install and play

You need Nuclear Sunset already installed with Wabbajack (it is a Mod Organizer 2 install).
NVForever only reads it; it never changes your game or MO2 folders.

1. **Unzip** the newest `NVForever-ns-*.zip` from this fork's [releases](https://github.com/FadedLight/NVForever-NuclearSunset/releases) to a folder of its own,
   **not** inside the game or the MO2 folder. Example: `C:\Games\NVForever-NS`.
2. **Start `nvforever-launcher.exe`** from that folder and open the **GAME FOLDER** page.
3. In the **Mod Organizer 2** card, click **Find it**. If that finds nothing, click
   **Browse…** and pick your Nuclear Sunset folder: the one that holds `ModOrganizer.exe`
   (the folder you installed Nuclear Sunset to with Wabbajack, for example
   `D:\Modlists\NuclearSunset`).
4. Pick your **profile** from the list. These are Nuclear Sunset's own profile names, the
   ones MO2 shows top left, for example `D - Hikikomori NVR High`.
5. On the same page, set **New game start** to **TTW on**. This makes a new game start
   with Tale of Two Wastelands' opening instead of Doc Mitchell's. (This replaces the old
   step of editing `NVForever.ini` by hand.)
6. Click **Save**, then **Play**. MO2 does not need to be open.

**Without the launcher**: open `Play Nuclear Sunset.cmd` in Notepad and change the two
`set` lines at the top to your own folder and profile, for example:

```
set "MO2=D:\Modlists\NuclearSunset"
set "PROFILE=D - Hikikomori NVR High"
```

`MO2` is the folder that holds `ModOrganizer.exe`; `PROFILE` is the profile's name exactly as
MO2 shows it (it is also the folder name under `<MO2>\profiles\`). Save, then double-click
the `.cmd`. For a TTW start, do step 5 in the launcher once, or add this to
`Documents\My Games\NVForever\NVForever.ini` (made at the first start):

```
[General]
sCharGenQuest=001FFFF8
sIntroMovie=
```

**See what the game is doing**: since NVForever 0.9.0 the game opens without a console
window. Add `--console` to show one: `"Play Nuclear Sunset.cmd" --console`, or put
`--console` after the exe's path in a shortcut. Every run is also logged in
`Documents\My Games\NVForever\logs\`.

**The rework look** (Clarity, Local contrast, Bump detail, Ambient light, Clarity 2, Depth
cues) is off by default: Settings > Graphics > **Whole rework look**, each with its own
strength slider.

**Reporting bugs**: press **F8** in game, then **N** to write a note (Enter saves); it is kept
with where you stood in `Documents\My Games\NVForever\bug-log.jsonl`. Send that file and the
newest log from `Documents\My Games\NVForever\logs\`.

The launcher's **Update** button installs only this fork's releases
(`NVForever-ns-<date>-x86_64-pc-windows-msvc.zip`), never upstream's. Don't run an upstream
NVForever launcher from the same folder: its updater puts upstream's files there.

NVForever never writes into the game folder, the MO2 folders or `Documents\My Games\FalloutNV`.

## Changelog

**2026-12-03, second build** (`ns-2026.12.03.2`; testers' reports from the first)
- **No more Dead Money, Honest Hearts, Big MT or Lonesome Road weather in the Mojave** (nor
  the Pitt's or Anchorage's in the Capital Wasteland). Desert Natural Weathers resets its DLC
  weathers itself, but the engine gave its script a wrong climate ID, so it skipped the reset.
  The same fix corrects record IDs every mod reads through script functions.
- **The seam across the sky after 15 minutes is gone**: a weather's whole-sky picture no longer
  scrolls like a cloud layer under Cloud Upgrade.
- **Realtime Pip-Boy Map** (key **F**) raises the map, lowers it again and gives the controls
  back; before, the Pip-Boy stayed up and Tab did nothing until a reload.
- **Keybinder's "same keybind to multiple vanilla controls" box** no longer shows at every
  start (there was no duplicate; the engine erred on an empty list).
- **No wait after the loading screen**: a save's mods' load scripts now run behind it.
- **Lucky 38**: the tower no longer shows its day and night models on top of each other.
- **Tumbleweeds** stuck against something are no longer pushed by the wind, and their spin
  dies down.
- **Launcher**: build `2026.12.03.2`.

**2026-12-02** (upstream `v0.9.0` merged; the full list is under "Bug fix list" below)
- Synced with upstream **v0.9.0** (84 commits, no conflicts); this fork's `main` matches
  upstream's exactly.
- **Rivers and lakes no longer look milky gray** (the Potomac under Arefu's bridge): the
  water's mirror drew the sky but no land since a depth prepass was added to it.
- **Fewer stutters**: people's outfit textures and a cell's ground textures are read ahead on
  worker threads; route searches are faster.
- **The rest of the owner's ReShade look built in**: Ambient light, Clarity 2 and Depth cues,
  each a switch with a strength slider, and **Whole rework look** turns all six look passes
  on or off together. Strength sliders for Bloom, Sharpening, Clarity, Local contrast and Bump
  detail, and a tune file (`nvforever-tune.ini`) that changes them while the game runs.
- **Bloom on lamps fixed**: bright lights no longer bloom many times too strongly or show a
  grid round them with HDR output.
- **Launcher**: build `2026.12.03` (release `ns-2026.12.03`); its Update button still installs only this fork's releases.
- **Debug tools**: the sweep (the game flies itself round an area and checks each spot), live
  shader reload in developer builds, and where the scripts' time goes (`NVF_PLAY_TEST_SCRIPT_TIMES`).

**2026-12-01** (upstream sync; see "Sync with upstream, 2026-12-01" below)
- Synced with upstream `main` again: 771 commits since 2026-11-28 (two merges, nothing
  rewritten). New from upstream among them: screen-space bounce light (SSGI), better ambient
  occlusion, Physical lighting fixes, a Steam Deck preset, AMD FSR SDK downloads, a world
  decal limit row, original-save import on Load Game, `.nvse` co-save import, Co-op fixes,
  aiming down the sights reworked, and many quest, script and AI fixes.
- **Sneaking on a controller no longer sticks**: DisableControl now holds the control back
  on the gamepad too, so Enhanced Movement's sneak toggle isn't undone by the button.
- **Bigger caches on bigger cards**: with more than 8 GB of video memory and 16 GB of RAM
  the model and texture caches grow with the card (up to 4x). New row **Graphics memory**
  (Auto, 4 to 16 GB) caps it; never above what the driver offers.
- **Lake Mead's underwater fog is teal again, not black**: NS Weather zeroes the lake's water
  colours; an all-black water colour now falls back to the earlier definition's.
- **The "Almost Makes You Wish For A Nuclear Sunset" look as built-in rows**: Clarity, Local
  contrast and Bump detail (Settings > Display).
- **More NVR effects**: Bloom Legacy's grade, rain on the lens while it rains, and Wet World
  (what faces up gets darker and glossier in rain). Cartographer's area presets now sit over
  NVR's own file, so a section a preset leaves out keeps NVR's setting.
- UIO menu lines that aim inside a menu's templates now apply; viewer screenshots after long
  waits are taken; FNV Mod Limit Fix shows as installed (the engine has no open-file cap).
- **Launcher**: build `2026.12.01`. Its Update button still installs only this fork's
  releases; upstream's updater changes (case-only renames) are in.

**2026-11-27** (upstream sync; see "Sync with upstream, 2026-11-27" below)
- Synced with upstream `main` (577 commits, merged, nothing rewritten). New from upstream
  among them: Co-op and Photo Mode in the pause menu, the game giving graphics memory back
  when it runs short, faster terrain, many script and quest fixes.
- **The launcher no longer swaps itself for upstream's.** Upstream's launcher updates from
  upstream's releases: on 2026-11-25 its Update button replaced this fork's launcher in a
  release folder with upstream's, which has no Mod Organizer 2 card (the MO2 settings stayed
  in `NVForever.ini`, only unread). This fork's launcher now reads only this fork's
  releases for its update check and Home page news, calls itself "Nuclear Sunset" in its
  title bar, and numbers itself by the fork's build (`2026.11.27`), so an update can only
  bring this fork's next build.

**2026-11-25** (after the upstream sync; notes 39–44 in
[LOCAL-CHANGES.md](docs/nuclear-sunset/LOCAL-CHANGES.md))
- A new game reaches the world in about 6 s instead of 98 s, and the new-game scripts take
  about 5 s instead of 2.5 min: file questions go through the MO2 index (39).
- Start-up boxes gone: "Outdated xNVSE plugins" (40), "B42 Inertia missing requirement"
  (41), "enable JohnnyGuitar patches: JIP Fixes" (42), "problem compiling
  ScaledRecurringChallenges.gek" (43), TTW "falloutcustom.ini misconfigured" (44).
- Engine tests (6,106) and clippy on both workspaces pass on Windows.
- Trees in Honest Hearts (Zion) no longer draw white, and one loading screen shows: DDS
  textures with an extra alpha flag beside DXT1/DXT5 are read (45).
- No more hard straight lines where ground textures meet with **Terrain anti-tiling** on
  (46), and the Goodsprings parking-lot road's collision is back in place (47): two of our
  first-pass fixes that the upstream merge had dropped.
- NVR's **Water Lens**: water drops on the screen for a few seconds after you surface (48).
- **Launcher**: a Mod Organizer 2 card on the Game folder page (find or browse to the
  instance, choose the profile, Save; Play starts through it), and the Mods page shows that
  profile's mods and plugins.
- NVR's look now follows **Cartographer's preset per area** (Capital Wasteland → DCWorld,
  the Pitt, Dead Money, Point Lookout, the Strip…) instead of one look everywhere (49).

## Bug fix list

Status words as in the release notes below: **verified** = seen working in a game run (log line,
screenshot or measurement named here); **built** = compiles and its tests pass in the fork's CI,
not yet seen in a run. Numbers 1-49 are the notes in
[LOCAL-CHANGES.md](docs/nuclear-sunset/LOCAL-CHANGES.md); the rest are listed with their commit.

### Fixed (this fork)

| What | Commit | Status |
|---|---|---|
| Synced with upstream v0.9.0; fork `main` identical to upstream | `186cc9f` | **verified**: fork CI all six jobs green on `0ec2f00` |
| Rivers and lakes milky gray: the water mirror drew the sky without the land (depth prepass) | `3dcca4a` | **verified**: Arefu river, release build, full screen 1080p |
| Stutter: people's alternate outfit texture sets read on the main thread (up to 150 ms) | `70a438a` | **verified**: worst texture read in an Arefu fly-through 988 → 91 ms |
| Stutter: ground textures read when a cell is drawn (frames up to 64 ms) | `70a438a` | **verified**: cell loading on the main thread 1.3-4.3 s → 0.3 s a run; terrain texture frames under 5 ms |
| Stutter: route searches of 2,000-3,500 units expanded 60,000-340,000 triangles | `70a438a` | **verified**: search time in long frames halved (1,964 → 969 ms a run) |
| Route searches: a fast hasher for the search's per-triangle maps | `b530ca8` | built |
| Benchmark settings test failed on the fork's memory rows (CI "engine" red) | `0ec2f00` | **verified**: CI green |
| Developer shader reload looked at the disk on the main thread (frames of ~33 ms) | `0ec2f00` | **verified**: Megaton slowest frame 33 → 19 ms with it off |
| Bloom many times too strong round lamps, grid pattern with HDR output | `a0100c6` | **verified**: Megaton string lights |
| Look: Ambient light, Clarity 2, Depth cues, Whole rework look switch | `1b1811b` | **verified**: Arefu and Megaton photos off/on, +0.5 ms GPU |
| Look: strength sliders for five post passes, live tune file | `020f892` | built (sliders not yet photographed at 0/100/200 %) |
| Upstream #5274 VCG00 start hour, #5265 message box over the Pip-Boy, #5266 NPC furniture position | `0dccb40` | built, not seen in a run |
| Bug hunter: a static resting on another drawn model is not called floating | `f8657b4` | built |
| Sweep tool and script timing (debug tools) | `c807769`, `b530ca8` | **verified** (used for the measurements above) |
| DLC weathers in the Mojave and Capital Wasteland: script record fields read FormIDs file-local, so DNW's handler saw a wrong climate and never reset its DLC weather globals | `f24e824` | **verified**: Goodsprings and Capital Wasteland logs, only the area's weathers roll after the reset |
| Sky seam after ~15 min: ONAM-0 panorama cloud layers scrolled under CloudUpgrade.ini | `f24e824` | **verified**: 18-minute Goodsprings run under FalloutWeather8, layer speeds 0 |
| Realtime Pip-Boy Map stuck up: a play-once clip's time ran past its end | `f24e824` | **verified**: F raises and lowers the map, controls back, Tab opens the Pip-Boy |
| Keybinder duplicate-controls box at every start: Ar_Find in ar_Null erred | `f24e824` | **verified**: no box in the runs since |
| DNW's reset rolled ~40 weathers in one frame | `16c9b9d` | **verified**: one roll in the log |
| Wait after the loading screen: a save's load scripts ran after it | `f2728cb` | **verified**: they finish under the screen; longest frame after it 0.25 s |
| Lucky 38 day and night tower imposters drawn together: imposters' scripts never ran | `ed71ccb` | **verified**: log shows each hidden at its time of day |
| Tumbleweeds spinning in place | `3d9a823` | built (none got stuck in the test run) |
| Everything before 2026-12-02 | notes 1-49 | see the release notes below and the changelog above |

### Still to do

Measured 2026-12-02/03 on an RTX 4060 Ti and Ryzen 7 5800XT, full screen 1920x1080, Fallout 3
saves, frame generation off.

**Frame rate and stutters**
- **Megaton is limited by the main thread** (about 77 % busy; 13 ms frames, GPU only 35-49 %
  busy): scripts take about 28 % of it in a conversation and 13 % walking about; physics 7 %.
- **Arefu is limited by the GPU** (16-17 ms; opaque pass 6 ms, depth prepass 3, volumetric
  trace 3, the water mirror's clouds 2.2 ms).
- Route searches still reach 140-175 ms when a goal is unreachable or very far (the search runs
  to its 400,000-triangle limit), several times a run.
- Freezes of 1.5-4.8 s right after a load or a fast fly-in that no game code accounts for
  (likely shaders being prepared); the start menu's 60 MenuMode frames run in one frame after
  the loading screen.
- Textures still read on the main thread: actor parts not prepared ahead, particle systems,
  shot effects, decals, distant trees, grass models.
- A conversation's first frame costs about 50 ms (the dialogue menu is built and the
  depth-of-field shader prepared then); prepare both behind the loading screen.
- Use spare video memory (memory_budget.rs): keep assets until the 85 % pressure check on cards
  with room, and read further ahead.
- A new `nvf score` baseline (last one 65.3 %, 2026-11-25, stale).

**Picture**
- **Far mountains flat orange/white**: the haze over far land saturates; Outdoor Fog Distance
  x4 and Volumetric light off do not cure it (Arefu, looking west). Parked 2026-12-03.
- Field of view showed 95° in some Goodsprings runs against 75° elsewhere; not explained.
- Testers: blood spray too bright at night, truck metal too bright at night, Goodsprings
  windmills too bright from a distance; not reproduced yet (screenshots asked for).
- The FPS counter covers the clock mod's text; an "HP: 0/100" label shows over rocks under the
  crosshair.
- NVR ImageAdjust and Tonemapping are held back (their values only make sense with NVR's own
  formula, which the clean-room rule keeps us from reading); NVR rain particles, Vanilla Plus AO
  settings and the FalloutPrefs view distances are not ported.
- Cartographer presets: bloom, sharpening, height fog, Cinema and Water Lens are used; their
  other effects are not.
- Prebaked ray-traced lighting (ambient occlusion and bounce light) for 8 GB cards: not started.

**Gameplay, scripts and collision**
- Check in game: upstream #5274, #5265 and #5266 (built only); the five strength sliders at
  0, 100 and 200 %.
- Collision: about 170 RockCanyon12/19 rocks without collision at Arefu come from the modlist's
  meshes (Optimization Patch 03); "a Goodsprings building with no collision" needs the exact
  building; the 11 small overlaps and 4 floating items the Goodsprings hunt lists; about 100
  sweep findings at Arefu not yet sorted.
- Scripts/AI: `script stubs` must stay at 0 unhandled after each merge; 17 condition uses of 6
  unnamed condition functions remain; Functional Post Game Ending's "overwritten" notice (a
  load-order question).
- More than 255 plugins: upstream #1758 (64-bit form IDs) is on its owner's "do not start"
  hold; Nuclear Sunset loads 251 of 255. FNV Mod Limit Fix shows as installed.
- Fallout 3 / TTW run-through (start, Vault 101, Megaton, travel between the wastelands).
- Blocked: the prone torso stretch needs a save where the player is prone; other modlists'
  start popups (The Frontier, STARS, MAPMO) need the tester's files.
- CI: the licence/advisory job turns red on its own when a library gets a new security notice
  or is pulled; it clears when the next upstream sync bumps the library.

**Modlist bugs, not ours** (left as they are)
- NS.esm's D.C. NPCs quest script (SCPT 0x79007E28 here) has `if GetStage <quest> 225 GetStage
  <quest> 250 ||` (no `==`), which leaves three values on the stack, so NVForever stops it there
  every 5 s as the original does [observed by upstream: observer-checks.md check 32]. The fix
  belongs in NS.esm.
- Hymn of The New West.esp's start script (SCPT 0xB402E563 here) asks Old World Blues for a
  FormID it does not have (`116A6`), then calls `SetBaseForm` on the null: the "setbaseform
  called on no reference" warnings [hypothesis: no such record].

## Sync with upstream, 2026-12-01

Upstream `main` (`5e96104`) was merged in two steps: `eff93b6` (349 commits, merged
2026-11-29, committed 2026-12-01) and then the 422 after it. Conflicts, all settled by keeping
both sides: the graphics plugin list (upstream's new SSGI pass beside this fork's NVR look,
height fog and Cinema passes), the Detail and Distance row order (upstream's `decal-limit`
beside this fork's `texture-size-limit` and `gpu-memory`), fnv-phys `World` (upstream's
`place_ref_body` for Co-op beside the bug hunter's `ref_boxes`), the gamepad control check
(upstream's hold/double-tap resolver after the DisableControl block) and the engine settings
switch count. The fork's lines against upstream were compared file by file before and after
the merge: the same 58 files, the same line counts, so nothing was dropped. The launcher's
update, news and GitHub addresses still all point at this fork.

## Sync with upstream, 2026-11-27

Upstream `main` (`2b7e51a`, 577 commits past the last sync) was merged in (merge commit, no
history rewritten). Upstream had taken several of this fork's fixes in its own form, so
those conflicts were settled in **upstream's code**: the painted-opacity-alone terrain and
mesh blend (#3789; our note 46), Engine Optimizations / HighResLocalMaps versions and the
Scaled Recurring Challenges `IsFormValid` fix (#4491; notes 40, 43), the HUD mod-text widths
(#4493), the Pip-Boy short clip (#4492) and top-level Data files outside the MO2 index.
**Kept from this fork**: yUI reported at 140 (Quick Select), the Mod List and Bug Log pause
entries beside upstream's Co-op and Photo Mode, the No Invisible Walls and Outdoor Fog
Distance rows, the collision view, and the texture size cap beside upstream's new memory
shedding. Both sides had added `loose_paths_under` (fnv-vfs) and `NEW_GAME_FILES_WAIT`
(nvf-play); one copy each was kept. The launcher's MO2 profile list now goes through
upstream's reworked `Layout::open`. Every fork line outside the conflicted files was checked
to be still in the merged tree (the lesson of the 2026-11-25 merge).

## Sync with upstream, 2026-11-25

Upstream `main` (`bd0c8f4`, 2,475 commits past `v0.8.0`) was merged into this branch (a merge
commit, no history rewritten). Upstream had meanwhile fixed several of the issues reported
from here in its own way; where its fix covers ours, **upstream's code was kept and ours
dropped**:

| # | Ours | Now |
|---|---|---|
| 11 | NIF size-table retry in `fnv-nif/src/file.rs` | upstream's same fallback (`size_table_ignored`) |
| 12 | Megaton railing ×7 (#3110) | upstream's identical fix in `fnv-collide/src/nif.rs` |
| 16 | stale TAA view (#2955) | upstream's `drop_stale` in `taa.rs` |
| 17 | SpeechChallengeFailure offered (#3024) | upstream's `player_links` filter in `dialogue.rs` |
| 18, 21 | karma and caps sounds (#3095) | upstream's `sound_by_edid` and `ItemAddedSound` |
| 19 | gilrs second-controller crash (#3097) | upstream's vendored `engine/vendor/gilrs` (same patch, skips to the next event) |
| 20 | interior fog 0..0 (#3038) | upstream's `interior_fog_active` in `sky.rs` |
| 22 | level-up held by searchers (#3030) | upstream's `after_combat::drawn_hunters` in `xp_meter.rs` (our `experience.rs` loaded-cell filter stays) |
| 24 | `GetCellFlag` on a worldspace (#3757) | upstream's CELL-only check in `nvse_gaps.rs` |
| 26 | our "Distant tree distance" slider (percent) | upstream's "Tree distance" row (game units, #3016) |

Kept and merged into upstream's new code: MO2 merged-file listings (`mod_files.rs` `list` next to
upstream's `read_roots`/directory-link walk), yUI 140 next to upstream's Improved Console, the
texture size cap (now also on BC4/BC7, after upstream's `colour_shape_ok`), the terrain
layer-alpha fix (also on the new parallax path), Outdoor Fog Distance (now
`sky.rs` `apply_cell_fog_spread`), No Invisible Walls, the Pip-Boy short-clip fix (inside
upstream's `set_pipboy_layer`), the Mod List/Bug Log hold, `bughunt`, F8 Bug Log and the NVR
look. One lane moved: the emissive hold for ordinary lit emitters (#9) is now
`emissive_rule.y` on lit shapes, because upstream uses `.w` as the authored-material mark.

Checked in the cloud: `cargo check --all-targets` of both workspaces, and the tests of the
root crates this merge touched (fnv-game, fnv-nif, fnv-collide, fnv-vfs, fnv-script,
nvf-settings-layout, fnv-phys), all passing. The engine's own tests were cut short by the cloud
machine's memory; a first run had 6 of about 6,000 failing, two of them fixed since (below).
**Still to do on the PC: the engine tests, clippy, and a game run on the Nuclear Sunset install**
(smoke test, Goodsprings and Megaton bug hunt).

## Release notes

Status words: **verified** = seen working in a game run (log line or screenshot named in the
notes); **built** = compiles and its unit tests pass, not yet seen in a run.

### Collision and the bug hunter

| # | Problem | Cause | Fix (files) | Testing |
|---|---|---|---|---|
| 36 | Parking-lot road (Goodsprings `SCOLParkingLotChunk03bSandy`) had collision 3,922 units long and 1,542 off-centre | a `bhkRigidBodyT` offset was multiplied by its node's scale as well as Havok's ×7; Nuclear Sunset's SCOL meshes have scaled nodes | `crates/fnv-collide/src/nif.rs` `to_object`; `docs/spec-notes/collision.md` | fnv-collide tests pass; bug hunt Goodsprings misaligned/too-big 1 → 0, Megaton floating 4 → 0 (**verified**) |
| 37 | Bug hunter said items on the gas-station roof floated 325 units up | its ray started 1 unit over the item's bottom, under a roof the item is set into | `engine/nvf-play/src/bug_hunt.rs` `rest_gap` | `bug_hunt` tests 8 pass; Goodsprings floating 13 → 4, the roof items clear (**verified**) |
| 31 | No tool to find collision and clipping problems | — | console `bughunt` (`engine/nvf-play/src/bug_hunt.rs`, `console.rs`, `crates/fnv-phys/src/world.rs` `ref_boxes`), `docs/debug-tools.md` | **verified** in Goodsprings and Megaton |
| 12 | Invisible wall across TTW Megaton's walkway (upstream #3110) | `bhkNiTriStripsShape` vertices are game units but were scaled ×7 | `crates/fnv-collide/src/nif.rs` `strips` | collision view before/after (**verified** visually) |
| 15 | Option to walk through invisible walls | — | tweak "No Invisible Walls" (`tweaks.rs`, `fnv-phys/src/layers.rs`) | built |

### Starting the modlist, scripts and UI

| # | Problem | Cause | Fix (files) | Testing |
|---|---|---|---|---|
| 39 | New game took 98 s to the world, then ~2.5 min more for the new-game scripts (after the upstream sync) | upstream's Script Runner files ran FileExists, INI and folder reads that walked all 1,665 MO2 mod folders on disk | `fnv-game/src/mod_files.rs` `Roots::hosted_from`/`disk_roots`, `fnv-vfs` sorted loose listing, `nvf-play/src/script_input.rs` | crate tests; new game 6.2 s to the world (**verified**, log named in note 39) |
| 40 | "Outdated xNVSE plugins detected!" box | Engine Optimizations / HighResLocalMaps reported absent | `fnv-script/src/vm/jip.rs` `PLUGINS` | box gone (**verified**) |
| 41 | "B42 Inertia missing requirement" box | its check ran before the player's first-person model existed | `nvf-play/src/script.rs`, `fnv-game/src/nif_blocks.rs` | box gone after new game and load (**verified**) |
| 42 | "Please enable JohnnyGuitar patches: JIP Fixes" box | JohnnyGuitar.ini read from stock Data, not the MO2 merge | `fnv-game/src/nvse_jg7.rs` | box gone (**verified**) |
| 43 | "Problem compiling ScaledRecurringChallenges.gek" box | IsFormValid said no to CompileScript's result | `fnv-game/src/game.rs` `form_sig` | box gone (**verified**) |
| 44 | TTW "falloutcustom.ini misconfigured" box | the MO2 profile's FalloutCustom.ini was not read | `fnv-install/src/mo2.rs` `PROFILE_INIS` | box gone (**verified**) |
| 1 | Black HUD/Pip-Boy; start-up error box | mod INI/config files exist only inside the MO2 merge | `crates/fnv-game/src/mod_files.rs`, `crates/fnv-vfs`, `nvf-play/src/script_input.rs` | test `mo2_mod_files.rs`; log `script switches: colour 1 130 232 112` (**verified**) |
| 2 | JIP Companions C&C scripts failed | `RemoveFac` is an accepted alias of RemoveFromFaction | `schemas/script/functions.json` | `fnvtool ext report` |
| 3 | "Download the latest yUI" box, game stuck in menu state | yUI reported absent | `crates/fnv-script/src/vm/jip.rs` | **verified** (no box) |
| 5, 6 | Plugins without FalloutNV.esm as master; `Quest.var` reads compiled to 0 | form resolution / stale source | `fnv-script/src/compile/env.rs`, `gen.rs` | `ext report` unknown names 17 → 8 |
| 7 | Gray world, red "!" models; 67 archives not mounted | archives named `<plugin> <anything>.bsa` were not claimed | `crates/fnv-vfs/src/lib.rs`, `engine/nvforever/src/main.rs` | fnv-vfs tests; viewer `models … (failed 0)` (**verified**) |
| 8, 29, 30 | In-game Mod List and Bug Log (F8); panels closed at once | — / `hold_player` closed unknown menus | `mod_list.rs`, `bug_log.rs`, `pause.rs`, `script.rs` | Bug Log **verified**; Mod List built |
| 11 | `cherrybomb01.nif` drawn as the error marker | wrong block-size table in the mesh | `crates/fnv-nif/src/file.rs` `split_by_decoding` | `fnvtool nif decode` reads all blocks |
| 17 | TTW dialogue offered "SpeechChallengeFailure" (upstream #3024) | Link From made it a choice | `crates/fnv-game/src/dialogue.rs` | integration tests; not seen in a run |
| 18, 21 | No karma / caps sounds (upstream #3095) | SOUN not in the EDID index; script-given items had no sound | `nvf-play/src/crime.rs`, `script_events.rs`, `script.rs`, `world_sounds.rs` | log lines (**verified**) |
| 22 | "LEVEL UP" but no menu (upstream #3030) | searchers in unloaded cells held it forever | `crates/fnv-game/src/experience.rs`, `nvf-play/src/xp_meter.rs` | tests; not seen in a run |
| 23 | TTW Birch never comes to the Oasis gate (upstream #3052) | persistent actors behind a load door into another worldspace got no AI | `engine/nvforever/src/residents.rs` | **verified** (Birch arrived, 300 s run) |
| 24 | Weather mod loop, snow never starts | `GetCellFlag` on a worldspace read WRLD data | `crates/fnv-game/src/nvse_gaps.rs` | **verified** (2 moves instead of thousands) |
| 32 | Pip-Boy off screen | NS's short `pipboy.kf` held past its end | `engine/nvforever/src/player_body.rs` | screenshots 1600×900 and 4K (**verified**) |
| 34 | HUD clock/date cut off | mod HUD texts had width 0 | `crates/fnv-game/src/ui_hud.rs`, `nvf-play/src/tiles/draw.rs` | screenshot (**verified**) |

### Rendering, performance and settings

| # | Problem | Cause | Fix (files) | Testing |
|---|---|---|---|---|
| 4 | 3–7 FPS, gray textures at 4K on 8 GB | NS textures over the GPU budget | texture size cap (`nvf-assets/src/texture.rs`, `nvforever/src/memory_budget.rs`) | GPU peak ~1.1 GB in the start cave (**verified**) |
| 9 | Puddles glowing neon | emissive added on top in HDR | `nvf-assets/src/nif_spawn.rs`, `nif_material.wesl` | **verified** on one pool |
| 13 | NPCs tip over when turning (upstream #2859) | tipped root in turn clips | `nvf-assets/src/anim_play.rs` | built, not proven |
| 14, 26 | Too much fog; more settings | — | tweaks and settings rows (`tweaks.rs`, `sky.rs`, `settings*.rs`, `nvf-settings-layout`, `docs/settings-reference.md`) | tests pass |
| 16 | Ghost image after switching to FSR/DLSS (upstream #2955) | TAA view kept | `nvforever/src/taa.rs` | built |
| 19 | Crash with a second controller (upstream #3097) | gilrs index out of bounds | vendored `engine/vendor/gilrs` + `[patch.crates-io]` | built |
| 20 | Grandma Sparkle's Shack black (upstream #3038) | fog range 0..0 meant full fog | `nvforever/src/sky.rs` | screenshot (**verified**) |
| 27 | Area queue support | — | `nvforever/src/lod.rs` log line | used by the queue tools |
| 28 | Terrain seam lines | landscape layers multiplied by texture alpha (NS DXT5 textures carry other data there) | `nvforever/src/terrain.wesl`, `nvf-assets/src/nif_surface_bindings.wesl` | top-down screenshots (**verified**) |
| 33, 35, 38 | Nuclear Sunset's NVR look (bloom, sharpening, volumetric fog, Cinema) | NVR's D3D9 shaders cannot run here | own code reading NVR's settings: `nvr_look.rs`, `height_fog.rs/.wesl`, `cinema.rs/.wesl`, `graphics.rs`, `post.rs` | log lines and screenshots; see notes 33/35/38 |

## Building

```
cd engine
cargo build --release -p nvforever
```

Run with the modlist: `nvforever --data "<Stock New Vegas>\Data" --mo2 "<MO2 instance>" --profile "<profile>"`
(plus the release's `--esm-schema`/`--nif-schema` folders). NVForever never writes into the
game folder or `Documents\My Games\FalloutNV`.
