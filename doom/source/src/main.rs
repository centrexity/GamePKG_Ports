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
            // Single letters (A-Z -> lowercase) so a play
            // script can type cheats and automap keys.
            let b = token.as_bytes();
            if b.len() == 1 {
                let c = b[0];
                if c >= b'A' && c <= b'Z' {
                    Some(c + 32)
                } else if c >= b'a' && c <= b'z' {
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
    let (x, y, z, angle) = match p.mo {
        Some(m) if m < doom.level.mobjs.len() => {
            let mo = &doom.level.mobjs[m];
            (
                mo.x / doom::fixed::FRACUNIT,
                mo.y / doom::fixed::FRACUNIT,
                mo.z / doom::fixed::FRACUNIT,
                ((mo.angle as u64 * 360) >> 32) as u32,
            )
        }
        _ => (0, 0, 0, 0),
    };
    println!(
        "{}: state={} leveltime={} pos=({},{},{}) angle={} health={} armor={} cheats={} ammo=[{},{},{},{}] kills={}/{} items={}/{} secrets={}/{} monsters_alive={} sim_hash={:08x}",
        label,
        state_name(doom),
        doom.level.leveltime,
        x,
        y,
        z,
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

// Write the final framebuffer as raw 64,000 paletted bytes
// (row-major, top row first, no header) — the pixel
// comparison format. Exits 2 on a write failure.
fn write_dump(path: &str, frame: &[u8; SCREEN_SIZE]) {
    match std::fs::write(path, frame) {
        Ok(()) => println!("dumped {} ({} bytes)", path, SCREEN_SIZE),
        Err(e) => {
            eprintln!("doom-dev: cannot write dump {}: {}", path, e);
            std::process::exit(2);
        }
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
    let mut quit = false;
    let mut savetest = false;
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
        } else if args[i] == "--dump" && i + 1 < args.len() {
            dump = Some(args[i + 1].clone());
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
    // screen.
    let mut doom = if demo.is_some() || play_script.is_some() || idle.is_some() || savetest {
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
    if title {
        doom.render_title();
        println!("title framehash: {:08x}", fnv1a(&doom.video.frame, 0));
        if let Some(path) = &dump {
            write_dump(path, &doom.video.frame);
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
        while f < frames {
            doom.tick();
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
        while t < idle_tics {
            doom.tick();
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
}
