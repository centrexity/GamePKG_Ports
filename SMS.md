# Super Mario Sunshine for GamePKG

Native Rust direct-port foundation for **Super Mario Sunshine (GMSE01, North America, rev 0)** on GamePKG native services. This recipe contains no Nintendo code or assets. You must provide your own supported disc image.

## Requirements

- GamePKG with native services / `textured-v1` graphics support (current GamePKG main / 0.1.38+ CLI for the signed 0.2.431 source recipe).
- Your own original **GMSE01 NTSC-U rev 0** disc image (`.iso`, `.gcm`, `.ciso`, NKit `.iso`, or RVZ v1 zstd-compressed). The image is read in place; it is never rewritten or bundled.
- No ROM/disc data, extracted assets, or signing keys are included.

## Install / build / run

```sh
gamepkg pack /path/to/GamePKG_Ports/super-mario-sunshine -o /path/to/sms-port.gamepkg --key /path/to/private/creator.key
gamepkg install /path/to/sms-port.gamepkg --trust-creator
gamepkg build com.gamepkg.sms-port
gamepkg run com.gamepkg.sms-port --rom /path/to/GMSE01.iso
```

Players do not need signing keys or Python. Select the package, add your disc image under **ROM files**, then Build/Play.

For the internal render-scale option (e.g. 2x):

```sh
gamepkg run com.gamepkg.sms-port --rom /path/to/GMSE01.iso --render-scale 2
```

## Controls

- Move: WASD / arrows (or left stick)
- Jump: Space / A
- Spray: J / X
- Cycle nozzle: K / Y
- Pause/menu: Enter / Esc / Start
- Stats overlay: backtick (`)
- Fullscreen toggle: Alt+Enter
- Close game: Alt+F4 (or Esc)

## Status / fidelity

This is a **partial direct port**, not a complete or retail-accurate game. It loads real disc data (FST/Yaz0/RARC/BTI/BMG/scene/COL/BMD/AFC/AAF/BARC/BMS/IBNK/WSYS/AW, including pure-Rust RVZ) and runs native guest logic for selected boot/title/world/HUD/actor/script paths. Exact retail graphics timing, JAudio DSP/bus/streaming, THP/VI/DAC presentation, rumble hardware behavior, and full scene/actor/camera/script fidelity are not claimed.

See [`super-mario-sunshine/README.md`](super-mario-sunshine/README.md) and [`super-mario-sunshine/HOST_CHANGES_REQUIRED.md`](super-mario-sunshine/HOST_CHANGES_REQUIRED.md) for details and host/runtime gaps.
