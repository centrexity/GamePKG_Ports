# Ports workspace

This directory is the independent GamePKG_Ports Git repository. Start individual port tasks here. All reviewed integration work lives on `main`.

GamePKG application: the GamePKG checkout beside this repository.
Ports repository: this checkout.

## Dedicated port repositories

The original eleven ports have been split into `centrexity/GamePKG_Port_<Platform>_<Game>`
repositories. 2048 and Arkanoo use the PC platform label. See
[port-repositories.json](port-repositories.json) for the exact names and
initial or import commits. Sonic is a new development scaffold, not an imported or catalog-released recipe. New game-specific work belongs in its dedicated repository,
including that port's `host-integration/engines/<port>` migration inputs.

This repository continues to own the shared catalog and maintainer tooling.
The twelve top-level port folders are pinned Git submodules, not copied package
directories. Each recipe lives in the same-named child directory inside its
submodule, for example `2048/2048/`. Run
`git submodule update --init --recursive` after cloning. Shared maintainer tools
resolve these paths through `tools/port_sources.py`. Port changes are committed
and pushed in their dedicated repository before its gitlink is updated here.
Historical commits retain the original trees; remaining parent-level integration
files are compatibility snapshots and are not automatically synchronized.
Existing release downloads and signed update URLs remain unchanged until a
separately authorized package release migration. The app's pinned `ports/`
submodule and shared service SDK remain unchanged by this repository split.

All new commits use `SirDorksAlot` and
`3157739+SirDorksAlot@users.noreply.github.com` for author and committer identity.
Preserve upstream attribution and existing published commit history.

## Ownership

The top-level game folders link to the dedicated repositories; their same-named package folders contain manifests, launcher/source recipes, thumbnails and notices. `host-integration/engines/<port>` contains tracked, asset-free integration source copied from the active app so each port task has its current patches, bridges and tests. `host-integration/snapshot.json` records provenance and file hashes. This is a migration starting point, not a second automatically synchronized build source. Existing app builds still consume their pinned `engines/<port>` copies. Coordinate any change that needs new shared interfaces with the app task before updating its pinned integration.

GamePKG owns generic input/controller, window/graphics, audio, filesystem, networking, permission enforcement, preparation/toolchain and process-launch services. Shared interfaces remain in the app under `include/`, `wit/`, `engines/native-input/` and `src/`. Game-specific translation, compatibility, generated game source, patches and package metadata belong here. Keep the generic host implementation in GamePKG.

## Required security migration

Ordinary game sources must have no Cargo dependencies. All game code, including native ports, must use GamePKG-owned interfaces for system services, files, networking, controllers, windows, graphics and audio. Native integrations currently retain direct platform/library calls; these are unfinished required work, not approved exceptions. Do not call a whole game engine a trusted host to bypass this rule. Move platform implementations behind audited host interfaces with runtime permissions and confinement; renamed functions and source checks alone do not enforce security.

## Individual port handoffs

- **Halo:** `halo/`, `HALO.md` and `host-integration/engines/halo/`. Shared-input, read-only ISO handles, settings and intro decoder checks exist. Normal Windows preparation/player launch and full service mediation remain unfinished. Private movie checks used dummy audio and do not establish audible output, campaign correctness or 60 FPS.
- **Burnout / Takedawn:** `takedawn/` and `host-integration/engines/takedawn/`. Preserve native generated Rust, image-in-place access, visuals and existing launch defaults. Rejected vertex-ring experiments must not be promoted. Complete host service migration and requalify controller input, frame pacing and audio on both devices.
- **Cube 2, Doom, Zelda 3:** matching game folders and `host-integration/engines/<port>/`. Migrate direct engine services without losing current input, rendering, ROM selection or native launch behavior.
- **2048 and Arkanoo:** corresponding top-level folders; preserve the dependency-free package policy.

## Local evidence and preserved files

Private verification evidence is kept outside this repository in the GamePKG workspace's `.verification` tree and is not published. Do not publish private evidence, credentials, keys, ROMs, extracted assets, saves or local tool bundles. User ROMs and remote test installations were not moved or modified.

Initialize the pinned submodules before local catalog validation: `git submodule update --init --recursive`, then `python3 tools/check_catalog.py`. Python is maintainer tooling here; it must not become an end-user requirement. Use the app's checks when changing host interfaces. Build and test locally; publish only when requested.

## Shared SDK for port migrations

Use the GamePKG application's `docs/PORT_SERVICES.md` as the current contract. Implementation: `app/src/port_host`; audited generated client: `app/engines/native-services/client.rs`; C interface: `app/include/gamepkg_port.h`. These remain owned by GamePKG. The SDK covers controller, keyboard, mouse and touch input; window/fullscreen/cursor controls; Vulkan textures, indexed geometry, depth/MSAA and cubemap mips; output audio; capability files and ROM reads in place; HTTPS/TCP/UDP multiplayer; private-pipe calls and object-import checks.

For each port: replace its direct calls, stage host-generated bindings after source checks, audit game objects before linking the trusted host runtime, wire the private service connection into its launcher, and retain OS confinement. Keep generated native Rust and validate graphics/input/audio against the existing port. Record SDK and shader hashes in native cache receipts. Shared APIs do not make the current legacy integrations compliant until that port task completes these steps.
