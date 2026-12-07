# GamePKG host changes required for full SMS fidelity

## Release pin and current state

- Active release tooling: `gamepkg 0.1.38`
  - Binary: `/home/user/.local/opt/gamepkg/gamepkg-0.1.38-linux-x86_64/bin/gamepkg`
  - SHA-256: `ab96b526052413d0a33bdb953e3d0f78406b2f493338b1b35786d456e4458fb3`
  - Reported version: `gamepkg 0.1.38`
- Current signed artifact: `dist/sms-port-0.2.431.gamepkg`
  - SHA-256: `ee408173b6951d34012346ee85afa0680613ad64813440b7ca0a327fb59aaee1`
  - Creator/trusted key: `80e921fb4c3edd743234ed7947cab3add88febd2dd0b4e84ec5fcb50622aa379`
- The `0.2.431` object builds cleanly under the pinned `0.1.38` two-pass native audit. Pass 1 objects are audited before optimization, pass 2 objects are rehashed and bound by a format-3 receipt, and the final linked executable is audited. **No audit bypass is needed for this artifact**.
- Terminology below: **SOURCE-FIXABLE** = the disc bytes and logic are available with current generic services, but the work is not done; **HOST-BLOCKED** = a required primitive is still absent from the GamePKG service surface. `0.1.38` supplies the previously requested J3D v2, callback/timing/PCM, THP read-ahead, font-atlas, SIMD-helper, JAudio control and rumble-stop primitives. The signed `0.2.431` source wires bounded adapters for these services, but exact pixels, font metrics, VI/DAC timing, DSP routing and THP presentation are not claimed.

---

## 1. Required host installation: matching `0.1.38` native SDK

The `0.1.38` SDK is pinned by the toolchain and is staged by the release driver:

- SDK source: `/home/user/.local/opt/gamepkg/gamepkg-0.1.38-linux-x86_64/share/gamepkg/native-service-sdk.tar.gz`
- SHA-256: `86290d9a1a9fec2649a7c4b683261d84b5cea34ad438b0db578c926032078b0c`
- Shared build path: `/home/user/.local/opt/gamepkg/share/gamepkg/native-service-sdk.tar.gz`
- Previously observed mismatched SHA-256: `0a5f524b5859e9337558796da8832ff1e7a8265dd3fc95c1e9828197f01abf05`
- Release-driver backup: `/tmp/opencode/native-service-sdk.pre-0402.tar.gz`

A mismatched shared SDK fails `gamepkg build --target native` with `native SDK hash differs from app build`. The release driver stages and restores the pinned SDK automatically; a normal unpinned build requires the pinned SDK installed at the shared path.

---

## 2. Native build audit: two-pass, currently clean

`gamepkg 0.1.38` audits every pass-1 native object, rehashes the optimized pass-2 objects, binds them through a format-3 receipt, and audits the final linked executable. The `0.2.431` source passes this audit without an allowlist change. Game compilation is sandbox-clearenv, and source attributes/unsafe/extern are scanner-rejected.

**Host action:** none for this artifact. Preserve the pinned SDK and receipt identity when rebuilding.

---

## 3. SIMD helpers: resolved by `0.1.38`

Guest source still cannot use `std::arch`, `core::arch`, AVX2/NEON intrinsics, feature detection, `#[target_feature]`, `#[cfg(target_arch = ...)]`, inline asm, helper crates or macros. `0.1.38` instead exposes reviewed, compile-time-selected `simd_u32x4_*`, `simd_u32x8_*`, `simd_f32x4_*` and `simd_f32x8_*` helpers from GamePKG-owned generated source. No CPUID query, runtime dispatch, pointer or intrinsic token crosses the guest boundary.

**Status:** the explicit SIMD host ask is resolved through host-approved helpers. Guest explicit intrinsics remain disallowed by policy.

---

## 4. J3D/GX v2 service: primitive supplied by `0.1.38`

`gamepkg 0.1.38` exposes J3D v2 ops `177..=184`: a validated 226-word state, stable material identities, up to 4096 retained states and 64 bounded framebuffers, perspective-correct rasterization, depth/stencil/blend, TEV stages, lighting/channels/NBT, fog, texture matrices, TLUTs and multilight state. This resolves the previous host primitive gap.

The signed `0.2.431` source keeps `native_graphics = "textured-v1"` for its existing BMD/particle path. `host_v2::j3d_prepare` creates and profiles a bounded v2 material/framebuffer, but the retail scene path is not yet rendered through `j3d_raster_v2`; exact pixels are not claimed. MAT3 texture matrix modes `2`, `6` and `9` remain deferred pending view/effect matrix wiring.

**Host action:** none for the v2 primitive itself. Remaining work is guest-side integration and visual verification of TEV, alpha test, fog, lighting/NBT, indirect/multi-texture, LOD, logic blend 2 and cull-all, plus a stable mapping of all distinct retail material states.

---

## 5. Font atlas service: primitive supplied by `0.1.38`

Ops `195..=198` accept a bounded guest-atlased RGBA bitmap with 512 glyph and 8192 kern records, return scaled glyph RGBA, measure signed kerning, and support explicit release. The `0.2.431` source installs a bounded 95-glyph printable ASCII atlas, renders `render::text()` through `host_v2::font_glyph_image`, uses `font_atlas_measure` for advances, and releases the atlas plus cached glyph images through `font_atlas_release` on renderer shutdown.

**Status:** the generic host text/font primitive no longer blocks this build. Exact retail font metrics, full Japanese glyph coverage and runtime text placement remain guest-side integration work and are not claimed.

---

## 6. Movie/THP timing: host primitives supplied by `0.1.38`

The source keeps its pure-Rust THP container/JPEG/ADPCM decoding and disc region/cadence handling. `0.1.38` adds the services that were previously host-blocked:

- Ops `185..=190` provide host-owned VI/DAC/AI/subframe records, real VI field/parity/standard state, AI stream counters, ordered 40-byte callback records, and bounded PCM snapshots. `host_v2::frame_tick()` and `movie_wait_host_frame()` consume these records; exact VI/DAC timing is not claimed.
- Ops `191..=194` provide host-owned bounded threaded read-ahead with ordered 64 KiB chunks, 2-4 slots, 64 MiB total and VI/AI stamps. Current GamePKG hosts accept only reviewed kind-1 asset grants, so disc-backed movies still use guest reads; the `host_v2::thp_read_collect()` wrapper is present for asset-mounted streams.
- `audio_stream_gain` is a real service op in the `0.1.38` client, and the local native harness no longer needs the old no-op stub.
- J3D v2 ops `177..=184` and the font-atlas ops now provide the previously missing per-pixel/text primitives, but retail THP planar YUV/TEV presentation is not yet routed through them.

**Status:** callback timing, PCM observation and read-ahead primitives are available and wrapped. Exact THP pixels, three-buffer prefetch, sample-exact fades, corner-circle wipes and threaded guest decode remain unclaimed integration work.

---

## 7. Audio live control: partial host control plane in `0.1.38`

`0.1.38` adds JAudio control ops `166..=174`: logical ticks, voice allocation, voice parameters and automation, bus parameters, disc-stream pause/generation and bounded event drain. `host_v2::jaudio_tick()` and `disc_stream_pause()` are wired into the main loop and movie lifecycle.

The host surface is a bounded table/event model, not a full JAudio DSP renderer. It does not expose guest DSP bytecode, exact pan/FX/Dolby/IIR/FIR bus rendering, DSP channel priority/arbitration, hardware AI stream sample-rate/play-state/sample-count control, or DVD stream-address callbacks. Native music/SFX mixing therefore remains a software PCM approximation; exact DSP routing is not claimed.

**Remaining host ask:** full JAudio DSP/bus/hardware-stream fidelity, if exact hardware audio presentation is required.

---

## 8. Rumble: resolved by `0.1.38`

`0.1.38` provides `rumble_frame` and `rumble_stop` with a strictly increasing per-player VI-frame guard. Replay and retrigger of an old frame are rejected, so a pulse can be cancelled at an exact frame boundary. `host_v2::rumble_frame()` and `host_v2::rumble_stop()` wrap the service and are exercised by the focused host-service gate.

**Status:** the exact-frame rumble primitive is available and wired by `0.2.431`. The source loads disc-derived cue counts from `MarioMotor.prm` and dispatches bounded exact-frame pulses for stomp, damage and ordinary landing. No additional host API is required for cancellation or the accepted cue mappings. Exact motor waveform, enforce-jump and hardware behavior are not exposed by `0.1.38` and remain host-blocked/unclaimed.

---

## 9. Persistent launch settings

Explicit CLI options such as `--render-scale 2` are **unaffected** and work; no host change is needed for that path. Persistent generic manifest launch settings remain **Takedawn-gated**.

**Host action:** if persistent render-scale/window settings are required, update the manifest/gating model; the current CLI path is already sufficient for release smoke and runtime use.

---

## 10. EventTable and `.sb` director-script runtime

### 10.1 EventTable data in `map/tables.bin` — SOURCE-FIXABLE

Concise evidence:

- Retail `EventTable` is a scene-graph node inside `/scene/map/tables.bin` with instance `"イベントテーブル"`; factory is `TNameRefAryT<TStageEventInfo>` (`MarNameRefGen.cpp:296-300`), loaded before `scene.bin` (`MarDirectorSetupObjects.cpp:296-321`). All 108 scanned stage archives contain the node at node offset `0x2a`; 103 have zero children.
- **Exact layout:** after `TNameRef::load()` (u16 key + string), `TNameRefAryT::load()` reads a `u32 child_count` *before* the children (`NameRefAry.tpp:7-17`). Each `TStageEventInfo` node reads `u32 unkC` at `0xC`, then six length-prefixed strings at `0x10..0x24`, with a resolved object pointer at `unk28` (`StageEventInfo.hpp:6-24`; `StageEventInfo.cpp:3-14`). Decoded children also have a 4-byte trailer.
- Retail assigns `event_id` from the **table index** after resolving `unk14` through `TNameRefGen::search()`, then calls `obj->setEventId(i)` (`MarDirectorSetup2.cpp:37-52`). `unkC == 0` in all five observed records and no decomp consumer exists, so it is **not** a command ID; `unkC`, the extra strings and the trailer are NOT-OBSERVABLE/DEFER.
- Native `load_tables()` now parses the `EventTable` child from `/scene/map/tables.bin` with the correct `u32 child_count`, six length-prefixed strings, `unkC`, and trailing bytes. `resolve_event_table()` assigns event IDs from table indices through exact `unk14` to `instance_name` matching, capped at 32 records. Records that do not resolve keep `0xffff`, and serialized scene Shine IDs remain authoritative.
- **The five nonempty records are inert on scanned retail data because their target names do not resolve to live actors:** `biancoBoss` has instance `ボスシャイン`, camera string `ボスシャインカメラ`, and `unk14 = なし`; `dolpic0`/`dolpic1` have `ヤシの木１`, camera `ヤシの木カメラ`, and `palm_0` (raw `palm_0` was not found in the sampled `scene.bin`); `option`/`test11` are `-1` / `なし`. A retail-faithful name/key lookup therefore yields no concrete target, so no mission-Shine flag regression is proven from the missing table. Existing actor-side event tails and the 0-based progression fallback (`world.rs:7354-7358`, `status.rs:366-376`) must remain authoritative while adding table resolution.

Parsing, record storage, name/key resolution and index assignment need no new host API.

### 10.2 `.sb` SPCB scripts and director builtins — SOURCE-FIXABLE core; presentation HOST-BLOCKED

Concise evidence:

- Retail discovers every `.sb` in `/common/sp` and `/scene/map/sp` and registers one `TEventWatcher` per script (`MarDirectorSetupObjects.cpp:335-362`); the disc has 151 SPCB files in 99 archives (33 unique internal paths). Native `spc_script.rs` implements the SPCB container parse, bounded interpreter, watcher registration and `CUE_MOVE` core, and `name_registry.rs` provides bounded name/handle storage. `stage.rs` now discovers scripts from stage and common archives, `world.rs` attaches the runtime and ticks it each frame, and bounded gameplay dispatch consumes flags, timers, event IDs, Shine/miss/game-over and talk-message outcomes; exact script presentation is still host-blocked by §§4–7.
- SPCB is a self-contained bytecode/symbol container: fixed opcodes `0..39`, typed `int`/`flt`/`str`/`adr`/`var` literals, a data-section string table indexed by `str`, per-file symbol indices resolved by name, and builtins popping arguments in reverse push order (`spcinterp.hpp:289-355`; `spcinterp.cpp:104-176,178-203,406-544`). Symbol indices vary per script, so they must be resolved through that file's symbol table, never hardcoded.
- Builtin argument/state semantics are ordinary guest state: `setEventID` pops id then object handle; `appearShine(name, demoCamera)` pops demo name then Shine name; `killShine`/Shine appear-kill maps to actor flags and dead/hidden state; `startTimer`/`stopTimer`/`getTime` use centiseconds with `timer/120*100` and a `599999` cap (`EventWatcher.cpp:732-748,1009-1018,611-682`; `GCConsole2.cpp:1582-1612,2386-2412`). Name-or-handle resolution accepts either a string or an int handle (`EventWatcher.cpp:89-105`).
- Red-coin behavior is script + actor state: search exact instance `"赤コイン用スイッチ"`, read `mRedCoinTimer` (`<=0 -> 1200`, else `*10`), spawn eight red coins, start HUD timer, then `getSystemFlag(393216) >= 8` → `appearShine("シャイン（赤コイン用）", "赤コインシャインカメラ")`; timeout → `startMiss()` (`EventWatcher.cpp:1183-1210`, `MapObjTown.cpp:552-620`). Native has no `RedCoinSwitch` actor branch (`stage.rs:2627-2777`).

#### 10.2.1 SOURCE-FIXABLE core and gameplay wiring implemented; presentation HOST-BLOCKED

- `0.2.431` adds bounded hidden-container trigger metadata for `WaterHitHideObj`/`WoodBox`: WoodBox uses the hidden-coin tail and a landing-from-above hip-drop proxy, spray remains separate. Retail hip-drop hit messages, fruit/basket/picture/twin linkage, live actor identity, camera and exact hidden-object lifetime/presentation remain host-blocked or unclaimed (§10.2.1).

- `0.2.430` adds a bounded generated red-coin lifecycle for exact switch and coin names, with flag-derived taken/complete state and a timer shadow. Pooled actor reuse, HUD presentation, demo camera, live actor identity and exact actor lifetime remain host-blocked or unclaimed; gameplay dispatch stays guest-side (§10.2.1).

- `0.2.429` publishes bounded intent for exact gate-open trace strings and `maniCoinFallDown` by name-only slot-27 dispatch. Fixed IDs replace raw strings or host objects; console printing and coin/star presentation remain host-blocked; gameplay dispatch stays guest-side (§10.2.1).

- `0.2.428` adds a bounded script-mode shadow for `fireStartDemoCamera`: exact ASCII/Shift-JIS camera-name dispatch, two-tick script-visible mode returns with duplicate suppression, and untouched `checkCurNerve4Npc`. MarDirector truth, camera lifecycle and real demo completion remain host-blocked; gameplay dispatch stays guest-side (§10.2.1).

- `0.2.427` adds bounded `changeSunglass` state: retail-inverted wear/take-off args, fade request `2`/`3`, script flag `0x5000D` mirror, and shirt presence gated by shine flag `0x10077`. Exact model fades and swaps remain host-blocked; gameplay dispatch stays guest-side (§10.2.1).

- `0.2.426` adds bounded Monteman race state: name-based replay id `0..=2`, running/goal flags, retail replay state `0x19`, a zero-argument goal query, and a ready/go request. Native replay playback, path following, animation, camera and literal Ready/Go rendering remain host-blocked; gameplay dispatch stays guest-side (§10.2.1).

- `0.2.425` parses disc cube tables and dispatches bounded woodbox/cube minigame state: rotated-box containment, inclusive box counts, DEAD-flag refresh/kill, seven-argument transform placement and Mario talk intent. Real actor pointers, Shine demo/camera effects and Mario pose/animation remain host-blocked; gameplay dispatch stays guest-side (§10.2.1).

- `0.2.424` generalizes bounded name/handle resolution in the SPCB runtime and adds exact E-Mario / Shadow Mario gate state for the disc-backed gate scripts. Exact balloon text, gate animation/audio and live pointer identity remain host-blocked; gameplay dispatch stays guest-side (§10.2.1).

- `0.2.423` adds bounded guest-side dummy-NPC talk connection and talk-forbid state for `connectDummyNpc`, `onTalkToDummyNpc` and `setNpcTalkForbidCount`. Exact live `TNameRef`/pointer identity, talk UI and presentation remain host-blocked; gameplay dispatch stays guest-side (§10.2.1).

- `0.2.422` dispatches all three retail `startAppearJetBalloon` argument branches by symbol name and carries bounded nozzle mask/count state into world state. Exact jet-balloon HUD panes, digit textures and animation remain presentation-blocked; gameplay dispatch stays guest-side (§10.2.1).

- `0.2.421` wires bounded registry-backed name/handle resolution, a talking-NPC proxy, and live-actor flag/hit-filter shadows into the SPCB runtime. Raw retail pointer identity, live `TNameRef` graph search, dynamic actor registration and talk UI remain unsupported; gameplay-level dispatch stays guest-side (§10.2.2).

- SPCB container parse: header, symbol table, typed literals, data section, and opcode stream are implemented in `spc_script.rs` (`spcinterp.hpp:289-355`, `spcinterp.cpp:104-176,488-544`).
- Bounded interpreter core: opcode dispatch, typed stack, script-defined functions (`func`/`call`/`ret`), watcher registration and `CUE_MOVE` tick are implemented and harnessed in `spc_script.rs` (`EventWatcher.cpp:1287-1415`).
- Script discovery from stage `sp/` and common `sp/` archives, mirroring `MarDirectorSetupObjects.cpp:335-362`, is implemented in `script_runtime.rs` and initiated from `stage.rs`.
- Gameplay builtins that map to existing native state are dispatched by `script_runtime.rs`: argument-keyed system flags (including `393216` and `327689`), timers, red-coin state, event IDs, two-STR Shine arguments, hidden-sign NPC handles, red-coin/timer and BGM/balloon call outcomes, consumed talk message IDs, Shine/miss/game-over outcomes, and the `RedCoinSwitch` actor branch. BMG selection and exact actor/presentation effects still need source-side work and the host primitives in §§4–7 (`EventWatcher.cpp:1290-1369`).
- Selecting correct disc-backed BMS/AAF/SFX and THP IDs is source-side; call records expose the arguments, but remaining trigger dispatch and exact timing/mixing are §§6–7 (`EventWatcher.cpp:1029-1084,1353-1369`).

#### 10.2.2 ACTOR-SUPPORT GAP (source-side, not a host API ask)

- `RedCoinSwitch` actor identity, `mRedCoinTimer` and pressed state, including the exact instance name `"赤コイン用スイッチ"` (`MarNameRefGen_MapObj.cpp:185-186`, `MapObjTown.cpp:552-620`).
- Pooled actor reuse and generated red coins (`makeObjAppeared(ACTOR_TYPE_COIN_RED)` and the named `"赤コイン 0"`–`"赤コイン 7"` actors killed by `loadAfter()`).
- A bounded name/handle registry spanning `scene.bin`, `tables.bin`, live actors and script-created actors, since script arguments can be strings or int handles (`EventWatcher.cpp:89-105`).
- Camera demo object state such as `appearWithDemo()` resolving `"赤コインシャインカメラ"` and reading `mDemoLengthFrames` (`Item.cpp:758-766`); dispatch is source-side, exact path/materials are host-limited.
- Hidden-container and talk states beyond water spray need additional actor/state support, not a service change.

#### 10.2.3 Presentation integration (primitives available in `0.1.38`)

- Retail font metrics/layout and runtime text placement can use the §5 atlas service, but exact metrics are not implemented.
- Exact camera demo path, materials, particles and coin presentation can use the §4 J3D v2 service, but the scene path is not yet routed through it.
- Exact audio/THP timing and mixing can use the §6 callbacks/PCM/read-ahead services and the §7 JAudio control plane; full DSP/bus fidelity remains a host gap.

**Boundary / host ask:** no generic host script-execution/binding service is being requested for the SPCB bytecode, symbol binding, interpreter core or gameplay builtins; those are native guest Rust work over disc bytes and bounded state using current generic services. Core gameplay dispatch is implemented; exact presentation requires guest integration of the now-available primitives and the remaining full-JAudio DSP work.

---

## 11. Data/scene metadata gaps that are not host-API gaps

These remain fidelity gaps, but they are not solved by a GamePKG host change alone:

- `kukku.prm` does not exist in `/data/params.szs` or scanned `/data/scene/*.szs`; Kukku defaults cannot be corrected from disc PRM data.
- Hard-coded values with no retail PRM key remain: Gesso shot offset/jitter, Pakkun seed offsets/bounce factors/water ignore height, Kukku spray cooldown.
- Gesso exact water-surface death depends on stage per-enemy ground water flags.
- Coin exact visuals need the renderer/model work in §4; native coins are projected rects.
- Hidden-container trigger classes beyond water spray and exact pooled actor reuse still need additional scene metadata/new actor support; these are source-side actor gaps (§10.2). SPCB container parsing, the bounded interpreter, core gameplay dispatch, the `RedCoinSwitch` branch and the remaining named builtins listed in §10.2.1 are implemented with current generic services; exact presentation depends on the host primitives in §§4–7.

These require continued source/data work and, where visuals/timers depend on renderer, audio or THP presentation, the host changes listed above.

---

## Bottom line for the GamePKG maintainer

For the current `0.2.431` release, the pinned `0.1.38` CLI and matching SDK build, verify, install, smoke-test, audit and trusted-verify cleanly. The format-3 two-pass native receipt is clean without an allowlist.

`0.1.38` resolved the previously enumerated host primitive gaps for J3D v2, host-timed callbacks/VI/AI/DAC/PCM, bounded THP read-ahead, guest font atlases, reviewed SIMD helpers, JAudio control ops and exact-frame rumble cancellation. The signed port now wraps these services through `host_v2`, but does not claim exact GX/TEV pixels, exact text/font metrics, exact VI/DAC timing, exact DSP routing, exact THP presentation or 100% retail fidelity.

Remaining host work is limited to full JAudio DSP/bus/hardware-stream fidelity and persistent generic launch settings. Remaining presentation fidelity is guest-side integration and verification over the primitives already supplied by `0.1.38`. Explicit CLI `--render-scale` is unaffected.



For the current `0.2.431` release: the pinned `0.1.38` SDK is staged by the release driver around the native build. The native build audit is clean and needs no allowlist change; portable build environments must preserve that SDK hash.

For a truly 100% retail-fidelity port: **yes, GamePKG host work is still required**, principally for:

- full J3D/GX per-pixel renderer state — TEV, alpha test, fog, lighting/channels/NBT, indirect/multi-texture, LOD, logic blend mode 2, cull-all, stable variant identity (§4);
- explicit AVX/NEON intrinsics or a reviewed host SIMD service — an explicit host ask, not source-side (§3);
- text/font services (§5);
- exact THP VI retrace/field cadence, PAL selection plumbing, GX/TEV YUV conversion, DAC callback timing and threaded decode/read overlap (§6);
- audio live control — pitch/pan/filter/expression automation, DSP bus routing, voice arbitration, exact DAC sample-rate/hardware streams (§7);
- exact `.sb` presentation only, via the already-listed renderer/font/audio/THP primitives; **no** generic host script-execution/binding service is requested for SPCB bytecode, symbol binding, interpreter core or gameplay builtins (§10);
- exact motor waveform, enforce-jump and hardware behavior (§8).

Source-side work can continue without these APIs — EventTable parsing/linking, SPCB parsing/interpreter/gameplay dispatch, target-aware `setEventID` name resolution, exact flag/timer semantics, exact Shine lifecycle target resolution and scripted `setNextStage` handling, tuple native returns, bounded near-actor/warp/force-close dispatch with live registry refresh, the remaining named builtins, and the THP/audio parameter and envelope fidelity work are part of the signed `0.2.401` artifact — but none of the host-blocked presentation items above are fixed, and exact fidelity cannot be claimed while they remain unavailable.  `0.2.416` further extends that registry refresh so near-actor queries
observe live visible/hidden coin, RedCoinSwitch and selected-Shine slots,
and `place_actor` writes those slots; generic props and exact actor
presentation remain source-side gaps.

 `0.2.416` selects per-layer pollution bitmaps from the stage-specific name
table and applies retail layer thresholds, decay deltas, u8 edge wrapping
and plane-aware spray bounds; exact GX/TEV pollution pixels, painting and
THP presentation are not claimed.

Explicit CLI `--render-scale` is unaffected; persistent generic manifest launch settings remain Takedawn-gated (§9).
