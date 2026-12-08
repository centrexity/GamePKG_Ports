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
//   doom-dev --wad /path/DOOM.WAD --demo demo1 [--frames 4000]
//       Play one demo to the end (single-demo mode: the run
//       stops when the demo ends), print the demo-state hash,
//       the demo tic count, and the final frame hash.
//   doom-dev --wad /path/DOOM.WAD --menu ESC,DOWN,ENTER
//       Apply one scripted key per tic (down for that tic,
//       up after), print the menu state and final frame hash.
//   doom-dev --wad /path/DOOM.WAD --attract [--frames 5000]
//       Run the attract loop, logging each state change
//       (title -> demo -> credit ...), print the final hash.
//   doom-dev --wad /path/DOOM.WAD --play UP:20,USE:2,UP:50,FIRE:15
//       Start a new game (E1M1, Medium) and apply one
//       scripted key set per tic: each segment is
//       KEYS:COUNT, KEYS '+'-joined (UP/DOWN/LEFT/RIGHT to
//       move/turn, FIRE, USE, RUN, STRAFE, STRAFE_L,
//       STRAFE_R). Prints the resulting sim state
//       (position, health, ammo, kills, monsters alive)
//       and the sim hash — the Phase 3 scripted-play
//       evidence: move, fire, open a door in E1M1.
//
//   doom-dev --wad /path/DOOM.WAD --idle 70 [--skill 3]
//       Start a new game (E1M1) and run exactly N tics
//       with no input — the counterpart of the C reference
//       harness's idle `-warp 1 1` captures. Tick 1 loads
//       the level and runs the first level tic, so N ticks
//       give leveltime N. --play cannot do this: its five
//       settle tics and per-segment idle tic make
//       leveltime 1 unreachable, and every segment holds
//       a key down. --skill N (0 Baby .. 4 Nightmare,
//       default 2 Medium) also applies to --play; the
//       reference idle captures used -skill 4, i.e.
//       Ultra-Violence = Hard = 3. --episode E --map M
//       (default 1, 1) choose the level for --idle/--play.
//
//   Any mode accepts --dump <path>: the final video.frame
//   is written to <path> as raw 64,000 paletted bytes
//   (row-major, top row first, no header) — the format the
//   pixel comparison uses.
//   Any mode accepts --audio <path>: the PCM the sound
//   system submitted to the host is written to <path> as a
//   48 kHz stereo s16 WAV, and an audio summary is printed
//   (frames, peak, RMS, non-silent frames, submit calls,
//   per-SFX trigger counts, music state). The shim's
//   audio_submit_stereo drops samples in real runs; the
//   dev sink in gamepkg.rs records them instead.
//
//   doom-dev --wad /path/DOOM.WAD --frametimes <scenario>
//       Phase 6 frame-time measurement: run one scenario
//       and time every doom.tick() (the guest tick+render
//       work game_tick does in a real package) in wall-clock
//       microseconds, printing one line per tic plus a
//       summary (count, mean, p50/p95/p99, worst frame with
//       tic + leveltime, count over 10 ms). Scenarios:
//       title, demo1/2/3, attract, play, idle-e1m1,
//       idle-e1m5, heavy. Headless, no vsync, no host
//       overhead: guest times only, the same proxy the
//       other ports' dev-harness measurements use.
//
// The hash is FNV-1a over the 320x200 paletted framebuffer plus
// the frame counter, printed as 8 hex digits. Deterministic:
// the same run twice prints the same hashes. The demo-state
// hash is FNV-1a over the demo ticcmds plus the gametic; two
// runs of the same demo print the same demo hash.

use doom::input;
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

// One script token -> a DOOM key code. Letters are lowercase
// (the menu's shortcut / confirm keys are lowercase).
fn script_key(token: &str) -> Option<u8> {
    match token {
        "ESC" => Some(input::KEY_ESCAPE),
        "UP" => Some(input::KEY_UPARROW),
        "DOWN" => Some(input::KEY_DOWNARROW),
        "LEFT" => Some(input::KEY_LEFTARROW),
        "RIGHT" => Some(input::KEY_RIGHTARROW),
        "ENTER" => Some(input::KEY_ENTER),
        "BACKSPACE" => Some(input::KEY_BACKSPACE),
        "SPACE" => Some(input::KEY_SPACE),
        "TAB" => Some(input::KEY_TAB),
        "MAP" => Some(input::KEY_TAB),
        "Y" => Some(b'y'),
        "N" => Some(b'n'),
        "F1" => Some(input::KEY_F1),
        "F2" => Some(input::KEY_F2),
        "F3" => Some(input::KEY_F3),
        "F4" => Some(input::KEY_F4),
        "F5" => Some(input::KEY_F5),
        "F6" => Some(input::KEY_F6),
        "F7" => Some(input::KEY_F7),
        "F8" => Some(input::KEY_F8),
        "F9" => Some(input::KEY_F9),
        "F10" => Some(input::KEY_F10),
        "F11" => Some(input::KEY_F11),
        "F12" => Some(input::KEY_F12),
        "EQUALS" => Some(input::KEY_EQUALS),
        "MINUS" => Some(input::KEY_MINUS),
        _ => {
            let b = token.as_bytes();
            if b.len() == 1 {
                let c = b[0];
                if c >= b'A' && c <= b'Z' {
                    Some(c + 32)
                } else if (c >= b'0' && c <= b'9') || c == b'=' || c == b'-' {
                    Some(c)
                } else {
                    None
                }
            } else {
                None
            }
        }
    }
}

fn state_name(doom: &Doom) -> &'static str {
    match doom.game.state {
        doom::g_game::GameState::Level => "LEVEL",
        doom::g_game::GameState::Intermission => "INTERMISSION",
        doom::g_game::GameState::Finale => "FINALE",
        doom::g_game::GameState::DemoScreen => "DEMOSCREEN",
    }
}

// One play-script segment -> the keys it holds down.
// Segment form is KEYS:COUNT; KEYS is '+'-joined.
fn play_keys(token: &str) -> Option<u8> {
    match token {
        "UP" => Some(input::KEY_UPARROW),
        "DOWN" => Some(input::KEY_DOWNARROW),
        "LEFT" => Some(input::KEY_LEFTARROW),
        "RIGHT" => Some(input::KEY_RIGHTARROW),
        "FIRE" => Some(input::KEY_FIRE),
        "USE" => Some(input::KEY_USE),
        "RUN" => Some(input::KEY_RSHIFT),
        "STRAFE" => Some(input::KEY_RALT),
        "STRAFE_L" => Some(input::KEY_STRAFE_L),
        "STRAFE_R" => Some(input::KEY_STRAFE_R),
        "TAB" => Some(input::KEY_TAB),
        "MAP" => Some(input::KEY_TAB),
        _ => {
            // Single letters (A-Z -> lowercase) and digits
            // so a play script can type cheats (idclev + 2
            // digits) and automap keys.
            let b = token.as_bytes();
            if b.len() == 1 {
                let c = b[0];
                if c >= b'A' && c <= b'Z' {
                    Some(c + 32)
                } else if (c >= b'a' && c <= b'z') || (c >= b'0' && c <= b'9') {
                    Some(c)
                } else {
                    None
                }
            } else {
                None
            }
        }
    }
}

// Live monsters: mobjs with MF_COUNTKILL that are still
// alive (not removed, health > 0).
fn monsters_alive(doom: &Doom) -> usize {
    let mut n: usize = 0;
    let mut i: usize = 0;
    while i < doom.level.mobjs.len() {
        let m = &doom.level.mobjs[i];
        if !m.removed && m.health > 0 && m.flags & doom::p_mobj::MF_COUNTKILL != 0 {
            n = n + 1;
        }
        i = i + 1;
    }
    n
}

// Print the sim state after a --play run: the console
// player's position (map units), facing (degrees), health,
// ammo and counts, plus monsters alive and the sim hash.
fn print_sim_state(doom: &Doom, label: &str) {
    let p = &doom.game.players[doom.game.console_player];
    let (x, y, z, angle, zraw, floorz) = match p.mo {
        Some(m) if m < doom.level.mobjs.len() => {
            let mo = &doom.level.mobjs[m];
            (
                mo.x / doom::fixed::FRACUNIT,
                mo.y / doom::fixed::FRACUNIT,
                mo.z / doom::fixed::FRACUNIT,
                ((mo.angle as u64 * 360) >> 32) as u32,
                mo.z,
                mo.floorz,
            )
        }
        _ => (0, 0, 0, 0, 0, 0),
    };
    println!(
        "{}: state={} episode={} map={} leveltime={} pos=({},{},{}) zraw={} floorz={} angle={} health={} armor={} cheats={} ammo=[{},{},{},{}] kills={}/{} items={}/{} secrets={}/{} monsters_alive={} sim_hash={:08x}",
        label,
        state_name(doom),
        doom.game.episode,
        doom.game.map,
        doom.level.leveltime,
        x,
        y,
        z,
        zraw,
        floorz,
        angle,
        p.health,
        p.armorpoints,
        p.cheats,
        p.ammo[0],
        p.ammo[1],
        p.ammo[2],
        p.ammo[3],
        p.killcount,
        doom.level.totalkills,
        p.itemcount,
        doom.level.totalitems,
        p.secretcount,
        doom.level.totalsecret,
        monsters_alive(doom),
        doom.sim_hash()
    );
}

// Per-tic player trace line (dev-only, t211 investigation):
// leveltime, raw fixed x/y/z/momx/momy/momz/floorz, raw angle,
// health, M_Random index, P_Random index — same columns as the
// C harness trace.
fn print_trace(doom: &Doom) {
    let p = &doom.game.players[doom.game.console_player];
    if let Some(m) = p.mo {
        if m < doom.level.mobjs.len() {
            let mo = &doom.level.mobjs[m];
            println!(
                "{} {} {} {} {} {} {} {} {} {} {} {}",
                doom.level.leveltime,
                mo.x,
                mo.y,
                mo.z,
                mo.momx,
                mo.momy,
                mo.momz,
                mo.floorz,
                mo.angle,
                p.health,
                doom.random.index,
                doom.random.p_index
            );
        }
    }
}

// One-shot mobj dump (dev-only, t211 investigation): every live
// mobj at the current leveltime, in the C harness format:
// type x y z angle state health target (-1 if none).
fn write_mobdump(doom: &Doom, path: &str) {
    use std::io::Write;
    let mut out = match std::fs::File::create(path) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("doom-dev: cannot write mobdump {}: {}", path, e);
            return;
        }
    };
    let _ = writeln!(
        out,
        "type x y z angle state health target tics movecount movedir reactiontime threshold lastlook"
    );
    let mut i: usize = 0;
    while i < doom.level.mobjs.len() {
        let mo = &doom.level.mobjs[i];
        if !mo.removed {
            let target = match mo.target {
                Some(t) if t < doom.level.mobjs.len() => {
                    doom.level.mobjs[t].mobj_type as i32
                }
                _ => -1,
            };
            let _ = writeln!(
                out,
                "{} {} {} {} {} {} {} {} {} {} {} {} {} {}",
                mo.mobj_type as i32,
                mo.x,
                mo.y,
                mo.z,
                mo.angle,
                mo.state as i32,
                mo.health,
                target,
                mo.tics,
                mo.movecount,
                mo.movedir,
                mo.reactiontime,
                mo.threshold,
                mo.lastlook
            );
        }
        i = i + 1;
    }
}

// Write the final framebuffer as raw 64,000 paletted bytes
// (row-major, top row first, no header) — the pixel
// comparison format. Exits 2 on a write failure.
// Write the captured submitted audio as a 48 kHz stereo
// s16 WAV and print the audio summary (dev-only: the
// capture buffer lives in the gamepkg shim, never in the
// guest library).
fn write_audio(path: &str, doom: &Doom) {
    let (samples, submits) = doom::gamepkg::audio_capture_take();
    let frames = samples.len() / 2;
    let mut peak: i32 = 0;
    let mut sum_sq: f64 = 0.0;
    let mut non_silent: u64 = 0;
    let mut f: usize = 0;
    while f < frames {
        let l = samples[f * 2] as i32;
        let r = samples[f * 2 + 1] as i32;
        if l != 0 || r != 0 {
            non_silent = non_silent + 1;
        }
        let al = if l < 0 { -l } else { l };
        let ar = if r < 0 { -r } else { r };
        if al > peak {
            peak = al;
        }
        if ar > peak {
            peak = ar;
        }
        sum_sq = sum_sq + (l as f64) * (l as f64) + (r as f64) * (r as f64);
        f = f + 1;
    }
    let rms = if samples.len() > 0 {
        (sum_sq / samples.len() as f64).sqrt()
    } else {
        0.0
    };
    // 44-byte WAV header, PCM16 stereo 48 kHz.
    let data_bytes = (samples.len() * 2) as u32;
    let mut wav: Vec<u8> = Vec::new();
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36u32 + data_bytes).to_le_bytes());
    wav.extend_from_slice(b"WAVE");
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&48000u32.to_le_bytes());
    wav.extend_from_slice(&192000u32.to_le_bytes());
    wav.extend_from_slice(&4u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_bytes.to_le_bytes());
    for v in &samples {
        wav.extend_from_slice(&v.to_le_bytes());
    }
    match std::fs::write(path, &wav) {
        Ok(_) => {}
        Err(e) => eprintln!("doom-dev: cannot write audio {}: {}", path, e),
    }
    println!(
        "audio {}: frames={} peak={} rms={:.1} non_silent_frames={} submits={} sfx_started_total={} music_song={} music_notes_started={} music_notes_stolen={} music_loops={}",
        path,
        frames,
        peak,
        rms,
        non_silent,
        submits,
        doom.sound.started_total,
        if doom.sound.music_has_song {
            doom::sounds::MUSIC_NAMES[doom.sound.music_id.as_usize()]
        } else {
            "none"
        },
        doom.sound.music.notes_started,
        doom.sound.music.notes_stolen,
        doom.sound.music.loops_done
    );
    let mut i: usize = 0;
    while i < doom::sounds::NUMSFX {
        let n = doom.sound.started[i];
        if n > 0 {
            println!(
                "audio sfx {}: {}",
                doom::sounds::SFX_INFO[i].name, n
            );
        }
        i = i + 1;
    }
}

fn write_dump(path: &str, frame: &[u8; SCREEN_SIZE]) {
    match std::fs::write(path, frame) {
        Ok(()) => println!("dumped {} ({} bytes)", path, SCREEN_SIZE),
        Err(e) => {
            eprintln!("doom-dev: cannot write dump {}: {}", path, e);
            std::process::exit(2);
        }
    }
}

// Dev-only visplane dump (gap-1 investigation): every visplane's
// key and top/bottom arrays, in the same text format as the C
// harness's R_DumpPlanesDbg, so the two can be diffed directly.
fn write_planedump(doom: &Doom, path: &str) {
    let mut out = String::new();
    out.push_str(&format!("numvisplanes {}\n", doom.render.num_visplanes));
    let mut i: usize = 0;
    while i < doom.render.num_visplanes {
        let pl = doom.render.visplanes[i];
        out.push_str(&format!(
            "plane {} height {} picnum {} lightlevel {} minx {} maxx {}\n",
            i, pl.height, pl.picnum, pl.lightlevel, pl.minx, pl.maxx
        ));
        out.push_str(" top");
        let mut x: usize = 0;
        while x < 320 {
            out.push_str(&format!(" {}", pl.top[x]));
            x = x + 1;
        }
        out.push_str("\n bottom");
        let mut x: usize = 0;
        while x < 320 {
            out.push_str(&format!(" {}", pl.bottom[x]));
            x = x + 1;
        }
        out.push_str("\n");
        i = i + 1;
    }
    match std::fs::write(path, out) {
        Ok(()) => println!("planedumped {}", path),
        Err(e) => {
            eprintln!("doom-dev: cannot write planedump {}: {}", path, e);
            std::process::exit(2);
        }
    }
}

// Dev-only vissprite dump (gap-1 investigation), appended to
// the plane dump: every projected sprite in array order with
// its screen range, scale, column step and patch lump.
fn write_spritedump(doom: &Doom, path: &str) {
    use std::io::Write;
    let mut f = match std::fs::OpenOptions::new().append(true).open(path) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("doom-dev: cannot append spritedump {}: {}", path, e);
            std::process::exit(2);
        }
    };
    let mut out = String::new();
    out.push_str(&format!("numvissprites {}\n", doom.render.num_vissprites));
    let mut i: usize = 0;
    while i < doom.render.num_vissprites {
        let s = doom.render.vissprites[i];
        let pname = match doom.wad.lump((s.patch + doom.rdata.firstspritelump) as usize) {
            Some(l) => {
                let mut n = String::new();
                let mut k: usize = 0;
                while k < 8 && l.name[k] != 0 {
                    n.push(l.name[k] as char);
                    k = k + 1;
                }
                n
            }
            None => String::from("?"),
        };
        out.push_str(&format!(
            "sprite {} patch={} x1={} x2={} gx={} gy={} gz={} gzt={} scale={} xiscale={} startfrac={} texturemid={} colormap={} flags={}\n",
            i, pname, s.x1, s.x2, s.gx, s.gy, s.gz, s.gzt, s.scale, s.xiscale, s.startfrac,
            s.texturemid, s.colormap, s.mobjflags
        ));
        i = i + 1;
    }
    if f.write_all(out.as_bytes()).is_err() {
        eprintln!("doom-dev: cannot write spritedump {}", path);
        std::process::exit(2);
    }
}

// Dev-only drawseg dump (gap-1 investigation), appended to the
// plane dump: every drawseg with its sprite clip arrays, in the
// same format as the C harness's R_DumpDrawSegsDbg.
fn write_drawsegdump(doom: &Doom, path: &str) {
    use std::io::Write;
    let mut f = match std::fs::OpenOptions::new().append(true).open(path) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("doom-dev: cannot append drawsegdump {}: {}", path, e);
            std::process::exit(2);
        }
    };
    let mut out = String::new();
    out.push_str(&format!("numdrawsegs {}\n", doom.render.num_drawsegs));
    let mut i: usize = 0;
    while i < doom.render.num_drawsegs {
        let ds = doom.render.drawsegs[i];
        out.push_str(&format!(
            "drawseg {} x1={} x2={} scale1={} scale2={} silhouette={} bsilheight={} tsilheight={}\n",
            i, ds.x1, ds.x2, ds.scale1, ds.scale2, ds.silhouette, ds.bsilheight, ds.tsilheight
        ));
        match ds.sprtopclip {
            Some(off) => {
                out.push_str(" sprtopclip");
                let mut x = ds.x1;
                while x <= ds.x2 {
                    let idx = off.wrapping_add(x as usize);
                    let v = if idx < doom.render.openings.len() {
                        doom.render.openings[idx]
                    } else {
                        0
                    };
                    out.push_str(&format!(" {}", v));
                    x = x + 1;
                }
                out.push_str("\n");
            }
            None => out.push_str(" sprtopclip none\n"),
        }
        match ds.sprbottomclip {
            Some(off) => {
                out.push_str(" sprbottomclip");
                let mut x = ds.x1;
                while x <= ds.x2 {
                    let idx = off.wrapping_add(x as usize);
                    let v = if idx < doom.render.openings.len() {
                        doom.render.openings[idx]
                    } else {
                        0
                    };
                    out.push_str(&format!(" {}", v));
                    x = x + 1;
                }
                out.push_str("\n");
            }
            None => out.push_str(" sprbottomclip none\n"),
        }
        i = i + 1;
    }
    if f.write_all(out.as_bytes()).is_err() {
        eprintln!("doom-dev: cannot write drawsegdump {}", path);
        std::process::exit(2);
    }
}

fn pagename(doom: &Doom) -> String {
    let n = doom.game.pagename;
    let mut s = String::new();
    let mut i: usize = 0;
    while i < 8 && n[i] != 0 {
        s.push(n[i] as char);
        i = i + 1;
    }
    s
}

// ---- Phase 6 frame-time measurement (main.rs only) ----
//
// FrameTimes times one doom.tick() per tic — the guest
// tick+render work game_tick does in a real package — in
// wall-clock microseconds, printing one line per tic plus a
// summary (count, mean, p50/p95/p99, worst frame with its
// tic number and leveltime, count of frames over 10 ms).
// The dev harness is headless with no vsync and no host
// overhead, so these are guest tick+render times, not
// real-package frame times — the best available proxy, and
// the same method the other ports' dev-harness measurements
// use.
//
// The ports' standard is zero frames over 10 ms,
// reproducible, not host noise: a frame over budget in both
// runs at the same tic is systematic; a one-off spike is
// host noise. The first tic of a level run loads the level
// (P_SetupLevel) and is reported separately
// (max_us_excl_first / over10ms_excl_first) so the
// steady-state picture is visible next to the honest
// totals, which always include it.
struct FrameTimes {
    label: String,
    us: Vec<u64>,
    leveltime: Vec<i32>,
}

impl FrameTimes {
    fn new(label: &str) -> FrameTimes {
        FrameTimes {
            label: label.to_string(),
            us: Vec::new(),
            leveltime: Vec::new(),
        }
    }

    // Time one guest tick and print its per-tic line.
    fn tick(&mut self, doom: &mut Doom) {
        let t0 = std::time::Instant::now();
        doom.tick();
        let dt = t0.elapsed().as_micros() as u64;
        let lt = doom.level.leveltime;
        let n = self.us.len();
        self.us.push(dt);
        self.leveltime.push(lt);
        println!(
            "ft {} tic={} leveltime={} us={}",
            self.label, n, lt, dt
        );
    }

    fn summary(&self) {
        let n = self.us.len();
        if n == 0 {
            println!("frametimes {}: no tics", self.label);
            return;
        }
        let mut sorted = self.us.clone();
        sorted.sort_unstable();
        let pct = |p: f64| -> u64 {
            let idx = ((p / 100.0) * (n as f64)).ceil() as usize;
            let idx = if idx == 0 { 0 } else { idx - 1 };
            sorted[idx.min(n - 1)]
        };
        let sum: u64 = self.us.iter().sum();
        let mean = sum as f64 / n as f64;
        let mut worst = 0usize;
        let mut over: u64 = 0;
        let mut over_ex: u64 = 0;
        let mut i = 0usize;
        while i < n {
            if self.us[i] > self.us[worst] {
                worst = i;
            }
            if self.us[i] > 10_000 {
                over = over + 1;
                if i > 0 {
                    over_ex = over_ex + 1;
                }
            }
            i = i + 1;
        }
        // Worst frame excluding the first tic (level load /
        // allocator warm-up on a fresh run).
        let mut worst_ex: usize = 0;
        let mut j = 1usize;
        while j < n {
            if self.us[j] > self.us[worst_ex + 1] {
                worst_ex = j - 1;
            }
            j = j + 1;
        }
        println!(
            "frametimes {}: n={} mean_us={:.1} p50={} p95={} p99={} max_us={} max_tic={} max_leveltime={} over10ms={} max_us_excl_first={} max_tic_excl_first={} over10ms_excl_first={}",
            self.label,
            n,
            mean,
            pct(50.0),
            pct(95.0),
            pct(99.0),
            self.us[worst],
            worst,
            self.leveltime[worst],
            over,
            if n > 1 { self.us[worst_ex + 1] } else { 0 },
            if n > 1 { worst_ex + 1 } else { 0 },
            over_ex
        );
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut wad_path: String = DEFAULT_WAD.to_string();
    let mut frames: u64 = 1;
    let mut frames_given = false;
    let mut title = false;
    let mut framehash = false;
    let mut demo: Option<String> = None;
    let mut menu_script: Option<String> = None;
    let mut play_script: Option<String> = None;
    let mut idle: Option<u64> = None;
    let mut skill = doom::d_iwad::Skill::Medium;
    let mut episode: i32 = 1;
    let mut map: i32 = 1;
    let mut attract = false;
    let mut dump: Option<String> = None;
    let mut planedump: Option<String> = None;
    let mut fuzztrace = false;
    let mut trace: Option<(u64, u64)> = None;
    let mut mobdump: Option<(u64, String)> = None;
    let mut audio: Option<String> = None;
    let mut quit = false;
    let mut savetest = false;
    let mut frametimes: Option<String> = None;
    let mut i: usize = 1;
    while i < args.len() {
        if args[i] == "--wad" && i + 1 < args.len() {
            wad_path = args[i + 1].clone();
            i = i + 1;
        } else if args[i] == "--frames" && i + 1 < args.len() {
            frames = args[i + 1].parse::<u64>().unwrap_or(1);
            frames_given = true;
            i = i + 1;
        } else if args[i] == "--title" {
            title = true;
        } else if args[i] == "--framehash" {
            framehash = true;
        } else if args[i] == "--demo" && i + 1 < args.len() {
            demo = Some(args[i + 1].clone());
            i = i + 1;
        } else if args[i] == "--menu" && i + 1 < args.len() {
            menu_script = Some(args[i + 1].clone());
            i = i + 1;
        } else if args[i] == "--play" && i + 1 < args.len() {
            play_script = Some(args[i + 1].clone());
            i = i + 1;
        } else if args[i] == "--idle" && i + 1 < args.len() {
            idle = Some(args[i + 1].parse::<u64>().unwrap_or(1));
            i = i + 1;
        } else if args[i] == "--skill" && i + 1 < args.len() {
            skill = doom::d_iwad::Skill::from_raw(args[i + 1].parse::<i32>().unwrap_or(2));
            i = i + 1;
        } else if args[i] == "--episode" && i + 1 < args.len() {
            episode = args[i + 1].parse::<i32>().unwrap_or(1);
            i = i + 1;
        } else if args[i] == "--map" && i + 1 < args.len() {
            map = args[i + 1].parse::<i32>().unwrap_or(1);
            i = i + 1;
        } else if args[i] == "--attract" {
            attract = true;
        } else if args[i] == "--quit" {
            quit = true;
        } else if args[i] == "--savetest" {
            savetest = true;
        } else if args[i] == "--frametimes" && i + 1 < args.len() {
            frametimes = Some(args[i + 1].clone());
            i = i + 1;
        } else if args[i] == "--planedump" && i + 1 < args.len() {
            planedump = Some(args[i + 1].clone());
            i = i + 1;
        } else if args[i] == "--fuzztrace" {
            fuzztrace = true;
        } else if args[i] == "--dump" && i + 1 < args.len() {
            dump = Some(args[i + 1].clone());
            i = i + 1;
        } else if args[i] == "--trace" && i + 2 < args.len() {
            // Dev-only per-tic player trace for the t211
            // investigation: --trace <t0> <t1> prints one line
            // per leveltime in [t0, t1] in the same format as the
            // C reference harness trace (raw fixed-point values).
            trace = Some((
                args[i + 1].parse::<u64>().unwrap_or(0),
                args[i + 2].parse::<u64>().unwrap_or(0),
            ));
            i = i + 2;
        } else if args[i] == "--mobdump" && i + 2 < args.len() {
            // Dev-only one-shot mobj dump (t211 investigation):
            // --mobdump <leveltime> <file> writes every live
            // mobj at that leveltime in the C harness format.
            mobdump = Some((
                args[i + 1].parse::<u64>().unwrap_or(0),
                args[i + 2].clone(),
            ));
            i = i + 2;
        } else if args[i] == "--audio" && i + 1 < args.len() {
            audio = Some(args[i + 1].clone());
            i = i + 1;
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
    // The --demo, --play and --idle paths skip the title (vanilla
    // -playdemo: G_DeferedPlayDemo then D_DoomLoop, no
    // D_StartTitle); every other mode boots to the title
    // screen. --frametimes title/attract boot to the title;
    // the other frametimes scenarios skip it.
    let ft_no_title = match &frametimes {
        Some(s) => s != "title" && s != "attract",
        None => false,
    };
    let mut doom = if demo.is_some() || play_script.is_some() || idle.is_some() || savetest || ft_no_title {
        match Doom::new_no_title(bytes) {
            Ok(d) => d,
            Err(_) => {
                eprintln!("doom-dev: cannot open WAD {}", wad_path);
                std::process::exit(2);
            }
        }
    } else {
        match Doom::new(bytes) {
            Ok(d) => d,
            Err(_) => {
                eprintln!("doom-dev: cannot open WAD {}", wad_path);
                std::process::exit(2);
            }
        }
    };
    if let Some(scenario) = &frametimes {
        // Phase 6 frame-time measurement. Every tick is timed
        // through FrameTimes::tick (doom.tick() only — the
        // per-tic println runs outside the timed region).
        // Scenarios: title (170 tics — the title screen
        // before the attract demo starts at tic 172),
        // demo1/2/3 (full playback to the end), attract
        // (5000 tics), play (the pinned E1M1 scripted-play
        // run, Medium), idle-e1m1 / idle-e1m5 (700 tics, no
        // input, skill 3 Hard), heavy (idle E3M5, 1400
        // tics, skill 3 — the largest demo map; the
        // busiest combat scene measured is DEMO1's E1M5,
        // covered by the demo1 scenario).
        let label = scenario.clone();
        let mut ft = FrameTimes::new(&label);
        match scenario.as_str() {
            "title" => {
                let mut t: u64 = 0;
                while t < 170 {
                    ft.tick(&mut doom);
                    t = t + 1;
                }
                ft.summary();
                println!(
                    "frametimes title final framehash: {:08x}",
                    fnv1a(&doom.video.frame, 170)
                );
            }
            "demo1" | "demo2" | "demo3" => {
                doom.game.single_demo = true;
                doom.defer_play_demo(scenario);
                let mut f: u64 = 0;
                while f < 4000 {
                    ft.tick(&mut doom);
                    f = f + 1;
                    if doom.game.single_demo_done {
                        break;
                    }
                }
                ft.summary();
                println!(
                    "demo {} ran {} tics ({} demo tics), demo_hash={:08x}, sim_hash={:08x}, single_demo_done={}, state={}, final framehash: {:08x}",
                    scenario,
                    f,
                    doom.game.demo_tics,
                    doom.game.demo_hash,
                    doom.sim_hash(),
                    doom.game.single_demo_done,
                    state_name(&doom),
                    fnv1a(&doom.video.frame, f)
                );
                print_sim_state(&doom, "demo end");
            }
            "attract" => {
                let mut f: u64 = 0;
                while f < 5000 {
                    ft.tick(&mut doom);
                    f = f + 1;
                }
                ft.summary();
                println!(
                    "attract ran {} tics, final framehash: {:08x}",
                    5000,
                    fnv1a(&doom.video.frame, 5000)
                );
            }
            "play" => {
                // The pinned E1M1 scripted-play run (same
                // script, skill and settle tics as --play,
                // so the sim_hash baseline applies).
                let script = "UP:130,LEFT:29,UP:12,RIGHT:29,DOWN:10,RIGHT:29,UP:40,LEFT:29,UP:60,RIGHT:29,UP:30,USE:2,UP:50,FIRE:60,UP:30,FIRE:60,FIRE:90";
                doom.defer_init_new(skill, episode, map);
                ft.tick(&mut doom);
                let segments: Vec<&str> = script.split(',').collect();
                let mut t: usize = 0;
                while t < segments.len() {
                    let seg = segments[t];
                    let (keys_part, count_part) = match seg.split_once(':') {
                        Some((k, c)) => (k, c),
                        None => {
                            eprintln!("doom-dev: bad play segment {}", seg);
                            t = t + 1;
                            continue;
                        }
                    };
                    let count: u64 = count_part.parse::<u64>().unwrap_or(0);
                    let mut held: Vec<u8> = Vec::new();
                    let mut ok = true;
                    for key in keys_part.split('+') {
                        match play_keys(key) {
                            Some(k) => held.push(k),
                            None => {
                                eprintln!("doom-dev: unknown play key {}", key);
                                ok = false;
                            }
                        }
                    }
                    if ok {
                        for k in &held {
                            doom.keys.set(*k, true);
                        }
                        let mut c: u64 = 0;
                        while c < count {
                            ft.tick(&mut doom);
                            c = c + 1;
                        }
                        for k in &held {
                            doom.keys.set(*k, false);
                        }
                        // One idle tic so the key-up reaches
                        // prev_keys before the next segment.
                        ft.tick(&mut doom);
                    }
                    t = t + 1;
                }
                let mut s: u64 = 0;
                while s < 5 {
                    ft.tick(&mut doom);
                    s = s + 1;
                }
                ft.summary();
                print_sim_state(&doom, "play end");
                println!(
                    "play script {} final framehash: {:08x}",
                    script,
                    fnv1a(&doom.video.frame, doom.tic as u64)
                );
            }
            "idle-e1m1" | "idle-e1m5" | "heavy" => {
                let (ep, mp, n) = match scenario.as_str() {
                    "idle-e1m1" => (1, 1, 700u64),
                    "idle-e1m5" => (1, 5, 700u64),
                    _ => (3, 5, 1400u64),
                };
                doom.defer_init_new(
                    doom::d_iwad::Skill::from_raw(3),
                    ep,
                    mp,
                );
                let mut t: u64 = 0;
                while t < n {
                    ft.tick(&mut doom);
                    t = t + 1;
                }
                ft.summary();
                print_sim_state(&doom, "idle end");
                println!(
                    "idle {} tics final framehash: {:08x}",
                    n,
                    fnv1a(&doom.video.frame, doom.tic as u64)
                );
            }
            _ => {
                eprintln!(
                    "doom-dev: unknown frametimes scenario {} (title, demo1/2/3, attract, play, idle-e1m1, idle-e1m5, heavy)",
                    scenario
                );
                std::process::exit(2);
            }
        }
        if let Some(path) = &dump {
            write_dump(path, &doom.video.frame);
        }
        if let Some(path) = &audio {
            write_audio(path, &doom);
        }
        return;
    }
    if title {
        doom.render_title();
        println!("title framehash: {:08x}", fnv1a(&doom.video.frame, 0));
        if let Some(path) = &dump {
            write_dump(path, &doom.video.frame);
        }
                if let Some(path) = &audio {
            write_audio(path, &doom);
        }
        return;
    }
    if let Some(name) = demo {
        // Single-demo mode: the run stops when the demo ends.
        if !frames_given {
            frames = 4000;
        }
        doom.game.single_demo = true;
        doom.defer_play_demo(&name);
        let mut f: u64 = 0;
        let mut mobdump_done = false;
        while f < frames {
            doom.tick();
            if let Some((t0, t1)) = trace {
                let lt = doom.level.leveltime as u64;
                if lt >= t0 && lt <= t1 {
                    print_trace(&doom);
                }
            }
            if let Some((mt, mpath)) = &mobdump {
                if !mobdump_done && doom.level.leveltime as u64 == *mt {
                    write_mobdump(&doom, mpath);
                    mobdump_done = true;
                }
            }
            if framehash {
                println!("framehash frame={} hash={:08x}", f, fnv1a(&doom.video.frame, f));
            }
            f = f + 1;
            if doom.game.single_demo_done {
                break;
            }
        }
        println!(
            "demo {} ran {} tics ({} demo tics), demo_hash={:08x}, sim_hash={:08x}, single_demo_done={}, state={}, final framehash: {:08x}",
            name,
            f,
            doom.game.demo_tics,
            doom.game.demo_hash,
            doom.sim_hash(),
            doom.game.single_demo_done,
            state_name(&doom),
            fnv1a(&doom.video.frame, f)
        );
        print_sim_state(&doom, "demo end");
        if let Some(path) = &dump {
            write_dump(path, &doom.video.frame);
        }
                if let Some(path) = &audio {
            write_audio(path, &doom);
        }
        return;
    }
    if let Some(idle_tics) = idle {
        // Idle E1M1: start a new game directly (episode 1,
        // map 1) at the chosen skill and run exactly N tics
        // with no input. Tick 1 processes the NewGame
        // action, loads the level and runs the first level
        // tic, so N ticks give leveltime N — the state the
        // C reference's gametic-N frame shows.
        doom.defer_init_new(skill, episode, map);
        let mut t: u64 = 0;
        let mut mobdump_done = false;
        while t < idle_tics {
            doom.tick();
            if fuzztrace {
                println!(
                    "fuzz leveltime={} fuzzpos={}",
                    doom.level.leveltime, doom.render.fuzzpos
                );
            }
            if let Some((mt, mpath)) = &mobdump {
                if !mobdump_done && doom.level.leveltime as u64 == *mt {
                    write_mobdump(&doom, mpath);
                    mobdump_done = true;
                }
            }
            t = t + 1;
        }
        print_sim_state(&doom, "idle end");
        println!(
            "idle {} tics final framehash: {:08x}",
            idle_tics,
            fnv1a(&doom.video.frame, doom.tic as u64)
        );
        if let Some(path) = &dump {
            write_dump(path, &doom.video.frame);
        }
        if let Some(path) = &planedump {
            write_planedump(&doom, path);
            write_spritedump(&doom, path);
            write_drawsegdump(&doom, path);
        }
                if let Some(path) = &audio {
            write_audio(path, &doom);
        }
        return;
    }
    if savetest {
        // Save/load round-trip (phase 5): start E1M1, play
        // a scripted run, save slot 0, record the sim hash,
        // play on, load, and show the restored hash is
        // identical to the save point — then replay the
        // same input and show the continuation matches too.
        doom.defer_init_new(skill, episode, map);
        doom.tick();
        doom.keys.set(input::KEY_UPARROW, true);
        doom.keys.set(input::KEY_RSHIFT, true);
        let mut c: u64 = 0;
        while c < 35 {
            doom.tick();
            c = c + 1;
        }
        doom.keys.set(input::KEY_UPARROW, false);
        doom.keys.set(input::KEY_RSHIFT, false);
        doom.tick();
        let saved_hash = doom.sim_hash();
        let saved = doom.save_game(0);
        println!(
            "savetest save slot=0 saved={} sim_hash={:08x} leveltime={}",
            saved,
            saved_hash,
            doom.level.leveltime
        );
        doom.keys.set(input::KEY_UPARROW, true);
        let mut c: u64 = 0;
        while c < 35 {
            doom.tick();
            c = c + 1;
        }
        doom.keys.set(input::KEY_UPARROW, false);
        doom.tick();
        let continued_hash = doom.sim_hash();
        println!(
            "savetest continued sim_hash={:08x} leveltime={}",
            continued_hash,
            doom.level.leveltime
        );
        let loaded = doom.load_game(0);
        let loaded_hash = doom.sim_hash();
        println!(
            "savetest load slot=0 loaded={} sim_hash={:08x} match_save={}",
            loaded,
            loaded_hash,
            loaded_hash == saved_hash
        );
        doom.keys.set(input::KEY_UPARROW, true);
        let mut c: u64 = 0;
        while c < 35 {
            doom.tick();
            c = c + 1;
        }
        doom.keys.set(input::KEY_UPARROW, false);
        doom.tick();
        let replay_hash = doom.sim_hash();
        println!(
            "savetest replay sim_hash={:08x} match_continued={} result={}",
            replay_hash,
            replay_hash == continued_hash,
            if loaded && loaded_hash == saved_hash && replay_hash == continued_hash {
                "PASS"
            } else {
                "FAIL"
            }
        );
        if let Some(path) = &dump {
            write_dump(path, &doom.video.frame);
        }
        return;
    }
    if let Some(script) = play_script {
        // Start a new game directly (E1M1, Medium): no
        // title, no menu navigation — the script drives the
        // level. One idle tic processes the NewGame action
        // and loads the level before the script starts.
        doom.defer_init_new(skill, episode, map);
        doom.tick();
        print_sim_state(&doom, "play start");
        let segments: Vec<&str> = script.split(',').collect();
        let mut t: usize = 0;
        while t < segments.len() {
            let seg = segments[t];
            let (keys_part, count_part) = match seg.split_once(':') {
                Some((k, c)) => (k, c),
                None => {
                    eprintln!("doom-dev: bad play segment {}", seg);
                    t = t + 1;
                    continue;
                }
            };
            let count: u64 = count_part.parse::<u64>().unwrap_or(0);
            let mut held: Vec<u8> = Vec::new();
            let mut ok = true;
            for key in keys_part.split('+') {
                match play_keys(key) {
                    Some(k) => held.push(k),
                    None => {
                        eprintln!("doom-dev: unknown play key {}", key);
                        ok = false;
                    }
                }
            }
            if ok {
                for k in &held {
                    doom.keys.set(*k, true);
                }
                let mut c: u64 = 0;
                while c < count {
                    doom.tick();
                    c = c + 1;
                }
                for k in &held {
                    doom.keys.set(*k, false);
                }
                // One idle tic so the key-up reaches
                // prev_keys before the next segment.
                doom.tick();
                print_sim_state(&doom, seg);
            }
            t = t + 1;
        }
        // A few idle tics to let the display settle.
        let mut s: u64 = 0;
        while s < 5 {
            doom.tick();
            s = s + 1;
        }
        print_sim_state(&doom, "play end");
        println!(
            "play script {} final framehash: {:08x}",
            script,
            fnv1a(&doom.video.frame, doom.tic as u64)
        );
        if let Some(path) = &dump {
            write_dump(path, &doom.video.frame);
        }
                if let Some(path) = &audio {
            write_audio(path, &doom);
        }
        return;
    }
    if let Some(script) = menu_script {
        // One token per tic: the key is down for that tic,
        // up after it. An idle tick runs after the release
        // so the key-up reaches prev_keys: without it the
        // next press of the same key has no down edge (the
        // host pump runs every tick, so the guest always
        // sees the release).
        let tokens: Vec<&str> = script.split(',').collect();
        let mut t: usize = 0;
        while t < tokens.len() {
            match script_key(tokens[t]) {
                Some(k) => {
                    doom.keys.set(k, true);
                    doom.tick();
                    doom.keys.set(k, false);
                    doom.tick();
                }
                None => {
                    eprintln!("doom-dev: unknown menu token {}", tokens[t]);
                }
            }
            t = t + 1;
        }
        // A few idle tics to let the display settle.
        let mut s: u64 = 0;
        while s < 5 {
            doom.tick();
            s = s + 1;
        }
        // I_Endoom (phase 5): --quit, or a menu script that
        // ended in the quit confirmation, shows the end
        // screen as the final frame.
        if quit || doom.menu.quit_requested {
            doom.endoom_drawer();
            println!(
                "endoom framehash: {:08x}",
                fnv1a(&doom.video.frame, 2 * tokens.len() as u64 + 5)
            );
        }
        let menu_name = match doom.menu.current {
            doom::m_menu::MenuId::Main => "MAIN",
            doom::m_menu::MenuId::Episode => "EPISODE",
            doom::m_menu::MenuId::NewGame => "NEWGAME",
            doom::m_menu::MenuId::Options => "OPTIONS",
            doom::m_menu::MenuId::ReadThis1 => "READTHIS1",
            doom::m_menu::MenuId::ReadThis2 => "READTHIS2",
            doom::m_menu::MenuId::Sound => "SOUND",
            doom::m_menu::MenuId::Controls => "CONTROLS",
            doom::m_menu::MenuId::Load => "LOAD",
            doom::m_menu::MenuId::Save => "SAVE",
        };
        println!(
            "menu script {} ({} tokens): menu_active={}, menu={}, item_on={}, state={}, skill={}, episode={}, map={}, quit_requested={}, final framehash: {:08x}",
            script,
            tokens.len(),
            doom.menu.active,
            menu_name,
            doom.menu.item_on,
            state_name(&doom),
            doom.game.skill.rank(),
            doom.game.episode,
            doom.game.map,
            doom.menu.quit_requested,
            fnv1a(&doom.video.frame, 2 * tokens.len() as u64 + 5)
        );
        if let Some(path) = &dump {
            write_dump(path, &doom.video.frame);
        }
                if let Some(path) = &audio {
            write_audio(path, &doom);
        }
        return;
    }
    if attract {
        if !frames_given {
            frames = 5000;
        }
        // Log each attract state change.
        let mut prev_state = state_name(&doom).to_string();
        let mut prev_seq = doom.game.demosequence;
        let mut prev_page = pagename(&doom);
        let mut prev_demo = doom.game.demo_playback;
        println!(
            "tic 0: state={} demosequence={} pagename={} demo={}",
            prev_state, prev_seq, prev_page, prev_demo
        );
        let mut f: u64 = 0;
        while f < frames {
            doom.tick();
            if framehash {
                println!("framehash frame={} hash={:08x}", f, fnv1a(&doom.video.frame, f));
            }
            let st = state_name(&doom);
            let pg = pagename(&doom);
            if st != prev_state
                || doom.game.demosequence != prev_seq
                || pg != prev_page
                || doom.game.demo_playback != prev_demo
            {
                println!(
                    "tic {}: state={} demosequence={} pagename={} demo={} (episode={}, map={}, demo_hash={:08x}, demo_tics={})",
                    f + 1,
                    st,
                    doom.game.demosequence,
                    pg,
                    doom.game.demo_playback,
                    doom.game.episode,
                    doom.game.map,
                    doom.game.demo_hash,
                    doom.game.demo_tics
                );
                prev_state = st.to_string();
                prev_seq = doom.game.demosequence;
                prev_page = pg;
                prev_demo = doom.game.demo_playback;
            }
            f = f + 1;
        }
        println!(
            "attract ran {} tics, final framehash: {:08x}",
            frames,
            fnv1a(&doom.video.frame, frames)
        );
        if let Some(path) = &dump {
            write_dump(path, &doom.video.frame);
        }
                if let Some(path) = &audio {
            write_audio(path, &doom);
        }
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
    if quit {
        doom.endoom_drawer();
        println!(
            "endoom framehash: {:08x}",
            fnv1a(&doom.video.frame, frames)
        );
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
    if let Some(path) = &dump {
        write_dump(path, &doom.video.frame);
    }
    if let Some(path) = &audio {
        write_audio(path, &doom);
    }
}
