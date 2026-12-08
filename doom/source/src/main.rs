// doom-dev: headless development harness for the DOOM guest.
//
// Loads a WAD from disk (the package path reads it through the ROM
// grant instead), runs the engine's ticks, and prints framebuffer
// hashes. This binary is dev-only and never ships in the package;
// it may use std::fs / std::env, which the guest library must not.
//
//   doom-dev --wad /path/DOOM.WAD --title
//       Render the title screen once, print the framebuffer hash.
//   doom-dev --wad /path/DOOM.WAD --framehash --frames 300
//       Run N ticks, print one hash per frame.
//   doom-dev --wad /path/DOOM.WAD --frames 300
//       Run N ticks, print only the final hash.
//
// The hash is FNV-1a over the 320x200 paletted framebuffer plus
// the frame counter, printed as 8 hex digits. Deterministic:
// the same run twice prints the same hashes.

use doom::video::{SCREEN_H, SCREEN_SIZE, SCREEN_W};
use doom::Doom;

const DEFAULT_WAD: &str = "/home/hatch/workspace/gamepkg-ports-staging/doom/DOOM.WAD";

fn fnv1a(frame: &[u8; SCREEN_SIZE], counter: u64) -> u32 {
    let mut h: u32 = 0x811c9dc5;
    let mut i: usize = 0;
    while i < frame.len() {
        h = (h ^ (frame[i] as u32)).wrapping_mul(0x01000193);
        i = i + 1;
    }
    let mut n = counter;
    let mut k: usize = 0;
    while k < 8 {
        h = (h ^ ((n & 0xff) as u32)).wrapping_mul(0x01000193);
        n = n >> 8;
        k = k + 1;
    }
    h
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut wad_path: String = DEFAULT_WAD.to_string();
    let mut frames: u64 = 1;
    let mut title = false;
    let mut framehash = false;
    let mut i: usize = 1;
    while i < args.len() {
        if args[i] == "--wad" && i + 1 < args.len() {
            wad_path = args[i + 1].clone();
            i = i + 1;
        } else if args[i] == "--frames" && i + 1 < args.len() {
            frames = args[i + 1].parse::<u64>().unwrap_or(1);
            i = i + 1;
        } else if args[i] == "--title" {
            title = true;
        } else if args[i] == "--framehash" {
            framehash = true;
        }
        i = i + 1;
    }
    let bytes = match std::fs::read(&wad_path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("doom-dev: cannot read WAD {}: {}", wad_path, e);
            std::process::exit(2);
        }
    };
    let mut doom = match Doom::new(bytes) {
        Ok(d) => d,
        Err(_) => {
            eprintln!("doom-dev: cannot open WAD {}", wad_path);
            std::process::exit(2);
        }
    };
    if title {
        doom.render_title();
        println!("title framehash: {:08x}", fnv1a(&doom.video.frame, 0));
        return;
    }
    let mut f: u64 = 0;
    while f < frames {
        doom.tick();
        if framehash {
            println!("framehash frame={} hash={:08x}", f, fnv1a(&doom.video.frame, f));
        }
        f = f + 1;
    }
    if !framehash {
        println!(
            "ran {} frames ({}x{}), final framehash: {:08x}",
            frames,
            SCREEN_W,
            SCREEN_H,
            fnv1a(&doom.video.frame, frames)
        );
    }
}
