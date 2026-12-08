# DOOM native-services port — plan

## Goal

Migrate the DOOM recipe in GamePKG_Ports from the host-owned builtin
engine (`builtin_engine = "doom-e257a095"`, which no longer exists on any
host this VM has) to a dependency-free Rust guest package using only
GamePKG native services — the same architecture as Twisted Metal 2 and
Blast Corps. Same bar: 100% accurate to the doomgeneric behaviour,
100% Rust, native, no emulation, GamePKG compatibility layer only, no
changes to GamePKG, static, backtick stats overlay, Alt+Enter/Alt+F4
are host behaviour, keyboard + controller, SIMD where it pays.

## Behaviour reference (read-only)

- `host-integration/engines/doom/upstream/` — the full Chocolate DOOM /
  doomgeneric C source (~66k lines): the behaviour reference. The guest
  is an original Rust reimplementation from that behaviour. Do not paste
  C in. Do not copy any other DOOM reimplementation.
- `host-integration/engines/doom/adapters/` — host-side adapter notes
  (angle/endian/fixed/map/music/sound/sprite/video patches): read these
  for known behaviour deltas before porting the matching subsystem.
- `host-integration/engines/doom/music/` — OPL/MUS music backends
  (reference for phase 5 music; the guest will mix through host audio).
- WAD for verification: `~/workspace/gamepkg-ports-staging/doom/DOOM.WAD`
  (registered DOOM.WAD, 11,159,840 bytes, MD5
  1cd63c5ddff1bf8ce844237f580e9cf3, 2194 lumps). Never commit it.

## Host contract (GamePKG 0.1.38)

- SDK doc: `~/workspace/blast/vendor/GamePKG/docs/PORT_SERVICES.md`.
- The injected `gamepkg` module for a game_tick package is mirrored by
  `doom/source/src/gamepkg.rs` (dev shim only; the hostcheck strips it
  and injects the real module from the vendor tree).
- `game_tick(input: u32, state: u64) -> u64`; persistent state in
  `gamepkg::GameState<Option<DoomLoop>>`; one `draw_image` per tick
  (320x200 framebuffer -> 640x400 on the 640x480 canvas).
- WAD through the ROM grant: `grants()` kind 3, `file_rom_view` +
  `scoped_file_read` in 1 MiB chunks, `scoped_file_close`
  (`read_rom_from_grant`, Blast pattern). No direct file access.
- Input: `input_events()` (physical key down/up, USB HID codes) +
  `gamepad(0)`; the `input` word is the host's pad-0 word.
- Audio: `audio_submit_stereo` (48 kHz stereo PCM16, max 1600 samples).
- Saves: `save_read` / `save_write` (single 1 MiB blob).
- Overlay: `draw_rect` + `frame_time_us` (real host only; 3x5 font).

## Guest rules (enforced by the host derive scan)

No Cargo dependencies, no build.rs / proc macros / unsafe, no
`#[derive]` (manual impls everywhere), no direct `std::fs` /
`std::net` / process / env, no `std::arch` or CPUID, SIMD only
through GamePKG `simd_f32x4` / `simd_u32x4` helpers, no macros /
aliases / closures / function pointers / dynamic dispatch in the
guest path the scanner covers. All engine state lives in the
`Doom` struct (no `static mut` — it needs unsafe); the only statics
are the `GameState` cell and `const` tables.

## Layout (`doom/source/src/`)

- `lib.rs` — `game_tick`, `DoomLoop` (persistent tick state),
  `read_rom_from_grant`, input pump, `present()`.
- `doom.rs` — `Doom` (the whole engine state), `Doom::new(wad)`,
  `Doom::tick` (one 35 Hz tic), `render_title` (phase 1).
- `gamepkg.rs` — dev shim only.
- `main.rs` — `doom-dev` headless harness: `--wad`, `--frames`,
  `--title`, `--framehash`.
- `wad.rs` — WAD directory + lump lookup + slices.
- `zone.rs` — zone allocator (tags from `z_zone.h`).
- `fixed.rs` — 16.16 fixed point.
- `tables.rs` — `FINESINE` / `FINECOSINE` / `FINETANGENT` /
  `TANTOANGLE` (+ slope tables), data extracted from `tables.c`.
- `random.rs` — `RNDTABLE` + `M_Random` / `P_Random`.
- `video.rs` — 320x200 paletted framebuffer, PLAYPAL, COLORMAP,
  `to_rgba`.
- `v_video.rs` — patch drawing (`V_DrawPatch`, flipped, block).
- `input.rs` — HID -> DOOM keys, pad word + gamepad mapping.
- `overlay.rs` — backtick stats overlay (3x5 font via `draw_rect`).
- `doom/` (engine, phased below) — `d_main`, `g_game`, `p_*`,
  `r_*`, `m_*`, `s_sound`, `st_*`, `hu_*`, `wi_*`, `f_*`, `am_map`,
  `w_*`, `i_*` replaced by host services, `d_iwad`, `d_mode`,
  `p_saveg`, `m_cheat`, `m_config`, `m_controls`.

## Phases

- **Phase 0 — scaffold (this turn).** Manifest migrated
  (`native_services`, `game_tick`, v0.2.0), guest skeleton,
  `gamepkg.rs` shim, `read_rom_from_grant`, `draw_image` present,
  overlay, `doom-dev` harness, host-faithful stub check
  (`doom-hostcheck.py`, 0 errors), `cargo test --release` passing,
  `check_catalog.py` passing, 0 `#[derive]`. Pushed.
- **Phase 1 — title.** WAD + zone + fixed + tables + random +
  video + patch drawing verified against the WAD: `doom-dev --title`
  renders TITLEPIC with the correct palette (framehash recorded).
  Input plumbing verified (keys reach `Doom.keys`).
- **Phase 2 — game core (done, 2026-12-08).** `d_iwad` /
  `d_mode` / `d_main` startup, `g_game` state machine, `m_menu`,
  `hu_stuff`, demo playback (DEMO1/2/3) — boot to title, attract
  demo plays, menu works. `doom-dev --title` still `d42d8d33`.
  Demos deterministic: DEMO1 1710 tics hash `050fe17d`, DEMO2
  2347 tics `6fb3aaad`, DEMO3 3863 tics `6eff80b9` (same hash in
  `--demo` and in the attract loop); attract 5000 tics final
  framehash `8e5cbb4c`, byte-identical twice. Menu demonstrated
  by script: new game E1M1 on Hurt Me, quit confirm, options
  toggles, save-name input. `cargo test --release` 77 passed,
  hostcheck 0 errors, `check_catalog.py` passes, 0 derives,
  no unsafe, no banned std in guest code. Pushed.
  Still open (later phases): renderer (a level draws black in
  phase 2), sound/music, saves (slots all "empty slot"), the
  palette gamma, the intermission/finale/status bar/automap.
  Corrections made in phase 2: `wad.find` uppercases the query
  (vanilla `W_CheckNumForName`); letter keys are lowercase
  (the SDL/doomgeneric event stream carries lowercase, and the
  menu confirm/abort keys are lowercase 'y'/'n'); menu
  shortcuts only move the skull (they do not call the routine
  or set lastOn); Save slots are always selectable, Load slots
  take their status from `M_ReadSaveStrings`; opening the menu
  does not pause (vanilla); `-playdemo` skips `D_StartTitle`
  (a demo deferred before the first tic is otherwise clobbered
  by the attract advance).
- **Phase 3 — play simulation.** `p_setup` + `p_map` + `p_mobj` +
  `p_tick` + `p_user` + `p_enemy` + `p_inter` + `p_spec` (doors,
  floors, ceilings, plats, lights, switches, teleports) + `p_sight` +
  `p_pspr` + `p_saveg`. E1M1 playable from the menu.
- **Phase 4 — renderer.** `r_main` + `r_bsp` + `r_segs` + `r_plane` +
  `r_things` + `r_draw` + `r_data` + `r_sky` + `v_video` full.
  Pixel comparison against a reference render (framehash of the
  demo playback, twice byte-identical).
- **Phase 5 — sound + music.** `s_sound` mixing through
  `audio_submit_stereo`; MUS/OPL music (reference in `music/`,
  ported, not copied). Saves through `save_read`/`save_write`.
  `f_finale`, `f_wipe`, `wi_stuff`, `st_stuff`, `am_map`,
  `m_cheat`, `m_config`, `m_controls`, ENDOOM.
- **Phase 6 — finish.** Full playthrough check (E1M1–E1M9
  completable via demo/scripted input), determinism (demo hash
  twice byte-identical), frame times vs the 10 ms standard,
  optimisation. Out of scope: multiplayer / netgame (`d_net`),
  extra WAD/mod loading, DeHackEd.

## Verification bar (same as TM2/Blast)

Host-faithful stub check 0 errors; `cargo test --release`
passing; `cargo build --release` clean; `check_catalog.py`
passing; 0 `#[derive]`; boot to title, demo playback, and
input-driven E1M1 gameplay with the WAD; determinism check
twice byte-identical; frame times reported honestly against
the 10 ms standard (zero frames over 10 ms, not just means).
