# GamePKG Ports

[GamePKG host](https://github.com/centrexity/GamePKG) · [Player releases](https://github.com/centrexity/GamePKG/releases/latest) · [Download catalog](https://github.com/centrexity/GamePKG_Ports/releases/latest/download/ports.gamepkglist)

Shared catalog and repository index for games adapted to [GamePKG](https://github.com/centrexity/GamePKG), maintained by Centrexity. Each port’s active source lives in its dedicated repository linked below.

## Individual port repositories

Each port now has a dedicated repository using `GamePKG_Port_<Platform>_<Game>`.
New port development belongs in those repositories. This repository retains the
shared catalog, tooling, historical commits and releases. The twelve top-level
port folders are Git submodules linking directly to the dedicated repositories.
Older app pins and package releases retain their original historical trees.
The split preserves package IDs, publisher identity and existing update URLs.
Release URLs will move only when replacement signed assets are published.

| Game | Source repository | Catalog status |
| --- | --- | --- |
| GB - Pokemon Yellow | [GamePKG_Port_GB_PokemonYellow](https://github.com/centrexity/GamePKG_Port_GB_PokemonYellow) | Catalog entry |
| GC - Super Mario Sunshine | [GamePKG_Port_GC_SuperMarioSunshine](https://github.com/centrexity/GamePKG_Port_GC_SuperMarioSunshine) | Catalog entry |
| GEN - Sonic the Hedgehog | [GamePKG_Port_GEN_SonicTheHedgehog](https://github.com/centrexity/GamePKG_Port_GEN_SonicTheHedgehog) | Scaffold only |
| N64 - Blast Corps | [GamePKG_Port_N64_BlastCorps](https://github.com/centrexity/GamePKG_Port_N64_BlastCorps) | Catalog entry |
| PC - 2048 | [GamePKG_Port_PC_2048](https://github.com/centrexity/GamePKG_Port_PC_2048) | Catalog entry |
| PC - Arkanoo | [GamePKG_Port_PC_Arkanoo](https://github.com/centrexity/GamePKG_Port_PC_Arkanoo) | Catalog entry |
| PC - Cube 2: Sauerbraten | [GamePKG_Port_PC_Cube2](https://github.com/centrexity/GamePKG_Port_PC_Cube2) | Catalog entry |
| PC - DOOM | [GamePKG_Port_PC_DOOM](https://github.com/centrexity/GamePKG_Port_PC_DOOM) | Catalog entry |
| PS1 - Twisted Metal 2 | [GamePKG_Port_PS1_TwistedMetal2](https://github.com/centrexity/GamePKG_Port_PS1_TwistedMetal2) | Catalog entry |
| SNES - Zelda3 | [GamePKG_Port_SNES_Zelda3](https://github.com/centrexity/GamePKG_Port_SNES_Zelda3) | Catalog entry |
| XBOX - Burnout 3: Takedown | [GamePKG_Port_XBOX_Burnout3Takedown](https://github.com/centrexity/GamePKG_Port_XBOX_Burnout3Takedown) | Catalog entry |
| XBOX - Halo: Combat Evolved | [GamePKG_Port_XBOX_HaloCombatEvolved](https://github.com/centrexity/GamePKG_Port_XBOX_HaloCombatEvolved) | Catalog entry |

[port-repositories.json](port-repositories.json) records the package IDs, repository URLs and exact initial/import commits. The gitlinks pin the checkout commits.

Clone the port folders with their contents:

```sh
git clone --recurse-submodules https://github.com/centrexity/GamePKG_Ports.git
# In an existing checkout:
git submodule update --init --recursive
```

Each submodule is a dedicated port repository; its package recipe (or development placeholder) is inside the
same-named child folder (for example `arkanoo/arkanoo/manifest.toml`).
`python3 tools/port_sources.py arkanoo` prints the recipe path for maintainer tools.
Commit and push game changes in the dedicated repository, then commit the updated
submodule pointer here. GitHub displays each top-level folder as a repository link.

The Genesis Sonic repository is a development scaffold only. It has no signed package or download entry in the catalog.

## Import into GamePKG

In the desktop Library source field paste:

```text
https://github.com/centrexity/GamePKG_Ports
```

Choose **Import .gamepkglist (no game downloads)**. The repository URL selects the catalog from the latest published stable release. Games appear as **Not downloaded**. Choose a game's **Download / inspect**, review the creator, install, then Build and Play. ROM/WAD-required recipes need your own selected files. Cube 2 needs GamePKG 0.1.15 on Linux and your original game-data installation.

You can also download [ports.gamepkglist](https://github.com/centrexity/GamePKG_Ports/releases/latest/download/ports.gamepkglist) and drag it into GamePKG. The [catalog source](ports.gamepkglist) pins each package to its published release. Importing a list downloads no game packages. Package signatures and creator continuity are verified when you download a game; catalog metadata alone is untrusted.

CLI:

```sh
gamepkg import-list https://github.com/centrexity/GamePKG_Ports
gamepkg list
gamepkg download com.gamepkg.2048 --trust-creator
gamepkg build com.gamepkg.2048
```

Review the [published creator fingerprint](creator-identity.json) before approving first installations. Players never enter a private key. Release [checksums](https://github.com/centrexity/GamePKG_Ports/releases/latest/download/ports.sha256) detect changed downloads. Packages contain source recipes and assets owned by their respective authors; ROMs, WADs, extracted commercial assets and signing keys are excluded.

## Available ports

| Port | Source repository | Requirements |
| --- | --- | --- |
| PC - Cube 2: Sauerbraten | [cube2](https://github.com/centrexity/GamePKG_Port_PC_Cube2) | GamePKG 0.1.15 on Linux and an original Sauerbraten installation; see [setup](https://github.com/centrexity/GamePKG_Port_PC_Cube2/blob/main/CUBE2.md) |
| PC - DOOM | [doom](https://github.com/centrexity/GamePKG_Port_PC_DOOM) | Current GamePKG main with the pinned DOOM engine and your own DOOM.WAD/DOOM2.WAD |
| SNES - Zelda3 | [zelda3](https://github.com/centrexity/GamePKG_Port_SNES_Zelda3) | GamePKG 0.1.6 or newer and your own Zelda: A Link to the Past (USA) ROM |
| PC - Arkanoo | [arkanoo](https://github.com/centrexity/GamePKG_Port_PC_Arkanoo) | GamePKG |
| PC - 2048 | [2048](https://github.com/centrexity/GamePKG_Port_PC_2048) | GamePKG |
| XBOX - Halo: Combat Evolved | [halo](https://github.com/centrexity/GamePKG_Port_XBOX_HaloCombatEvolved) | GamePKG 0.1.17 or newer. On 64-bit Linux the default is linux-x86_64. 32-bit Linux and both Windows cross builds are ready. You supply the Xbox disc or extracted maps. The package has no Halo assets and no OpenCE source. See [HALO.md](https://github.com/centrexity/GamePKG_Port_XBOX_HaloCombatEvolved/blob/main/HALO.md). |
| GB - Pokemon Yellow | [pokemon-yellow](https://github.com/centrexity/GamePKG_Port_GB_PokemonYellow) | GamePKG 0.2.3 native services and your own clean Pokemon Yellow (UE) ROM. No ROM or extracted assets are included. |
| N64 - Blast Corps | [blast-corps](https://github.com/centrexity/GamePKG_Port_N64_BlastCorps) | GamePKG 0.1.38 or newer and your own Blast Corps (USA) (Rev 1) ROM. No ROM or extracted assets are included. |
| PS1 - Twisted Metal 2 | [twisted-metal-2](https://github.com/centrexity/GamePKG_Port_PS1_TwistedMetal2) | GamePKG 0.1.38 or newer and your own Twisted Metal 2 (USA) PS1 disc. No ROM or extracted assets are included. |
| GC - Super Mario Sunshine | [super-mario-sunshine](https://github.com/centrexity/GamePKG_Port_GC_SuperMarioSunshine) | GamePKG native services and your own supported GMSE01 disc image (including RVZ). No Nintendo code or assets are included. See [SMS.md](https://github.com/centrexity/GamePKG_Port_GC_SuperMarioSunshine/blob/main/SMS.md). |
| XBOX - Burnout 3: Takedown | [takedawn](https://github.com/centrexity/GamePKG_Port_XBOX_Burnout3Takedown) | Current GamePKG and your supported Xbox USA ISO; see the dedicated repository for native build requirements. |

## Native gameplay preview

The [Takedawn recipe](https://github.com/centrexity/GamePKG_Port_XBOX_Burnout3Takedown) version 0.1.16 targets GamePKG 0.1.24 on Linux x86-64 and Windows x64. It contains 24,003 prepared Rust game functions and the pinned original native runtime, with 24,035 retained exports. Linux uses a native ELF executable and Vulkan; Wine and Proton are not player dependencies. Windows uses native standalone tools without WSL. Python and C2Rust remain maintainer tools.

The signed manifest declares launch defaults: windowed, 16:9, 2× internal resolution, SMAA antialiasing, automatic texture LOD, 10% sharpening, widescreen HUD correction and 2× menu/HUD upscaling. GamePKG's game page saves player overrides or restores package defaults without rebuilding. The updated game runtime adds Alt+Enter, including keypad Enter, to toggle borderless fullscreen without activating game menus. The shortcut also works when the in-game overlay is disabled, and failed window changes leave the saved setting unchanged. Older game builds need an updated package and rebuild for the shortcut.

Select your original supported Xbox USA ISO, read in place, and set the memory ceiling to at least 4096 MiB. Verified compiler checkpoints retain completed work across builds. The original game Rust and media code are unchanged by the graphics/defaults/shortcut update; high native optimizations remain enabled.

Local native game builds pass on Linux and physical Windows. The shared shortcut policy passes 983,047 checks on each of Linux64, Linux32 and physical Windows64; the settings reader passes 271 original checks and three launch-override configurations on Linux64 and Linux32. These component checks do not establish physical-keyboard/window-transition or complete gameplay qualification. Steady 60 FPS throughout all events, under-10-ms frame work, and complete multiplayer/campaign coverage remain open. The near-view-plane perspective correction eliminates the reproduced road-lettering disappearance in bounded Linux and actual Windows countdown captures; original native Crash controls and menu return still pass. See the host's [native validation record](https://github.com/centrexity/GamePKG/blob/native-takedawn-rust-preview/docs/native-windows-gameplay-validation.md).

The source catalog targets the next v0.1.8 ports release. Its new downloads are not yet published; importing the stable catalog does not install this source preview. Maintainers can pack a local preview using a source-built GamePKG 0.1.24:

```sh
gamepkg pack takedawn/takedawn --output takedawn.gamepkg --key /private/existing-creator.key
```

Players import that signed package and select their ISO; they never enter a
signing key. The kit retains upstream notices and includes no ISO or extracted
original media. The cover is an original geometric racing illustration.

Use the GamePKG CLI to create a package with your creator key:

```sh
gamepkg keygen --output creator.key
gamepkg pack arkanoo/arkanoo --output arkanoo.gamepkg --key creator.key
gamepkg install arkanoo.gamepkg --trust-creator
gamepkg build com.gamepkg.arkanoo
gamepkg-gui --play com.gamepkg.arkanoo
```

Players do not need signing keys or Python. Zelda uses a registered ROM in place; this repository contains no ROM or extracted ROM assets. See the [Zelda setup guide](https://github.com/centrexity/GamePKG/blob/main/engines/zelda3/README.md).

GamePKG pins this repository as its `ports` Git submodule. Host integration tests exercise these recipes, including gameplay rules, source validation, isolated builds, GUI play, and compiler exchanges. Clone the host with `git clone --recurse-submodules https://github.com/centrexity/GamePKG.git`; update an existing checkout with `git submodule update --init --recursive`.

See [DOOM setup and controls](https://github.com/centrexity/GamePKG_Port_PC_DOOM/blob/main/DOOM.md) for the new source recipe.

The trusted DOOM and Zelda engines and runtime security controls remain in GamePKG. Existing official signed package download and update endpoints remain available in the host repository.

## Provenance and licensing

These recipes were moved without source changes from Centrexity/GamePKG commit `1ed7ffd11a6237db288c08fd334d74f07ebd6a07`: `examples/ports/zelda3`, `examples/good/arkanoo`, and `examples/good/2048`. Each port retains its upstream LICENSE, NOTICE, and CREDITS documents. Upstream code remains under those licenses; Centrexity additions are Apache-2.0 unless a file states otherwise.

## Maintainer releases

Use the existing private release creator key, kept outside this repository and release output. Bump changed package versions, retain IDs/creator identity/save schema as appropriate, set each stable update URL, and update the catalog to immutable versioned release asset URLs. Pack and verify with a current GamePKG CLI:

```sh
python3 tools/package_ports.py --cli /path/to/gamepkg --key /private/release.key --output /path/to/fresh/release-output
```

This is a maintainer tool; players need no Python. It checks catalog/package metadata, creator identity, signatures, dependency-free source and excluded file types, then writes the signed packages listed in the catalog, the catalog, the public identity and checksums. Upload only the explicit `release_assets` it reports, never the verification folder or private key. Verify builds/playback locally, publish the tagged release, then test repository-URL import and each downloaded signature in a fresh library. Never replace assets in an already published release; create a higher version for changes.

Pushing a `vX.Y.Z` tag runs `.github/workflows/release.yml`. That job builds the GamePKG `main` pack CLI, signs every catalog package with the `GAMEPKG_PORTS_RELEASE_KEY` secret, and uploads the assets. The secret must be the existing creator seed whose public key is in `creator-identity.json`. GamePKG `main` must already contain the external-engine catalog before the Halo package can be signed. The catalog download URLs for this source tree point at `v0.1.6`/`v0.1.7`/`v0.1.8` as listed. Older published releases stay as they were published.

## Thumbnail artwork

2048 uses Gabriele Cirulli’s original MIT-licensed icon. The other covers adapt Game-icons.net icons by Lorc and Delapouite under CC BY 3.0. Their signed package NOTICE files include source links, author credits, changes and full license text. The covers are generic illustrations; no ROM-derived artwork is included. Original sources, checksums and editable compositions are in [artwork/thumbnails](artwork/thumbnails).

Version 0.1.4 packages and catalogs require GamePKG 0.1.13 or newer for signed titles, descriptions, authors, project links and genres. Update the host before importing the new catalog. Catalog descriptions are unverified previews; installed game pages use the signed manifest metadata.
