# Blast Corps → GamePKG (Rust port)

Dependency-free Rust port of Blast Corps (USA) (Rev 1) on GamePKG
native services.

## Status

- 60/60 levels completable, 60/60 load, 0 load failures (fresh sweep
  in the port repository).
- 243 tests passing in the port repository.
- Framehash unchanged from the verified baseline.
- Zero reproducible frames over 10 ms in any vehicle, including J-Bomb.

## Layout

```
blast-corps/
  manifest.toml          native_services = true, [[roms]]
  source/
    Cargo.toml / Cargo.lock
    src/                 game_tick entry, 100% Rust, no dependencies
  assets/
  shaders/main.slang
  thumbnail.png / CREDITS.md
```

## Build

Pack with a GamePKG creator key (the maintainer release key signs
catalog packages):

```
gamepkg pack blast-corps -o blastcorps.gamepkg --key <creator.key>
gamepkg verify blastcorps.gamepkg
gamepkg install blastcorps.gamepkg --trust-creator
gamepkg build com.sirdorksalot.blastcorps
```

## Rules

- 100% Rust source, no crates beyond the injected GamePKG
  compatibility module.
- No ROM data in the package; players select their own US Rev 1 ROM
  in GamePKG.
- Native compiled guest, not an emulator.
- No GamePKG source was changed.
