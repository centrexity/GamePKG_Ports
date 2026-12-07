pub fn run(
    img: &mut crate::image::Image,
    header: &crate::disc::Header,
    table: &crate::fst::Fst,
    common: Option<(u64, u64)>,
    icon_ref: Option<&crate::assets::Icon>,
    staged: Option<&crate::assets::StagedText>,
    render_scale: u8,
) -> i32 {
    let palette = match crate::render::create() {
        Ok(value) => value,
        Err(code) => return code,
    };
    let mut scene = crate::render::scene_create();
    let mut controls = crate::controls::create();
    let mut sfx = crate::sound::sfx_create();
    crate::sound::sfx_load(&mut sfx, img, table);
    let mv_boot = match crate::boot::create(img, table) {
        Ok(value) => Some(value),
        Err(_) => None,
    };
    let mut boot_result = 0i32;
    if let Some(mut value) = mv_boot {
        boot_result = crate::boot::play(&mut value, &mut controls, &mut sfx, &palette);
        crate::boot::release(&value);
    }
    if boot_result != 0i32 {
        crate::render::scene_release(&mut scene);
        crate::render::release(&palette);
        if boot_result == -4i32 {
            return 0i32;
        }
        return boot_result;
    }
    let mut progress = crate::save::load_progress();
    if !crate::save::movie_seen(&progress, crate::save::MOVIE_SEEN_ENTRANCE) {
        match crate::movie::movie_create_with_region(
            img,
            table,
            crate::movie::MOVIE_ENTRANCE,
            header.region == b'P',
            0u8,
        ) {
            Ok(mut entrance) => {
                let movie_result = crate::movie::play(
                    &mut entrance,
                    &mut controls,
                    &mut sfx,
                    &palette,
                );
                crate::movie::release(&entrance);
                if movie_result == -4i32 {
                    crate::render::scene_release(&mut scene);
                    crate::render::release(&palette);
                    return 0i32;
                }
                if movie_result != 0i32 {
                    crate::render::scene_release(&mut scene);
                    crate::render::release(&palette);
                    return movie_result;
                }
                crate::save::set_movie_seen(
                    &mut progress,
                    crate::save::MOVIE_SEEN_ENTRANCE,
                );
                crate::save::store_progress(&progress);
            }
            Err(_) => {}
        }
    }
    let title_music = crate::assets::load_title_music(img, table);
    let mut title_samples: Vec<i16> = Vec::new();
    let mut title_rate = 32000u32;
    if let Ok(ref value) = title_music {
        title_samples = value.samples.clone();
        title_rate = value.sample_rate;
    }
    let title_art = match crate::assets::load_title_textures(img, table) {
        Ok(value) => Some(value),
        Err(_) => None,
    };
    let scenario_names = match crate::assets::load_named_text(img, table, b"scenarioname.bmg") {
        Ok(value) => Some(value),
        Err(_) => None,
    };
    let stage_names = match crate::assets::load_named_text(img, table, b"stagename.bmg") {
        Ok(value) => Some(value),
        Err(_) => None,
    };
    let mut select_slots = [crate::progression::SELECT_SHINE_UNLOCKED; 8usize];
    let mut selected_shine = crate::progression::select_shine_states(
        progress.stage,
        progress.shine_flags,
        &mut select_slots,
    );
    if crate::progression::select_menu_active(progress.stage) {
        progress.episode = selected_shine as u32;
        progress.scenario = selected_shine as u32;
    }
    let mut stored_mask = progress.mask;
    let mut stored_enemy_mask = progress.enemy_mask;
    let mut stored_coin_mask = progress.coin_taken_mask;
    let mut stored_episode = progress.episode;
    let mut stored_shines = progress.shines;
    let mut stored_stage = progress.stage;
    let mut stored_scenario = progress.scenario;
    let mut stored_flags = progress.flags;
    let mut stored_shine_flags = progress.shine_flags;
    let mut pending_mario_pos = 0u32;
    let disk_size = img.size;
    let mut particles = crate::particle::ParticleSystem::load(img, table);
    let mut world = crate::world::world_create(&progress);
    if let Ok(loaded_player) = crate::assets::load_player_params(img, table) {
        world.player_prm = loaded_player;
        world.water = crate::world::prm_water_capacity(loaded_player);
    }
    if let Ok(loaded_slip) = crate::assets::load_slip_params(img, table) {
        world.slip_prm = loaded_slip;
    }
    if let Ok(loaded_camera) = crate::assets::load_camera_params(img, table) {
        world.camera_prm = loaded_camera;
    }
    if let Ok(rt) = crate::stage::load_runtime(img, table, progress.stage, progress.scenario) {
        crate::world::attach_stage_runtime(&mut world, rt);
    }
    let player_prm = world.player_prm;
    let slip_prm = world.slip_prm;
    let camera_prm = world.camera_prm;
    let mut text_page = 0usize;
    let mut script_bgm_started = crate::script_runtime::SCRIPT_NONE;
    let mut script_bgm_stopped = crate::script_runtime::SCRIPT_NONE;
    let mut paused = false;
    let mut title = true;
    let mut show_stats = false;
    let mut stats_time = 0u64;
    let mut title_start_ns = 0u64;
    let mut title_left_held = false;
    let mut title_right_held = false;
    let mut start_armed = true;
    let initial_coords = crate::progression::legacy_coords(0u32);
    let mut fresh_game = progress.episode == 0u32
        && progress.stage == initial_coords.0
        && progress.scenario == initial_coords.1
        && progress.shine_flags == 0u128
        && !crate::save::plane_crash_scenario_watched(&progress)
        && !crate::save::plane_crash_watched(&progress);
    let mut intro = crate::intro::intro_create();
    let mut music = crate::sound::music_create();
    match title_music {
        Ok(m) => { crate::sound::music_set(&mut music, m.samples, m.sample_rate); }
        Err(_) => {}
    }
    let result = loop {
        let state = match crate::gamepkg::window_state() {
            Ok(value) => value,
            Err(-4) => break 0,
            Err(code) => break code,
        };
        if state.closed {
            break 0;
        }
        let _ = crate::host_v2::frame_tick();
        crate::render::scene_sync(&mut scene, state.width, state.height, render_scale);
        crate::render::scene_poll(&mut scene);
        let (now, generation) = match crate::gamepkg::monotonic() {
            Ok(value) => value,
            Err(code) => break code,
        };
        if title && title_start_ns == 0u64 {
            title_start_ns = now;
        }
        crate::host_v2::jaudio_tick(now);
        crate::sound::sfx_tick(&mut sfx);
        let mut actions = match crate::controls::sample(&mut controls, state.width, state.height) {
            Ok(value) => value,
            Err(-4) => break 0,
            Err(code) => break code,
        };
        if actions.fullscreen {
            let _ = crate::gamepkg::fullscreen(!state.fullscreen);
        }
        if actions.stats {
            show_stats = !show_stats;
        }
        if actions.exit {
            break 0;
        }
        let title_frame = title;
        if title_frame {
            crate::rumble::cancel();
            if actions.page {
                match staged {
                    Some(value) => {
                        if value.messages.count > 0 {
                            text_page += 1;
                            if text_page >= value.messages.count {
                                text_page = 0;
                            }
                        }
                    }
                    None => {}
                }
            }
            if actions.left && !title_left_held {
                let chosen = crate::progression::select_shine_move(
                    &select_slots,
                    selected_shine,
                    false,
                );
                if chosen != 255u8 {
                    selected_shine = chosen;
                    progress.episode = chosen as u32;
                    progress.scenario = chosen as u32;
                    let current_stage = progress.stage;
                    crate::save::reset_counters_for_stage(&mut progress, current_stage);
                    progress.shines = stored_shines;
                    world = crate::world::world_create(&progress);
                    world.player_prm = player_prm;
                    world.slip_prm = slip_prm;
                    world.camera_prm = camera_prm;
                    world.mario_pos_index = 0u32;
                    world.water = crate::world::prm_water_capacity(player_prm);
                    stored_mask = 0u32;
                    stored_enemy_mask = 0u64;
                    stored_coin_mask = 0u64;
                    stored_episode = progress.episode;
                    stored_scenario = progress.scenario;
                    crate::save::store_progress(&progress);
                }
            }
            if actions.right && !title_right_held {
                let chosen = crate::progression::select_shine_move(
                    &select_slots,
                    selected_shine,
                    true,
                );
                if chosen != 255u8 {
                    selected_shine = chosen;
                    progress.episode = chosen as u32;
                    progress.scenario = chosen as u32;
                    let current_stage = progress.stage;
                    crate::save::reset_counters_for_stage(&mut progress, current_stage);
                    progress.shines = stored_shines;
                    world = crate::world::world_create(&progress);
                    world.player_prm = player_prm;
                    world.slip_prm = slip_prm;
                    world.camera_prm = camera_prm;
                    world.mario_pos_index = 0u32;
                    world.water = crate::world::prm_water_capacity(player_prm);
                    stored_mask = 0u32;
                    stored_enemy_mask = 0u64;
                    stored_coin_mask = 0u64;
                    stored_episode = progress.episode;
                    stored_scenario = progress.scenario;
                    crate::save::store_progress(&progress);
                }
            }
            title_left_held = actions.left;
            title_right_held = actions.right;
            let start_pressed = actions.jump
                || actions.action
                || actions.pause
                || actions.restart
                || actions.details
                || actions.start;
            if !start_pressed {
                start_armed = true;
            }
            if start_pressed && start_armed {
                start_armed = false;
                title = false;
                title_start_ns = 0u64;
                if fresh_game
                    && !crate::save::plane_crash_scenario_watched(&progress)
                    && !crate::save::plane_crash_watched(&progress)
                {
                    crate::sound::music_stop_stream(&mut music);
                    match crate::movie::movie_create_with_region(
                        img,
                        table,
                        crate::movie::MOVIE_OPENING,
                        header.region == b'P',
                        0u8,
                    ) {
                        Ok(mut opening) => {
                            let movie_result = crate::movie::play(
                                &mut opening,
                                &mut controls,
                                &mut sfx,
                                &palette,
                            );
                            crate::movie::release(&opening);
                            if movie_result == -4i32 {
                                break 0i32;
                            }
                            if movie_result != 0i32 {
                                break movie_result;
                            }
                            crate::save::set_plane_crash_scenario_watched(
                                &mut progress,
                                true,
                            );
                            crate::save::set_plane_crash_watched(&mut progress, true);
                            crate::save::store_progress(&progress);
                            fresh_game = false;
                        }
                        Err(_) => {
                            // The scenario bool is session-only: no retry this
                            // boot, but the persistent 0x10392 bit stays clear
                            // because the movie never played.
                            crate::save::set_plane_crash_scenario_watched(
                                &mut progress,
                                true,
                            );
                            fresh_game = false;
                        }
                    }
                }
                if let Ok(rt) = crate::stage::load_runtime(img, table, progress.stage, progress.scenario) {
                    crate::world::attach_stage_runtime(&mut world, rt);
                }
                world.last_time = now;
                stored_mask = crate::world::save_mask(&world);
                stored_enemy_mask = crate::world::save_enemy_mask(&world);
                stored_episode = world.episode;
                stored_scenario = world.scenario;
                stored_stage = world.stage;
                stored_flags = progress.flags;
                stored_shine_flags = progress.shine_flags;
                crate::save::store_progress(&progress);
                script_bgm_started = crate::script_runtime::SCRIPT_NONE;
                script_bgm_stopped = crate::script_runtime::SCRIPT_NONE;
                let stage_music = crate::assets::load_stage_music(img, table, progress.episode);
                match stage_music {
                    Ok(value) => {
                        crate::sound::music_set(&mut music, value.samples, value.sample_rate);
                    }
                    Err(_) => {}
                }
                intro = crate::intro::intro_begin(
                    now,
                    progress.stage,
                    progress.scenario,
                    progress.flags,
                    progress.shine_flags,
                );
            }
            world.last_time = now;
            crate::sound::music_tick(&mut music, now);
        } else {
            let intro_was_active = crate::intro::intro_running(&intro);
            if intro_was_active {
                let intro_skip = actions.jump
                    || actions.action
                    || actions.pause
                    || actions.start;
                crate::intro::intro_tick(&mut intro, now, intro_skip);
                world.last_time = now;
            } else {
                if actions.pause {
                    paused = !paused;
                }
                if actions.restart {
                    crate::world::world_respawn(&mut world, &mut sfx, state.width as i32);
                    paused = false;
                }
            }
            if !paused {
                crate::sound::music_tick(&mut music, now);
            }
            if actions.page {
                match staged {
                    Some(value) => {
                        if value.messages.count > 0 {
                            text_page += 1;
                            if text_page >= value.messages.count {
                                text_page = 0;
                            }
                        }
                    }
                    None => {}
                }
            }
            if actions.details {
                world.details = !world.details;
            }
            let intro_live = crate::intro::intro_running(&intro);
            if paused || intro_live {
                crate::rumble::cancel();
                world.last_time = now;
            } else {
                crate::rumble::tick();
                crate::world::world_update(
                    &mut world,
                    &mut particles,
                    &mut sfx,
                    &actions,
                    now,
                    state.width as i32,
                    state.height as i32,
                );
                if world.script_bgm_start != crate::script_runtime::SCRIPT_NONE
                    && world.script_bgm_start != script_bgm_started
                {
                    script_bgm_started = world.script_bgm_start;
                    script_bgm_stopped = crate::script_runtime::SCRIPT_NONE;
                    match crate::assets::load_music_id(img, table, world.script_bgm_start) {
                        Ok(value) => {
                            let boss_bgm = crate::sound::is_boss_bgm(world.script_bgm_start);
                            if boss_bgm {
                                crate::sound::music_stop_tracks_mask(&mut music, 3u32, 0u32);
                            }
                            crate::sound::music_track_set(
                                &mut music,
                                1usize,
                                world.script_bgm_start,
                                value.samples,
                                value.sample_rate,
                                120u32,
                                0.5f32,
                            );
                            if !boss_bgm {
                                crate::sound::music_crossfade(&mut music, 0usize, 1usize, 10u32);
                            }
                        }
                        Err(_) => {}
                    }
                }
                if world.script_bgm_stop != crate::script_runtime::SCRIPT_NONE
                    && world.script_bgm_stop != script_bgm_stopped
                {
                    script_bgm_stopped = world.script_bgm_stop;
                    crate::sound::music_track_fade(&mut music, 0usize, 0u32, 10u32);
                    crate::sound::music_track_fade(&mut music, 1usize, 0u32, 10u32);
                }
                let mut script_se_slot = 0usize;
                while script_se_slot < world.script_se_count as usize
                    && script_se_slot < world.script_se_ids.len()
                {
                    crate::sound::sfx_trigger(&mut sfx, world.script_se_ids[script_se_slot]);
                    script_se_slot += 1usize;
                }
                world.script_se_count = 0u32;
                if world.script_talk_msg != 0u32 {
                    match staged {
                        Some(value) => {
                            let index = world.script_talk_msg as usize;
                            if index < value.messages.count {
                                text_page = index;
                            }
                        }
                        None => {}
                    }
                }
                if world.complete {
                    let shine_id = if world.shine_event < 120u32 {
                        world.shine_event
                    } else if let Some(value) = crate::progression::get_shine_id(
                        world.stage,
                        world.scenario,
                        false,
                    ) {
                        value as u32
                    } else {
                        world.shine_event
                    };
                    let _ = crate::progression::set_shine_flag(
                        &mut progress.shine_flags,
                        shine_id,
                    );
                    progress.flags = crate::progression::update_shadow_flag(
                        progress.flags,
                        progress.shine_flags,
                    );
                    let new_shines = crate::progression::shine_count(progress.shine_flags);
                    progress.shines = new_shines;
                    stored_shines = new_shines;
                    let packed = if world.script_requested_stage
                        != crate::script_runtime::SCRIPT_STAGE_NONE
                    {
                        (world.script_requested_stage, world.script_requested_scenario)
                    } else {
                        crate::progression::decide_next_stage(world.stage)
                    };
                    let next_scenario = if world.script_requested_stage
                        != crate::script_runtime::SCRIPT_STAGE_NONE
                        && packed.1 != 0xffu32
                    {
                        packed.1
                    } else {
                        crate::progression::resolve_scenario(
                            packed.0,
                            packed.1,
                            world.scenario,
                            progress.flags,
                            progress.shine_flags,
                        )
                    };
                    pending_mario_pos = crate::world::mario_pos_index_for(packed.0);
                    crate::save::reset_counters_for_stage(&mut progress, packed.0);
                    progress.stage = packed.0;
                    progress.scenario = next_scenario;
                    progress.episode = next_scenario;
                    stored_mask = 0u32;
                    stored_enemy_mask = 0u64;
                    stored_coin_mask = 0u64;
                    stored_episode = next_scenario;
                    stored_scenario = next_scenario;
                    stored_stage = progress.stage;
                    stored_flags = progress.flags;
                    stored_shine_flags = progress.shine_flags;
                    crate::save::store_progress(&progress);
                    world = crate::world::world_create(&progress);
                    world.player_prm = player_prm;
                    world.slip_prm = slip_prm;
                    world.camera_prm = camera_prm;
                    world.mario_pos_index = pending_mario_pos;
                    world.water = crate::world::prm_water_capacity(player_prm);
                    crate::rumble::cancel();
                    title = true;
                    title_start_ns = 0u64;
                    intro = crate::intro::intro_create();
                    paused = false;
                    start_armed = false;
                    title_left_held = actions.left;
                    title_right_held = actions.right;
                    if title_samples.len() > 1 {
                        crate::sound::music_set(
                            &mut music,
                            title_samples.clone(),
                            title_rate,
                        );
                    }
                } else {
                    let current_mask = crate::world::save_mask(&world);
                    let current_enemy_mask = crate::world::save_enemy_mask(&world);
                    let current_coin_mask = crate::world::save_coin_mask(&world);
                    if current_mask != stored_mask
                        || current_enemy_mask != stored_enemy_mask
                        || current_coin_mask != stored_coin_mask
                        || stored_episode != world.episode
                        || stored_stage != world.stage
                        || stored_scenario != world.scenario
                        || stored_flags != progress.flags
                        || stored_shine_flags != progress.shine_flags
                    {
                        progress.mask = current_mask;
                        progress.enemy_mask = current_enemy_mask;
                        progress.coin_taken_mask = current_coin_mask;
                        progress.gold_coin_count = world.gold_coin_count;
                        progress.red_coin_count = world.red_coin_count;
                        progress.coin_record = world.coin_record;
                        progress.blue_coin_flags = world.blue_coin_flags;
                        progress.collected = world.collected;
                        progress.episode = world.episode;
                        progress.stage = world.stage;
                        progress.scenario = world.scenario;
                        progress.shines = stored_shines;
                        crate::save::store_progress(&progress);
                        stored_mask = current_mask;
                        stored_enemy_mask = current_enemy_mask;
                        stored_coin_mask = current_coin_mask;
                        stored_episode = world.episode;
                        stored_stage = world.stage;
                        stored_scenario = world.scenario;
                        stored_flags = progress.flags;
                        stored_shine_flags = progress.shine_flags;
                    }
                }
            }
        }
        let mut frame = crate::render::begin();
        let scene_base_active = !title_frame && scene.image_ready && scene.image != 0;
        if scene_base_active {
            crate::render::scene_base(&mut frame, &scene, state.width as i32, state.height as i32);
        }
        if title_frame {
            draw_title(
                &mut frame,
                &palette,
                state.width as i32,
                state.height as i32,
                title_art.as_ref(),
                scenario_names.as_ref(),
                stage_names.as_ref(),
                &world,
                if now > title_start_ns { now - title_start_ns } else { 0u64 },
            );
        } else {
            draw_scene(
                &mut frame,
                &palette,
                state.width,
                state.height,
                now,
                header,
                table,
                common,
                disk_size,
                icon_ref,
                staged,
                scenario_names.as_ref(),
                stage_names.as_ref(),
                &mut world,
                &mut particles,
                &mut scene,
                scene_base_active,
                text_page,
            );
            if paused {
                draw_pause(
                    &mut frame,
                    &palette,
                    state.width as i32,
                    state.height as i32,
                );
            }
        }
        if !title_frame && !crate::intro::intro_running(&intro) {
            draw_touch_controls(
                &mut frame,
                &palette,
                state.width as i32,
                state.height as i32,
                &controls,
            );
        }
        if !title_frame && crate::intro::intro_running(&intro) {
            draw_intro(
                &mut frame,
                &palette,
                state.width as i32,
                state.height as i32,
                scenario_names.as_ref(),
                stage_names.as_ref(),
                &intro,
            );
        }
        if show_stats {
            let frame_ms = if stats_time == 0u64 {
                0u64
            } else {
                now.saturating_sub(stats_time) / 1000000u64
            };
            let draw_count = frame.used;
            draw_stats(
                &mut frame,
                &palette,
                state.width as i32,
                state.height as i32,
                &scene,
                &world,
                frame_ms,
                draw_count,
                render_scale,
            );
        }
        stats_time = now;
        if crate::render::present(&frame).is_err() {
            break -3;
        }
        match pace(now, generation) {
            Ok(()) => {}
            Err(code) => break code,
        }
    };
    particles.release();
    crate::render::scene_release(&mut scene);
    crate::render::release(&palette);
    match title_art {
        Some(value) => crate::assets::close_title(&value),
        None => {}
    }
    result
}

pub fn fail(code: i32) -> i32 {
    let palette = match crate::render::create() {
        Ok(value) => value,
        Err(failure) => return failure,
    };
    let result = loop {
        let state = match crate::gamepkg::window_state() {
            Ok(value) => value,
            Err(-4) => break 0,
            Err(failure) => break failure,
        };
        if state.closed {
            break 0;
        }
        let (now, generation) = match crate::gamepkg::monotonic() {
            Ok(value) => value,
            Err(failure) => break failure,
        };
        let mut frame = crate::render::begin();
        let width = state.width as i32;
        let height = state.height as i32;
        crate::render::rect(&mut frame, palette.panel, 0, 0, width, height);
        let scale = if width < 800 { 4 } else { 6 };
        crate::render::text(&mut frame, palette.red, 32, 40, scale, b"BOOT ERROR");
        crate::render::text(
            &mut frame,
            palette.ink,
            32,
            40 + scale * 8,
            3,
            b"GMSE01 NATIVE RUST BOOT",
        );
        crate::render::text(
            &mut frame,
            palette.gold,
            32,
            40 + scale * 8 + 32,
            3,
            b"ERROR CODE",
        );
        crate::render::write_number(
            &mut frame,
            palette.red,
            32,
            40 + scale * 8 + 64,
            4,
            code as i64 as u64,
        );
        if crate::render::present(&frame).is_err() {
            break -3;
        }
        match handle_input() {
            Ok(true) => break 0,
            Ok(false) => {}
            Err(failure) => break failure,
        }
        match pace(now, generation) {
            Ok(()) => {}
            Err(failure) => break failure,
        }
    };
    crate::render::release(&palette);
    result
}

fn eq_ignore_ascii_case(a: u8, b: u8) -> bool {
    let aa = if a >= b'a' && a <= b'z' { a - 32 } else { a };
    let bb = if b >= b'a' && b <= b'z' { b - 32 } else { b };
    aa == bb
}

fn contains_bytes_ci(hay: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() || needle.len() > hay.len() {
        return needle.is_empty();
    }
    let mut i = 0usize;
    while i + needle.len() <= hay.len() {
        let mut j = 0usize;
        let mut ok = true;
        while j < needle.len() {
            if !eq_ignore_ascii_case(hay[i + j], needle[j]) {
                ok = false;
                break;
            }
            j += 1;
        }
        if ok {
            return true;
        }
        i += 1;
    }
    false
}

fn write_episode_label(out: &mut [u8; 16]) -> usize {
    // "EPISODE "
    let prefix = b"EPISODE ";
    let mut n = 0usize;
    while n < prefix.len() {
        out[n] = prefix[n];
        n += 1;
    }
    n
}

fn write_u32_decimal(mut value: u32, out: &mut [u8; 16], at: usize) -> usize {
    let mut tmp = [0u8; 10];
    let mut len = 0usize;
    if value == 0 {
        tmp[0] = b'0';
        len = 1;
    } else {
        while value > 0 {
            let digit = (value % 10) as u8;
            tmp[len] = b'0' + digit;
            len += 1;
            value /= 10;
        }
    }
    let mut i = 0usize;
    while i < len && at + i < out.len() {
        out[at + i] = tmp[len - 1 - i];
        i += 1;
    }
    at + i
}

fn find_episode_message(staged: &crate::assets::StagedText, episode: u32) -> Option<usize> {
    let mut label = [0u8; 16];
    let mut len = write_episode_label(&mut label);
    len = write_u32_decimal(episode + 1, &mut label, len);
    let needle = &label[..len];
    let mut index = 0usize;
    while index < staged.messages.count {
        let item = &staged.messages.items[index];
        if contains_bytes_ci(&item.bytes[..item.length], needle) {
            return Some(index);
        }
        index += 1;
    }
    None
}

fn ui_stage_message_index(stage: u32) -> u32 {
    match crate::progression::stage_name_index(stage) {
        Some(value) => value as u32,
        None => 0xffffffffu32,
    }
}

fn ui_scenario_message_index(stage: u32, scenario: u32) -> u32 {
    match crate::progression::current_scenario_name_index(stage, scenario) {
        Some(value) => value as u32,
        None => 0xffffffffu32,
    }
}

fn message_bytes(
    named_text: Option<&crate::assets::StagedText>,
    index: u32,
) -> Option<&[u8]> {
    match named_text {
        Some(value) => {
            if index >= value.messages.count as u32 {
                None
            } else {
                let item = &value.messages.items[index as usize];
                if item.length == 0usize {
                    None
                } else {
                    Some(&item.bytes[..item.length])
                }
            }
        }
        None => None,
    }
}

fn briefing_page(
    staged: Option<&crate::assets::StagedText>,
    episode: u32,
    text_page: usize,
) -> usize {
    match staged {
        Some(value) => {
            if value.messages.count == 0 {
                0
            } else {
                let found = find_episode_message(value, episode);
                if let Some(page) = found {
                    return page;
                }
                let mut page = episode as usize;
                if page >= value.messages.count {
                    page = text_page;
                }
                if page >= value.messages.count {
                    0
                } else {
                    page
                }
            }
        }
        None => 0,
    }
}

fn briefing_mission_kind(
    staged: Option<&crate::assets::StagedText>,
    episode: u32,
    text_page: usize,
) -> u32 {
    let mut mission_kind = crate::world::episode_kind(episode);
    match staged {
        Some(value) => {
            let page = briefing_page(staged, episode, text_page);
            if page < value.messages.count {
                let item = &value.messages.items[page];
                let msg = &item.bytes[..item.length];
                let has_coin = contains_bytes_ci(msg, b"COIN");
                let has_clean = contains_bytes_ci(msg, b"CLEAN")
                    || contains_bytes_ci(msg, b"GOOP")
                    || contains_bytes_ci(msg, b"PEST");
                if has_coin && has_clean {
                    mission_kind = 2;
                } else if has_coin {
                    mission_kind = 1;
                } else if has_clean {
                    mission_kind = 0;
                }
            }
        }
        None => {}
    }
    mission_kind
}

fn draw_title(
    frame: &mut crate::render::Frame,
    palette: &crate::render::Palette,
    width: i32,
    height: i32,
    title_art: Option<&crate::assets::TitleArt>,
    scenario_names: Option<&crate::assets::StagedText>,
    stage_names: Option<&crate::assets::StagedText>,
    world: &crate::world::World,
    elapsed_ns: u64,
) {
    crate::render::rect(frame, palette.sky, 0, 0, width, height);
    let band_height = height / 16;
    let mut band = 0u32;
    while band < 6 {
        let y = height * 62 / 100 + band as i32 * band_height;
        crate::render::rect(frame, palette.sea, 0, y, width, band_height);
        let shift = (band as i32 * width) / 16;
        let mut x = shift - width / 4;
        while x < width {
            crate::render::rect(frame, palette.foam, x, y, width / 8, 3);
            x += width / 4;
        }
        band += 1;
    }
    match title_art {
        Some(art) => {
            let logo_w = art.logo.width as i32;
            let logo_h = art.logo.height as i32;
            if logo_w > 0 && logo_h > 0 {
                let mut draw_w = width * 4 / 5;
                let mut draw_h = draw_w * logo_h / logo_w;
                let max_h = height * 3 / 10;
                if draw_h > max_h {
                    draw_h = max_h;
                    draw_w = draw_h * logo_w / logo_h;
                }
                let logo_x = (width - draw_w) / 2;
                let logo_y = height / 8;
                crate::render::rect(frame, art.logo.handle, logo_x, logo_y, draw_w, draw_h);
                if elapsed_ns >= 1500000000u64 {
                    let blink = (elapsed_ns / 400000000u64) % 2u64;
                    if blink == 0 {
                        let press_w = art.press_start.width as i32;
                        let press_h = art.press_start.height as i32;
                        if press_w > 0 && press_h > 0 {
                            let prompt_w = width / 4;
                            let prompt_h = prompt_w * press_h / press_w;
                            let prompt_x = (width - prompt_w) / 2;
                            let prompt_y = height * 7 / 10;
                            crate::render::rect(
                                frame,
                                art.press_start.handle,
                                prompt_x,
                                prompt_y,
                                prompt_w,
                                prompt_h,
                            );
                        }
                    }
                }
            }
        }
        None => {}
    }
    let stage_message = ui_stage_message_index(world.stage);
    match message_bytes(stage_names, stage_message) {
        Some(stage_bytes) => {
            crate::render::text(frame, palette.gold, 24, height - 86, 3, b"STAGE ");
            crate::render::text(frame, palette.foam, 24 + 6 * 12, height - 86, 3, stage_bytes);
        }
        None => {
            crate::render::text(frame, palette.gold, 24, height - 86, 3, b"STAGE ");
            crate::render::write_number(
                frame,
                palette.foam,
                24 + 6 * 12,
                height - 86,
                3,
                world.stage as u64,
            );
        }
    }
    let scenario_message = ui_scenario_message_index(world.stage, world.episode);
    match message_bytes(scenario_names, scenario_message) {
        Some(mission_bytes) => {
            crate::render::text(frame, palette.gold, 24, height - 60, 3, b"MISSION ");
            crate::render::text(
                frame,
                palette.foam,
                24 + 8 * 12,
                height - 60,
                3,
                mission_bytes,
            );
        }
        None => {
            crate::render::text(frame, palette.gold, 24, height - 60, 3, b"EPISODE ");
            crate::render::write_number(
                frame,
                palette.foam,
                24 + 8 * 12,
                height - 60,
                3,
                (world.episode + 1) as u64,
            );
        }
    }
    crate::render::text(
        frame,
        palette.ink,
        24,
        height - 30,
        3,
        b"LEFT/RIGHT SELECT - START TO BEGIN - ESC CLOSE",
    );
}

fn draw_touch_button(
    frame: &mut crate::render::Frame,
    palette: &crate::render::Palette,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    label: &[u8],
    active: bool,
    scale: i32,
) {
    let border = if active { palette.foam } else { palette.gold };
    let fill = if active { palette.sea } else { palette.panel };
    crate::render::rect(frame, border, x, y, width, height);
    crate::render::rect(frame, fill, x + 3, y + 3, width - 6, height - 6);
    crate::render::text(frame, border, x + 8, y + 8, scale, label);
}

fn draw_touch_controls(
    frame: &mut crate::render::Frame,
    palette: &crate::render::Palette,
    width: i32,
    height: i32,
    controls: &crate::controls::Controls,
) {
    let scale = if width < 800 { 2 } else { 3 };
    let button_width = width * 10 / 100;
    let button_height = height * 10 / 100;
    let top_y = height * 58 / 100;
    let bottom_y = height * 70 / 100;
    draw_touch_button(
        frame,
        palette,
        width * 2 / 100,
        top_y,
        button_width,
        button_height,
        b"FWD",
        crate::controls::touch_pressed(controls, crate::controls::TOUCH_FORWARD),
        scale,
    );
    draw_touch_button(
        frame,
        palette,
        width * 2 / 100,
        bottom_y,
        button_width,
        button_height,
        b"BACK",
        crate::controls::touch_pressed(controls, crate::controls::TOUCH_BACK),
        scale,
    );
    draw_touch_button(
        frame,
        palette,
        width * 14 / 100,
        top_y,
        button_width,
        button_height,
        b"TL",
        crate::controls::touch_pressed(controls, crate::controls::TOUCH_TURN_LEFT),
        scale,
    );
    draw_touch_button(
        frame,
        palette,
        width * 14 / 100,
        bottom_y,
        button_width,
        button_height,
        b"TR",
        crate::controls::touch_pressed(controls, crate::controls::TOUCH_TURN_RIGHT),
        scale,
    );
    draw_touch_button(
        frame,
        palette,
        width * 26 / 100,
        top_y,
        button_width,
        button_height,
        b"LEFT",
        crate::controls::touch_pressed(controls, crate::controls::TOUCH_LEFT),
        scale,
    );
    draw_touch_button(
        frame,
        palette,
        width * 26 / 100,
        bottom_y,
        button_width,
        button_height,
        b"RIGHT",
        crate::controls::touch_pressed(controls, crate::controls::TOUCH_RIGHT),
        scale,
    );
    let action_width = width * 11 / 100;
    let action_height = height * 10 / 100;
    draw_touch_button(
        frame,
        palette,
        width * 68 / 100,
        height * 62 / 100,
        action_width,
        action_height,
        b"JUMP",
        crate::controls::touch_pressed(controls, crate::controls::TOUCH_JUMP),
        scale,
    );
    draw_touch_button(
        frame,
        palette,
        width * 81 / 100,
        height * 62 / 100,
        action_width,
        action_height,
        b"SPRAY",
        crate::controls::touch_pressed(controls, crate::controls::TOUCH_SPRAY),
        scale,
    );
    draw_touch_button(
        frame,
        palette,
        width * 81 / 100,
        height * 75 / 100,
        action_width,
        action_height,
        b"NOZZLE",
        crate::controls::touch_pressed(controls, crate::controls::TOUCH_NOZZLE),
        scale,
    );
    draw_touch_button(
        frame,
        palette,
        width * 68 / 100,
        height * 75 / 100,
        action_width,
        action_height,
        b"TEXT",
        crate::controls::touch_pressed(controls, crate::controls::TOUCH_TEXT),
        scale,
    );
    let menu_width = width * 8 / 100;
    let menu_height = height * 8 / 100;
    draw_touch_button(
        frame,
        palette,
        width * 41 / 100,
        height * 2 / 100,
        menu_width,
        menu_height,
        b"PAUSE",
        crate::controls::touch_pressed(controls, crate::controls::TOUCH_PAUSE),
        2,
    );
    draw_touch_button(
        frame,
        palette,
        width * 51 / 100,
        height * 2 / 100,
        menu_width,
        menu_height,
        b"INFO",
        crate::controls::touch_pressed(controls, crate::controls::TOUCH_INFO),
        2,
    );
}

fn draw_scene(
    frame: &mut crate::render::Frame,
    palette: &crate::render::Palette,
    window_width: u32,
    window_height: u32,
    now: u64,
    header: &crate::disc::Header,
    table: &crate::fst::Fst,
    common: Option<(u64, u64)>,
    disk_size: u64,
    icon_ref: Option<&crate::assets::Icon>,
    staged: Option<&crate::assets::StagedText>,
    scenario_names: Option<&crate::assets::StagedText>,
    stage_names: Option<&crate::assets::StagedText>,
    world: &mut crate::world::World,
    particles: &mut crate::particle::ParticleSystem,
    scene: &mut crate::render::SceneLayer,
    scene_base_active: bool,
    text_page: usize,
) {
    let width = window_width as i32;
    let height = window_height as i32;
    if scene_base_active {
        crate::world::world_draw_native(world, particles, scene, width, height);
    } else {
        crate::render::rect(frame, palette.sky, 0, 0, width, height);
        let band_height = height / 16;
        let phase = (now / 50000000) % 8;
        let mut band = 0u32;
        while band < 8 {
            let y = height * 55 / 100 + band as i32 * band_height;
            crate::render::rect(frame, palette.sea, 0, y, width, band_height);
            let shift = ((phase + band as u64) % 8) as i32 * width / 32;
            let mut x = shift - width / 4;
            while x < width {
                crate::render::rect(frame, palette.foam, x, y, width / 6, 3);
                x += width / 4;
            }
            band += 1;
        }
    }
    let avatar = match icon_ref {
        Some(value) => value.handle,
        None => 0,
    };
    if !scene_base_active {
        crate::world::world_draw(frame, world, particles, palette, scene, avatar, width, height);
    }
    if world.details {
        draw_details(
            frame, palette, width, height, header, table, common, disk_size, icon_ref, staged,
            world, text_page,
        );
    } else {
        draw_play_hud(
            frame,
            palette,
            width,
            height,
            staged,
            text_page,
            scenario_names,
            stage_names,
            world,
        );
    }
}

fn draw_details(
    frame: &mut crate::render::Frame,
    palette: &crate::render::Palette,
    width: i32,
    height: i32,
    header: &crate::disc::Header,
    table: &crate::fst::Fst,
    common: Option<(u64, u64)>,
    disk_size: u64,
    icon_ref: Option<&crate::assets::Icon>,
    staged: Option<&crate::assets::StagedText>,
    world: &crate::world::World,
    text_page: usize,
) {
    let panel_width = width * 3 / 4;
    let panel_height = height * 3 / 5;
    let px = (width - panel_width) / 2;
    let py = height / 10;
    crate::render::rect(frame, palette.panel, px, py, panel_width, panel_height);
    let scale = if width < 800 { 4 } else { 6 };
    crate::render::text(
        frame,
        palette.gold,
        px + 24,
        py + 24,
        scale,
        b"SUPER MARIO SUNSHINE",
    );
    crate::render::text(
        frame,
        palette.ink,
        px + 24,
        py + 24 + scale * 8,
        3,
        b"GMSE01 REV 0 NATIVE RUST BOOT",
    );
    let status_y = py + 24 + scale * 8 + 32;
    if header.valid {
        crate::render::text(
            frame,
            palette.foam,
            px + 24,
            status_y,
            3,
            b"DISC VALID - FST MOUNTED",
        );
    } else {
        crate::render::text(
            frame,
            palette.red,
            px + 24,
            status_y,
            3,
            b"DISC CHECK FAILED",
        );
    }
    crate::render::text(
        frame,
        palette.ink,
        px + 24,
        status_y + 28,
        3,
        b"FST ENTRIES ",
    );
    crate::render::write_number(
        frame,
        palette.gold,
        px + 24 + 13 * 12,
        status_y + 28,
        3,
        crate::fst::count(table) as u64,
    );
    crate::render::text(
        frame,
        palette.ink,
        px + 24,
        status_y + 56,
        3,
        b"IMAGE BYTES ",
    );
    crate::render::write_number(
        frame,
        palette.gold,
        px + 24 + 13 * 12,
        status_y + 56,
        3,
        disk_size,
    );
    match common {
        Some((offset, length)) => {
            crate::render::text(
                frame,
                palette.ink,
                px + 24,
                status_y + 84,
                3,
                b"/DATA/COMMON.SZS ",
            );
            crate::render::write_number(
                frame,
                palette.gold,
                px + 24 + 18 * 12,
                status_y + 84,
                3,
                length,
            );
            crate::render::text(
                frame,
                palette.ink,
                px + 24,
                status_y + 112,
                3,
                b"FILE OFFSET ",
            );
            crate::render::write_number(
                frame,
                palette.gold,
                px + 24 + 13 * 12,
                status_y + 112,
                3,
                offset,
            );
        }
        None => {
            crate::render::text(
                frame,
                palette.red,
                px + 24,
                status_y + 84,
                3,
                b"/DATA/COMMON.SZS MISSING",
            );
        }
    }
    let icon_scale = if width < 800 { 3 } else { 4 };
    let icon_size = 32 * icon_scale;
    let icon_x = px + panel_width - icon_size - 24;
    let icon_y = py + 24;
    match icon_ref {
        Some(asset) => {
            crate::render::rect(frame, asset.handle, icon_x, icon_y, icon_size, icon_size);
            crate::render::text(
                frame,
                palette.foam,
                icon_x,
                icon_y + icon_size + 8,
                2,
                b"C8/RGB5A3 ICON",
            );
            crate::render::text(
                frame,
                palette.ink,
                px + 24,
                status_y + 140,
                3,
                b"RARC BYTES ",
            );
            crate::render::write_number(
                frame,
                palette.gold,
                px + 24 + 11 * 12,
                status_y + 140,
                3,
                asset.archive_bytes as u64,
            );
            crate::render::text(
                frame,
                palette.ink,
                px + 24,
                status_y + 168,
                3,
                b"BTI BYTES ",
            );
            crate::render::write_number(
                frame,
                palette.gold,
                px + 24 + 10 * 12,
                status_y + 168,
                3,
                asset.texture_bytes as u64,
            );
        }
        None => {
            crate::render::text(
                frame,
                palette.red,
                px + 24,
                status_y + 140,
                3,
                b"NATIVE ICON UNAVAILABLE",
            );
        }
    }
    draw_actor_details(frame, palette, px + 24, py + panel_height - 148, world);
    crate::render::text(
        frame,
        palette.gold,
        px + 24,
        py + panel_height - 88,
        3,
        b"BMG MESSAGE",
    );
    match staged {
        Some(value) => {
            let page = if text_page < value.messages.count {
                text_page
            } else {
                0
            };
            let item = &value.messages.items[page];
            crate::render::text(
                frame,
                palette.ink,
                px + 24,
                py + panel_height - 60,
                3,
                &item.bytes[..item.length],
            );
        }
        None => {
            crate::render::text(
                frame,
                palette.red,
                px + 24,
                py + panel_height - 60,
                3,
                b"NATIVE BMG UNAVAILABLE",
            );
        }
    }
    crate::render::text(
        frame,
        palette.foam,
        px + 24,
        py + panel_height - 28,
        3,
        b"F4 TO HIDE DETAILS - ESC TO CLOSE",
    );
}

fn draw_actor_details(
    frame: &mut crate::render::Frame,
    palette: &crate::render::Palette,
    x: i32,
    y: i32,
    world: &crate::world::World,
) {
    let rt = match world.stage_rt.as_ref() {
        Some(value) => value,
        None => {
            crate::render::text(frame, palette.red, x, y, 2, b"STAGE RUNTIME UNAVAILABLE");
            return;
        }
    };
    crate::render::text(frame, palette.foam, x, y, 2, b"ACTOR MODEL ");
    crate::render::write_number(frame, palette.gold, x + 96, y, 2, rt.actor_geo_count as u64);
    crate::render::text(frame, palette.ink, x + 120, y, 2, b" INST ");
    crate::render::write_number(frame, palette.gold, x + 168, y, 2, rt.actor_inst_count as u64);
    crate::render::text(frame, palette.ink, x + 208, y, 2, b" LOAD ");
    crate::render::write_number(frame, palette.gold, x + 248, y, 2, rt.actor_loaded as u64);
    crate::render::text(frame, palette.ink, x + 272, y, 2, b" ERR ");
    crate::render::write_number(frame, palette.gold, x + 312, y, 2, rt.actor_err as u64);
    crate::render::text(frame, palette.foam, x, y + 20, 2, b"ACTOR VERT ");
    crate::render::write_number(frame, palette.gold, x + 88, y + 20, 2, rt.actor_verts as u64);
    crate::render::text(frame, palette.ink, x + 144, y + 20, 2, b" TRI ");
    crate::render::write_number(frame, palette.gold, x + 184, y + 20, 2, rt.actor_tris as u64);
    crate::render::text(frame, palette.ink, x + 232, y + 20, 2, b" BMD ");
    crate::render::write_number(frame, palette.gold, x + 272, y + 20, 2, rt.bmd_draw_ok as u64);
    crate::render::text(frame, palette.ink, x + 296, y + 20, 2, b" ERR ");
    crate::render::write_number(frame, palette.gold, x + 336, y + 20, 2, rt.bmd_draw_err as u64);
    crate::render::text(frame, palette.foam, x, y + 40, 2, b"PRM TELESA ");
    crate::render::write_number(frame, palette.gold, x + 96, y + 40, 2, rt.telesa_prm.loaded as u64);
    crate::render::text(frame, palette.ink, x + 120, y + 40, 2, b" REC ");
    crate::render::write_number(frame, palette.gold, x + 168, y + 40, 2, rt.telesa_prm.records as u64);
}

fn draw_stats(
    frame: &mut crate::render::Frame,
    palette: &crate::render::Palette,
    width: i32,
    height: i32,
    scene: &crate::render::SceneLayer,
    world: &crate::world::World,
    frame_ms: u64,
    draw_count: usize,
    render_scale: u8,
) {
    let panel_width = 256;
    let panel_height = 176;
    let px = if width > panel_width { width - panel_width } else { 0 };
    crate::render::rect(frame, palette.panel, px, 8, panel_width, panel_height);
    crate::render::text(frame, palette.gold, px + 12, 16, 3, b"STATS");
    crate::render::text(frame, palette.foam, px + 12, 36, 2, b"WINDOW");
    crate::render::write_number(frame, palette.ink, px + 112, 36, 2, width as u64);
    crate::render::write_number(frame, palette.ink, px + 168, 36, 2, height as u64);
    crate::render::text(frame, palette.foam, px + 12, 56, 2, b"INTERNAL");
    crate::render::write_number(frame, palette.ink, px + 112, 56, 2, scene.width as u64);
    crate::render::write_number(frame, palette.ink, px + 168, 56, 2, scene.height as u64);
    crate::render::text(frame, palette.foam, px + 12, 76, 2, b"SCALE");
    crate::render::write_number(frame, palette.ink, px + 112, 76, 2, render_scale as u64);
    crate::render::text(frame, palette.foam, px + 12, 96, 2, b"FRAME MS");
    crate::render::write_number(frame, palette.ink, px + 112, 96, 2, frame_ms);
    crate::render::text(frame, palette.foam, px + 12, 116, 2, b"DRAWS");
    crate::render::write_number(frame, palette.ink, px + 112, 116, 2, draw_count as u64);
    crate::render::text(frame, palette.foam, px + 12, 136, 2, b"ENEMIES");
    crate::render::write_number(frame, palette.ink, px + 112, 136, 2, world.enemy_count as u64);
    crate::render::text(frame, palette.foam, px + 12, 156, 2, b"STAGE");
    crate::render::write_number(frame, palette.ink, px + 112, 156, 2, world.stage as u64);
}

fn draw_play_hud(
    frame: &mut crate::render::Frame,
    palette: &crate::render::Palette,
    width: i32,
    height: i32,
    staged: Option<&crate::assets::StagedText>,
    text_page: usize,
    scenario_names: Option<&crate::assets::StagedText>,
    stage_names: Option<&crate::assets::StagedText>,
    world: &crate::world::World,
) {
    crate::render::rect(frame, palette.panel, 0, 0, width, 36);
    crate::render::text(frame, palette.gold, 16, 8, 3, b"SMS NATIVE");
    let stage_message = ui_stage_message_index(world.stage);
    if width > 900 {
        if let Some(stage_bytes) = message_bytes(stage_names, stage_message) {
            crate::render::text(frame, palette.foam, 112, 8, 2, stage_bytes);
        }
    }
    let scenario_message = ui_scenario_message_index(world.stage, world.episode);
    if let Some(mission_bytes) = message_bytes(scenario_names, scenario_message) {
        crate::render::text(frame, palette.ink, 112, 22, 2, mission_bytes);
    }
    if width > 520 {
        crate::render::text(
            frame,
            palette.ink,
            width - 348,
            10,
            2,
            b"F4 DETAILS  E TEXT  ESC CLOSE",
        );
    }
    let hud_red = world.red_coin_count;
    let mut hud_shown = 0u32;
    if hud_red > 8u32 {
        hud_shown = 8u32;
    } else {
        hud_shown = hud_red;
    }
    crate::render::text(frame, palette.red, width - 128, 8, 2, b"RED");
    crate::render::write_number(
        frame,
        palette.gold,
        width - 64,
        8,
        2,
        hud_shown as u64,
    );
    crate::render::rect(frame, palette.panel, 0, height - 32, width, 32);
    match staged {
        Some(value) => {
            let page = if text_page < value.messages.count {
                text_page
            } else {
                0
            };
            let item = &value.messages.items[page];
            crate::render::text(
                frame,
                palette.ink,
                16,
                height - 24,
                2,
                &item.bytes[..item.length],
            );
            if width > 700 {
                crate::render::text(frame, palette.foam, width - 108, height - 24, 2, b"PAGE ");
                crate::render::write_number(
                    frame,
                    palette.gold,
                    width - 48,
                    height - 24,
                    2,
                    (page + 1) as u64,
                );
            }
        }
        None => {
            crate::render::text(
                frame,
                palette.red,
                16,
                height - 24,
                2,
                b"NATIVE BMG UNAVAILABLE",
            );
        }
    }
}

fn draw_pause(
    frame: &mut crate::render::Frame,
    palette: &crate::render::Palette,
    width: i32,
    height: i32,
) {
    let panel_width = width / 2;
    let panel_height = height / 3;
    let px = (width - panel_width) / 2;
    let py = (height - panel_height) / 2;
    crate::render::rect(frame, palette.panel, px, py, panel_width, panel_height);
    crate::render::rect(frame, palette.gold, px, py, panel_width, 4);
    let scale = if width < 800 { 4 } else { 6 };
    crate::render::text(frame, palette.gold, px + 24, py + 24, scale, b"PAUSED");
    crate::render::text(
        frame,
        palette.ink,
        px + 24,
        py + 24 + scale * 8,
        3,
        b"P OR START TO RESUME",
    );
    crate::render::text(
        frame,
        palette.ink,
        px + 24,
        py + 24 + scale * 8 + 28,
        3,
        b"R TO RESTART FROM CHECKPOINT",
    );
    crate::render::text(
        frame,
        palette.foam,
        px + 24,
        py + panel_height - 28,
        3,
        b"ESCAPE CLOSES GAME",
    );
}

fn draw_intro(
    frame: &mut crate::render::Frame,
    palette: &crate::render::Palette,
    width: i32,
    height: i32,
    scenario_names: Option<&crate::assets::StagedText>,
    stage_names: Option<&crate::assets::StagedText>,
    card: &crate::intro::Intro,
) {
    let card_alpha = crate::intro::intro_alpha(card);
    if card.phase == crate::intro::INTRO_CLOSED_WAIT {
        crate::render::rect(frame, palette.panel, 0, 0, width, height);
        return;
    }
    if card.phase == crate::intro::INTRO_WIPER_OPENING {
        let opening = height * (card.tick as i32) / 30 / 2;
        let band_height = height / 2 - opening;
        if band_height > 0 {
            crate::render::rect(frame, palette.panel, 0, 0, width, band_height);
            crate::render::rect(
                frame,
                palette.panel,
                0,
                height - band_height,
                width,
                band_height,
            );
        }
        return;
    }
    if card.phase == crate::intro::INTRO_GO {
        let band_height = height / 32;
        crate::render::rect(
            frame,
            palette.gold,
            0,
            height - band_height * 2,
            width,
            band_height,
        );
        return;
    }
    if card_alpha <= 0 {
        return;
    }
    let scale = if width < 800 { 3 } else { 4 };
    let panel_width = width * 3 / 4;
    let panel_height = height / 4;
    let panel_x = (width - panel_width) / 2;
    let panel_y = height / 3;
    crate::render::rect(
        frame,
        palette.panel,
        panel_x - 6,
        panel_y - 6,
        panel_width + 12,
        panel_height + 12,
    );
    crate::render::rect(
        frame,
        palette.gold,
        panel_x - 4,
        panel_y - 4,
        panel_width + 8,
        4,
    );
    crate::render::rect(
        frame,
        palette.foam,
        panel_x - 4,
        panel_y + panel_height,
        panel_width + 8,
        4,
    );
    let fill_width = panel_width * card_alpha / 255;
    crate::render::rect(frame, palette.sea, panel_x, panel_y, fill_width, panel_height);
    if card_alpha >= 96 {
        let stage_message = ui_stage_message_index(card.stage);
        match message_bytes(stage_names, stage_message) {
            Some(stage_bytes) => {
                crate::render::text(
                    frame,
                    palette.gold,
                    panel_x + 16,
                    panel_y + 16,
                    scale,
                    stage_bytes,
                );
            }
            None => {}
        }
        if card.stage != 15u32 {
            let mission_message = ui_scenario_message_index(card.stage, card.scenario);
            match message_bytes(scenario_names, mission_message) {
                Some(mission_bytes) => {
                    crate::render::text(
                        frame,
                        palette.ink,
                        panel_x + 16,
                        panel_y + 24 + scale * 8,
                        3,
                        mission_bytes,
                    );
                }
                None => {}
            }
        }
    }
}

fn handle_input() -> std::result::Result<bool, i32> {
    let events = match crate::gamepkg::input_events() {
        Ok(value) => value,
        Err(-4) => return Ok(true),
        Err(code) => return Err(code),
    };
    let mut index = 0usize;
    while index < events.len() {
        if events[index].kind == 1 && events[index].code == 41 {
            close_window();
        }
        index += 1;
    }
    Ok(false)
}

fn close_window() {
    let request = [4u8, 0, 0, 0, 0, 0, 0, 0];
    let mut reply = [0u8; 0];
    let _ = crate::gamepkg::call(10, &request, &mut reply);
}

fn pace(now: u64, generation: u64) -> std::result::Result<(), i32> {
    let deadline = now + 16666666u64;
    let mut observed = generation;
    loop {
        match crate::gamepkg::wait_until(deadline, observed) {
            Ok((time, next_generation, _reason)) => {
                if time >= deadline {
                    return Ok(());
                }
                observed = next_generation;
            }
            Err(-4) => return Ok(()),
            Err(code) => return Err(code),
        }
    }
}

