# Super Mario Sunshine — native Rust GamePKG direct port (`0.2.431`)

This package is a native Rust direct-port foundation for **Super Mario Sunshine
(GMSE01, North America, revision 0)** on the GamePKG compatibility layer. It
does not contain Nintendo code or Nintendo assets. It loads disc data only from
a player-supplied image at runtime through `crate::gamepkg::*`.

The current build validates the NA disc header, reads FST entries, decodes
Yaz0/RARC archives, reads BTI/BMG data, streams real AFC music, decodes
AAF/BARC/BMS/IBNK/WSYS/AW audio for disc-backed stage music and sound effects,
including retail event IDs for AP-switch, objective-clear, stomp, and FLUDD cues,
parses real `map.col`/`map.bmd`/`scene.bin` stage data, uses retail COL collision metadata,
and draws decoded BMD geometry with GamePKG `native_graphics = "textured-v1"`.
The corrected `IdxGroup` record layout recovers the retail object set from
`scene.bin`: Mario spawn, 18 visible coins, 13 hidden `WaterHitHideObj` coins,
one Shine, and all 38 Delfino0 enemy/NPC actors, including `LoopTelesa`,
`BoxTelesa`, `MarioModokiTelesa`, and Monte NPCs. Retail Telesa tails supply graph IDs and Modoki disguise indices, while
`/data/params.szs` → `enemy/telesa.prm` supplies retail health, damage, fade,
loop visibility, fly, march, and search parameters. These real positions and
rotations drive placement every frame instead of being overwritten by synthetic
episode formulas.
BMD rendering now decodes VTX1 POS/TEX0/CLR0 arrays by their real nonzero
offset table entries, parses SHP1 VCD `GX_INDEX16` attributes, carries per-corner
texture/color indices through triangle packets, and samples decoded TEX1/BTI
textures per triangle corner. Native BMD frames render into a retained target and
are promoted through bounded async readback into an image base layer, so the
real BMG/HUD/menu text is composited over decoded scene geometry rather than
suppressing the UI. On retail Delfino0 this yields 94 materials,
99 textures, 91 textured material bindings, 91 decoded bound textures, 6,208
TEX0 entries, 2,472 CLR0 entries, 135,804 textured triangle corners, 135,963
vertex-colored triangle corners, and 131,127 texture samples.
Pure-Rust RVZ decoding is included in the package source.

This is still a **partial port**, not a complete or content-accurate game.
Actor scripts/AI, full J3D TEV/material fidelity, final JAudio/MSound
track/voice fidelity, cutscenes, and the remaining stage-specific systems are not
implemented. Real AAF/BARC/BMS/IBNK/WSYS/AW stage music and disc-backed SFX
clips are active, but final mixing fidelity remains approximate. Mario/FLUDD,
camera, Telesa motion, spawn selection, progression, and HUD now consume retail
PRM/scene data, although some rendering and actor-behavior approximations remain.
See `HOST_CHANGES_REQUIRED.md` for the GamePKG host work still needed for full
retail fidelity.

## Supported input

- Game ID `GMSE`, maker `01`, revision `0` only.
- Native reader support: `.iso`, `.gcm`, `.ciso`, NKit `.iso`, and RVZ v1 with
  zstd-compressed groups.
- RVZ is decoded in pure Rust; no external decoder, plugin, or extracted asset
  is required.
- Do not commit or package Nintendo ROM data.

## What is built now

- `native_services = true`, standalone `game_main()`, no compatibility-layer
  changes.
- Disc-backed `/common/2d/stagename.bmg` and `scenarioname.bmg` text indexed
  through retail shine-stage/shine-ID tables, shown on title and play HUD.
- Disc/FST reader, Yaz0 decoder, RARC walker, BTI icon decode, BMG text decode,
  AFC music decode/streaming, and AAF/BARC/BMS/IBNK/WSYS/AW stage-music decoding
  in Rust.
- Stage loading from the disc: Yaz0 scene archive, RARC extraction,
  `scene.bin`, `map.col`, and `map.bmd`.
- Canonical retail COL group parsing: vertex data, triangle indices, BGType
  flags, per-triangle custom data, sound/attribute bytes, floor/ceiling/wall
  queries, and spawn/contact resolution.
- J3D2 BMD vertex and shape parsing, native indexed draws, and a projected
  fallback when native graphics are unavailable.
- Real VTX1 arrays: POS, TEX0, and CLR0 are decoded from the nonzero VTX1 offset
  table in offset order. Vertex formats use the J3D component-count mapping,
  including POS `compCnt=1` for XYZ.
- SHP1 VCD packets: index types `GX_INDEX8`/`GX_INDEX16` carry real POS, TEX,
  and CLR indices per triangle corner; the `0xffff` skip sentinel is honored.
- Material/texture sampling: MAT3 color/texNo bindings and TEX1/BTI frames are
  decoded; each triangle corner's material color and CLR0 vertex color are
  carried in the 64-byte `textured-v1` vertex alongside real TEX0 UVs.
  Consecutive triangles are also batched by texture slot, filter, and wrap; one
  decoded BTI frame per slot is uploaded as an RGBA8 GPU texture with its retail
  mip chain and bound with sampler flags derived from TEX1 metadata. Real
  `delfino0.arc/map.bmd` supplies 28 mipmapped bound textures and 123 extra
  mip levels. GX `RGBA8` and `CI14x2` BTI formats are also decoded from their
  retail tiled layouts. CPU-side texel sampling remains for validation and
  fallback data, while full J3D TEV chains remain follow-on work.
- MAT3 render-state indices for culling, Z compare/write, alpha compare, and
  blending are converted into bounded 27-word host state variants. Consecutive
  triangles sharing a state are submitted as one state-pass batch, while the
  default pipeline remains unchanged for legacy materials. Pending or failed
  variants block their state pass rather than silently drawing with the default
  pipeline.
- Real `scene.bin` node/IdxGroup parsing: object names, positions, rotations,
  and scales are kept in `StageRuntime`, then projected through the same bounds
  as the native BMD draw so spawn/coin/Shine/NPC placement persists across
  frames instead of being replaced by episode-indexed synthetic layout.
  The retail Delfino0 `scene.bin` currently yields 18 coins, one Shine, and
  all 38 enemy/NPC objects; world arrays were expanded to 64 slots and retail
  Telesa actors now load `telesa.bmd`.
- Native save file `sms-progress.bin`: 160-byte `SMS3` layout. Header fields
  remain `mask@4`, `collected@8`, `episode@12`, `shines@13`, a big-endian
  64-bit defeated-enemy mask at 14, 15 shine flag bytes at 22, stage/flags/
  scenario at 37-39, gold and red coin totals at 40 and 44, nine big-endian
  coin records at 48, eight 64-bit blue-coin flag words at 84, a 64-bit
  taken-coin mask at 148, and a `CIN1` marker at 156. Gold/red/blue coin
  counters and one-time coin-record pickups persist across stage loads.
  Legacy 8/16/24/40-byte `SMS3`, `SMS2`, and `SMS1` saves are still read and
  mapped forward.

## Controls

| Action | Keyboard / pointer | Gamepad |
| --- | --- | --- |
| Strafe | `A`/`D` or left/right arrows | D-pad left/right or left stick X |
| Move forward/back | `W`/`S` or up/down arrows | Left stick Y |
| Turn camera | `,`/`.` | Right stick X |
| Jump | `Space` | D-pad up or south face button |
| Spray FLUDD | `F` / left shift | D-pad down, east face button, right trigger |
| Hover / rocket | Hold jump + spray with hover/rocket nozzle | Hold jump + spray with hover/rocket nozzle |
| Cycle nozzle | `Q` | Left bumper or left trigger |
| Page BMG text | `E` | Select or mode button |
| Toggle details | `F4` / `Z` | North face button |
| Toggle stats overlay | `` ` `` (backquote) | — |
| Toggle fullscreen | `Alt+Enter` | — |
| Pause/resume | `P` | Start |
| Restart/checkpoint | `R` | — |
| Start from title | jump/spray/pause/action/start/tap | Start/action |
| Close game | `Escape` or `Alt+F4` | `Escape` only |

Touch/pointer buttons are drawn during gameplay and map to the same semantic
actions.

The host CLI's `--render-scale 2` (or `1`..`4`) selects the internal scene
resolution. The scene is rendered into that target, then stretched to the
current window rectangle on presentation, so independently resizing the window
keeps the game view filling it without recreating gameplay coordinates. The
stats overlay reports both the window size and the active internal resolution.

## Package artifact

The current signed artifact is `dist/sms-port-0.2.431.gamepkg`.

- SHA-256: `ee408173b6951d34012346ee85afa0680613ad64813440b7ca0a327fb59aaee1`
- Creator key: `80e921fb4c3edd743234ed7947cab3add88febd2dd0b4e84ec5fcb50622aa379`
- Verified with `gamepkg verify` and with `--trusted-key`.
- Clean-home install, native build, and real-RVZ fullscreen smoke completed;
  the 12-second smoke exited cleanly with accepted status `0` (status `124` is
  also accepted for a smoke that remains alive until the timeout) with no crash
  or renderer failure.
- Older `dist/sms-port-*.gamepkg` artifacts were removed; only the current
  artifact remains.

The package version, Cargo crate version, lockfile version, and manifest lock
hash must all be updated before reinstalling a changed package.

## Layout

- `package/manifest.toml` — signed package manifest; `native_services = true`,
  one required ROM, input/audio/save permissions, 4 GiB hard memory limit.
- `package/source/Cargo.toml` — dependency-free crate.
- `package/source/Cargo.lock` — pinned lockfile; its SHA-256 is in the manifest
  for the engine build cache key.
- `package/source/src/*.rs` — native disc/image readers, RVZ/zstd decoder,
  archive/texture/message/audio decoders, controls, save, world, renderer,
  sound, and entrypoints.
- `dist/sms-port-0.2.426.gamepkg` — previous signed artifact.
- `dist/sms-port-0.2.427.gamepkg` — previous signed artifact.
- `dist/sms-port-0.2.428.gamepkg` — previous signed artifact.
- `dist/sms-port-0.2.429.gamepkg` — previous signed artifact.
- `dist/sms-port-0.2.430.gamepkg` — previous signed artifact.
- `dist/sms-port-0.2.431.gamepkg` — current signed artifact.
- `package/source/target` and `package/target` are build outputs and must be
  removed before packing.

## Build and run

Requires the pinned GamePKG `0.1.38` CLI with desktop/native support and its
matching native SDK, plus Slang 2026.19 available through
`GAMEPKG_SLANG_ROOT`. The release driver stages and restores the SDK around
the native build; normal unpinned builds require it installed at the shared
SDK path. The pinned binary SHA-256 is
`ab96b526052413d0a33bdb953e3d0f78406b2f493338b1b35786d456e4458fb3`; the
matching native SDK SHA-256 is
`86290d9a1a9fec2649a7c4b683261d84b5cea34ad438b0db578c926032078b0c`. See
`HOST_CHANGES_REQUIRED.md` for remaining fidelity work.

```bash
GAMEPKG=/home/user/.local/opt/gamepkg/gamepkg-0.1.38-linux-x86_64/bin/gamepkg
ART="$PWD/dist/sms-port-0.2.431.gamepkg"

rm -rf package/source/target package/target
$GAMEPKG pack ./package -o "$ART" --key /path/to/dev.key
$GAMEPKG verify "$ART" --trusted-key <creator-public-key>
$GAMEPKG install --trust-creator "$ART"
GAMEPKG_SLANG_ROOT=/path/to/linux-slang-2026.19 $GAMEPKG build com.gamepkg.sms-port --target native
$GAMEPKG run --fullscreen --rom /path/to/GMSE01.rvz com.gamepkg.sms-port
```

For reliable native graphics validation, use a real Vulkan display
(`DISPLAY=:0`). Xvfb fails with `vulkan: No DRI3 support detected`.

## Status

- Native, `crate::gamepkg::*`-only port foundation on GamePKG.
- Real disc data is parsed and used at runtime; RVZ is supported in-package.
- Debug-only logs, counters, sample harnesses, and stale signed artifacts were
  removed in `0.2.318`; real scene-object placement replaced overwritten
  synthetic placement in `0.2.319`; full IdxGroup object recovery arrived in
  `0.2.320`; real VTX1/SHP1/MAT3/TEX1 per-corner material sampling arrived in
  `0.2.321`; full title AFC and disc-backed BMS/IBNK/WSYS/AW stage music arrived
  in `0.2.324`; strict AAF/BARC/BMS/IBNK/WSYS/AW disc-backed SFX clips arrived
  in `0.2.325`; all 38 retail Delfino0 enemy/NPC actors, 64-bit defeat
  persistence, retail Telesa tails, Loop/Box/Modoki behavior profiles, and
  actor visibility/alpha sync arrived in `0.2.327`; disc-loaded Telesa PRM tuning arrived in `0.2.328`.
  `0.2.337` completed scene-backed progression and camera/actor fidelity; `0.2.338`
  adds persistent gold/red/blue coin totals, nine one-time coin records, a
  taken-coin mask, one-time activation of the parsed 100-coin Shine event, and
  the 160-byte `CIN1` save layout. `0.2.339` adds `WaterHitHideObj` tails from
  `scene.bin`: 13 hidden Delfino0 coins wait unseen, reveal on water spray with
  the retail 50-unit lift and parsed throw speed/vertical speed/frame timer,
  suppress already-collected blue coins, and share the persistent coin counters.
  `0.2.340` parses MAT3 cull/Z/alpha/blend state into bounded host-prepared
  state variants and splits draws by state runs; hidden-coin water hits now use
  the retail 50/80 water attack volume against the scaled 60/20
  `WaterHitHideObj` damage volume instead of a Mario-centred radius.
  `0.2.341` submits pending MAT3 state variants through the state pass so the
  host can report Busy, and `0.2.342` makes preparation failures and non-busy
  state-pass failures block the pass explicitly. `0.2.343` corrects WSYS C-DF
  lookup so virtual wave IDs select the retail AW record by control index,
  giving disc-backed coin, spray, nozzle, and other SFX their correct sample,
  key, and rate. `0.2.345` selects mission Shines by retail scene tail event ID
  instead of first-scene order, applies the retail `-1 → 120` remap, and
  preserves the 100-coin Shine event and first-Shine fallback.
  `0.2.345` adds scene-wired Kukku shot behavior: retail stage/global PRM lookup,
  strict 800-unit planar search, the retail shot timer, a fixed three-ball pool
  per Kukku, `vy -= 0.9` then `velocity *= 0.94` projectile physics, 30/30 hit
  volume, collision-ground death, pollution stamps, the disc-backed bird-shot
  cue `MSD_SE_EN_TORI_SHIT` (`0x28F3`), and projected ball rendering.
  `0.2.346` adds retail Telesa find/escape/give-up nerves: `MsIsInSight`
  awareness-sphere and PRM cone detection, `unk150 = 0x12` escape routing,
  `TGraphWeb::getEscapeFromMarioIndex` node selection, visible-flag node
  switching, give-up and attacker-resign distances, and counter-observable
  state transitions without changing freeze/fade or PRM gameplay values.
  `0.2.347` completes those nerves with retail `walkBehavior(1/2, 2.0)`:
  escape and generated-attacker Telesas move directly to their current node at
  doubled march/turn speed without wander zigzag, measured per tick.
  `0.2.349` fixes the disc-backed SFX stream handoff: mono layout `0` clips
  submit one decoded sample per source frame, cap each submit at the host's
  1600-frame atomic limit, advance the voice only after acceptance, and respect
  the low-water queue so all 23 SFX actually play instead of being silently
  rejected as oversized stereo-shaped mono submissions.
  `0.2.349` adds retail `MSHandle` category volume and camera-distance volume
  to disc-backed SFX: each trigger sets bounded GamePKG gain from the sound
  ID's category bus volume and retail 1200-unit full-volume distance, and
  positioned cues (coins, one-ups, Kukku shots, stomps, checkpoints, objective
  clears, and Shine completion) use camera-space listener distance.
  `0.2.350` adds retail `TNerveTelesaImitate` gating for `MarioModokiTelesa`:
  outside stages 7/14 the disguise stays visible while the Telesa body becomes
  inert after 500 ticks; inside those stages it turns in place, targets Mario at
  tick 10, reveals only through strict `MsIsInSight` awareness or the one-shot
  `resetBaseGround()` water signal, and plays disc-backed `0x2937`. The 24th
  strict SFX clip is loaded from the retail AAF/BMS/AW assets.
  `0.2.351` completes the retail Kukku knockdown lifecycle: water hits enter
  `TNerveKukkuFall` only outside fall/recover states, the first fall tick sets
  `-water_power_y` and drops coins once, `doHabataki()` uses retail air friction
  and strict `-0.1` stopping, graph motion yields to the active Kukku nerve,
  ground contact kills on the next tick with the 1000-unit pollution stamp, and
  a strict 45-tick air timer returns to graph wandering. Drop bursts use the
  retail `{3,3,1,2}` table with a 10-coin cap and one 1-UP on the next
  `dropCoins()`, while existing ball kills keep the 500-unit stamp and all cues
  reuse the 24 strict disc-backed SFX clips.
  `0.2.352` corrects retail spine timing for the Kukku fall outcome: water hits
  no longer force the airborne flag, scene Kukkus initialize as airborne, a
  grounded fall defers `TNerveSmallEnemyDie` by one tick, and a stopped flap
  defers `TNerveKukkuRecoverGraph` by one tick while preserving the fall-tick
  velocity and 1000-unit death stamp.
  `0.2.353` adds retail Kukku spray feedback and damage ordering: each water hit
  triggers the disc-backed spray cue before the one-shot cooldown gate, Kukkus
  start with retail one-HP health and lose at least one HP per accepted hit,
  `spray_cooldown` advances independently of the `unk1A4` ignore timer from
  `1` to `30` before clearing, and stomps/tramples route through
  `TNerveSmallEnemyDie` with deferred death, clear, and 1000-unit pollution
  stamp instead of instant synthetic deactivation.
  `0.2.354` adds retail Gesso-family lifecycle wiring for `Gesso`, `LandGesso`,
  and `SurfGesso`: stage-local/global `enemy/gesso.prm` supplies retail health,
  attack/freeze timing, search and pollution geometry, fall gravity, and water
  knockback speeds. Chilled upright Gessos take PRM `18/5` knockback into a fall,
  wandering Gessos freeze on spray with `4/5` displacement, water feedback stays
  audible during the one-shot 1..30 cooldown, freeze exits on the strict
  `freeze_wait + 1` tick, pollution fires only past `pollution_interval`, and
  close-range punches use the retail `attack_wait` gate. Lifecycle cues reuse the
  24 strict disc-backed SFX clips; BCK indices, mouth joints, random jitter,
  retail-only voices, and particles remain intentionally out of scope.
  `0.2.355` adds retail `mushroom1upR` timing for the Kukku tenth drop: the
  one-up becomes collectable only after 120 frames, lives 1200 frames when
  missed, refills health and FLUDD water on pickup, is excluded from the stage
  coin counters, and trails Mario around the 180-frame orbit before the
  terminal kill check. `0.2.356` adds the remaining retail `mushroom1upR`
  pre-pickup behavior: after landing the one-up accelerates away from Mario at
  the retail 3.8 units per frame, and pickup increments the persistent Mario
  one-up count instead of a scene-coin counter. `0.2.357` adds the retail
  terminal blink cue: during the last 240 frames of the one-up state the draw
  entry appears for three of every six move ticks, without changing pickup or
  collision behavior. `0.2.358` adds real disc-backed Pakkun PRM plumbing:
  stage-local `enemy/pakkun.prm` is preferred before `/data/params.szs`, parsed
  into a bounded 46-field parameter set, and applied to kind-12 scene enemies;
  the real PRM supplies 500-frame ready time, 1200 shoot range, 20/15 seed
  speeds, and the 300-frame fallback damage-hide time. `0.2.359` drives kind-12
  actors with a retail-derived Generate/Appear/Stay/Shoot/Freeze state machine:
  seed appearance checks every fifth frame, `shootIn()` and `shoot()` cues at
  frames 60 and 70, seeded horizontal launch speed with `vy = -5`, retail
  seed gravity/bounce damping, water freeze with the 50-unit ignore height and
  `HP > 5 → -= 4`, and Stay stomps surviving through a 300-frame hide state.
  `0.2.360` wires the retail scene identity discovered on the disc: real
  `StayPakkun` nodes are counted kind-12 enemies, load `pakun.bmd`, trigger
  stage-local Pakkun PRM, and project the real 21 disc placements in stages 2
  and 55 into live world actors; `PakkunManager`/`BossPakkunManager` remain
  inert scene nodes. `0.2.361` loads the separate retail
  `/enemy/staypakkun.prm` used by `TStayPakkun::getSaveParam()` after
  stage-local override lookup, applies its 45 real records only to
  `StayPakkun`-derived kind-12 actors, and makes their health, seed
  timing/range/speeds, search, pollution, and hide timers diverge from generic
  Pakkun values (1000-frame ready, 1500 shoot range, 255 HP).
  `0.2.362` adds retail BAS animation-state cueing to kind-12 Pakkun actors:
  nerve entry selects the real `pakkun_bastable` index for SET, WAIT, HIDE,
  SHOOT, FREEZE (`UNK6`), and Stay stomp `CRUSH_TO_HIDE`; shoot-in/shoot cues
  are driven from the shoot animation frame at retail frames 60 and 70; water
  freeze cycles `UNK6 → UNK4 → UNK5` before returning to Stay; and all cues are
  observable through per-enemy animation index/frame plus counters without a
  renderer or asset-path change. `0.2.363` replaces hardcoded Gesso pollution
  shot motion with the disc's `gesso.prm` launch speed, launch gravity, and
  mouth-forward spawn offset: shots use retail `calcVelocityToJumpToY` timing
  against a seeded ±100-unit Mario-target jitter, zero launch speed when the
  enemy is upside down, and per-shot gravity from the same PRM record.
  `0.2.364` corrects the retail water-knockback clamp: scaled `vx`/`vz`
  components below 5 units are pushed to ±5 with their own sign instead of the
  previous mis-signed branches, while zero-x still resolves to the retail -5.
  `0.2.365` removes the synthetic upward water-knockback impulse: retail builds
  the chill knockback vector with `y = 0` before applying `mSLHitWaterSpY`, so
  the port now leaves `velocity_y` at zero and lets the retail fall gravity act.
  `0.2.366` adds retail's consuming `unk165` re-spray latch: spraying an already
  frozen Gesso extends the freeze instead of restarting it, and the next timeout
  tick clears the latch and exits normally. It also restores retail coin healing:
  gold remains +1 HP while red and blue coins grant +2 HP with add-then-clamp
  semantics against the port's health cap. `0.2.367` adds direct `GX_TF_IA8`
  texture decoding: the existing 4x4 tile packer now feeds real IA8 intensity
  and alpha through the CPU material bake, restoring MAT3-bound disc textures
  that previously failed with `Err(-5)` without changing the host API.
  `0.2.368` adds the representable retail SE arbitration subset: a live SFX with
  the same ID is coalesced instead of allocating another stream, and its gain is
  refreshed for the new listener distance; a finishing voice still permits a
  fresh cue. `0.2.369` applies retail `JAISoundInfo::mPriority` arbitration when
  all eight SFX voices are occupied: a new cue may replace only a strictly less
  important live voice, with finishing/age tie-breaks, while equal or more
  important voices and same-ID coalescing remain untouched. `0.2.370` applies
  retail `u8` Shine-event narrowing: IDs `>= 120` (including the disc's two
  event-`120` Shines in stage 12) set flag `0` instead of being discarded, while
  normal-table fallback IDs remain authoritative. `0.2.371` holds a frozen
  Normal/Loop Telesa visibly opaque while its freeze nerve is active: the
  appear counter is suppressed just like Box/See Telesa, but ordinary unfrozen
  Telesa still fades out on the retail PRM timer. `0.2.372` corrects CMPR
  texture decoding to retail's four 4x4 blocks per 8x8 tile (32 bytes, not 36),
  restoring 91 decoded MAT3 textures and 131,127 baked pixel samples in retail
  `delfino0.arc/map.bmd` instead of silently failing most CMPR-bound materials.
  `0.2.373` carries disc-backed `JAISoundInfo::mSwBit` from `AAF` sound records
  into SFX clips: `NoDistanceVolume` bypasses attenuation and the retail curve
  field selects one of eight distance spans, with the legacy gain helper kept as
  the curve-0 wrapper. `0.2.374` normalizes blue-coin scene events through
  retail's `u8` boundary and 50-slot per-stage-group flag layout: ids `>= 50`
  wrap to slot 0, groups 0 and `>= 10` clamp to group 1, and stage 7's disc
  event 22 now persists at flag 272 instead of raw bit 22. `0.2.375` aligns
  StayPakkun stomp acceptance with `TStayPakkun::isHitValid()`: every nerve
  except StayAppear and StayHide now crushes to the StayHide nerve, so a stomp
  while frozen or shooting no longer fails silently. `0.2.376` reads
  `ResTIMG.wrapS/wrapT` from real BMD texture headers and applies GX clamp,
  repeat, and per-axis mirror independently in the CPU material bake; retail
  `delfino0.arc/map.bmd` keeps its 91 decoded textures and 131,127 samples while
  switching mirrored texels to the retail hash. `0.2.377` gives wandering Gesso
  the retail fixed world-`+Z` pollution sight cone from `getSightDirection()`,
  so a 180-degree actor yaw no longer makes a player directly ahead invisible
  while the projectile spawn offset keeps using actor yaw. `0.2.378` parses
  MAT3 `J3DTexMtxInfo` SRT matrices from real stage data and bakes the 2x3
  transform before GX wrap sampling; `delfino0.arc/map.bmd` keeps 13 matrices,
  14 non-identity material bindings, 91 decoded textures, and 131,127 samples
  while changing the material bake to the retail UV hash. `0.2.379` reads
  `ResTIMG.minFilter/magFilter` from real BMD texture headers and bakes LOD-0
  bilinear samples for linear-filtered textures while preserving wrap modes and
  sample counts; `delfino0.arc/map.bmd` keeps 91 decoded textures and 131,127
  samples with 63 linear-min, 28 trilinear-min, and 91 linear-mag bindings.
  `0.2.380` applies retail `TCoin::appear()` untouchability to spray-revealed
  hidden coins: real Delfino0 `WaterHitHideObj` coins are visible and launched
  immediately but cannot be collected for 120 gameplay frames, with frame
  deadlines tracked per coin and pickup counters for verification; ordinary
  scene coins, hidden blue-coin persistence, and lifetime expiry are unchanged.
  `0.2.381` clears the retail stage-int red-coin count on every stage/scenario
  setup by routing select-menu restarts and Shine transitions through a shared
  save helper; gold counts remain retained within a shine group, while the 160-byte
  `CIN1` layout and all other persistent counters are unchanged.
  `0.2.382` stores the raw gold-coin stage record through retail
  `incGoldCoinFlag` semantics: the record follows a new high-water gold count
  instead of incrementing to a 999 cap, while HUD-side clamping remains a
  display concern; save layout, coin totals, and Shine behavior are unchanged.
  `0.2.383` matches retail PRM record walking: unknown-size payload records are
  skipped and the remaining declared records still load, instead of rejecting
  the entire file. Real `enemy/namekuri_b.prm` now loads 35 known fields past
  its two unregistered 16-byte records, while truncated unknown payloads still
  fail closed.
  `0.2.384` migrates the signed native package from `vertex-color-v1` to the
  host-reviewed `textured-v1` profile in GamePKG 0.1.28. BMD draws now use the
  pinned `shaders/textured_v1.slang`, 64-byte float4/float2/float4/float4
  vertices with real UV/material params, a 64-byte modulation uniform, and one
  bound texture/sampler pair while preserving the existing CPU-baked retail
  texel colors and MAT3 state variants.
  `0.2.385` replaces the temporary white texture with real decoded BTI frames
  bound through `textured-v1`. Batches now split on texture slot, TEX1 filter,
  and wrap mode; each slot's RGBA8 frame is uploaded and cached for the frame,
  with sampler flags derived from the disc texture header. Actor geometry carries
  its own texture frames/filter/wrap vectors, and the shader receives material
  times CLR0 vertex color with real transformed TEX0 UVs.
  `0.2.386` decodes and uploads the retail BTI mip chains exposed by
  `ResTIMG.mipmapEnabled`/`mipmapCount`. Each bound texture keeps its LOD-0 RGBA
  frame plus flat packed lower levels, and `textured-v1` writes every level into
  the GPU texture so the host sampler can perform linear or nearest LOD filtering.
  Real `delfino0.arc/map.bmd` yields 28 bound mipmapped textures with 123 extra
  levels; the 12-second real-ROM smoke still exits cleanly.
  `0.2.387` adds GX `RGBA8` (two-plane AR/GB 4x4 tiles) and `CI14x2`
  (14-bit palette indices with the existing IA8/RGB565/RGB5A3 TLUT formats) BTI
  decoding, closing the remaining standard texture-format gaps while leaving
  the real Delfino0 decode hashes unchanged.
  `0.2.388` carries each bound TEX1 header's min/mag/mip filter selection,
  1/8-step min/max LOD bounds, and S/T wrap modes into bounded host sampler
  descriptors created through the sampler service and submitted per draw with
  the existing state pass; raw LOD bias is preserved in the decoded frame for
  validation only because the current host sampler API has no bias field. Real
  `delfino0.arc/map.bmd` yields 91 decoded sampler signatures with 63/28
  min-filter values, 17 textures clamped at LOD 4 and 11 at LOD 5, 8 recorded
  nonzero biases, and 88 repeat-U wrap modes.
  `0.2.390` consumes the native launch render-scale service to select a 1x-4x
  internal scene target (including `--render-scale 2`), recreates it on resize,
  and presents it stretched through the existing window rectangle. It adds a
  backquote stats overlay showing window/internal sizes, scale, frame time,
  draw count, enemy count, and stage, plus Alt+Enter fullscreen toggling and
  Alt+F4 close handling that does not trigger the F4 details panel.
  `0.2.390` maps GX blend factors 6/7 to host factors 8/9, keys owned sampler
  descriptors by the complete TEX1 signature instead of texture slot, and
  applies BTI `maxAniso` (1/2/4/8/16) only for fully linear filter chains. It
  replaces generic water-hit cues with the disc-backed `0x6802` clip, and
  distinguishes ordinary `Pakkun` from `StayPakkun` for PRM selection, health,
  and forced-shoot behavior.
  `0.2.391` merges stage-local PRM records over the global tables by key so
  stage overrides win without discarding unrelated global parameters. It reads
  real Pakkun BCK end frames and BAS cue times from the active stage archive and
  uses the `UNK6`/`UNK4`/`UNK5` clip ends for freeze transitions; the retail
  gameplay shoot callbacks remain at frames 60 and 70.
  `0.2.392` merges sparse stage-overlay PRM records over the global tables by
  key, reads Gesso BCK/BAS timing from the active stage archive with disc-backed
  fall and land phases, and selects the first connected logical controller slot
  instead of assuming pad 0. It keeps the PRM and animation paths data-driven
  from the player-supplied disc and adds gate coverage for the merged tables,
  Gesso timing, and controller selection.
  `0.2.393` adds disc-backed boot logos, the retail fade/chime chain, any-button
  skip, persistent movie-seen flags, THP playback for `openingA.thp` and
  `Entrance.thp`, the M-mark wipe, coin lifecycle timing, and kernel-validated
  decoder modules. `0.2.394` removes the last unapproved `RawVec::grow_one`
  import from the native object by using fixed-size THP/movie buffers, allowing
  the pinned GamePKG `0.1.31` native build audit to pass without a host
  allowlist change.
  `0.2.395` corrects BTI IA4 bit replication, THP's GX-equivalent integer
  YUV-to-RGB conversion, per-packet ADPCM reconstruction, audio-track selection,
  stable movie deadlines, PAL/NTSC cadence plumbing, timed BMS/INST/PER2 audio
  parameters and envelopes, AAF-derived SFX IDs, three bounded music handles,
  the `SFX_TO_WATER` identity, retail Gesso water-surface death, and the
  FlowerCoin/Kukku one-up split. It also resolves EventTable records from
  `map/tables.bin` against scene instance names, adds the harnessed native
  SPCB container parser/interpreter core and bounded name registry (gameplay
  dispatch remains pending), and expands `HOST_CHANGES_REQUIRED.md` with the
  remaining host-side renderer, THP/VI/DAC, audio-control, text/font, and SIMD
  gaps.
  `0.2.396` wires retail SPCB `.sb` discovery from stage and common archives
  into bounded per-frame watchers. Native call dispatch now consumes
  argument-keyed `getSystemFlag` returns for the red-coin count and switch
  flag, drives system flags/timers, event IDs, Shine, miss and game-over
  outcomes, captures retail talk message IDs, and handles unary SPCB
  `neg`/`not` operands. The focused runtime/SPCB checks and native scanner
  compile cover this increment. Exact script-driven presentation still needs
  the host renderer/font/audio/THP primitives listed in
  `HOST_CHANGES_REQUIRED.md`.
  `0.2.397` extends SPCB gameplay dispatch with retail two-STR Shine arguments,
  hidden-sign NPC handle resolution, red-coin/timer and BGM/balloon call
  outcomes, talk-message consumption, six bounded native builtin returns,
  target-aware `setEventID`, and the `RedCoinSwitch` actor branch. Focused
  SPCB/runtime checks and the native scanner compile cover this increment.
  Exact script-driven presentation still depends on the host renderer/font/
  audio/THP primitives listed in `HOST_CHANGES_REQUIRED.md`.
  `0.2.398` fixes target-aware `setEventID` STR arguments to resolve the
  exact Shift-JIS scene-object name length, so the manievent event ID is
  assigned to the named Shine object instead of being dropped. Focused
  synthetic and real-script runtime checks cover the correction; exact
  script-driven presentation remains host-primitive dependent.
  `0.2.400` resolves SPCB Shine lifecycle calls against exact retail scene
  objects: `appearShine` (including the red-coin Shine/camera pair),
  `appearShineFromNPC`, `appearShineFromNPCWithoutDemo`,
  `appearShineFromKageMario`, and `appearShineForWoodBox` (both indexed
  woodbox Shines and the woodbox camera) resolve the named/handle target
  through the bounded name registry, while `killShine` clears only that
  target and suppresses its immediate reappearance. Scripted `setNextStage`
  now consumes the retail stage-first/scenario-second stack order; `-1`
  scenario is resolved by the progression table, and the explicit stage and
  scenario override the next transition. Focused runtime checks and real
  stage-script regressions cover target resolution and stage requests.
  Exact script-driven presentation still depends on the host primitives
  listed in `HOST_CHANGES_REQUIRED.md`.
  `0.2.431` adds bounded hidden-container trigger metadata for exact
  `WaterHitHideObj` and `WoodBox` scene names. `WoodBox` now reuses the
  retail hidden-coin tail and a landing-from-above hip-drop proxy to reveal
  hidden coins, while spray reveal remains the `WaterHitHideObj` path. This
  is guest-side metadata/trigger bookkeeping only; no retail hip-drop hit
  message, fruit/basket/picture/twin linkage, live actor identity, camera,
  or exact hidden-object lifetime/presentation is claimed.
  `0.2.430` adds a bounded generated red-coin lifecycle for the exact
  `"赤コイン用スイッチ"` / `"赤コイン 0".."7"` names. The script-visible mirror
  derives spawn, taken, completion, disappear-frame and centisecond timer state
  from the existing switch countdown and system flag, with name-only dispatch
  and no symbol-index semantics. Pooled actor reuse, HUD timer rendering, demo
  camera playback, live actor identity and exact actor lifetime remain
  host-blocked or unclaimed; gameplay dispatch stays guest-side.
  `0.2.429` publishes bounded SPCB intent for the two exact gate-open trace
  strings and for `maniCoinFallDown`. Name-only dispatch uses the shared void
  slot, never script-local symbol indices, and records fixed IDs rather than
  raw strings or host objects. Console printing and the retail star/coin
  presentation remain host-blocked; no rendered effect or live actor lifetime
  is claimed.
  `0.2.428` adds a bounded script-mode shadow for `fireStartDemoCamera`.
  Exact ASCII and Shift-JIS camera-name requests, dispatched by name and never
  by symbol index, flip script-visible `isGameModeNormal`/`isDemoMode` returns
  for two deterministic ticks and then restore the existing safe defaults.
  Duplicate active requests are ignored so local wait helpers cannot stall.
  `checkCurNerve4Npc` remains untouched because live NPC nerve identity is
  host-owned. MarDirector modes, camera lifecycle and real demo completion are
  not claimed.
  `0.2.427` adds bounded sunglasses/shirt state for `changeSunglass`. Retail
  argument `0` means wear: the runtime records sunglasses on, requests fade
  `2`, mirrors script flag `0x5000D`, and marks the shirt present only when the
  bounded shine flag `0x10077` is set. Argument `1` means take off: it clears
  those states and requests fade `3`. Exact ASCII `changeSunglass` name dispatch
  stays guest-side; `TSunGlass` fades and Mario model swaps remain host-blocked
  and are not claimed.
  `0.2.426` adds bounded Monteman race state to the SPCB runtime.
  `startMonteman` dispatches by script name, resolves the exact Shift-JIS
  `モンテマン` name-registry handle, accepts only replay ids `0..=2`, clears
  goal state, and marks the race running with retail state `0x19`; repeated
  selection of the same id while running is idempotent. `monteManReachFlag`
  publishes a bounded zero-argument goal result, and `appearReadyGo` records a
  ready/go request. Native replay playback, path following, actor animation,
  camera, and literal Ready/Go rendering remain host-blocked and are not
  claimed.
  `0.2.425` adds bounded Dolpic woodbox/cube minigame state to the SPCB runtime.
  `isInsideCube` parses the disc `tables.bin` `CubeGeneralInfoTable` and applies
  the retail rotated-box containment test to Mario's position plus `10.0f` Y.
  `checkWoodBox`, `refreshWoodBox` and `killWoodBox` use the exact Shift-JIS
  `ゲーム木箱01`..`ゲーム木箱10` names and bounded `DEAD` live-flag state.
  `setTransScale` now exposes all seven retail arguments and records a bounded
  appearance/SRT outcome, while `startMarioTalking` records talk intent. Script
  locals `placeWoodBox` and `setPattern0/1/2` remain interpreter-local. Real
  actor pointers, native Shine demo/camera effects and Mario pose/animation are
  presentation-host-blocked and are not claimed.
  `0.2.424` extends the bounded SPCB runtime with E-Mario / Shadow Mario gate
  state. `getAddressFromViewObjName` and `getNameRefHandle` now resolve any
  known name-registry entry by exact name or bounded integer handle, never by
  symbol index or raw pointer. `isEMarioDownWaitingToTalk` and
  `isEMarioReachedToGoal` return arg-keyed `1`/`0` for the exact retail states
  `0x0F` and `0x18`; `startEMarioRunAway`, `startEMarioGateDrawing` and
  `startEMarioDisappear` write the retail states `0x10`, `0x17` and `0x09`;
  `startOpenModelGate` records a gate-open outcome by resolved handle; and
  `setNpcBalloonMessage` records the retail message id and duration in pop
  order. The boss-lives side effect of `startEMarioDisappear` is deferred
  because the required stage/scenario is not in `ScriptInput`; balloon text,
  gate animation and audio remain presentation-host-blocked/unclaimed.
  `0.2.423` extends the bounded SPCB runtime with dummy-NPC talk connection and
  talk-forbid state. `connectDummyNpc` validates the exact Shift-JIS dummy-NPC
  name and the disc-derived actor-type proxy, stores the connected handle and
  copies its bounded position/rotation, and returns an arg-keyed `1` or `0`
  without using symbol indices. `onTalkToDummyNpc` clears the retail dead and
  talk-requested live-flag bits and sets the retail `120` talk-forbid count;
  `setNpcTalkForbidCount` writes a bounded `u16` count. Invalid actors leave
  state unchanged. These are gameplay-state proxies over disc-derived registry
  data; full live `TNameRef` identity, raw pointer identity, talk UI and exact
  presentation remain host-blocked/unclaimed.
  `0.2.422` completes the bounded SPCB dispatch of the three retail
  `startAppearJetBalloon` argument branches by symbol name: nozzle `0` with
  count `8`, nozzle `1` with count `10`, and the existing red-coin counter
  branch. The fixed nozzle mask/count state is carried from the interpreter
  outcome into world state, and invalid argument pairs remain no-ops. These
  are gameplay-state proxies for the retail counter branches; exact
  `GCConsole2` HUD panes, digit textures and balloon animation are not drawn
  and remain host/presentation-blocked.
  `0.2.421` extends the bounded SPCB runtime with registry-backed name and
  handle resolution for `getNameRefHandle` and `getAddressFromViewObjName`,
  a talking-NPC proxy for `__forceStartTalk` and `__forceStartTalkExceptNpc`,
  and guest-side shadows for the retail live-actor flag and hit-filter bits.
  `isOnLiveActorFlag` returns the exact masked value, while
  `setHide4LiveActor`, `setDead4LiveActor` and `setFlagNPCDontTalk` mutate
  bounded registry state. `getTalkNPC` and `getTalkNPCName` now prefer the
  captured proxy, `forceCloseTalk` clears it, and the runtime exposes read-only
  registry access for bounded verification. The exact Shift-JIS dummy-NPC name
  is used for except-talk, flag banks reject their strict `*_END` sentinel,
  and script argument keys are used instead of symbol indices. Public
  `SCRIPT_MSF_SHINE_COUNT`, `SCRIPT_MSF_GOLD_COIN_COUNT` and
  `SCRIPT_MSF_EPISODE` query constants and the live-flag value constants are
  exposed as bounded query surfaces; they are not yet consumed by dispatch.
  These are bounded gameplay proxies over disc-derived scene names; no raw
  retail pointer identity, dynamic actor registration, live `TNameRef` graph
  search, talk UI, or exact presentation fidelity is claimed.
  `0.2.420` aligns dynamic coin drops with the retail `TItem`/`TCoin`
  lifecycle available from the disc: scene-loaded coins retain
  `MAP_OBJ_FLAG_UNK10000000` and stay persistent, while dynamic gold coins
  clear that flag through the `appearWithoutSound` equivalent and use the
  retail `120` untouchable plus `480` disappearing frame schedule. Dynamic
  red and blue drops keep the flag, stay untouchable for `120` frames, then
  persist until collected. Hidden `WaterHitHideObj` coins keep their parsed
  duration path, one-ups keep their own life, and respawn/stage attach clears
  all dynamic item state. This is a bounded gameplay integration and does not
  claim exact retail actor presentation, audio, graphics/TEV, VI/DAC, or
  full game fidelity.
  `0.2.419` extends the disc-backed runtime by loading retail `MarioMotor.prm`
  cue counts from the disc at runtime and dispatching bounded exact-frame rumble
  pulses for stomp, damage, and ordinary landing through the existing gamepkg
  `0.1.38` `rumble_frame`/`rumble_stop` interface. Exact motor waveform,
  enforce-jump, and hardware fidelity remain host-blocked/unclaimed; this does
  not claim exact retail audio, graphics/TEV, VI/DAC, or actor-presentation
  fidelity.
  `0.2.418` extends the disc-backed Telesa subset with scene-tail-driven event
  and generic coin drops through `telesa_gen_event_coin()`. A scene enemy's
  tail `param0` now selects the drop: ids `0..0x31` spawn a blue event coin with
  that event id, `200` spawns a red coin, and id `100` or an unregistered tail
  takes the generic gold path. The `100` drop keeps the plain gold launch while
  other unregistered tails use the retail generic-coin offset rotated by the
  enemy yaw with 4x horizontal and 8..16 upward velocity. Stomps of live scene
  Telesas request one drop; generated attackers and Modoki reveals are
  suppressed, and a per-enemy `drop_done` latch prevents duplicate drops.
  Bounded total, blue, red, and gold counters record the result. This is a
  bounded gameplay integration and does not claim exact retail audio,
  graphics/TEV, VI/DAC, or actor-presentation fidelity.
  `0.2.417` extends the disc-backed port with retail slip parameter data and
  bounded surface-aware movement gating. `params.szs` now supplies `mario.prm`
  slip thresholds plus the normal, oil, all-surface, slider, water-ground,
  water-slope, Yoshi, and steep-slip profiles; floor contact selects the active
  profile for speed scaling and jump eligibility. This is a bounded PRM-driven
  integration and does not claim exact retail slip animation, collision
  response, or full physics fidelity.

  `0.2.416` extends the disc-backed HamuKuri subset with a bounded
  football search: `mSLSearchActorTimer` and `mSLCanSearchDist` from
  `enemy/hamukuri.prm` gate a search that collects disc scene
  `Football`/`football` candidates mapped to `soccerball.bmd` actors and
  selects the nearest live grounded candidate in range after the timer
  threshold, with state/reset/getters cleared on stage attach. Focused
  pure-manager and live-world harnesses pass; no new GamePKG host
  primitive is required, and exact HamuKuri AI, animation and rendering
  remain unclaimed.
  `0.2.415` extends the disc-backed HamuKuri subset with the retail
  jitabata serial-kill reward path. Water contact marks an active HamuKuri
  as jitabata; stomping that actor requests a serial kill over the other
  active jitabata slots. `mSLTrampleBonusNum` from `enemy/hamukuri.prm`
  gates one `MUSHROOM1UP` reward at the requester position. The live path
  deactivates only the other jitabata actors it actually killed, records
  one bounded spawn request, and clears all serial state on stage attach.
  Focused pure-manager and live-world harnesses check requester/other
  counts, threshold and single-reward behavior, kind/active/out-of-range
  gating, reward coordinates, and stage reset. No new GamePKG host
  primitive is required; exact HamuKuri AI, animation and rendering remain
  unclaimed.
  `0.2.414` adds a bounded HamuKuri serial-kill subset driven by disc
  parameters. Stage-local and global `enemy/hamukuri.prm` records supply
  `mSLTrampleBonusNum`, `mSLCrashBonusNum` and `mSLSerialCrashFrame`; retail
  defaults are `3/3/15`, while the shipped Delfino0-style values are
  `3/2/60`. Wall-death crash-ready reports arm a bounded per-enemy timer,
  qualifying deaths are counted across update frames, and reaching the
  crash-bonus threshold requests one bonus spawn at the last qualifying
  position. Lifecycle resets clear the slot. A focused harness checks
  PRM defaults, shipped-style values, wrong-size and malformed fallback,
  timer arming/expiry, threshold/no-threshold, last qualifying position,
  reset-frame spawn and no deduplication. No new GamePKG host primitive is
  required; exact HamuKuri AI, animation and rendering remain unclaimed.
  `0.2.413` applies the retail BGM master level and boss-start track stop.
  Disc-loaded BGM mixes at `MSBgm::smMainVolume = 0.75`, and starting
  `0x8001000a` (Chuchu boss), `0x8001000c` (boss), or `0x80010028`
  (second/third Hana boss) clears tracks 0 and 1 with the equivalent of
  `stopTrackBGMs(3, 0)` before installing the boss BGM, matching the retail
  no-crossfade path. Other SPCB BGM starts keep the bounded crossfade. The
  focused harness checks the mixed sample level, stop mask, boss IDs and
  status wiring; no new host primitive is required, and exact DSP routing
  remains unclaimed.
  `0.2.412` implements the disc-backed trigger-nozzle charge lifecycle.
  Hover and rocket PRMs now supply their retail inside-pressure decrement,
  pressure maximum and trigger frame count; right-trigger analog level
  charges pressure at `150.0` units per frame, and only a completed charge
  enables water emission. Nozzle cycling, empty water and trigger release
  reset the bounded state, while the normal nozzle keeps continuous spray.
  The focused harness reads the real `nozzletrghover.prm` and
  `nozzletrgrocket.prm` values from the player disc; no new host primitive
  is required and exact particle/DSP presentation remains unclaimed.
  `0.2.411` implements the retail SPCB `startMontemanBGM` and
  `startMontemanFanfare` builtins by name: race BGM `0x8001002f` plus
  race-start SE `0x4851`, and fanfare BGM `0x80010026`. The queue uses the
  existing bounded `ScriptOutcome` audio slots and disc-loaded music/SE
  tables. No new host primitive is required; exact DSP routing remains
  unclaimed.
  `0.2.410` applies decomp-derived `MSound::setSeExtParameter` random-volume
  normalization to bounded disc-backed SFX gain: retail sw-bit P-slope
  gating, `JALCalc::getRandom_0_1` LCG draws and `MSRandVol` amplitude,
  C-slope and P-slope tables. Clips without the retail mask keep their
  existing gain. No new host primitive or ROM asset is required; exact
  JAudio DSP routing and mixing fidelity remain unclaimed.
  `0.2.409` wires the retail SPCB `startSE(id)` and `startEventSE(0|1)`
  builtins by call-record name, maps event selectors to `0x4842`/`0x484f`,
  and triggers the bounded queued sound IDs through existing disc-backed
  `sound::sfx_trigger`. No new host primitive or ROM asset is required; the
  focused SPCB harness checks pass-through, selector mapping, and queue
  ordering. Final JAudio routing and mixing fidelity remain unclaimed.
  `0.2.408` releases the host font atlas and all cached scaled glyph
  images during renderer shutdown through the bounded `font_atlas_release`
  primitive, so a session no longer leaves those host images allocated.
  The focused host-service gate checks the release path and disables the
  font after shutdown. Exact retail font metrics and presentation remain
  unclaimed.
  `0.2.407` expands the host font atlas from 41 to 95 printable ASCII
  glyphs, so lowercase text and punctuation render through
  `font_atlas_glyph` instead of the primitive fallback. `render::text()`
  now derives its advance from the bounded `font_atlas_measure` service,
  and a focused harness checks the expanded atlas plus the measured
  advance/count path. Exact retail font metrics, full Japanese coverage
  and runtime text placement remain unclaimed.
  `0.2.406` refines disc-backed pollution initialization from the retail
  layer table: per-layer bitmap selection follows stage-specific pollution
  name tables, layer type and decay flags choose the per-frame threshold
  and delta, u8 edge wrapping and the Mare border exclusion are preserved,
  and wall planes use their own Y/X-Z spray bounds. A focused harness checks
  those cases plus the live hit/clean path, and a real-disc sweep covers
  every stage scenario. Exact TEV pixels, painting and full pollution
  presentation remain unclaimed.
  `0.2.405` seeds `getPollutionLevel` from disc-backed `ymap.ymp` layer
  records and pollution-bitmap coverage. Prohibited texels and edge-depth
  penalties are applied before the retail counter correction, so stage load
  starts from real initial coverage instead of a hit-counter proxy. Gesso
  hits raise the live degree and spraying inside a layer lowers it with a
  bounded cooldown. It also corrects THP ADPCM predictor indexing: each
  packet byte selects one of eight coefficient pairs directly, so indices
  `4..7` no longer index outside the table during opening-movie audio. A
  focused harness decodes all eight predictors and checks their pair
  selection; the pinned native build and both fullscreen smoke paths are
  green. Pixel-identical pollution coverage, GX/TEV output and THP
  presentation are not claimed.
  `0.2.403` extends the SPCB name registry so `isNearActors` and
  `isNearSameActors` observe live visible/hidden coin, RedCoinSwitch and
  selected-Shine positions instead of stale scene-file coordinates. The
  `place_actor` outcome now writes those live slots as well as the staged
  scene object, so scripted placement stays authoritative. A focused native
  harness checks visible/hidden coin mapping, switch and Shine selection,
  all three name aliases, Mario/enemy refresh and every placement branch.
  Exact actor presentation is not claimed.
  `0.2.402` migrates the release pin to GamePKG `0.1.38` and its matching
  native SDK. A bounded `host_v2` adapter now registers host-timed VI/DAC/AI/
  subframe callbacks, drains callback records and PCM snapshots, prepares a
  J3D v2 material/framebuffer/profile, renders text through a guest-supplied
  font atlas, advances JAudio timing and disc-stream control, provides a
  per-frame rumble-stop wrapper, and exposes host-owned THP read-ahead.
  Disc-backed movies still use guest reads because `0.1.38` accepts only
  reviewed kind-1 asset grants for read-ahead. The refreshed generated
  binding carries the full 0.1.38 wrapper surface, and the pinned pack,
  verify, install, two-pass native build, smoke runs, scanner compile,
  focused gates, audit and trusted verification cover the migration. Exact
  GX/TEV pixels, font metrics, VI/DAC timing, DSP routing, THP presentation
  and 100% retail fidelity are not claimed.
  `0.2.401` extends native SPCB dispatch with `getPollutionLevel`, `isNearActors`, `isNearSameActors`, `warpMario`, `warpFrontToMario` and `forceCloseTalk`. Native argument returns now carry bounded argument tuples for multi-argument builtins, and query replay reuses the recorded call arguments instead of a single overflow slot. The name registry is refreshed from staged scene objects before each script tick, and the world consumes bounded warp, actor-placement and force-close outcomes. Focused SPCB/runtime checks and the native scanner compile cover this increment. Pollution degree, live non-enemy actor transforms, real talk state and exact talk/warp presentation remain source gaps or depend on the host primitives listed in `HOST_CHANGES_REQUIRED.md`.
  `0.2.399` corrects retail SPCB flag and timer semantics: `setSystemFlag`
  uses `(value, flag)` native-pop order, exact FlagManager banks and ends
  replace modulo-64 slot collisions, bool banks mask to one bit, invalid
  IDs are ignored, `insertTimer`/`startTimer`/`stopTimer`/`getTime` use
  retail centisecond state, and red-coin timer stop is scoped to the
  `timerredcoin` script. Focused exact-ID/collision/timer checks and real
  stage-script regressions cover the correction. Exact HUD digit and
  presentation fidelity still needs the host text/font and graphics
  primitives listed in `HOST_CHANGES_REQUIRED.md`.
- `0.2.331` added player/camera PRM calibration and retail progression/menu
  behavior; `0.2.332` added scene-derived Mario-position respawns and full
  RVZ validation. `0.2.333` wires retail `開始後カメラ<n>` overrides,
  `MarioPositionObj` group dispatch including the group-9 waiting-start yaw,
  scene-graph (`scene.ral`) Telesa targets and zigzag pitch, seeded PRM
  march/turn/fly ranges, per-tick gravity/fly decay, water knockback with
  freeze exit, and attacker-vs-normal Telesa semantics.
- `0.2.334` adds stage-local/global `npcNormal.prm` and `npcMonteM.prm` loading,
  Monte PRM march acceleration/deceleration, walk/wait/U-turn speeds, wander
  and wait frame limits, and `scene.ral` node handoff driven by retail nerve
  timing instead of fixed synthetic speed/turn values. `0.2.335` applies that
  same retail Monte PRM rail behavior to `NPCMonteMB` as well as `NPCMonteMC`.
  `0.2.336` corrects retail SFX identities for AP switches, generic objective
  clears, stomps, and FLUDD attacks, and fixes IBNK percussion-region bounds so
  the retail rocket cue resolves from `w2ndLoad_0.aw` instead of falling silent.
- Still early, partial, and **not content-accurate** to Super Mario Sunshine.
- Next work is replacing the remaining synthetic actor behavior and rendering
  fallbacks with real scripts, TEV/material fidelity, and stage-specific
  systems driven by the original disc data.
