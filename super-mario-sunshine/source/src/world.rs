const COIN_COUNT: usize = 64;
const SYNTHETIC_COIN_COUNT: usize = 18;
const COIN_KIND_GOLD: u8 = 0u8;
const COIN_KIND_RED: u8 = 1u8;
const COIN_KIND_BLUE: u8 = 2u8;
const COIN_KIND_ONEUP: u8 = 3u8;
const ENEMY_COUNT: usize = 64;
const KUKKU_BALLS_PER_ENEMY: usize = 3;
const KUKKU_BALL_TOTAL: usize = ENEMY_COUNT * KUKKU_BALLS_PER_ENEMY;
const KUKKU_BALL_RADIUS: f32 = 30.0f32;
const KUKKU_BALL_HEIGHT: f32 = 30.0f32;
const KUKKU_BALL_GRAVITY: f32 = 0.9f32;
const KUKKU_BALL_DRAG: f32 = 0.94f32;
const KUKKU_NERVE_WANDER: u8 = 0u8;
const KUKKU_NERVE_FALL: u8 = 1u8;
const KUKKU_NERVE_POST_FALL: u8 = 2u8;
const KUKKU_NERVE_RECOVER: u8 = 3u8;
const KUKKU_NERVE_DIE: u8 = 4u8;
const KUKKU_FLAP_STOP: f32 = -0.1f32;
const KUKKU_DROP_LIMIT: u32 = 10u32;
const KUKKU_ONEUP_ARM_FRAMES: i32 = 120i32;
const KUKKU_ONEUP_LIFE_FRAMES: i32 = 1200i32;
const KUKKU_ONEUP_TRAIL_FRAMES: i32 = 180i32;
const KUKKU_ONEUP_TRAIL_RADIUS: f32 = 75.0f32;
const KUKKU_ONEUP_TRAIL_HEIGHT: f32 = 200.0f32;
const KUKKU_ONEUP_TRAIL_STEP: f32 = 5.0f32;
const KUKKU_ONEUP_SCALE: f32 = 1.5f32;
const KUKKU_ONEUP_BLINK_FRAMES: i32 = 240i32;
const KUKKU_ONEUP_BLINK_MOD: u32 = 6u32;
const KUKKU_BALL_STAMP_RADIUS: f32 = 500.0f32;
const KUKKU_DEATH_STAMP_RADIUS: f32 = 1000.0f32;
const KUKKU_PI: f32 = 3.14159265f32;
pub const GESSO_STATE_CHILL: u8 = 0u8;
pub const GESSO_STATE_WANDER: u8 = 1u8;
pub const GESSO_STATE_ROLL: u8 = 2u8;
pub const GESSO_STATE_FALL: u8 = 3u8;
pub const GESSO_NERVE_WANDER: u8 = 0u8;
pub const GESSO_NERVE_FREEZE: u8 = 1u8;
pub const GESSO_NERVE_FALL: u8 = 2u8;
pub const GESSO_NERVE_POLLUTE: u8 = 3u8;
pub const GESSO_NERVE_PUNCH: u8 = 4u8;
pub const GESSO_NERVE_ROLL: u8 = 5u8;
pub const GESSO_NERVE_TURN: u8 = 6u8;
const GESSO_SHOT_LIMIT: usize = 16usize;
const GESSO_ROLL_FRAMES: i32 = 30i32;
const GESSO_TURN_STEP: f32 = 7.2f32;
const GESSO_TURN_LIMIT: f32 = 180.0f32;
const GESSO_SPRAY_COOLDOWN: i32 = 30i32;
const GESSO_ATTACK_COOLDOWN_LIMIT: i32 = 200i32;
const GESSO_HEAD_HEIGHT: f32 = 120.0f32;
const GESSO_WANDER_GRAVITY: f32 = 0.15f32;
const GESSO_WATER_PREDICT_STEPS: i32 = 50i32;
const GESSO_WATER_QUERY_HEIGHT: f32 = 240.0f32;
const GESSO_ANM_TURN: u8 = 2u8;
const GESSO_ANM_FALL: u8 = 4u8;
const GESSO_ANM_SPIT: u8 = 5u8;
const GESSO_ANM_HIT: u8 = 6u8;
const GESSO_ANM_LAND: u8 = 7u8;
const GESSO_ANM_FREEZE_START: u8 = 10u8;
const GESSO_ANM_FREEZE_LOOP: u8 = 9u8;
const GESSO_ANM_FREEZE_END: u8 = 8u8;
const GESSO_ANM_PUNCH: u8 = 11u8;
const GESSO_ANM_ROLL_UP: u8 = 16u8;
const GESSO_ANM_ROLL_DOWN: u8 = 19u8;
const GESSO_ANM_WAIT: u8 = 21u8;
const GESSO_ANM_FALL_START_UP: u8 = 6u8;
const GESSO_ANM_FALL_START_DOWN: u8 = 18u8;
const GESSO_ANM_FALLBACK_ENDS: [i32; 23usize] = [
    24i32, 20i32, 29i32, 29i32, 15i32, 69i32, 29i32, 34i32,
    29i32, 40i32, 19i32, 29i32, 60i32, 29i32, 29i32, 129i32,
    59i32, 69i32, 29i32, 69i32, 60i32, 60i32, 59i32,
];
const GESSO_FALL_PHASE_START: u8 = 0u8;
const GESSO_FALL_PHASE_DROP: u8 = 1u8;
const GESSO_FALL_PHASE_LAND: u8 = 2u8;
pub const PAKKUN_SEED_HIDE: u8 = 0u8;
pub const PAKKUN_SEED_APPEAR: u8 = 1u8;
pub const PAKKUN_SEED_SET: u8 = 2u8;
pub const PAKKUN_SEED_SHOOT: u8 = 3u8;
pub const PAKKUN_SEED_CIRCLE: u8 = 4u8;
pub const PAKKUN_NERVE_GENERATE: u8 = 0u8;
pub const PAKKUN_NERVE_APPEAR: u8 = 1u8;
pub const PAKKUN_NERVE_STAY: u8 = 2u8;
pub const PAKKUN_NERVE_HIDE: u8 = 3u8;
pub const PAKKUN_NERVE_SHOOT: u8 = 4u8;
pub const PAKKUN_NERVE_FREEZE: u8 = 5u8;
pub const PAKKUN_NERVE_STAY_HIDE: u8 = 6u8;
pub const PAKKUN_NERVE_STAY_APPEAR: u8 = 7u8;
pub const PAKKUN_ANM_CRUSH_TO_HIDE: u8 = 0u8;
pub const PAKKUN_ANM_DAMAGE: u8 = 1u8;
pub const PAKKUN_ANM_DOWN: u8 = 2u8;
pub const PAKKUN_ANM_HIDE: u8 = 3u8;
pub const PAKKUN_ANM_UNK4: u8 = 4u8;
pub const PAKKUN_ANM_UNK5: u8 = 5u8;
pub const PAKKUN_ANM_UNK6: u8 = 6u8;
pub const PAKKUN_ANM_SET: u8 = 7u8;
pub const PAKKUN_ANM_SHOOT: u8 = 8u8;
pub const PAKKUN_ANM_WAIT: u8 = 9u8;
const PAKKUN_SEED_LIMIT: usize = 64usize;
const PAKKUN_GENERATE_MOD: i32 = 5i32;
const PAKKUN_SHOOT_IN_FRAME: i32 = 60i32;
const PAKKUN_SHOOT_FRAME: i32 = 70i32;
const PAKKUN_STAY_APPEAR_FRAMES: i32 = 30i32;
const PAKKUN_ANM_CUE_FRAMES: i32 = 30i32;
const PAKKUN_ANM_FRAME_LIMIT: i32 = 120i32;

fn pakkun_anm_cue_frame(world: &World, anm: u8) -> i32 {
    if anm >= 10u8 { return PAKKUN_ANM_CUE_FRAMES; }
    let timing = &world.pakkun_state.anm_timing;
    if timing.loaded != 0u32 && timing.ends[anm as usize] > 0i32 {
        return timing.ends[anm as usize];
    }
    PAKKUN_ANM_CUE_FRAMES
}

fn pakkun_anm_frame_limit(world: &World, anm: u8) -> i32 {
    if anm >= 10u8 { return PAKKUN_ANM_FRAME_LIMIT; }
    let timing = &world.pakkun_state.anm_timing;
    if timing.loaded != 0u32 && timing.ends[anm as usize] > 0i32 {
        return timing.ends[anm as usize];
    }
    PAKKUN_ANM_FRAME_LIMIT
}
const PAKKUN_WATER_IGNORE_HEIGHT: f32 = 50.0f32;
const PAKKUN_SEED_LAUNCH_VY: f32 = -5.0f32;
const PAKKUN_SEED_GROUND_VY: f32 = -0.3f32;
const PAKKUN_SPRAY_COOLDOWN: i32 = 30i32;
const MASK_COINS: u32 = 0x0003ffffu32;
const MASK_ENEMY0: u32 = 0x00040000u32;
const MASK_ENEMY1: u32 = 0x00080000u32;
const MASK_ENEMY2: u32 = 0x00100000u32;
const MASK_SWITCH: u32 = 0x00200000u32;
const MASK_COMPLETE: u32 = 0x00400000u32;
const MASK_CHECKPOINT1: u32 = 0x00800000u32;
const MASK_CHECKPOINT2: u32 = 0x01000000u32;
const PLATFORM_COUNT: usize = 4;
const CHECKPOINT_COUNT: usize = 3;
const CHECKPOINT_U: [f32; CHECKPOINT_COUNT] = [0.10, 0.49, 0.74];
const CHECKPOINT_V: [f32; CHECKPOINT_COUNT] = [0.72, 0.80, 0.84];
const MAX_HEALTH: u32 = 3;
const REFILL_COOLDOWN: f32 = 8.0;
const PROJECTILE_COOLDOWN: f32 = 2.8;
const PLAYER_SIZE: f32 = 48.0;
// Retail MSF_RED_COIN_COUNT (0x60000) is 393216; scripts test it for >= 8.
pub const MSF_RED_COIN_COUNT: u32 = 393216u32;
// Retail MSF_RED_COIN_SWITCH_PRESSED is set at the switch animation end.
pub const MSF_RED_COIN_SWITCH_PRESSED: u32 = 0x00050009u32;
const RED_COIN_SWITCH_SLOTS: usize = 8usize;
const RED_COIN_SWITCH_CONTACT_XZ: f32 = 72.0f32;
const RED_COIN_SWITCH_CONTACT_Y: f32 = 96.0f32;
const RED_COIN_SWITCH_SPAWN_COUNT: u32 = 8u32;
const WATER_MAX: f32 = 100.0;
const WATER_ATTACK_RADIUS: f32 = 50.0;
const WATER_ATTACK_HEIGHT: f32 = 80.0;
const HIDE_DAMAGE_RADIUS: f32 = 60.0;
const HIDE_DAMAGE_HEIGHT: f32 = 20.0;
const HEART_COUNT: usize = 2;
const HEART_COOLDOWN: f32 = 12.0;
pub const SPRAY_STATE_INACTIVE: u8 = 0u8;
pub const SPRAY_STATE_ACTIVE: u8 = 1u8;
pub const SPRAY_STATE_DEAD: u8 = 2u8;
const TRIGGER_CHARGE_RATE: f32 = 150.0f32;

pub fn prm_clamp(value: f32, low_bound: f32, high_bound: f32) -> f32 {
    if value < low_bound {
        return low_bound;
    }
    if value > high_bound {
        return high_bound;
    }
    value
}

pub fn prm_move_speed(params: crate::prm::PlayerParams) -> f32 {
    prm_clamp(params.max_speed * 10.0f32, 80.0f32, 480.0f32)
}

pub fn prm_jump_speed(params: crate::prm::PlayerParams) -> f32 {
    prm_clamp(params.jumping_max * 11.25f32, 300.0f32, 1400.0f32)
}

pub fn prm_jump_speed_flat(params: crate::prm::PlayerParams) -> f32 {
    prm_clamp(params.jumping_max * 5.375f32, 200.0f32, 700.0f32)
}

pub fn prm_gravity(params: crate::prm::PlayerParams) -> f32 {
    prm_clamp(1150.0f32 * params.gravity, 400.0f32, 2400.0f32)
}

pub fn prm_water_capacity(params: crate::prm::PlayerParams) -> f32 {
    prm_clamp(params.spray_amount_max * 0.01f32, 20.0f32, 200.0f32)
}

pub fn prm_spray_rate(params: crate::prm::PlayerParams) -> f32 {
    prm_clamp(params.spray_damage_loss * 0.072f32, 4.0f32, 64.0f32)
}

pub fn prm_hover_rate(params: crate::prm::PlayerParams) -> f32 {
    prm_clamp(params.hover_amount_max * 0.0014f32, 2.0f32, 40.0f32)
}

pub fn prm_rocket_rate(params: crate::prm::PlayerParams) -> f32 {
    prm_clamp(params.rocket_damage_loss * 0.104f32, 4.0f32, 80.0f32)
}

pub fn prm_refill_rate(params: crate::prm::PlayerParams) -> f32 {
    prm_clamp(params.spray_amount_max * 0.0009f32, 1.0f32, 24.0f32)
}

pub fn prm_spray_reach(params: crate::prm::PlayerParams) -> f32 {
    prm_clamp(params.spray_hit_radius * 1.875f32, 60.0f32, 480.0f32)
}

pub fn prm_hover_height(params: crate::prm::PlayerParams) -> f32 {
    prm_clamp(params.hhover_height, 80.0f32, 600.0f32)
}

pub fn prm_real_gravity(params: crate::prm::PlayerParams) -> f32 {
    prm_clamp(2200.0f32 * params.gravity, 800.0f32, 4400.0f32)
}

pub fn prm_terminal_speed(params: crate::prm::PlayerParams) -> f32 {
    prm_clamp(1800.0f32 * params.gravity, 700.0f32, 3600.0f32)
}

pub fn prm_turn_speed(params: crate::prm::PlayerParams) -> f32 {
    prm_clamp(params.nozzle_angle_y_speed * 0.024f32, 0.4f32, 6.0f32)
}

pub const SLIP_KIND_NORMAL: u32 = 0u32;
pub const SLIP_KIND_OIL: u32 = 1u32;
pub const SLIP_KIND_ALL: u32 = 2u32;
pub const SLIP_KIND_SLIDER: u32 = 3u32;
pub const SLIP_KIND_WATER_GROUND: u32 = 4u32;
pub const SLIP_KIND_WATER_SLOPE: u32 = 5u32;
pub const SLIP_KIND_YOSHI: u32 = 6u32;
pub const SLIP_KIND_STEEP: u32 = 7u32;

pub struct SlipDecision {
    pub speed_scale: f32,
    pub jump_allowed: bool,
    pub slide_accel_up: f32,
    pub slide_accel_down: f32,
}

pub fn slip_surface_kind(flags: u16, normal_y: f32, pollution: u32, slip_start: f32) -> u32 {
    if crate::stage::bg_is_water_surface(flags) || crate::stage::bg_is_wet_ground(flags) {
        if normal_y < 0.95f32 {
            return SLIP_KIND_WATER_SLOPE;
        }
        return SLIP_KIND_WATER_GROUND;
    }
    if pollution > 0u32 {
        return SLIP_KIND_OIL;
    }
    let slope = 1.0f32 - normal_y;
    if slope >= slip_start * 0.5f32 {
        return SLIP_KIND_STEEP;
    }
    SLIP_KIND_NORMAL
}

pub fn slip_profile_for(params: crate::prm::SlipParams, kind: u32) -> crate::prm::SlipProfile {
    if kind == SLIP_KIND_OIL {
        return params.oil;
    }
    if kind == SLIP_KIND_ALL {
        return params.all;
    }
    if kind == SLIP_KIND_SLIDER {
        return params.slider;
    }
    if kind == SLIP_KIND_WATER_GROUND {
        return params.water_ground;
    }
    if kind == SLIP_KIND_WATER_SLOPE {
        return params.water_slope;
    }
    if kind == SLIP_KIND_YOSHI {
        return params.yoshi;
    }
    if kind == SLIP_KIND_STEEP {
        return params.steep;
    }
    params.normal
}

pub fn slip_decision(profile: crate::prm::SlipProfile) -> SlipDecision {
    let mut scale = profile.slip_friction;
    if scale < 0.80f32 {
        scale = 0.80f32;
    }
    if scale > 1.05f32 {
        scale = 1.05f32;
    }
    SlipDecision {
        speed_scale: scale,
        jump_allowed: profile.jump_enable != 0u32,
        slide_accel_up: profile.slide_accel_up,
        slide_accel_down: profile.slide_accel_down,
    }
}

pub fn reset_nozzle_trigger(world: &mut World) {
    world.core.spray_state = SPRAY_STATE_INACTIVE;
    world.core.spray_timer = 0i32;
    world.core.trigger_pressure = 0.0f32;
}

pub fn nozzle_trigger_active(world: &World) -> bool {
    world.core.nozzle != 0u32 && world.core.spray_state == SPRAY_STATE_ACTIVE
}

pub fn advance_nozzle_trigger(world: &mut World, actions: &crate::controls::Actions) {
    if world.core.nozzle == 0u32 || world.water <= 0.0f32 {
        reset_nozzle_trigger(world);
        return;
    }
    let pressure_decay = if world.core.nozzle == 1u32 {
        world.player_prm.hover_trigger_dec
    } else {
        world.player_prm.rocket_trigger_dec
    };
    let pressure_max = if world.core.nozzle == 1u32 {
        world.player_prm.hover_trigger_max
    } else {
        world.player_prm.rocket_trigger_max
    };
    let trigger_frames = if world.core.nozzle == 1u32 {
        world.player_prm.hover_trigger_time as i32
    } else {
        world.player_prm.rocket_trigger_time as i32
    };
    if world.core.spray_state == SPRAY_STATE_ACTIVE {
        world.core.spray_timer = world.core.spray_timer - 1i32;
        if actions.analog_r == 0.0f32 || world.core.spray_timer <= 0i32 {
            world.core.spray_state = SPRAY_STATE_DEAD;
            world.core.trigger_pressure = 0.0f32;
            world.core.spray_timer = 0i32;
        }
    }
    if actions.analog_r > 0.0f32 {
        world.core.trigger_pressure =
            world.core.trigger_pressure + TRIGGER_CHARGE_RATE * actions.analog_r;
    }
    world.core.trigger_pressure = world.core.trigger_pressure - pressure_decay;
    if world.core.trigger_pressure < 0.0f32 {
        world.core.trigger_pressure = 0.0f32;
    }
    if world.core.trigger_pressure > pressure_max {
        world.core.trigger_pressure = pressure_max;
        if world.core.spray_state == SPRAY_STATE_INACTIVE {
            world.core.spray_state = SPRAY_STATE_ACTIVE;
            world.core.spray_timer = trigger_frames;
        }
    }
    if world.core.spray_state == SPRAY_STATE_DEAD {
        world.core.trigger_pressure = 0.0f32;
        if actions.analog_r == 0.0f32 {
            world.core.spray_state = SPRAY_STATE_INACTIVE;
        }
    }
}

pub fn prm_telesa_speed(params: crate::prm::TelesaParams) -> f32 {
    prm_clamp(params.march_speed_low, 0.0f32, 10.0f32)
}

fn prm_fraction(seed: u32) -> f32 {
    (seed & 0xffffu32) as f32 / 65535.0f32
}

fn gesso_body_scale(params: crate::prm::GessoParams, index: usize) -> f32 {
    let seed = (index as u32 + 1u32).wrapping_mul(0x9e3779b9u32);
    let base = params.body_scale_low
        + (params.body_scale_high - params.body_scale_low) * prm_fraction(seed);
    prm_clamp(base, 0.01f32, 4.0f32)
}

pub fn prm_telesa_speed_seeded(params: crate::prm::TelesaParams, seed: u32) -> f32 {
    let base = params.march_speed_low
        + (params.march_speed_high - params.march_speed_low) * prm_fraction(seed);
    prm_clamp(base, 0.0f32, 10.0f32)
}

pub fn prm_telesa_turn_speed(params: crate::prm::TelesaParams, seed: u32) -> f32 {
    let base = params.turn_speed_low
        + (params.turn_speed_high - params.turn_speed_low) * prm_fraction(seed);
    prm_clamp(base, 0.1f32, 90.0f32)
}

pub fn prm_npc_march_speed(params: crate::prm::NpcParams, seed: u32) -> f32 {
    let base = params.min_march_speed
        + (params.max_march_speed - params.min_march_speed) * prm_fraction(seed);
    prm_clamp(base, 0.0f32, 10.0f32)
}

pub fn prm_npc_frame_limit(params: crate::prm::NpcParams, seed: u32, low: f32, high: f32) -> f32 {
    let min_value = if low < 0.0f32 { 0.0f32 } else { low };
    let max_value = if high < min_value { min_value } else { high };
    let base = min_value + (max_value - min_value) * prm_fraction(seed);
    prm_clamp(base + 1.0f32, 1.0f32, 12000.0f32)
}

fn scene_npc_chase(current: f32, desired: f32, speed: f32) -> f32 {
    let mut step = speed;
    if step < 0.0f32 { step = -step; }
    let mut delta = desired - current;
    if delta > 0.0f32 {
        delta = delta - step;
        if delta > 0.0f32 { return desired - delta; }
        return desired;
    }
    delta = delta + step;
    if delta < 0.0f32 { return desired - delta; }
    desired
}

pub fn prm_telesa_fly_height(params: crate::prm::TelesaParams, seed: u32) -> f32 {
    let base = params.fly_height_min
        + (params.fly_height_max - params.fly_height_min) * prm_fraction(seed);
    prm_clamp(base, 0.0f32, 2000.0f32)
}

pub fn prm_telesa_fly_amplitude(params: crate::prm::TelesaParams, seed: u32) -> f32 {
    let base = params.fly_amplitude_min
        + (params.fly_amplitude_max - params.fly_amplitude_min) * prm_fraction(seed);
    prm_clamp(base, -1000.0f32, 1000.0f32)
}

pub fn prm_telesa_fly_frequency(params: crate::prm::TelesaParams, seed: u32) -> f32 {
    let base = params.fly_frequency_min
        + (params.fly_frequency_max - params.fly_frequency_min) * prm_fraction(seed);
    prm_clamp(base, 1.0f32, 10000.0f32)
}

pub fn prm_camera_focal(params: crate::prm::CameraParams) -> f32 {
    if params.loaded == 0u32 { return 1.6f32; }
    let half_fovy = prm_clamp(params.fovy, 20.0f32, 120.0f32) * 0.00872664626f32;
    let tuned = 1.0f32 / f32::tan(half_fovy);
    prm_clamp(tuned, 0.5f32, 2.0f32)
}

pub fn prm_camera_yaw_offset(params: crate::prm::CameraParams) -> f32 {
    if params.loaded == 0u32 { return 0.0f32; }
    prm_clamp(params.offset_angle_y * 0.000095873799f32, -0.5f32, 0.5f32)
}

pub fn prm_camera_pitch_ratio(params: crate::prm::CameraParams) -> f32 {
    if params.loaded == 0u32 { return 0.5f32; }
    prm_clamp(params.x_rot_start, 0.0f32, 1.0f32)
}

pub fn prm_camera_pitch(params: crate::prm::CameraParams) -> f32 {
    if params.loaded == 0u32 { return 0.0f32; }
    prm_camera_pitch_with_ratio(params, prm_camera_pitch_ratio(params))
}

pub fn prm_camera_pitch_with_ratio(params: crate::prm::CameraParams, ratio: f32) -> f32 {
    if params.loaded == 0u32 { return 0.0f32; }
    let span = params.x_angle_max - params.x_angle_min;
    let angle = params.x_angle_min + span * ratio + params.offset_angle_x;
    prm_clamp(angle * 0.000095873799f32, -1.2f32, 1.2f32)
}

pub fn prm_camera_look_offset_y(params: crate::prm::CameraParams) -> f32 {
    if params.loaded == 0u32 { return 0.0f32; }
    prm_camera_look_offset_y_with_ratio(params, prm_camera_pitch_ratio(params))
}

pub fn prm_camera_look_offset_y_with_ratio(params: crate::prm::CameraParams, ratio: f32) -> f32 {
    if params.loaded == 0u32 { return 0.0f32; }
    let extra = ratio * params.x_rot_ratio_at_offset_y;
    prm_clamp(params.at_offset_y + extra, -500.0f32, 500.0f32)
}

pub fn prm_camera_look_offset_xz(params: crate::prm::CameraParams) -> f32 {
    if params.loaded == 0u32 { return 0.0f32; }
    prm_clamp(params.offset_look_xz, -500.0f32, 500.0f32)
}

pub fn prm_camera_distance(params: crate::prm::CameraParams) -> f32 {
    if params.loaded == 0u32 { return 0.0f32; }
    prm_camera_distance_with_ratio(params, prm_camera_pitch_ratio(params))
}

pub fn prm_camera_distance_with_ratio(params: crate::prm::CameraParams, ratio: f32) -> f32 {
    if params.loaded == 0u32 { return 0.0f32; }
    let span = params.dist_max - params.dist_min;
    let wanted = params.dist_min + span * ratio;
    prm_clamp(wanted, 120.0f32, 1200.0f32)
}

pub fn prm_camera_at_offset_y(params: crate::prm::CameraParams) -> f32 {
    if params.loaded == 0u32 { return 0.0f32; }
    prm_clamp(params.at_offset_y, -500.0f32, 500.0f32)
}

pub fn prm_camera_chase_xz(params: crate::prm::CameraParams) -> f32 {
    if params.loaded == 0u32 { return 0.0f32; }
    prm_clamp(params.pos_chase_rate_xz, 0.01f32, 0.5f32)
}

pub fn prm_camera_chase_y(params: crate::prm::CameraParams) -> f32 {
    if params.loaded == 0u32 { return 0.0f32; }
    prm_clamp(params.pos_chase_rate_y, 0.01f32, 0.5f32)
}

pub fn prm_camera_at_chase_xz(params: crate::prm::CameraParams) -> f32 {
    if params.loaded == 0u32 { return 0.0f32; }
    prm_clamp(params.at_chase_rate_xz, 0.01f32, 0.5f32)
}

pub fn prm_camera_at_chase_y(params: crate::prm::CameraParams) -> f32 {
    if params.loaded == 0u32 { return 0.0f32; }
    prm_clamp(params.at_chase_rate_y, 0.01f32, 0.5f32)
}

pub fn prm_camera_extent(params: crate::prm::CameraParams, view_scale: f32) -> f32 {
    let tuned_scale = if view_scale < 0.000001f32 { 0.000001f32 } else { view_scale };
    prm_clamp(prm_camera_focal(params) / tuned_scale, 100.0f32, 30000.0f32)
}

// Retail SE distance uses the camera-space listener distance. The projection
// code derives the eye height from look_y, pitch, and PRM distance, so mirror
// that here for positioned SFX. Legacy mode has no 3D camera and uses Mario.
fn world_sfx_distance(world: &World, x: f32, y: f32, z: f32) -> f32 {
    let mut eye_x = world.real_x;
    let mut eye_y = world.real_y;
    let mut eye_z = world.real_z;
    if world.camera_prm.loaded != 0u32 && world.real_mode != 0u32 {
        let pitch = prm_camera_pitch(world.camera_prm);
        let eye_distance = prm_camera_distance(world.camera_prm);
        eye_x = world.camera_eye_x;
        eye_y = world.camera_look_y + f32::sin(pitch) * eye_distance;
        eye_z = world.camera_eye_z;
    }
    let dx = x - eye_x;
    let dy = y - eye_y;
    let dz = z - eye_z;
    f32::sqrt(dx * dx + dy * dy + dz * dz)
}

fn world_enemy_sfx_distance(world: &World, index: usize) -> f32 {
    if world.real_mode != 0u32 && world.enemy_scene[index] {
        world_sfx_distance(
            world,
            world.enemy_world_x[index],
            world.enemy_world_y[index],
            world.enemy_world_z[index],
        )
    } else {
        world_sfx_distance(
            world,
            world.core.enemy_x[index],
            world.core.enemy_y[index],
            world.real_z,
        )
    }
}

pub fn world_camera_pitch_ratio(world: &World) -> f32 {
    if world.camera_start_ratio_valid != 0u32 {
        return prm_clamp(world.camera_start_ratio, 0.0f32, 1.0f32);
    }
    prm_camera_pitch_ratio(world.camera_prm)
}

pub fn camera_reset(world: &mut World) {
    let params = world.camera_prm;
    let ratio = world_camera_pitch_ratio(world);
    let base_yaw = if world.camera_start_yaw_valid != 0u32 {
        world.camera_start_yaw
    } else {
        world.real_yaw
    };
    let yaw = base_yaw + prm_camera_yaw_offset(params);
    let distance = prm_camera_distance_with_ratio(params, ratio);
    let horizontal = distance * f32::cos(prm_camera_pitch_with_ratio(params, ratio));
    let look_shift = prm_camera_look_offset_xz(params);
    world.camera_look_x = world.real_x - look_shift * f32::cos(yaw);
    world.camera_look_y = world.real_y + prm_camera_look_offset_y_with_ratio(params, ratio);
    world.camera_look_z = world.real_z + look_shift * f32::sin(yaw);
    world.camera_eye_x = world.camera_look_x - f32::sin(yaw) * horizontal;
    world.camera_eye_z = world.camera_look_z - f32::cos(yaw) * horizontal;
}

pub fn camera_follow(world: &mut World, step: f32) {
    if world.camera_prm.loaded == 0u32 || world.real_mode == 0u32 { return; }
    let params = world.camera_prm;
    let ratio = world_camera_pitch_ratio(world);
    let yaw = world.real_yaw + prm_camera_yaw_offset(params);
    let distance = prm_camera_distance_with_ratio(params, ratio);
    let at_rate = prm_camera_at_chase_xz(params) * step * 60.0f32;
    let at_y_rate = prm_camera_at_chase_y(params) * step * 60.0f32;
    let pos_rate = prm_camera_chase_xz(params) * step * 60.0f32;
    let at_mix = prm_clamp(at_rate, 0.0f32, 1.0f32);
    let at_y_mix = prm_clamp(at_y_rate, 0.0f32, 1.0f32);
    let pos_mix = prm_clamp(pos_rate, 0.0f32, 1.0f32);
    let look_shift = prm_camera_look_offset_xz(params);
    let wanted_x = world.real_x - look_shift * f32::cos(yaw);
    let wanted_y = world.real_y + prm_camera_look_offset_y_with_ratio(params, ratio);
    let wanted_z = world.real_z + look_shift * f32::sin(yaw);
    world.camera_look_x = world.camera_look_x + (wanted_x - world.camera_look_x) * at_mix;
    world.camera_look_y = world.camera_look_y + (wanted_y - world.camera_look_y) * at_y_mix;
    world.camera_look_z = world.camera_look_z + (wanted_z - world.camera_look_z) * at_mix;
    let horizontal = distance * f32::cos(prm_camera_pitch_with_ratio(params, ratio));
    let wanted_eye_x = world.camera_look_x - f32::sin(yaw) * horizontal;
    let wanted_eye_z = world.camera_look_z - f32::cos(yaw) * horizontal;
    world.camera_eye_x = world.camera_eye_x + (wanted_eye_x - world.camera_eye_x) * pos_mix;
    world.camera_eye_z = world.camera_eye_z + (wanted_eye_z - world.camera_eye_z) * pos_mix;
}

pub fn mario_pos_index_for(prev_stage: u32) -> u32 {
    let group = match crate::progression::shine_stage(prev_stage) {
        Some(value) => value as u32,
        None => return 0u32,
    };
    if group >= 2u32 && group <= 9u32 { return group - 1u32; }
    0u32
}

fn stage_mario_pos(rt: &crate::stage::StageRuntime, index: u32) -> Option<(f32, f32, f32, f32)> {
    if index == 0u32 || index > 8u32 || index > rt.mario_pos_count { return None; }
    let i = (index - 1u32) as usize;
    // Retail group 9 arrives via the default waitingStart path, which passes
    // yaw 0 even when the position table contains a heading.
    let yaw = if index == 8u32 {
        0.0f32
    } else {
        rt.mario_pos_yaw[i] * 0.0174532925f32
    };
    Some((rt.mario_pos_x[i], rt.mario_pos_y[i], rt.mario_pos_z[i], yaw))
}

fn platform_u(episode: u32, index: usize) -> f32 {
    if episode == 0 {
        if index == 0 {
            0.24
        } else if index == 1 {
            0.49
        } else if index == 2 {
            0.74
        } else {
            0.16
        }
    } else if episode == 1 {
        if index == 0 {
            0.22
        } else if index == 1 {
            0.47
        } else if index == 2 {
            0.70
        } else {
            0.14
        }
    } else if episode == 2 {
        if index == 0 {
            0.26
        } else if index == 1 {
            0.51
        } else if index == 2 {
            0.76
        } else {
            0.18
        }
    } else if episode == 3 {
        if index == 0 {
            0.23
        } else if index == 1 {
            0.48
        } else if index == 2 {
            0.72
        } else {
            0.15
        }
    } else if episode == 4 {
        if index == 0 {
            0.25
        } else if index == 1 {
            0.50
        } else if index == 2 {
            0.75
        } else {
            0.17
        }
    } else if episode == 5 {
        if index == 0 {
            0.21
        } else if index == 1 {
            0.46
        } else if index == 2 {
            0.69
        } else {
            0.13
        }
    } else if episode == 6 {
        if index == 0 {
            0.27
        } else if index == 1 {
            0.52
        } else if index == 2 {
            0.77
        } else {
            0.19
        }
    } else {
        if index == 0 {
            0.24
        } else if index == 1 {
            0.50
        } else if index == 2 {
            0.73
        } else {
            0.16
        }
    }
}

fn platform_span(episode: u32, index: usize) -> f32 {
    if episode == 0 {
        if index == 0 {
            0.12
        } else if index == 1 {
            0.11
        } else if index == 2 {
            0.10
        } else {
            0.09
        }
    } else if episode == 1 {
        if index == 0 {
            0.11
        } else if index == 1 {
            0.10
        } else if index == 2 {
            0.10
        } else {
            0.09
        }
    } else if episode == 2 {
        if index == 0 {
            0.12
        } else if index == 1 {
            0.12
        } else if index == 2 {
            0.09
        } else {
            0.08
        }
    } else if episode == 3 {
        if index == 0 {
            0.11
        } else if index == 1 {
            0.11
        } else if index == 2 {
            0.10
        } else {
            0.09
        }
    } else if episode == 4 {
        if index == 0 {
            0.12
        } else if index == 1 {
            0.10
        } else if index == 2 {
            0.11
        } else {
            0.08
        }
    } else if episode == 5 {
        if index == 0 {
            0.11
        } else if index == 1 {
            0.12
        } else if index == 2 {
            0.09
        } else {
            0.09
        }
    } else if episode == 6 {
        if index == 0 {
            0.13
        } else if index == 1 {
            0.10
        } else if index == 2 {
            0.10
        } else {
            0.08
        }
    } else {
        if index == 0 {
            0.12
        } else if index == 1 {
            0.11
        } else if index == 2 {
            0.10
        } else {
            0.09
        }
    }
}

fn platform_v(episode: u32, index: usize) -> f32 {
    if episode == 0 {
        if index == 0 {
            0.80
        } else if index == 1 {
            0.73
        } else if index == 2 {
            0.84
        } else {
            0.66
        }
    } else if episode == 1 {
        if index == 0 {
            0.81
        } else if index == 1 {
            0.74
        } else if index == 2 {
            0.83
        } else {
            0.67
        }
    } else if episode == 2 {
        if index == 0 {
            0.79
        } else if index == 1 {
            0.72
        } else if index == 2 {
            0.85
        } else {
            0.65
        }
    } else if episode == 3 {
        if index == 0 {
            0.80
        } else if index == 1 {
            0.71
        } else if index == 2 {
            0.84
        } else {
            0.66
        }
    } else if episode == 4 {
        if index == 0 {
            0.82
        } else if index == 1 {
            0.73
        } else if index == 2 {
            0.83
        } else {
            0.68
        }
    } else if episode == 5 {
        if index == 0 {
            0.78
        } else if index == 1 {
            0.72
        } else if index == 2 {
            0.85
        } else {
            0.64
        }
    } else if episode == 6 {
        if index == 0 {
            0.81
        } else if index == 1 {
            0.74
        } else if index == 2 {
            0.82
        } else {
            0.67
        }
    } else {
        if index == 0 {
            0.79
        } else if index == 1 {
            0.71
        } else if index == 2 {
            0.84
        } else {
            0.65
        }
    }
}

struct WorldEnemyState {
    enemy_param0: [u32; ENEMY_COUNT],
    enemy_param1: [u32; ENEMY_COUNT],
    enemy_actor: [u16; ENEMY_COUNT],
    enemy_disguise_geo: [u16; ENEMY_COUNT],
    enemy_reveal_geo: [u16; ENEMY_COUNT],
    enemy_phase: [f32; ENEMY_COUNT],
    enemy_ral_prev: [u16; ENEMY_COUNT],
    enemy_target_x: [f32; ENEMY_COUNT],
    enemy_target_y: [f32; ENEMY_COUNT],
    enemy_target_z: [f32; ENEMY_COUNT],
    enemy_zigzag_pitch: [f32; ENEMY_COUNT],
    enemy_ground_damp_speed: [f32; ENEMY_COUNT],
    enemy_visible: [bool; ENEMY_COUNT],
}

pub struct WorldKukkuBall {
    pub active: bool,
    pub owner: u16,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vy: f32,
    pub vz: f32,
}
impl Clone for WorldKukkuBall {
    fn clone(&self) -> WorldKukkuBall {
        WorldKukkuBall { active: self.active.clone(), owner: self.owner.clone(), x: self.x.clone(), y: self.y.clone(), z: self.z.clone(), vx: self.vx.clone(), vy: self.vy.clone(), vz: self.vz.clone() }
    }
}


pub struct WorldKukkuCounters {
    pub fired: u32,
    pub hits: u32,
    pub ground_kills: u32,
    pub stamps: u32,
    pub knockdowns: u32,
    pub flaps: u32,
    pub recoveries: u32,
    pub coins_dropped: u32,
    pub one_ups: u32,
    pub deaths: u32,
    pub ball_stamps: u32,
    pub death_stamps: u32,
    pub ball_stamp_radius: f32,
    pub death_stamp_radius: f32,
    pub water_feedbacks: u32,
    pub water_hits: u32,
    pub water_damage: u32,
    pub tramples: u32,
}

pub struct WorldKukkuState {
    pub params: crate::prm::KukkuParams,
    pub balls: Vec<WorldKukkuBall>,
    pub shoot_timer: [i32; ENEMY_COUNT],
    pub nerve: [u8; ENEMY_COUNT],
    pub nerve_time: [i32; ENEMY_COUNT],
    pub ignore_time: [i32; ENEMY_COUNT],
    pub spray_cooldown: [i32; ENEMY_COUNT],
    pub velocity_x: [f32; ENEMY_COUNT],
    pub velocity_y: [f32; ENEMY_COUNT],
    pub velocity_z: [f32; ENEMY_COUNT],
    pub dropped_coins: [u32; ENEMY_COUNT],
    pub drop_seed: [u32; ENEMY_COUNT],
    pub loose_active: [bool; COIN_COUNT],
    pub loose_vx: [f32; COIN_COUNT],
    pub loose_vy: [f32; COIN_COUNT],
    pub loose_vz: [f32; COIN_COUNT],
    pub loose_life: [f32; COIN_COUNT],
    pub loose_state_frames: [i32; COIN_COUNT],
    pub loose_owner: [u16; COIN_COUNT],
    pub loose_age: [i32; COIN_COUNT],
    pub loose_picked: [bool; COIN_COUNT],
    pub loose_grounded: [bool; COIN_COUNT],
    pub acc: f32,
    pub counters: WorldKukkuCounters,
}

pub struct WorldHamuState {
    pub params: crate::prm::HamuKuriParams,
    pub serial: crate::hamukuri::HamuKuriManagerState,
    pub serial_spawns: u32,
    pub last_spawn_x: f32,
    pub last_spawn_y: f32,
    pub last_spawn_z: f32,
    pub trample_spawns: u32,
    pub last_trample_x: f32,
    pub last_trample_y: f32,
    pub last_trample_z: f32,
    pub search_acquisitions: u32,
    pub last_search_target: u16,
    pub last_search_goal_x: f32,
    pub last_search_goal_y: f32,
    pub last_search_goal_z: f32,
}

pub struct WorldGessoShot {
    pub active: bool,
    pub owner: u16,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vy: f32,
    pub vz: f32,
    pub gravity: f32,
}
impl Clone for WorldGessoShot {
    fn clone(&self) -> WorldGessoShot {
        WorldGessoShot { active: self.active.clone(), owner: self.owner.clone(), x: self.x.clone(), y: self.y.clone(), z: self.z.clone(), vx: self.vx.clone(), vy: self.vy.clone(), vz: self.vz.clone(), gravity: self.gravity.clone() }
    }
}


pub struct WorldGessoCounters {
    pub freezes: u32,
    pub punches: u32,
    pub punch_hits: u32,
    pub pollution_shots: u32,
    pub pollution_hits: u32,
    pub water_knockbacks: u32,
    pub rolls: u32,
    pub turns: u32,
    pub falls: u32,
    pub deaths: u32,
    pub water_feedbacks: u32,
    pub water_hits: u32,
}

pub struct WorldGessoState {
    pub params: crate::prm::GessoParams,
    pub shots: Vec<WorldGessoShot>,
    pub body_state: [u8; ENEMY_COUNT],
    pub nerve: [u8; ENEMY_COUNT],
    pub nerve_time: [i32; ENEMY_COUNT],
    pub pollution_timer: [i32; ENEMY_COUNT],
    pub spray_cooldown: [i32; ENEMY_COUNT],
    pub attack_cooldown: [i32; ENEMY_COUNT],
    pub velocity_x: [f32; ENEMY_COUNT],
    pub velocity_y: [f32; ENEMY_COUNT],
    pub velocity_z: [f32; ENEMY_COUNT],
    pub right_side_up: [bool; ENEMY_COUNT],
    pub stay_flip: [bool; ENEMY_COUNT],
    pub body_scale: [f32; ENEMY_COUNT],
    pub anm_timing: crate::stage::GessoAnmTiming,
    pub anm_index: [u8; ENEMY_COUNT],
    pub anm_frame: [i32; ENEMY_COUNT],
    pub fall_phase: [u8; ENEMY_COUNT],
    pub fall_offset: [f32; ENEMY_COUNT],
    pub turn_angle: [f32; ENEMY_COUNT],
    pub punch_hit: [bool; ENEMY_COUNT],
    pub pending_shot_sound: [bool; ENEMY_COUNT],
    pub pending_hurt_sound: [bool; ENEMY_COUNT],
    pub pending_water_sound: [bool; ENEMY_COUNT],
    pub freeze_spray_pending: [bool; ENEMY_COUNT],
    pub acc: f32,
    pub counters: WorldGessoCounters,
}

pub struct WorldPakkunSeed {
    pub active: bool,
    pub owner: u16,
    pub state: u8,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vy: f32,
    pub vz: f32,
    pub rebirths: u32,
}
impl Clone for WorldPakkunSeed {
    fn clone(&self) -> WorldPakkunSeed {
        WorldPakkunSeed { active: self.active.clone(), owner: self.owner.clone(), state: self.state.clone(), x: self.x.clone(), y: self.y.clone(), z: self.z.clone(), vx: self.vx.clone(), vy: self.vy.clone(), vz: self.vz.clone(), rebirths: self.rebirths.clone() }
    }
}


pub struct WorldPakkunCounters {
    pub generates: u32,
    pub appears: u32,
    pub stays: u32,
    pub hides: u32,
    pub shoots: u32,
    pub seed_appears: u32,
    pub seed_sets: u32,
    pub seed_launches: u32,
    pub seed_grounds: u32,
    pub seed_bounces: u32,
    pub freezes: u32,
    pub water_feedbacks: u32,
    pub water_hits: u32,
    pub water_damage: u32,
    pub stomp_survives: u32,
    pub anm_set_cues: u32,
    pub anm_wait_cues: u32,
    pub anm_hide_cues: u32,
    pub anm_shoot_entries: u32,
    pub anm_shoot_in_cues: u32,
    pub anm_shoot_fire_cues: u32,
    pub anm_unk6_cues: u32,
    pub anm_unk4_cues: u32,
    pub anm_unk5_cues: u32,
    pub anm_crush_hide_cues: u32,
    pub anm_freeze_cycles: u32,
}

pub struct WorldPakkunState {
    pub params: crate::prm::PakkunParams,
    pub stay_params: crate::prm::PakkunParams,
    pub anm_timing: crate::stage::PakkunAnmTiming,
    pub stay_enemy: [bool; ENEMY_COUNT],
    pub seeds: Vec<WorldPakkunSeed>,
    pub nerve: [u8; ENEMY_COUNT],
    pub nerve_time: [i32; ENEMY_COUNT],
    pub seed_state: [u8; ENEMY_COUNT],
    pub spray_cooldown: [i32; ENEMY_COUNT],
    pub hide_timer: [i32; ENEMY_COUNT],
    pub force_shoot: [bool; ENEMY_COUNT],
    pub freeze_pending: [bool; ENEMY_COUNT],
    pub anm_index: [u8; ENEMY_COUNT],
    pub anm_frame: [i32; ENEMY_COUNT],
    pub acc: f32,
    pub counters: WorldPakkunCounters,
}

pub struct WorldTelesaCounters {
    pub finds: u32,
    pub escapes: u32,
    pub switches: u32,
    pub giveups: u32,
    pub resigns: u32,
    pub event_coins_dropped: u32,
    pub blue_coins_dropped: u32,
    pub red_coins_dropped: u32,
    pub gold_coins_dropped: u32,
}

pub struct WorldTelesaState {
    pub mode: [u8; ENEMY_COUNT],
    pub timer: [f32; ENEMY_COUNT],
    pub modoki_mode: [u8; ENEMY_COUNT],
    pub modoki_timer: [f32; ENEMY_COUNT],
    pub modoki_reset: [bool; ENEMY_COUNT],
    pub modoki_sound: [bool; ENEMY_COUNT],
    pub drop_done: [bool; ENEMY_COUNT],
    pub counters: WorldTelesaCounters,
}

pub struct WorldHiddenCoinCounters {
    pub reveals: u32,
    pub untouchable_blocks: u32,
    pub pickups: u32,
}

pub struct WorldHiddenCoinState {
    pub mode: [u8; COIN_COUNT],
    pub vx: [f32; COIN_COUNT],
    pub vy: [f32; COIN_COUNT],
    pub vz: [f32; COIN_COUNT],
    pub timer: [f32; COIN_COUNT],
    pub yaw: [f32; COIN_COUNT],
    pub speed: [f32; COIN_COUNT],
    pub y_speed: [f32; COIN_COUNT],
    pub duration: [f32; COIN_COUNT],
    // 0 = unclassified, 1 = water spray, 2 = hip-drop proxy (WoodBox).
    pub trigger: [u8; COIN_COUNT],
    pub frame: u32,
    pub untouchable: [u32; COIN_COUNT],
    pub counters: WorldHiddenCoinCounters,
}

pub struct WorldCoinItemCounters {
    pub untouchable_blocks: u32,
    pub disappearances: u32,
}

pub struct WorldCoinItemState {
    pub flags: [u32; COIN_COUNT],
    pub phase: [u8; COIN_COUNT],
    pub deadline: [u32; COIN_COUNT],
    pub counters: WorldCoinItemCounters,
}

struct WorldCore {
    player_x: f32,
    player_y: f32,
    velocity_x: f32,
    velocity_y: f32,
    camera_x: f32,
    camera_y: f32,
    level_width: f32,
    grounded: bool,
    coin_u: [f32; COIN_COUNT],
    coin_v: [f32; COIN_COUNT],
    cleared: u32,
    heart_u: [f32; HEART_COUNT],
    heart_v: [f32; HEART_COUNT],
    heart_cooldown: [f32; HEART_COUNT],
    spraying: bool,
    spray_held: bool,
    nozzle: u32,
    spray_state: u8,
    spray_timer: i32,
    trigger_pressure: f32,
    cycle_held: bool,
    hazard_x: f32,
    hazard_y: f32,
    hazard_health: f32,
    refill_x: f32,
    refill_y: f32,
    refill_active: bool,
    refill_cooldown: f32,
    projectile_x: f32,
    projectile_y: f32,
    projectile_vx: f32,
    projectile_vy: f32,
    projectile_active: bool,
    projectile_cooldown: f32,
    enemy_x: [f32; ENEMY_COUNT],
    enemy_dir: [f32; ENEMY_COUNT],
    enemy_health: [f32; ENEMY_COUNT],
    goal_active: bool,
    goal_x: f32,
    goal_y: f32,
    goal_z: f32,
    checkpoint: u32,
    hurt_flash: f32,
    visual_time: f32,
    celebrated: bool,
    ready: bool,
    jump_played: bool,
    jet_played: bool,
    mission_kind: u32,
    stage_loaded: u32,
    bmd_gpu_ready: u32,
    bmd_gpu_vertex: u64,
    bmd_gpu_index: u64,
    bmd_gpu_uniform: u64,
    bmd_gpu_index_count: u32,
    scene_view_cx: f32,
    scene_view_cy: f32,
    enemy_y: [f32; ENEMY_COUNT],
}

pub struct World {
    core: WorldCore,
    pub camera_look_x: f32,
    pub camera_look_y: f32,
    pub camera_look_z: f32,
    pub camera_eye_x: f32,
    pub camera_eye_z: f32,
    pub facing: i32,
    pub coin_taken: [bool; COIN_COUNT],
    pub collected: u32,
    pub mario_one_ups: u32,
    pub heart_active: [bool; HEART_COUNT],
    pub water: f32,
    pub hazard_active: bool,
    pub enemy_count: usize,
    pub enemy_active: [bool; ENEMY_COUNT],
    pub enemy_kind: [u8; ENEMY_COUNT],
    pub enemy_yaw: [f32; ENEMY_COUNT],
    pub enemy_base_yaw: [f32; ENEMY_COUNT],
    pub enemy_graph: [u16; ENEMY_COUNT],
    enemy_aux: WorldEnemyState,
    pub enemy_state: [u8; ENEMY_COUNT],
    pub enemy_march_speed: [f32; ENEMY_COUNT],
    pub enemy_fly_height: [f32; ENEMY_COUNT],
    pub enemy_fly_target: [f32; ENEMY_COUNT],
    pub enemy_bob_phase: [f32; ENEMY_COUNT],
    pub enemy_bob_amplitude: [f32; ENEMY_COUNT],
    pub enemy_bob_frequency: [f32; ENEMY_COUNT],
    pub enemy_bob_offset: [f32; ENEMY_COUNT],
    pub enemy_ral_graph: [u16; ENEMY_COUNT],
    pub enemy_ral_node: [u16; ENEMY_COUNT],
    pub enemy_turn_speed: [f32; ENEMY_COUNT],
    pub enemy_npc_mode: [u8; ENEMY_COUNT],
    pub enemy_npc_timer: [f32; ENEMY_COUNT],
    pub enemy_npc_frame_limit: [f32; ENEMY_COUNT],
    pub enemy_npc_target_speed: [f32; ENEMY_COUNT],
    pub enemy_fade_acc: [f32; ENEMY_COUNT],
    pub enemy_fade_timer: [f32; ENEMY_COUNT],
    pub enemy_fade_loop_timer: [f32; ENEMY_COUNT],
    pub enemy_fade_alpha: [f32; ENEMY_COUNT],
    pub enemy_fade_state: [u8; ENEMY_COUNT],
    pub enemy_telesa_type: [u8; ENEMY_COUNT],
    pub enemy_telesa_state: [u8; ENEMY_COUNT],
    pub enemy_attacker: [bool; ENEMY_COUNT],
    pub enemy_airborne: [bool; ENEMY_COUNT],
    pub enemy_ground_y: [f32; ENEMY_COUNT],
    pub enemy_velocity_x: [f32; ENEMY_COUNT],
    pub enemy_velocity_y: [f32; ENEMY_COUNT],
    pub enemy_velocity_z: [f32; ENEMY_COUNT],
    pub enemy_home_x: [f32; ENEMY_COUNT],
    pub enemy_home_y: [f32; ENEMY_COUNT],
    pub enemy_home_z: [f32; ENEMY_COUNT],
    pub switch_active: bool,
    pub checkpoint_x: f32,
    pub checkpoint_y: f32,
    pub checkpoint_z: f32,
    pub checkpoint_yaw: f32,
    pub mario_pos_index: u32,
    pub health: u32,
    pub hurt_cooldown: f32,
    pub complete: bool,
    pub last_time: u64,
    pub move_tick_count: u32,
    pub details: bool,
    pub episode: u32,
    pub stage: u32,
    pub scenario: u32,
    pub shine_event: u32,
    pub stage_rt: Option<crate::stage::StageRuntime>,
    pub script: crate::script_runtime::ScriptRuntime,
    pub script_talk_msg: u32,
    pub script_force_talk: u32,
    pub script_bgm_start: u32,
    pub script_bgm_stop: u32,
    pub script_se_ids: [u32; 4usize],
    pub script_se_count: u32,
    pub script_hide_npc: u32,
    pub script_red_coin_counter: u32,
    pub script_jet_balloon_mask: u32,
    pub script_jet_balloon_counts: [u32; crate::script_runtime::SCRIPT_JET_BALLOON_CAP],
    pub script_killed_shine_scene: u32,
    pub script_requested_stage: u32,
    pub script_requested_scenario: u32,
    pub telesa: crate::prm::TelesaParams,
    pub telesa_ai: WorldTelesaState,
    pub npc_prm: crate::prm::NpcParams,
    pub kukku_state: WorldKukkuState,
    pub hamu_state: WorldHamuState,
    pub gesso_state: WorldGessoState,
    pub pollution_degree: u32,
    pub pollution_clean_cooldown: u32,
    pub pakkun_state: WorldPakkunState,
    pub player_prm: crate::prm::PlayerParams,
    pub slip_prm: crate::prm::SlipParams,
    pub slip_kind: u32,
    pub camera_prm: crate::prm::CameraParams,
    pub camera_start_ratio_valid: u32,
    pub camera_start_ratio: f32,
    pub camera_start_yaw_valid: u32,
    pub camera_start_yaw: f32,
    pub real_mode: u32,
    pub real_x: f32,
    pub real_y: f32,
    pub real_z: f32,
    pub real_vy: f32,
    pub real_yaw: f32,
    pub real_flags: u32,
    pub bmd_draw_ok: u32,
    pub scene_wired: u32,
    pub scene_coin_count: u32,
    pub scene_hidden_coin_count: u32,
    pub scene_enemy_count: u32,
    pub scene_goal_count: u32,
    pub scene_view_sc: f32,
    pub coin_world_x: [f32; COIN_COUNT],
    pub coin_world_y: [f32; COIN_COUNT],
    pub coin_world_z: [f32; COIN_COUNT],
    pub coin_scale_x: [f32; COIN_COUNT],
    pub coin_scale_y: [f32; COIN_COUNT],
    pub coin_scale_z: [f32; COIN_COUNT],
    pub coin_kind: [u8; COIN_COUNT],
    pub coin_event: [u32; COIN_COUNT],
    pub hidden_aux: WorldHiddenCoinState,
    pub coin_item: WorldCoinItemState,
    pub gold_coin_count: u32,
    pub red_coin_count: u32,
    // Bounded mirror of the retail TRedCoinSwitch scene state. The first
    // timer is the parsed lifetime; the per-slot timers are the same values
    // and countdown holds the armed lifetime after activation.
    pub red_coin_switch_count: u32,
    pub red_coin_switch_x: [f32; RED_COIN_SWITCH_SLOTS],
    pub red_coin_switch_y: [f32; RED_COIN_SWITCH_SLOTS],
    pub red_coin_switch_z: [f32; RED_COIN_SWITCH_SLOTS],
    pub red_coin_switch_timer: u32,
    pub red_coin_switch_timers: [u32; RED_COIN_SWITCH_SLOTS],
    pub red_coin_switch_pressed: bool,
    pub red_coin_switch_pressed_flags: [bool; RED_COIN_SWITCH_SLOTS],
    pub red_coin_switch_hidden: bool,
    pub red_coin_switch_hidden_flags: [bool; RED_COIN_SWITCH_SLOTS],
    pub red_coin_switch_activated: bool,
    pub red_coin_switch_activated_flags: [bool; RED_COIN_SWITCH_SLOTS],
    pub red_coin_switch_spawned: bool,
    pub red_coin_switch_spawned_flags: [bool; RED_COIN_SWITCH_SLOTS],
    pub red_coin_switch_spawned_count: u32,
    pub red_coin_switch_spawned_counts: [u32; RED_COIN_SWITCH_SLOTS],
    pub red_coin_switch_countdown: u32,
    pub red_coin_switch_event_ids: [u16; RED_COIN_SWITCH_SLOTS],
    pub red_coin_switch_pressed_flag: u32,
    pub red_coin_switch_system_flag: u32,
    pub coin_record: [u32; 9usize],
    pub blue_coin_flags: [u64; 8usize],
    pub shine_flags: u128,
    pub hundred_coin_shine_event: u32,
    pub hundred_coin_shine_ready: u32,
    pub hundred_coin_shine_x: f32,
    pub hundred_coin_shine_y: f32,
    pub hundred_coin_shine_z: f32,
    pub enemy_world_x: [f32; ENEMY_COUNT],
    pub enemy_world_y: [f32; ENEMY_COUNT],
    pub enemy_world_z: [f32; ENEMY_COUNT],
    pub enemy_scene: [bool; ENEMY_COUNT],
    pub goal_world_x: f32,
    pub goal_world_y: f32,
    pub goal_world_z: f32,
}

impl World {
    pub fn particle_level_width(&self) -> f32 { self.core.level_width }
    pub fn red_coin_switch_count(&self) -> u32 { self.red_coin_switch_count }
    pub fn red_coin_switch_timer(&self) -> u32 { self.red_coin_switch_timer }
    pub fn red_coin_switch_pressed(&self) -> bool { self.red_coin_switch_pressed }
    pub fn red_coin_switch_activated(&self) -> bool { self.red_coin_switch_activated }
    pub fn red_coin_switch_spawned(&self) -> bool { self.red_coin_switch_spawned }
    pub fn red_coin_switch_spawned_count(&self) -> u32 { self.red_coin_switch_spawned_count }
    pub fn red_coin_switch_hidden(&self) -> bool { self.red_coin_switch_hidden }
    pub fn red_coin_switch_countdown(&self) -> u32 { self.red_coin_switch_countdown }
    pub fn red_coin_switch_position(&self, index: usize) -> Option<(f32, f32, f32)> {
        if index >= RED_COIN_SWITCH_SLOTS || index >= self.red_coin_switch_count as usize {
            return None;
        }
        Some((self.red_coin_switch_x[index], self.red_coin_switch_y[index], self.red_coin_switch_z[index]))
    }
    pub fn red_coin_switch_event_id(&self, index: usize) -> u16 {
        if index >= RED_COIN_SWITCH_SLOTS || index >= self.red_coin_switch_count as usize {
            return 0xffffu16;
        }
        self.red_coin_switch_event_ids[index]
    }
    pub fn red_coin_switch_pressed_flag(&self) -> u32 { self.red_coin_switch_pressed_flag }
    // Scripts call getSystemFlag(393216) and compare with >= 8, so expose the
    // count itself rather than a boolean once the eighth coin is collected.
    pub fn red_coin_eight_flag(&self) -> u32 { self.red_coin_switch_system_flag }
    pub fn msf_red_coin_count(&self) -> u32 { MSF_RED_COIN_COUNT }
    pub fn msf_red_coin_switch_pressed(&self) -> u32 { MSF_RED_COIN_SWITCH_PRESSED }
}

fn init_scene_enemy_arrays(world: &mut World) {
    let mut index: usize = 0usize;
    while index < ENEMY_COUNT {
        world.enemy_kind[index] = 0u8;
        world.enemy_yaw[index] = 0.0f32;
        world.enemy_base_yaw[index] = 0.0f32;
        world.enemy_graph[index] = 0u16;
        world.enemy_aux.enemy_param0[index] = 0u32;
        world.enemy_aux.enemy_param1[index] = 0u32;
        world.enemy_aux.enemy_actor[index] = 0xffffu16;
        world.enemy_aux.enemy_disguise_geo[index] = 0xffffu16;
        world.enemy_aux.enemy_reveal_geo[index] = 0xffffu16;
        world.enemy_state[index] = 0u8;
        world.enemy_aux.enemy_phase[index] = 0.0f32;
        world.enemy_march_speed[index] = 0.0f32;
        world.enemy_fly_height[index] = 0.0f32;
        world.enemy_fly_target[index] = 0.0f32;
        world.enemy_bob_phase[index] = 0.0f32;
        world.enemy_bob_amplitude[index] = 0.0f32;
        world.enemy_bob_frequency[index] = 1.0f32;
        world.enemy_bob_offset[index] = 0.0f32;
        world.enemy_ral_graph[index] = 0xffffu16;
        world.enemy_ral_node[index] = 0xffffu16;
        world.enemy_aux.enemy_ral_prev[index] = 0xffffu16;
        world.enemy_aux.enemy_target_x[index] = 0.0f32;
        world.enemy_aux.enemy_target_y[index] = 0.0f32;
        world.enemy_aux.enemy_target_z[index] = 0.0f32;
        world.enemy_aux.enemy_zigzag_pitch[index] = 0.0f32;
        world.enemy_turn_speed[index] = 0.0f32;
        world.enemy_npc_mode[index] = 0u8;
        world.enemy_npc_timer[index] = 0.0f32;
        world.enemy_npc_frame_limit[index] = 1.0f32;
        world.enemy_npc_target_speed[index] = 0.0f32;
        world.enemy_fade_acc[index] = 0.0f32;
        world.enemy_fade_timer[index] = 0.0f32;
        world.enemy_fade_loop_timer[index] = 0.0f32;
        world.enemy_fade_alpha[index] = 0.0f32;
        world.enemy_fade_state[index] = 0u8;
        world.enemy_telesa_type[index] = 0u8;
        world.enemy_telesa_state[index] = 0u8;
        world.telesa_ai.mode[index] = 0u8;
        world.telesa_ai.timer[index] = 0.0f32;
        world.telesa_ai.modoki_mode[index] = TELESA_MODOKI_DISGUISED;
        world.telesa_ai.modoki_timer[index] = 0.0f32;
        world.telesa_ai.modoki_reset[index] = false;
        world.telesa_ai.modoki_sound[index] = false;
        world.telesa_ai.drop_done[index] = false;
        world.kukku_state.shoot_timer[index] = 0i32;
        world.kukku_state.nerve[index] = KUKKU_NERVE_WANDER;
        world.kukku_state.nerve_time[index] = 0i32;
        world.kukku_state.ignore_time[index] = 0i32;
        world.kukku_state.spray_cooldown[index] = 0i32;
        world.kukku_state.velocity_x[index] = 0.0f32;
        world.kukku_state.velocity_y[index] = 0.0f32;
        world.kukku_state.velocity_z[index] = 0.0f32;
        world.kukku_state.dropped_coins[index] = 0u32;
        world.kukku_state.drop_seed[index] = (index as u32 + 1u32).wrapping_mul(0x9e3779b9u32);
        world.pakkun_state.freeze_pending[index] = false;
        world.pakkun_state.anm_index[index] = PAKKUN_ANM_WAIT;
        world.pakkun_state.anm_frame[index] = 0i32;
        world.gesso_state.body_state[index] = GESSO_STATE_CHILL;
        world.gesso_state.nerve[index] = GESSO_NERVE_WANDER;
        world.gesso_state.nerve_time[index] = 0i32;
        world.gesso_state.pollution_timer[index] = 0i32;
        world.gesso_state.spray_cooldown[index] = 0i32;
        world.gesso_state.attack_cooldown[index] = 0i32;
        world.gesso_state.velocity_x[index] = 0.0f32;
        world.gesso_state.velocity_y[index] = 0.0f32;
        world.gesso_state.velocity_z[index] = 0.0f32;
        world.gesso_state.right_side_up[index] = true;
        world.gesso_state.stay_flip[index] = false;
        world.gesso_state.body_scale[index] = gesso_body_scale(world.gesso_state.params, index);
        world.gesso_state.anm_index[index] = GESSO_ANM_WAIT;
        world.gesso_state.anm_frame[index] = 0i32;
        world.gesso_state.fall_phase[index] = GESSO_FALL_PHASE_START;
        world.gesso_state.fall_offset[index] = 0.0f32;
        world.gesso_state.turn_angle[index] = 0.0f32;
        world.gesso_state.punch_hit[index] = false;
        world.gesso_state.pending_shot_sound[index] = false;
        world.gesso_state.pending_hurt_sound[index] = false;
        world.gesso_state.pending_water_sound[index] = false;
        world.gesso_state.freeze_spray_pending[index] = false;
        world.pakkun_state.nerve[index] = PAKKUN_NERVE_GENERATE;
        world.pakkun_state.nerve_time[index] = 0i32;
        world.pakkun_state.seed_state[index] = PAKKUN_SEED_HIDE;
        world.pakkun_state.spray_cooldown[index] = 0i32;
        world.pakkun_state.hide_timer[index] = 0i32;
        world.pakkun_state.force_shoot[index] = false;
        world.enemy_attacker[index] = false;
        world.enemy_airborne[index] = false;
        world.enemy_ground_y[index] = 0.0f32;
        world.enemy_aux.enemy_ground_damp_speed[index] = 0.0f32;
        world.enemy_velocity_x[index] = 0.0f32;
        world.enemy_velocity_y[index] = 0.0f32;
        world.enemy_velocity_z[index] = 0.0f32;
        world.enemy_aux.enemy_visible[index] = true;
        world.enemy_scene[index] = false;
        world.enemy_home_x[index] = 0.0f32;
        world.enemy_home_y[index] = 0.0f32;
        world.enemy_home_z[index] = 0.0f32;
        index += 1usize;
    }
    let mut coin_index: usize = 0usize;
    while coin_index < COIN_COUNT {
        world.kukku_state.loose_active[coin_index] = false;
        world.kukku_state.loose_vx[coin_index] = 0.0f32;
        world.kukku_state.loose_vy[coin_index] = 0.0f32;
        world.kukku_state.loose_vz[coin_index] = 0.0f32;
        world.kukku_state.loose_life[coin_index] = 0.0f32;
        world.kukku_state.loose_owner[coin_index] = 0xffffu16;
        coin_index += 1usize;
    }
}

fn gesso_health_from_prm(hit_points: f32) -> f32 {
    if hit_points > 0.0f32 { hit_points } else { 1.0f32 }
}

fn pakkun_health_from_prm(hit_points: f32) -> f32 {
    if hit_points > 0.0f32 { hit_points } else { 1.0f32 }
}

pub fn scene_enemy_health(kind: u8, hit_points: f32) -> f32 {
    if kind == 9u8 { return 1.0f32; }
    if kind == 11u8 { return gesso_health_from_prm(hit_points); }
    if kind == 12u8 { return pakkun_health_from_prm(hit_points); }
    if scene_is_telesa_kind(kind) {
        if hit_points > 0.0f32 { return hit_points; }
        return 1.0f32;
    }
    100.0f32
}

pub fn kukku_health(world: &World, index: usize) -> f32 {
    if index >= ENEMY_COUNT { return 0.0f32; }
    world.core.enemy_health[index]
}

pub fn kukku_set_health(world: &mut World, index: usize, value: f32) {
    if index < ENEMY_COUNT { world.core.enemy_health[index] = value; }
}

pub fn kukku_clear_total(world: &World) -> u32 {
    world.core.cleared
}

fn scene_enemy_speed(kind: u8, graph: u16) -> f32 {
    if kind >= 5u8 && kind <= 7u8 { return 18.0f32; }
    if kind == 3u8 { return 24.0f32; }
    if kind >= 13u8 { return 84.0f32; }
    48.0f32 + (graph % 8u16) as f32 * 6.0f32
}

fn scene_enemy_radius(kind: u8) -> f32 {
    if kind >= 13u8 { return 120.0f32; }
    if kind >= 5u8 && kind <= 7u8 { return 48.0f32; }
    80.0f32
}

fn world_coin_limit(world: &World) -> usize {
    if world.scene_wired != 0u32 { COIN_COUNT } else { SYNTHETIC_COIN_COUNT }
}

const HIDDEN_COIN_WAITING: u8 = 1u8;
const HIDDEN_COIN_ACTIVE: u8 = 2u8;
const HIDDEN_COIN_EXPIRED: u8 = 3u8;
const HIDDEN_COIN_UNTOUCHABLE_FRAMES: u32 = 120u32;
const HIDDEN_COIN_DEFAULT_TIMER_FRAMES: u32 = 1200u32;
const HIDDEN_TRIGGER_UNCLASSIFIED: u8 = 0u8;
const HIDDEN_TRIGGER_SPRAY: u8 = 1u8;
const HIDDEN_TRIGGER_HIP_DROP: u8 = 2u8;
const HIDDEN_BREAK_CONTACT_XZ: f32 = 72.0f32;
const HIDDEN_BREAK_CONTACT_Y: f32 = 96.0f32;
const COIN_DEFAULT_DISAPPEAR_FRAMES: u32 = 480u32;
const COIN_RED_SFX: u32 = 0x4846u32;
const HIDDEN_COIN_SETTLED_FLAG: u32 = 0x80000000u32;
const HIDDEN_COIN_DISAPPEARING_FLAG: u32 = 0x40000000u32;
const HIDDEN_COIN_DEADLINE_MASK: u32 = 0x3fffffffu32;
const COIN_ITEM_FLAG_DISAPPEARING: u32 = 0x00040000u32;
const COIN_ITEM_FLAG_RESPAWNING: u32 = 0x00080000u32;
const COIN_ITEM_FLAG_UNK10000000: u32 = 0x10000000u32;
const COIN_ITEM_UNTOUCHABLE_FRAMES: u32 = 120u32;
const COIN_ITEM_PHASE_NONE: u8 = 0u8;
const COIN_ITEM_PHASE_UNTOUCHABLE: u8 = 1u8;
const COIN_ITEM_PHASE_DISAPPEARING: u8 = 2u8;
const COIN_ITEM_PHASE_DEAD: u8 = 3u8;
const COIN_ITEM_PHASE_PERSISTENT: u8 = 4u8;

fn hidden_coin_disappear_frames(world: &World, index: usize) -> u32 {
    let frames = world.hidden_aux.duration[index] as u32;
    if frames == 0u32 { COIN_DEFAULT_DISAPPEAR_FRAMES } else { frames }
}

fn hidden_coin_deadline(world: &World, index: usize) -> u32 {
    world.hidden_aux.untouchable[index] & HIDDEN_COIN_DEADLINE_MASK
}

fn hidden_coin_settle(world: &mut World, index: usize) {
    if index >= COIN_COUNT { return; }
    world.hidden_aux.untouchable[index] = world.hidden_aux.untouchable[index]
        | HIDDEN_COIN_SETTLED_FLAG;
}

fn hidden_coin_expire(world: &mut World, index: usize, rearm: bool) {
    if index >= COIN_COUNT { return; }
    world.hidden_aux.mode[index] = if rearm {
        HIDDEN_COIN_WAITING
    } else {
        HIDDEN_COIN_EXPIRED
    };
    world.hidden_aux.timer[index] = 0.0f32;
    world.hidden_aux.untouchable[index] = 0u32;
    world.hidden_aux.vx[index] = 0.0f32;
    world.hidden_aux.vy[index] = 0.0f32;
    world.hidden_aux.vz[index] = 0.0f32;
    world.coin_world_y[index] = world.coin_world_y[index] - 50.0f32;
}

fn hidden_coin_tick_lifetime(world: &mut World, index: usize) {
    if index >= COIN_COUNT { return; }
    if world.coin_taken[index] { return; }
    if world.hidden_aux.mode[index] != HIDDEN_COIN_ACTIVE { return; }
    let state = world.hidden_aux.untouchable[index];
    let settled = (state & HIDDEN_COIN_SETTLED_FLAG) != 0u32;
    let disappearing = (state & HIDDEN_COIN_DISAPPEARING_FLAG) != 0u32;
    let deadline = state & HIDDEN_COIN_DEADLINE_MASK;
    if !disappearing {
        if world.hidden_aux.frame < deadline {
            let timer = world.hidden_aux.timer[index];
            if timer > 0.0f32 { world.hidden_aux.timer[index] = timer - 1.0f32; }
            return;
        }
        let frames = hidden_coin_disappear_frames(world, index);
        world.hidden_aux.timer[index] = frames as f32;
        world.hidden_aux.untouchable[index] = state | HIDDEN_COIN_DISAPPEARING_FLAG;
        if settled { return; }
        let moving_timer = frames.saturating_sub(1u32);
        world.hidden_aux.timer[index] = moving_timer as f32;
        if moving_timer == 0u32 { hidden_coin_expire(world, index, true); }
        return;
    }
    let timer = world.hidden_aux.timer[index];
    if timer <= 0.0f32 {
        hidden_coin_expire(world, index, true);
        return;
    }
    let timer = timer - 1.0f32;
    world.hidden_aux.timer[index] = timer;
    if timer <= 0.0f32 && !settled { hidden_coin_expire(world, index, true); }
}

fn reveal_hidden_coin(world: &mut World, index: usize) {
    if index >= COIN_COUNT { return; }
    world.hidden_aux.mode[index] = HIDDEN_COIN_ACTIVE;
    world.coin_world_y[index] = world.coin_world_y[index] + 50.0f32;
    let yaw_c = f32::cos(world.hidden_aux.yaw[index]);
    let yaw_s = f32::sin(world.hidden_aux.yaw[index]);
    let speed = world.hidden_aux.speed[index];
    world.hidden_aux.vx[index] = yaw_s * speed;
    world.hidden_aux.vy[index] = world.hidden_aux.y_speed[index];
    world.hidden_aux.vz[index] = yaw_c * speed;
    world.hidden_aux.timer[index] = HIDDEN_COIN_UNTOUCHABLE_FRAMES as f32;
    world.hidden_aux.untouchable[index] = world.hidden_aux.frame
        .saturating_add(HIDDEN_COIN_UNTOUCHABLE_FRAMES)
        & HIDDEN_COIN_DEADLINE_MASK;
    world.hidden_aux.counters.reveals = world.hidden_aux.counters.reveals.saturating_add(1u32);
}

fn hidden_object_scale(value: f32) -> f32 {
    if value > 0.0f32 { value } else { 1.0f32 }
}
fn hidden_coin_reveal_hit(world: &World, index: usize, spray_range: f32, yaw_s: f32, yaw_c: f32) -> bool {
    let scale_x = hidden_object_scale(world.coin_scale_x[index]);
    let scale_y = hidden_object_scale(world.coin_scale_y[index]);
    let scale_z = hidden_object_scale(world.coin_scale_z[index]);
    let horizontal_scale = if scale_x > scale_z { scale_x } else { scale_z };
    let target_radius = HIDE_DAMAGE_RADIUS * horizontal_scale;
    let target_height = HIDE_DAMAGE_HEIGHT * scale_y;
    let radius_sum = WATER_ATTACK_RADIUS + target_radius;
    let dx = world.coin_world_x[index] - world.real_x;
    let dz = world.coin_world_z[index] - world.real_z;
    let forward = dx * yaw_s + dz * yaw_c;
    if forward < -radius_sum { return false; }
    let travel = if forward < 0.0f32 {
        0.0f32
    } else if forward > spray_range {
        spray_range
    } else {
        forward
    };
    let particle_x = world.real_x + yaw_s * travel;
    let particle_z = world.real_z + yaw_c * travel;
    let particle_y = world.real_y;
    let hit_x = world.coin_world_x[index] - particle_x;
    let hit_z = world.coin_world_z[index] - particle_z;
    if hit_x * hit_x + hit_z * hit_z >= radius_sum * radius_sum { return false; }
    let coin_y = world.coin_world_y[index];
    particle_y <= coin_y + target_height && particle_y + WATER_ATTACK_HEIGHT >= coin_y
}
fn update_hidden_coins(world: &mut World, spray_range: f32, step: f32) {
    let start = world.scene_coin_count as usize;
    let limit = start + world.scene_hidden_coin_count as usize;
    let yaw_c = f32::cos(world.real_yaw);
    let yaw_s = f32::sin(world.real_yaw);
    let mut index = start;
    while index < limit && index < COIN_COUNT {
        let mode = world.hidden_aux.mode[index];
        if mode == HIDDEN_COIN_WAITING && world.core.spraying && world.real_mode != 0u32 {
            if hidden_coin_reveal_hit(world, index, spray_range, yaw_s, yaw_c) {
                reveal_hidden_coin(world, index);
            }
        } else if mode == HIDDEN_COIN_ACTIVE {
            world.hidden_aux.vy[index] = world.hidden_aux.vy[index]
                - prm_real_gravity(world.player_prm) * step;
            world.coin_world_x[index] = world.coin_world_x[index]
                + world.hidden_aux.vx[index] * step;
            world.coin_world_y[index] = world.coin_world_y[index]
                + world.hidden_aux.vy[index] * step;
            world.coin_world_z[index] = world.coin_world_z[index]
                + world.hidden_aux.vz[index] * step;
            if world.hidden_aux.vy[index] <= 0.0f32 {
                hidden_coin_settle(world, index);
            }
            hidden_coin_tick_lifetime(world, index);
        }
        index += 1usize;
    }
}

pub(crate) fn update_woodbox_hidden_coins(
    world: &mut World,
    grounded: bool,
    was_grounded: bool,
    landing_vy: f32,
    before_y: f32,
) {
    if world.real_mode == 0u32 || world.scene_wired == 0u32
        || !grounded || was_grounded || landing_vy >= 0.0f32
    {
        return;
    }
    let start = world.scene_coin_count as usize;
    let limit = start + world.scene_hidden_coin_count as usize;
    let px = world.real_x;
    let py = world.real_y;
    let pz = world.real_z;
    let mut index = start;
    while index < limit && index < COIN_COUNT {
        if world.hidden_aux.trigger[index] == HIDDEN_TRIGGER_HIP_DROP
            && world.hidden_aux.mode[index] == HIDDEN_COIN_WAITING
        {
            let hx = world.coin_world_x[index];
            let hy = world.coin_world_y[index];
            let hz = world.coin_world_z[index];
            let dx = if px > hx { px - hx } else { hx - px };
            let dy = if py > hy { py - hy } else { hy - py };
            let dz = if pz > hz { pz - hz } else { hz - pz };
            if before_y >= hy && dx < HIDDEN_BREAK_CONTACT_XZ
                && dz < HIDDEN_BREAK_CONTACT_XZ && dy < HIDDEN_BREAK_CONTACT_Y
            {
                reveal_hidden_coin(world, index);
            }
        }
        index += 1usize;
    }
}

fn advance_hidden_coin_frames(world: &mut World, step: f32) {
    if step <= 0.0f32 { return; }
    world.hidden_aux.frame = world.hidden_aux.frame.wrapping_add(1u32);
}

fn blue_coin_index(world: &World, event_id: u32) -> u32 {
    crate::progression::blue_coin_flag_index(world.stage, event_id)
}

fn blue_coin_word(world: &World, event_id: u32) -> usize {
    (blue_coin_index(world, event_id) / 64u32) as usize
}

fn blue_coin_mask(world: &World, event_id: u32) -> u64 {
    1u64 << (blue_coin_index(world, event_id) & 63u32)
}

fn blue_coin_collected(world: &World, event_id: u32) -> bool {
    let index = blue_coin_index(world, event_id);
    if index >= 512u32 { return false; }
    let word = blue_coin_word(world, event_id);
    (world.blue_coin_flags[word] & blue_coin_mask(world, event_id)) != 0u64
}

fn collect_blue_coin(world: &mut World, event_id: u32) {
    let index = blue_coin_index(world, event_id);
    if index >= 512u32 { return; }
    let word = blue_coin_word(world, event_id);
    world.blue_coin_flags[word] = world.blue_coin_flags[word] | blue_coin_mask(world, event_id);
}

fn coin_restore_health(world: &mut World, heal_amount: u32) {
    let healed = world.health.saturating_add(heal_amount);
    world.health = if healed > MAX_HEALTH { MAX_HEALTH } else { healed };
}

// The retail EventWatcher builtin spawns eight pooled red coins, starts the HUD
// timer and (optionally) a demo camera when the switch is hit. Those parts are
// intentionally deferred here: they require pooled actor reuse, font/HUD and
// renderer support. This increment only makes the switch identity/timer and
// activation state faithful, and exposes the 393216 system flag that scripts
// read once eight red coins have been collected.
fn update_red_coin_eight_flag(world: &mut World) {
    if world.red_coin_count >= 8u32 {
        world.red_coin_switch_system_flag = world.red_coin_count;
    } else {
        world.red_coin_switch_system_flag = 0u32;
    }
}

fn sync_red_coin_switch_aggregates(world: &mut World) {
    let mut pressed = false;
    let mut hidden = false;
    let mut activated = false;
    let mut spawned = false;
    let mut spawned_count = 0u32;
    let mut si: usize = 0usize;
    while si < RED_COIN_SWITCH_SLOTS {
        pressed = pressed || world.red_coin_switch_pressed_flags[si];
        hidden = hidden || world.red_coin_switch_hidden_flags[si];
        activated = activated || world.red_coin_switch_activated_flags[si];
        spawned = spawned || world.red_coin_switch_spawned_flags[si];
        spawned_count = spawned_count.saturating_add(world.red_coin_switch_spawned_counts[si]);
        si += 1usize;
    }
    world.red_coin_switch_pressed = pressed;
    world.red_coin_switch_hidden = hidden;
    world.red_coin_switch_activated = activated;
    world.red_coin_switch_spawned = spawned;
    world.red_coin_switch_spawned_count = spawned_count;
    world.red_coin_switch_pressed_flag = if pressed { MSF_RED_COIN_SWITCH_PRESSED } else { 0u32 };
}

// controls::Actions does not expose the retail hip-drop button and the map
// collision layer does not surface HIT_MESSAGE_HIP_DROP, so a descending
// landing from above the switch is the closest source-side proxy. The retail
// timer/pressed/activated and eight-coin spawn state is armed here; pooled
// actor reuse, HUD time and the demo camera remain deferred as noted above.
fn update_red_coin_switch(world: &mut World, sfx: &mut crate::sound::Sfx,
                          was_grounded: bool, landing_vy: f32, before_y: f32) {
    if world.red_coin_switch_countdown > 0u32 {
        world.red_coin_switch_countdown = world.red_coin_switch_countdown.saturating_sub(1u32);
    }
    update_red_coin_eight_flag(world);
    if world.real_mode == 0u32 || world.scene_wired == 0u32
        || world.red_coin_switch_count == 0u32 || !world.core.grounded || was_grounded
        || landing_vy >= 0.0f32
    {
        sync_red_coin_switch_aggregates(world);
        return;
    }
    let px = world.real_x;
    let py = world.real_y;
    let pz = world.real_z;
    let mut si: usize = 0usize;
    while si < RED_COIN_SWITCH_SLOTS && si < world.red_coin_switch_count as usize {
        if !world.red_coin_switch_activated_flags[si] && !world.red_coin_switch_hidden_flags[si] {
            let sx = world.red_coin_switch_x[si];
            let sy = world.red_coin_switch_y[si];
            let sz = world.red_coin_switch_z[si];
            let dx = if px > sx { px - sx } else { sx - px };
            let dy = if py > sy { py - sy } else { sy - py };
            let dz = if pz > sz { pz - sz } else { sz - pz };
            if before_y >= sy && dx < RED_COIN_SWITCH_CONTACT_XZ
                && dz < RED_COIN_SWITCH_CONTACT_XZ && dy < RED_COIN_SWITCH_CONTACT_Y
            {
                let armed = world.red_coin_switch_timers[si];
                world.red_coin_switch_pressed_flags[si] = true;
                world.red_coin_switch_hidden_flags[si] = false;
                world.red_coin_switch_activated_flags[si] = true;
                world.red_coin_switch_spawned_flags[si] = true;
                world.red_coin_switch_spawned_counts[si] = RED_COIN_SWITCH_SPAWN_COUNT;
                world.red_coin_switch_timer = armed;
                world.red_coin_switch_countdown = armed;
                if let Some(rt) = world.stage_rt.as_mut() {
                    let _ = crate::stage::red_coin_switch_press(rt, si);
                }
                crate::sound::stomp_at(sfx, 0.0f32);
                break;
            }
        }
        si += 1usize;
    }
    sync_red_coin_switch_aggregates(world);
}

fn take_coin_at(
    world: &mut World,
    particles: &mut crate::particle::ParticleSystem,
    sfx: &mut crate::sound::Sfx,
    coin_index: usize,
    coin_x: f32,
    coin_y: f32,
    coin_z: f32,
) {
    if coin_index >= COIN_COUNT || world.coin_taken[coin_index] { return; }
    if coin_item_blocks_pickup(world, coin_index) { return; }
    if world.hidden_aux.mode[coin_index] == HIDDEN_COIN_ACTIVE
        && world.hidden_aux.frame < hidden_coin_deadline(world, coin_index)
    {
        world.hidden_aux.counters.untouchable_blocks =
            world.hidden_aux.counters.untouchable_blocks.saturating_add(1u32);
        return;
    }
    let kind = world.coin_kind[coin_index];
    if kind == COIN_KIND_ONEUP {
        world.coin_taken[coin_index] = true;
        world.health = MAX_HEALTH;
        world.water = WATER_MAX;
        crate::sound::one_up_at(sfx, world_sfx_distance(world, coin_x, coin_y, coin_z));
        return;
    }
    if world.real_mode != 0u32 {
        particles.emit_coin(world.real_x, world.real_y, world.real_z);
    } else {
        particles.emit_coin_screen(coin_x, coin_y, coin_z);
    }
    world.coin_taken[coin_index] = true;
    if world.hidden_aux.mode[coin_index] == HIDDEN_COIN_ACTIVE {
        world.hidden_aux.counters.pickups = world.hidden_aux.counters.pickups.saturating_add(1u32);
        world.hidden_aux.mode[coin_index] = HIDDEN_COIN_EXPIRED;
    }
    world.collected += 1u32;
    if world.real_mode != 0u32 {
        if let Some(rt) = world.stage_rt.as_mut() {
            rt.scene_coin_pickups = rt.scene_coin_pickups.saturating_add(1u32);
        }
    }
    if kind == COIN_KIND_BLUE {
        let event_id = world.coin_event[coin_index];
        if blue_coin_collected(world, event_id) { return; }
        collect_blue_coin(world, event_id);
        coin_restore_health(world, 2u32);
        crate::sound::coin_at(sfx, world_sfx_distance(world, coin_x, coin_y, coin_z));
        return;
    }
    if kind == COIN_KIND_RED {
        world.red_coin_count = world.red_coin_count + 1u32;
        update_red_coin_eight_flag(world);
        coin_restore_health(world, 2u32);
        crate::sound::sfx_trigger_at(
            sfx,
            COIN_RED_SFX,
            world_sfx_distance(world, coin_x, coin_y, coin_z),
        );
        return;
    }
    world.gold_coin_count = world.gold_coin_count + 1u32;
    let group = match crate::progression::shine_stage(world.stage) {
        Some(value) => value as usize,
        None => 0usize,
    };
    if group < 9usize && world.coin_record[group] < world.gold_coin_count {
        world.coin_record[group] = world.gold_coin_count;
    }
    coin_restore_health(world, 1u32);
    crate::sound::coin_at(sfx, world_sfx_distance(world, coin_x, coin_y, coin_z));
    if world.gold_coin_count % 50u32 == 0u32 {
        crate::sound::one_up_at(sfx, world_sfx_distance(world, coin_x, coin_y, coin_z));
    }
    if world.gold_coin_count == 100u32 && world.hundred_coin_shine_ready == 0u32 {
        let event_id = world.hundred_coin_shine_event;
        if event_id < 120u32 && !crate::progression::is_shine_set(world.shine_flags, event_id) {
            world.hundred_coin_shine_ready = 1u32;
            world.shine_event = event_id;
            world.core.goal_active = true;
            world.core.goal_x = coin_x;
            world.core.goal_y = coin_y;
            world.core.goal_z = coin_z;
        }
    }
}

fn take_kukku_oneup_at(
    world: &mut World,
    sfx: &mut crate::sound::Sfx,
    slot: usize,
    coin_x: f32,
    coin_y: f32,
    coin_z: f32,
) {
    if slot >= COIN_COUNT { return; }
    if !world.kukku_state.loose_active[slot] || world.kukku_state.loose_picked[slot] { return; }
    world.health = MAX_HEALTH;
    world.water = WATER_MAX;
    world.mario_one_ups = world.mario_one_ups.saturating_add(1u32);
    world.kukku_state.loose_picked[slot] = true;
    world.kukku_state.loose_age[slot] = 0i32;
    world.kukku_state.loose_vx[slot] = 0.0f32;
    world.kukku_state.loose_vy[slot] = 0.0f32;
    world.kukku_state.loose_vz[slot] = 0.0f32;
    world.coin_scale_x[slot] = KUKKU_ONEUP_SCALE;
    world.coin_scale_y[slot] = KUKKU_ONEUP_SCALE;
    world.coin_scale_z[slot] = KUKKU_ONEUP_SCALE;
    crate::sound::one_up_at(sfx, world_sfx_distance(world, coin_x, coin_y, coin_z));
}

const TELESA_TYPE_NORMAL: u8 = 0u8;
const TELESA_TYPE_LOOP: u8 = 1u8;
const TELESA_TYPE_CAN_SEE: u8 = 2u8;

const TELESA_STATE_NORMAL: u8 = 0u8;
const TELESA_STATE_FROZEN: u8 = 1u8;
const TELESA_STATE_DYING: u8 = 2u8;

const BOX_TELESA_NERVE_TRAMPLE: u8 = 1u8;
const BOX_TELESA_BCK_TRAMPLE: u8 = 1u8;
const BOX_TELESA_BCK_WAIT: u8 = 6u8;
const BOX_TELESA_TRAMPLE_END_FRAME: f32 = 49.0f32;

const TELESA_AI_WANDER: u8 = 0u8;
const TELESA_AI_ESCAPE: u8 = 1u8;

const TELESA_MODOKI_DISGUISED: u8 = 0u8;
const TELESA_MODOKI_INERT: u8 = 1u8;
const TELESA_MODOKI_REVEALED: u8 = 2u8;
const TELESA_MODOKI_TIMEOUT: f32 = 500.0f32;
const TELESA_MODOKI_GOAL_TICK: f32 = 10.0f32;
const STAGE_TELESA_IMITATE_A: u32 = 7u32;
const STAGE_TELESA_IMITATE_B: u32 = 14u32;

const REAL_MARIO_FLAG_VISIBLE: u32 = 0x2u32;
const REAL_MARIO_FLAG_IN_SHALLOW_WATER: u32 = 0x10000u32;
const REAL_MARIO_FLAG_IN_WATER: u32 = 0x20000u32;
const REAL_MARIO_FLAG_WATER_MASK: u32 = 0x30000u32;

const FADE_STATE_INVISIBLE: u8 = 0u8;
const FADE_STATE_FADE_IN: u8 = 1u8;
const FADE_STATE_FADE_OUT: u8 = 2u8;
const FADE_STATE_VISIBLE: u8 = 3u8;

fn scene_is_telesa_kind(kind: u8) -> bool {
    kind == 1u8 || kind == 2u8 || kind == 3u8 || kind == 4u8 || kind == 15u8
}

fn scene_telesa_type(kind: u8) -> u8 {
    if kind == 2u8 { return TELESA_TYPE_LOOP; }
    if kind == 3u8 || kind == 15u8 { return TELESA_TYPE_CAN_SEE; }
    TELESA_TYPE_NORMAL
}

fn fade_ticks(value: f32) -> f32 {
    if value < 1.0f32 { 1.0f32 } else { value }
}

// Mirrors TTelesa::changeTevKColor() tick-for-tick. The telesa type and fade
// state are independent from the Modoki reveal state used by enemy_state.
fn advance_telesa_fade(world: &mut World, index: usize, ticks: u32) {
    let mut fade_count = 0u32;
    while fade_count < ticks {
        let telesa_type = world.enemy_telesa_type[index];
        let telesa_state = world.enemy_telesa_state[index];
        let state = world.enemy_fade_state[index];
        if state == FADE_STATE_VISIBLE {
            world.enemy_fade_timer[index] = 0.0f32;
            world.enemy_fade_alpha[index] = 1.0f32;
            // The freeze nerve suppresses the appear counter just like
            // TELESA_TYPE_CAN_SEE in TTelesa::changeTevKColor().
            if telesa_type == TELESA_TYPE_CAN_SEE || telesa_state == TELESA_STATE_FROZEN {
                // Decomp sets mFadeTimer to mSLFadeOutTime here so an external
                // fade-out of frozen/Box/See Telesa happens immediately.
                world.enemy_fade_timer[index] = fade_ticks(world.telesa.fade_out_time);
                world.enemy_fade_loop_timer[index] = 0.0f32;
            } else {
                let loop_timer = world.enemy_fade_loop_timer[index] + 1.0f32;
                world.enemy_fade_loop_timer[index] = loop_timer;
                let mut appear_time = world.telesa.loop_appear_time;
                if telesa_type == TELESA_TYPE_NORMAL {
                    appear_time = world.telesa.appear_time;
                }
                if loop_timer > fade_ticks(appear_time) {
                    world.enemy_fade_state[index] = FADE_STATE_FADE_OUT;
                    world.enemy_fade_loop_timer[index] = 0.0f32;
                }
            }
        } else if state == FADE_STATE_INVISIBLE {
            world.enemy_fade_timer[index] = 0.0f32;
            world.enemy_fade_alpha[index] = 0.0f32;
            if telesa_type == TELESA_TYPE_LOOP {
                let loop_timer = world.enemy_fade_loop_timer[index] + 1.0f32;
                world.enemy_fade_loop_timer[index] = loop_timer;
                if loop_timer > fade_ticks(world.telesa.loop_hide_time) {
                    world.enemy_fade_state[index] = FADE_STATE_FADE_IN;
                    world.enemy_fade_loop_timer[index] = 0.0f32;
                }
            }
        } else if state == FADE_STATE_FADE_IN {
            let timer = world.enemy_fade_timer[index] + 1.0f32;
            world.enemy_fade_timer[index] = timer;
            let ticks = timer as i32;
            let duration = fade_ticks(world.telesa.fade_in_time) as i32;
            let progress = ticks * 255i32 / duration;
            if progress >= 255i32 {
                world.enemy_fade_state[index] = FADE_STATE_VISIBLE;
                world.enemy_fade_timer[index] = 0.0f32;
                world.enemy_fade_alpha[index] = 1.0f32;
                world.enemy_fade_loop_timer[index] = 0.0f32;
            } else {
                world.enemy_fade_alpha[index] = progress as f32 / 255.0f32;
            }
        } else {
            // Retail checks the previous alpha before writing the new one, so
            // the invisible transition happens one tick after alpha reaches 0.
            let previous_alpha = world.enemy_fade_alpha[index];
            let timer = world.enemy_fade_timer[index] + 1.0f32;
            world.enemy_fade_timer[index] = timer;
            if previous_alpha <= 0.0f32 {
                world.enemy_fade_state[index] = FADE_STATE_INVISIBLE;
                world.enemy_fade_timer[index] = 0.0f32;
                world.enemy_fade_alpha[index] = 0.0f32;
            } else {
                let ticks = timer as i32;
                let duration = fade_ticks(world.telesa.fade_out_time) as i32;
                let mut progress = 255i32 - ticks * 255i32 / duration;
                if progress < 0i32 { progress = 0i32; }
                world.enemy_fade_alpha[index] = progress as f32 / 255.0f32;
            }
        }
        fade_count += 1u32;
    }
}

fn scene_actor_alpha(world: &World, index: usize) -> f32 {
    if !world.enemy_active[index] || !world.enemy_aux.enemy_visible[index] { return 0.0f32; }
    let kind = world.enemy_kind[index];
    if !scene_is_telesa_kind(kind) { return 1.0f32; }
    // The imitated item stays visible while a Modoki is still disguised.
    if kind == 4u8 && world.enemy_state[index] == 0u8 { return 1.0f32; }
    world.enemy_fade_alpha[index]
}

fn scene_modoki_near(world: &World, index: usize) -> bool {
    let dx = world.real_x - world.enemy_world_x[index];
    let dy = world.real_y - world.enemy_world_y[index];
    let dz = world.real_z - world.enemy_world_z[index];
    let aware = world.telesa.search_aware;
    dx * dx + dy * dy + dz * dz < aware * aware
}

fn scene_modoki_stage(world: &World) -> bool {
    world.stage == STAGE_TELESA_IMITATE_A || world.stage == STAGE_TELESA_IMITATE_B
}

fn scene_modoki_seed(index: usize) -> u32 {
    (index as u32 + 1u32).wrapping_mul(0x9e3779b9u32) ^ 0x85ebca6bu32
}

fn scene_angle_delta(a: f32, b: f32) -> f32 {
    let mut delta = a - b;
    while delta > 180.0f32 { delta = delta - 360.0f32; }
    while delta < -180.0f32 { delta = delta + 360.0f32; }
    delta
}

fn scene_wrap_degrees(value: f32) -> f32 {
    let mut result = value;
    while result >= 360.0f32 { result = result - 360.0f32; }
    while result < 0.0f32 { result = result + 360.0f32; }
    result
}

fn scene_deg_sin(value: f32) -> f32 {
    f32::sin(value * 0.0174532925f32)
}

fn scene_deg_cos(value: f32) -> f32 {
    f32::cos(value * 0.0174532925f32)
}

fn scene_atan2_degrees(x: f32, z: f32) -> f32 {
    f32::atan2(x, z) * 57.2957795f32
}

fn scene_telesa_mario_in_water(world: &World) -> bool {
    (world.real_flags & REAL_MARIO_FLAG_WATER_MASK) != 0u32
}

// Mirrors TSmallEnemy::isFindMarioFromParam and MsIsInSight. The awareness
// sphere is checked first, then the PRM cone search.
fn scene_telesa_find_mario(world: &World, index: usize) -> bool {
    if world.enemy_airborne[index] || scene_telesa_mario_in_water(world) { return false; }
    let dy = world.real_y - world.enemy_world_y[index];
    if f32::abs(dy) >= world.telesa.search_height { return false; }
    let dx = world.real_x - world.enemy_world_x[index];
    let dz = world.real_z - world.enemy_world_z[index];
    let squared = dx * dx + dy * dy + dz * dz;
    let aware = world.telesa.search_aware;
    if squared <= aware * aware { return true; }
    let length = world.telesa.search_length;
    if squared >= length * length { return false; }
    let target_yaw = scene_atan2_degrees(dx, dz);
    let delta = f32::abs(scene_angle_delta(target_yaw, world.enemy_yaw[index]));
    delta < world.telesa.search_angle * 0.5f32
}

// Mirrors TGraphWeb::getEscapeFromMarioIndex: one connection is followed, two
// connections avoid the previous node, and larger fans pick the neighbour
// pointing most strongly away from Mario.
fn scene_telesa_escape_destination(world: &World, index: usize) -> u16 {
    let graph = world.enemy_ral_graph[index];
    let node = world.enemy_ral_node[index];
    if graph == 0xffffu16 || node == 0xffffu16 { return node; }
    let mut here: Option<crate::stage::RalNode> = None;
    if let Some(rt) = world.stage_rt.as_ref() {
        here = crate::stage::scene_ral_node(rt, graph, node);
    }
    let current = match here {
        Some(value) => value,
        None => { return node; }
    };
    let previous = world.enemy_aux.enemy_ral_prev[index];
    let mut neighbour_total: usize = 0usize;
    let mut first = 0xffffu16;
    let mut second = 0xffffu16;
    let mut li: usize = 0usize;
    while li < 8usize {
        let candidate = current.connections[li];
        if candidate != 0xffffu16 {
            if neighbour_total == 0usize { first = candidate; }
            else if neighbour_total == 1usize { second = candidate; }
            neighbour_total = neighbour_total + 1usize;
        }
        li += 1usize;
    }
    if neighbour_total == 0usize { return node; }
    if neighbour_total == 1usize { return first; }
    if neighbour_total == 2usize && previous != 0xffffu16 {
        if first != previous { return first; }
        return second;
    }
    let mut mx = world.real_x - world.enemy_world_x[index];
    let mut my = world.real_y - world.enemy_world_y[index];
    let mut mz = world.real_z - world.enemy_world_z[index];
    let mlen = f32::sqrt(mx * mx + my * my + mz * mz);
    if mlen > 0.000001f32 {
        mx = mx / mlen;
        my = my / mlen;
        mz = mz / mlen;
    } else {
        mx = 0.0f32;
        my = 0.0f32;
        mz = 1.0f32;
    }
    let mut best = 0xffffu16;
    let mut best_score = 0.0f32;
    let mut li: usize = 0usize;
    while li < 8usize {
        let candidate = current.connections[li];
        if candidate != 0xffffu16 && candidate != previous {
            let mut neighbour: Option<crate::stage::RalNode> = None;
            if let Some(rt) = world.stage_rt.as_ref() {
                neighbour = crate::stage::scene_ral_node(rt, graph, candidate);
            }
            if let Some(point) = neighbour {
                let nx = point.x - world.enemy_world_x[index];
                let ny = point.y - world.enemy_world_y[index];
                let nz = point.z - world.enemy_world_z[index];
                let nlen = f32::sqrt(nx * nx + ny * ny + nz * nz);
                if nlen > 0.000001f32 {
                    let score = (nx * mx + ny * my + nz * mz) / nlen;
                    if best == 0xffffu16 || score < best_score {
                        best_score = score;
                        best = candidate;
                    }
                }
            }
        }
        li += 1usize;
    }
    if best == 0xffffu16 { first } else { best }
}

fn scene_telesa_move_to_escape_node(world: &mut World, index: usize, escape: bool) {
    let destination = scene_telesa_escape_destination(world, index);
    if destination != 0xffffu16 && destination != world.enemy_ral_node[index] {
        world.enemy_aux.enemy_ral_prev[index] = world.enemy_ral_node[index];
        world.enemy_ral_node[index] = destination;
    }
    scene_telesa_target(world, index);
    if escape {
        world.telesa_ai.counters.escapes = world.telesa_ai.counters.escapes + 1u32;
    } else {
        world.telesa_ai.counters.switches = world.telesa_ai.counters.switches + 1u32;
    }
}

fn scene_telesa_give_up(world: &mut World, index: usize) {
    world.telesa_ai.mode[index] = TELESA_AI_WANDER;
    world.telesa_ai.timer[index] = 0.0f32;
    world.telesa_ai.counters.giveups = world.telesa_ai.counters.giveups + 1u32;
    let graph = world.enemy_ral_graph[index];
    let mut nearest = 0xffffu16;
    if graph != 0xffffu16 {
        if let Some(rt) = world.stage_rt.as_ref() {
            nearest = crate::stage::scene_ral_nearest_node(
                rt,
                graph,
                world.enemy_world_x[index],
                world.enemy_world_y[index],
                world.enemy_world_z[index],
            );
        }
    }
    if nearest != 0xffffu16 {
        world.enemy_aux.enemy_ral_prev[index] = 0xffffu16;
        world.enemy_ral_node[index] = nearest;
    }
    scene_telesa_target(world, index);
}

fn advance_modoki_imitate(world: &mut World, index: usize, ticks: u32) {
    if ticks == 0u32 { return; }
    if world.enemy_kind[index] != 4u8 || world.enemy_state[index] != 0u8 { return; }
    if world.telesa_ai.modoki_mode[index] == TELESA_MODOKI_REVEALED { return; }
    let elapsed = ticks as f32;
    world.telesa_ai.modoki_timer[index] = world.telesa_ai.modoki_timer[index] + elapsed;
    let timer = world.telesa_ai.modoki_timer[index];
    world.enemy_aux.enemy_visible[index] = true;
    if !scene_modoki_stage(world) {
        if timer > TELESA_MODOKI_TIMEOUT {
            world.telesa_ai.modoki_mode[index] = TELESA_MODOKI_INERT;
            world.telesa_ai.modoki_reset[index] = false;
        }
        return;
    }
    if world.telesa_ai.modoki_mode[index] == TELESA_MODOKI_INERT { return; }
    scene_telesa_target(world, index);
    if timer >= TELESA_MODOKI_GOAL_TICK {
        world.enemy_aux.enemy_target_x[index] = world.real_x;
        world.enemy_aux.enemy_target_y[index] = world.real_y;
        world.enemy_aux.enemy_target_z[index] = world.real_z;
    }
    let dx = world.enemy_aux.enemy_target_x[index] - world.enemy_world_x[index];
    let dz = world.enemy_aux.enemy_target_z[index] - world.enemy_world_z[index];
    if dx * dx + dz * dz > 0.000001f32 {
        let turn_base = prm_clamp(world.enemy_turn_speed[index], 0.1f32, 90.0f32);
        let amount = turn_base * elapsed;
        let desired = scene_wrap_degrees(scene_atan2_degrees(dx, dz));
        let mut delta = scene_angle_delta(desired, world.enemy_yaw[index]);
        if delta > amount { delta = amount; }
        if delta < -amount { delta = -amount; }
        world.enemy_yaw[index] = scene_wrap_degrees(world.enemy_yaw[index] + delta);
    }
    world.core.enemy_dir[index] = if scene_deg_cos(world.enemy_yaw[index]) >= 0.0f32 {
        1.0f32
    } else {
        -1.0f32
    };
    let water_hit = world.telesa_ai.modoki_reset[index];
    if water_hit { world.telesa_ai.modoki_reset[index] = false; }
    if water_hit || scene_modoki_near(world, index) {
        let _ = reveal_modoki(world, index);
    }
}

// Retail Telesa has unk150 = 0x12, so TNerveWalkerGraphWander's find branch
// pushes escape, not attack. Attackers still use the give-up rules from
// TNerveWalkerAttack.
fn advance_telesa_ai(world: &mut World, index: usize, ticks: u32) {
    if ticks == 0u32 { return; }
    let state = world.enemy_telesa_state[index];
    if state == TELESA_STATE_FROZEN || state == TELESA_STATE_DYING { return; }
    let elapsed = ticks as f32;
    if world.enemy_attacker[index] {
        world.enemy_aux.enemy_target_x[index] = world.real_x;
        world.enemy_aux.enemy_target_y[index] = world.real_y;
        world.enemy_aux.enemy_target_z[index] = world.real_z;
        let dy = f32::abs(world.real_y - world.enemy_world_y[index]);
        if scene_telesa_mario_in_water(world) || dy > world.telesa.give_up_height {
            scene_telesa_give_up(world, index);
            return;
        }
        let dx = world.real_x - world.enemy_world_x[index];
        let dz = world.real_z - world.enemy_world_z[index];
        let give_up_length = world.telesa.give_up_length;
        if dx * dx + dz * dz > give_up_length * give_up_length {
            world.telesa_ai.counters.resigns = world.telesa_ai.counters.resigns + 1u32;
            scene_telesa_give_up(world, index);
        }
        return;
    }
    if world.telesa_ai.mode[index] == TELESA_AI_WANDER {
        if scene_telesa_find_mario(world, index) {
            world.telesa_ai.counters.finds = world.telesa_ai.counters.finds + 1u32;
            world.telesa_ai.mode[index] = TELESA_AI_ESCAPE;
            world.telesa_ai.timer[index] = 0.0f32;
            scene_telesa_move_to_escape_node(world, index, true);
        }
        return;
    }
    world.telesa_ai.timer[index] = world.telesa_ai.timer[index] + elapsed;
    if (world.real_flags & REAL_MARIO_FLAG_VISIBLE) != 0u32 {
        scene_telesa_move_to_escape_node(world, index, false);
        world.telesa_ai.mode[index] = TELESA_AI_WANDER;
        world.telesa_ai.timer[index] = 0.0f32;
        return;
    }
    let dx = world.real_x - world.enemy_world_x[index];
    let dy = world.real_y - world.enemy_world_y[index];
    let dz = world.real_z - world.enemy_world_z[index];
    let squared = dx * dx + dy * dy + dz * dz;
    let give_up_length = world.telesa.give_up_length;
    if squared > give_up_length * give_up_length {
        scene_telesa_give_up(world, index);
        return;
    }
    let tx = world.enemy_aux.enemy_target_x[index] - world.enemy_world_x[index];
    let tz = world.enemy_aux.enemy_target_z[index] - world.enemy_world_z[index];
    if tx * tx + tz * tz < 40000.0f32 {
        scene_telesa_move_to_escape_node(world, index, true);
    }
}

fn scene_min_turn_radius(march: f32, turn: f32) -> f32 {
    if turn >= 90.0f32 { return 0.0f32; }
    let sine = scene_deg_sin(turn);
    if sine == 0.0f32 { return 100000.0f32; }
    march * scene_deg_sin(90.0f32 - turn * 0.5f32) / sine
}

fn advance_telesa_velocity(world: &mut World, index: usize, ticks: u32) {
    if ticks == 0u32 { return; }
    let elapsed = ticks as f32;
    let gravity = if world.enemy_attacker[index] {
        world.telesa.attack_gravity_y
    } else {
        world.telesa.gravity_y
    };
    let mut velocity_y = world.enemy_velocity_y[index] - gravity * elapsed;
    if velocity_y < -40.0f32 { velocity_y = -40.0f32; }
    world.enemy_velocity_y[index] = velocity_y;

    // TTelesa damps its ground height toward Mario's ground plane, or toward
    // y=500 for generated attackers. Gravity changes velocity only; fly height
    // and bob remain independent.
    let desired = if world.enemy_attacker[index] {
        500.0f32
    } else {
        world.enemy_home_y[index]
    };
    let mut ground = world.enemy_ground_y[index];
    let mut ground_speed = world.enemy_aux.enemy_ground_damp_speed[index];
    if ground_speed == 0.0f32 && f32::abs(ground - desired) > 5.0f32 {
        ground_speed = (world.enemy_home_y[index] - desired) / 120.0f32;
        if world.enemy_attacker[index] {
            ground_speed = prm_clamp(ground_speed, -2.0f32, 2.0f32);
        } else if f32::abs(ground_speed) > 10.0f32 {
            ground_speed = 0.0f32;
        }
    }
    if ground_speed > 0.0f32 {
        ground = ground + ground_speed * elapsed;
        if ground > desired {
            ground_speed = 0.0f32;
        }
    } else if ground_speed < 0.0f32 {
        ground = ground + ground_speed * elapsed;
        if ground < desired {
            ground_speed = 0.0f32;
            ground = desired + 1.0f32;
        }
    }
    world.enemy_ground_y[index] = ground;
    world.enemy_aux.enemy_ground_damp_speed[index] = ground_speed;
    if world.enemy_velocity_y[index] < 0.0f32
        && world.enemy_world_y[index] <= desired + 0.05f32
    {
        world.enemy_velocity_x[index] = 0.0f32;
        world.enemy_velocity_y[index] = 0.0f32;
        world.enemy_velocity_z[index] = 0.0f32;
        world.enemy_airborne[index] = false;
    }
}

fn advance_telesa_flight(world: &mut World, index: usize, ticks: u32) {
    if ticks == 0u32 { return; }
    let elapsed = ticks as f32;
    let state = world.enemy_telesa_state[index];
    let frozen = state == TELESA_STATE_FROZEN || state == TELESA_STATE_DYING;
    let mut fly = world.enemy_fly_height[index];
    if frozen {
        fly = fly - 4.0f32 * elapsed;
        if fly < 0.0f32 { fly = 0.0f32; }
        let mut bob = world.enemy_bob_offset[index];
        if bob > 0.0f32 {
            bob = bob - 4.0f32 * elapsed;
            if bob < 0.0f32 { bob = 0.0f32; }
        } else if bob < 0.0f32 {
            bob = bob + 4.0f32 * elapsed;
            if bob > 0.0f32 { bob = 0.0f32; }
        }
        world.enemy_bob_offset[index] = bob;
        world.enemy_bob_phase[index] = world.enemy_bob_phase[index] * 0.9f32;
    } else {
        if fly < world.enemy_fly_target[index] {
            fly = fly + elapsed;
            if fly > world.enemy_fly_target[index] { fly = world.enemy_fly_target[index]; }
        }
        let mut frequency = world.enemy_bob_frequency[index];
        if frequency <= 0.0f32 { frequency = 1.0f32; }
        let mut bob_phase = world.enemy_bob_phase[index] + elapsed;
        if bob_phase > frequency { bob_phase = 0.0f32; }
        world.enemy_bob_phase[index] = bob_phase;
        let bob_angle = bob_phase * 6.2831853f32 / frequency;
        world.enemy_bob_offset[index] = world.enemy_bob_amplitude[index] * f32::sin(bob_angle);
    }
    world.enemy_fly_height[index] = fly;
    world.enemy_world_y[index] = world.enemy_ground_y[index] + fly + world.enemy_bob_offset[index];
}

fn scene_telesa_target(world: &mut World, index: usize) {
    let graph = world.enemy_ral_graph[index];
    let node = world.enemy_ral_node[index];
    let mut target_x = world.enemy_home_x[index] + 160.0f32;
    let mut target_y = world.enemy_home_y[index];
    let mut target_z = world.enemy_home_z[index];
    let mut pitch = 1.0f32;
    if graph != 0xffffu16 && node != 0xffffu16 {
        if let Some(rt) = world.stage_rt.as_ref() {
            if let Some(value) = crate::stage::scene_ral_node(rt, graph, node) {
                target_x = value.x;
                target_y = value.y;
                target_z = value.z;
                pitch = value.pitch as f32 * (1.0f32 / 65535.0f32);
            }
        }
    }
    world.enemy_aux.enemy_target_x[index] = target_x;
    world.enemy_aux.enemy_target_y[index] = target_y;
    world.enemy_aux.enemy_target_z[index] = target_z;
    world.enemy_aux.enemy_zigzag_pitch[index] = pitch;
}

fn scene_telesa_advance_node(world: &mut World, index: usize) {
    let graph = world.enemy_ral_graph[index];
    if graph == 0xffffu16 { return; }
    let previous = world.enemy_ral_node[index];
    let mut next_node = previous;
    if let Some(rt) = world.stage_rt.as_ref() {
        next_node = crate::stage::scene_ral_next_node(rt, graph, previous, world.enemy_aux.enemy_ral_prev[index]);
    }
    if next_node != previous && next_node != 0xffffu16 {
        world.enemy_aux.enemy_ral_prev[index] = previous;
        world.enemy_ral_node[index] = next_node;
    }
    scene_telesa_target(world, index);
}

pub fn telesa_water_knockback(world: &mut World, index: usize) {
    if index >= ENEMY_COUNT || !scene_is_telesa_kind(world.enemy_kind[index]) { return; }
    if world.enemy_kind[index] == 4u8 && world.enemy_state[index] == 0u8
        && world.scene_wired != 0u32 && world.real_mode != 0u32
    {
        // TTelesa::behaveToWater sets unk165 even while TNerveTelesaImitate
        // suppresses the knockback. The imitate nerve consumes that one-shot
        // signal as resetBaseGround().
        world.telesa_ai.modoki_reset[index] = true;
        return;
    }
    let attacker = world.enemy_attacker[index];
    let lift = if attacker { 30.0f32 } else { 2.0f32 };
    let power = if attacker {
        prm_clamp(world.telesa.power_by_water, 0.0f32, 200.0f32)
    } else {
        5.0f32
    };
    let mut dx = world.enemy_world_x[index] - world.real_x;
    let mut dy = lift;
    let mut dz = world.enemy_world_z[index] - world.real_z;
    let length = f32::sqrt(dx * dx + dy * dy + dz * dz);
    if length > 0.000001f32 {
        dx = dx / length;
        dy = dy / length;
        dz = dz / length;
    } else {
        dx = 0.0f32;
        dy = 1.0f32;
        dz = 0.0f32;
    }
    // Retail adds the lift directly to mPosition for this frame only; the
    // dampened ground height is not changed by knockback.
    world.enemy_world_y[index] = world.enemy_world_y[index] + lift;
    world.enemy_velocity_x[index] = dx * power;
    world.enemy_velocity_y[index] = dy * power;
    world.enemy_velocity_z[index] = dz * power;
    world.enemy_telesa_state[index] = TELESA_STATE_FROZEN;
    world.enemy_airborne[index] = true;
    if world.enemy_fade_state[index] != FADE_STATE_VISIBLE
        && world.enemy_fade_state[index] != FADE_STATE_FADE_IN
    {
        world.enemy_fade_state[index] = FADE_STATE_FADE_IN;
        world.enemy_fade_timer[index] = 0.0f32;
    }
}

fn advance_telesa_motion(world: &mut World, index: usize, ticks: u32) {
    if ticks == 0u32 { return; }
    let elapsed = ticks as f32;
    let state = world.enemy_telesa_state[index];
    if world.enemy_ral_node[index] == 0xffffu16 { scene_telesa_target(world, index); }
    let target_x = world.enemy_aux.enemy_target_x[index];
    let target_y = world.enemy_aux.enemy_target_y[index];
    let target_z = world.enemy_aux.enemy_target_z[index];
    let ground = world.enemy_world_y[index]
        - world.enemy_fly_height[index] - world.enemy_bob_offset[index];
    let dx = target_x - world.enemy_world_x[index];
    let dy = target_y - ground;
    let dz = target_z - world.enemy_world_z[index];
    let distance = f32::sqrt(dx * dx + dy * dy + dz * dz);
    let frozen = state == TELESA_STATE_FROZEN || state == TELESA_STATE_DYING;
    let ai_mode = world.telesa_ai.mode[index];
    let direct = world.enemy_attacker[index] || ai_mode == TELESA_AI_ESCAPE;
    let behaviour_scale = if direct { 2.0f32 } else { 1.0f32 };
    let march_base = if frozen { 0.0f32 } else { world.enemy_march_speed[index] };
    let turn_base = if frozen {
        world.enemy_turn_speed[index] * 0.2f32
    } else {
        world.enemy_turn_speed[index]
    };
    let speed = march_base * behaviour_scale * elapsed;
    let turn = prm_clamp(turn_base * behaviour_scale, 0.1f32, 90.0f32) * elapsed;
    let mut yaw = world.enemy_yaw[index];
    if distance > 0.001f32 {
        let mut amplitude = 0.0f32;
        if !direct {
            let cycle = prm_clamp(world.telesa.zigzag_cycle, 1.0f32, 100000.0f32);
            let mut phase = distance;
            while phase >= cycle { phase = phase - cycle; }
            let wave = scene_deg_sin(phase * 360.0f32 / cycle);
            amplitude = world.telesa.zigzag_angle
                * world.enemy_aux.enemy_zigzag_pitch[index] * wave;
        }
        let desired = scene_wrap_degrees(scene_atan2_degrees(dx, dz) + amplitude);
        let mut delta = scene_angle_delta(desired, yaw);
        let radius = scene_min_turn_radius(speed, turn);
        if distance > radius * 2.0f32 {
            if delta > turn { delta = turn; }
            if delta < -turn { delta = -turn; }
        }
        yaw = scene_wrap_degrees(yaw + delta);
    }
    world.enemy_world_x[index] = world.enemy_world_x[index]
        + scene_deg_sin(yaw) * speed + world.enemy_velocity_x[index] * elapsed;
    world.enemy_world_z[index] = world.enemy_world_z[index]
        + scene_deg_cos(yaw) * speed + world.enemy_velocity_z[index] * elapsed;
    if distance < 200.0f32 { scene_telesa_advance_node(world, index); }
    world.enemy_yaw[index] = yaw;
    world.enemy_aux.enemy_phase[index] = world.enemy_aux.enemy_phase[index] + elapsed;
    world.core.enemy_dir[index] = if scene_deg_cos(yaw) >= 0.0f32 { 1.0f32 } else { -1.0f32 };
}

fn scene_patrol_range(graph: u16) -> f32 {
    120.0f32 + (graph % 4u16) as f32 * 40.0f32
}

const NPC_MODE_WANDER: u8 = 0u8;
const NPC_MODE_WAIT: u8 = 1u8;
const NPC_MODE_UTURN: u8 = 2u8;

fn advance_npc_graph_motion(world: &mut World, index: usize, ticks: f32) -> bool {
    let params = world.npc_prm;
    if params.loaded == 0u32 { return false; }
    let graph = world.enemy_ral_graph[index];
    if graph == 0xffffu16 { return false; }
    if world.enemy_ral_node[index] == 0xffffu16 {
        if let Some(runtime) = world.stage_rt.as_ref() {
            world.enemy_ral_node[index] = crate::stage::scene_ral_nearest_node(
                runtime,
                graph,
                world.enemy_world_x[index],
                world.enemy_world_y[index],
                world.enemy_world_z[index],
            );
        }
        if world.enemy_ral_node[index] == 0xffffu16 { return false; }
    }
    let connections = if let Some(runtime) = world.stage_rt.as_ref() {
        crate::stage::scene_ral_connection_count(runtime, graph, world.enemy_ral_node[index])
    } else {
        0usize
    };
    let only_next = connections <= 1usize;
    let arrival = if only_next { 50.0f32 } else { 100.0f32 };
    let seed = world.enemy_aux.enemy_param0[index]
        ^ world.enemy_aux.enemy_param1[index]
        ^ (index as u32).wrapping_mul(0x9e3779b9u32)
        ^ (world.enemy_ral_node[index] as u32).wrapping_mul(0x85ebca6bu32);
    let mut mode = world.enemy_npc_mode[index];
    let mut march = world.enemy_march_speed[index];
    let mut timer = world.enemy_npc_timer[index];
    let mut frame_limit = world.enemy_npc_frame_limit[index];
    if mode == NPC_MODE_WAIT {
        march = scene_npc_chase(march, 0.0f32, params.march_decrease * ticks);
        timer = timer + ticks;
        if march < 0.001f32 && timer >= frame_limit {
            mode = NPC_MODE_WANDER;
            timer = 0.0f32;
            frame_limit = prm_npc_frame_limit(params, seed, params.wander_min_frame, params.wander_max_frame);
        }
    } else if mode == NPC_MODE_UTURN {
        march = 0.0f32;
    } else {
        march = scene_npc_chase(march, world.enemy_npc_target_speed[index], params.march_accel * ticks);
        timer = timer + ticks;
    }
    let turn_base = if mode == NPC_MODE_UTURN {
        params.u_turn_speed
    } else if march < 0.001f32 {
        params.wait_turn_speed
    } else {
        params.walk_turn_speed
    };
    let turn_speed = prm_clamp(turn_base, 0.0f32, 90.0f32);
    scene_telesa_target(world, index);
    let rail_point_x = world.enemy_aux.enemy_target_x[index];
    let rail_point_y = world.enemy_aux.enemy_target_y[index];
    let rail_point_z = world.enemy_aux.enemy_target_z[index];
    let rail_dx = rail_point_x - world.enemy_world_x[index];
    let rail_dz = rail_point_z - world.enemy_world_z[index];
    let rail_distance = f32::sqrt(rail_dx * rail_dx + rail_dz * rail_dz);
    let mut yaw = world.enemy_yaw[index];
    if rail_distance > 0.001f32 {
        let desired = scene_atan2_degrees(rail_dx, rail_dz);
        let mut delta = scene_angle_delta(desired, yaw);
        if mode == NPC_MODE_UTURN {
            let amount = turn_speed * ticks;
            if delta > amount { delta = amount; }
            if delta < -amount { delta = -amount; }
        } else {
            let radius = scene_min_turn_radius(march, turn_speed);
            if rail_distance > radius * 2.0f32 {
                let amount = turn_speed * ticks;
                if delta > amount { delta = amount; }
                if delta < -amount { delta = -amount; }
            }
        }
        yaw = scene_wrap_degrees(yaw + delta);
        if mode == NPC_MODE_UTURN && f32::abs(delta) <= turn_speed * ticks {
            mode = NPC_MODE_WANDER;
            timer = 0.0f32;
            frame_limit = prm_npc_frame_limit(params, seed, params.wander_min_frame, params.wander_max_frame);
        }
        if mode != NPC_MODE_UTURN && march > 0.0f32 {
            let mut move_amount = march * ticks;
            if move_amount > rail_distance { move_amount = rail_distance; }
            world.enemy_world_x[index] = world.enemy_world_x[index] + scene_deg_sin(yaw) * move_amount;
            world.enemy_world_z[index] = world.enemy_world_z[index] + scene_deg_cos(yaw) * move_amount;
        }
    }
    let height_blend = prm_clamp(ticks * 4.0f32 / 60.0f32, 0.0f32, 1.0f32);
    world.enemy_world_y[index] = world.enemy_world_y[index]
        + (rail_point_y - world.enemy_world_y[index]) * height_blend;
    if mode == NPC_MODE_WANDER && rail_distance <= arrival {
        if timer >= frame_limit {
            mode = NPC_MODE_WAIT;
            timer = 0.0f32;
            frame_limit = prm_npc_frame_limit(params, seed ^ 0x632be59bu32, params.wait_min_frame, params.wait_max_frame);
        } else {
            scene_telesa_advance_node(world, index);
            if only_next {
                mode = NPC_MODE_UTURN;
                timer = 0.0f32;
            }
        }
    }
    world.enemy_march_speed[index] = march;
    world.enemy_turn_speed[index] = turn_speed;
    world.enemy_npc_mode[index] = mode;
    world.enemy_npc_timer[index] = timer;
    world.enemy_npc_frame_limit[index] = frame_limit;
    world.enemy_yaw[index] = yaw;
    world.enemy_aux.enemy_phase[index] = world.enemy_aux.enemy_phase[index] + ticks;
    world.core.enemy_dir[index] = if scene_deg_cos(yaw) >= 0.0f32 { 1.0f32 } else { -1.0f32 };
    world.enemy_state[index] = 0u8;
    world.enemy_aux.enemy_visible[index] = true;
    true
}

fn advance_scene_graph_motion(world: &mut World, index: usize, step: f32) -> bool {
    let graph_index = world.enemy_ral_graph[index];
    if graph_index == 0xffffu16 { return false; }
    if (world.enemy_kind[index] == 5u8 || world.enemy_kind[index] == 6u8)
        && world.npc_prm.loaded != 0u32
    {
        return advance_npc_graph_motion(world, index, step * 60.0f32);
    }
    if world.enemy_ral_node[index] == 0xffffu16 {
        if let Some(runtime) = world.stage_rt.as_ref() {
            world.enemy_ral_node[index] = crate::stage::scene_ral_nearest_node(
                runtime,
                graph_index,
                world.enemy_world_x[index],
                world.enemy_world_y[index],
                world.enemy_world_z[index],
            );
        }
        if world.enemy_ral_node[index] == 0xffffu16 { return false; }
    }
    scene_telesa_target(world, index);
    let rail_point_x = world.enemy_aux.enemy_target_x[index];
    let rail_point_y = world.enemy_aux.enemy_target_y[index];
    let rail_point_z = world.enemy_aux.enemy_target_z[index];
    let rail_dx = rail_point_x - world.enemy_world_x[index];
    let rail_dz = rail_point_z - world.enemy_world_z[index];
    let rail_distance = f32::sqrt(rail_dx * rail_dx + rail_dz * rail_dz);
    let rail_speed = scene_enemy_speed(world.enemy_kind[index], graph_index) * step;
    let rail_turn = 180.0f32 * step;
    if rail_distance > 0.001f32 {
        let desired_yaw = scene_atan2_degrees(rail_dx, rail_dz);
        let mut rail_delta = scene_angle_delta(desired_yaw, world.enemy_yaw[index]);
        if rail_delta > rail_turn { rail_delta = rail_turn; }
        if rail_delta < -rail_turn { rail_delta = -rail_turn; }
        world.enemy_yaw[index] = scene_wrap_degrees(world.enemy_yaw[index] + rail_delta);
        let move_amount = if rail_speed < rail_distance { rail_speed } else { rail_distance };
        world.enemy_world_x[index] = world.enemy_world_x[index]
            + scene_deg_sin(world.enemy_yaw[index]) * move_amount;
        world.enemy_world_z[index] = world.enemy_world_z[index]
            + scene_deg_cos(world.enemy_yaw[index]) * move_amount;
    }
    let height_blend = prm_clamp(step * 4.0f32, 0.0f32, 1.0f32);
    world.enemy_world_y[index] = world.enemy_world_y[index]
        + (rail_point_y - world.enemy_world_y[index]) * height_blend;
    if rail_distance < 120.0f32 { scene_telesa_advance_node(world, index); }
    world.enemy_aux.enemy_phase[index] = world.enemy_aux.enemy_phase[index] + step;
    world.core.enemy_dir[index] = if scene_deg_cos(world.enemy_yaw[index]) >= 0.0f32 { 1.0f32 } else { -1.0f32 };
    world.enemy_state[index] = 0u8;
    world.enemy_aux.enemy_visible[index] = true;
    true
}

fn scene_enemy_pose(world: &World, index: usize, step: f32) -> (f32, f32, f32, f32) {
    let kind = world.enemy_kind[index];
    let graph = world.enemy_graph[index];
    let speed = scene_enemy_speed(kind, graph);
    let phase = world.enemy_aux.enemy_phase[index] + step;
    let range = scene_patrol_range(graph);
    let turn = phase * speed / range;
    let wave = f32::sin(turn);
    let mut yaw = world.enemy_base_yaw[index];
    if f32::cos(turn) < 0.0f32 { yaw = yaw + 180.0f32; }
    (phase, wave, yaw, range)
}

fn gesso_emit(world: &World, index: usize, sfx: &mut crate::sound::Sfx, sound_id: u32, audible: bool) {
    if !audible { return; }
    let distance = world_enemy_sfx_distance(world, index);
    crate::sound::sfx_trigger_at(sfx, sound_id, distance);
}

fn gesso_water_surface_at(world: &mut World, x: f32, y: f32, z: f32) -> bool {
    let mut water = false;
    if let Some(rt) = world.stage_rt.as_mut() {
        if let Some(hit) = crate::stage::col_floor_hit(rt, x, y, z) {
            water = crate::stage::bg_is_water_surface(hit.flags);
        }
    }
    water
}

fn gesso_check_drop_in_water(world: &mut World, index: usize) -> bool {
    if index >= ENEMY_COUNT || world.enemy_kind[index] != 11u8 { return false; }
    let params = world.gesso_state.params;
    let gravity = if world.gesso_state.body_state[index] == GESSO_STATE_WANDER {
        GESSO_WANDER_GRAVITY
    } else if world.gesso_state.right_side_up[index] {
        params.drop_gravity_y * 0.5f32
    } else {
        params.drop_gravity_y
    };
    let mut px = world.enemy_world_x[index];
    let mut py = world.enemy_world_y[index];
    let mut pz = world.enemy_world_z[index];
    let mut vx = world.gesso_state.velocity_x[index];
    let mut vy = world.gesso_state.velocity_y[index];
    let mut vz = world.gesso_state.velocity_z[index];
    let ground_y = world.enemy_ground_y[index];
    let mut step: i32 = 0i32;
    while step < GESSO_WATER_PREDICT_STEPS {
        px += vx;
        py += vy;
        pz += vz;
        vy -= gravity;
        if py < ground_y { break; }
        step += 1i32;
    }
    gesso_water_surface_at(world, px, py + GESSO_WATER_QUERY_HEIGHT, pz)
}

fn gesso_check_ground_water(world: &mut World, index: usize) -> bool {
    if index >= ENEMY_COUNT || world.enemy_airborne[index] { return false; }
    let x = world.enemy_world_x[index];
    let y = world.enemy_world_y[index];
    let z = world.enemy_world_z[index];
    gesso_water_surface_at(world, x, y + GESSO_WATER_QUERY_HEIGHT, z)
}

fn gesso_die_in_water(world: &mut World, index: usize) {
    if index >= ENEMY_COUNT || !world.enemy_active[index] { return; }
    world.enemy_active[index] = false;
    world.enemy_aux.enemy_visible[index] = false;
    world.enemy_airborne[index] = false;
    world.core.enemy_health[index] = 0.0f32;
    world.gesso_state.pending_water_sound[index] = true;
    world.gesso_state.velocity_x[index] = 0.0f32;
    world.gesso_state.velocity_y[index] = 0.0f32;
    world.gesso_state.velocity_z[index] = 0.0f32;
    world.gesso_state.counters.deaths =
        world.gesso_state.counters.deaths.saturating_add(1u32);
    if world.scene_wired != 0u32 && world.real_mode != 0u32 && world.enemy_scene[index] {
        world.core.cleared = world.core.cleared.saturating_add(1u32);
    }
}

fn gesso_enter_water_fall(world: &mut World, index: usize) {
    let wandering = world.gesso_state.body_state[index] == GESSO_STATE_WANDER;
    let upright = world.gesso_state.right_side_up[index];
    if !wandering && !upright { world.enemy_world_y[index] -= 200.0f32; }
    world.enemy_airborne[index] = true;
    world.gesso_state.body_state[index] = GESSO_STATE_FALL;
    world.gesso_state.nerve[index] = GESSO_NERVE_FALL;
    world.gesso_state.nerve_time[index] = 0i32;
    world.gesso_state.fall_phase[index] = GESSO_FALL_PHASE_START;
    world.gesso_state.fall_offset[index] = 0.0f32;
    gesso_set_anm(world, index, if upright { GESSO_ANM_FALL_START_UP } else { GESSO_ANM_FALL_START_DOWN });
    world.gesso_state.counters.falls =
        world.gesso_state.counters.falls.saturating_add(1u32);
}

fn gesso_away_vector(world: &World, index: usize) -> (f32, f32, f32) {
    let dx = world.enemy_world_x[index] - world.real_x;
    let dz = world.enemy_world_z[index] - world.real_z;
    let length = f32::sqrt(dx * dx + dz * dz);
    if length <= 0.001f32 { return (0.0f32, 0.0f32, -1.0f32); }
    (dx / length, dz / length, length)
}

fn gesso_find_free_shot(world: &World) -> usize {
    let mut slot: usize = 0usize;
    while slot < world.gesso_state.shots.len() {
        if !world.gesso_state.shots[slot].active { return slot; }
        slot += 1usize;
    }
    GESSO_SHOT_LIMIT
}

fn gesso_jitter(seed: u32) -> f32 {
    prm_fraction(seed) * 200.0f32 - 100.0f32
}

fn gesso_jump_velocity(dx: f32, dy: f32, dz: f32, speed: f32, gravity: f32) -> (f32, f32, f32) {
    let mut current_y = 0.0f32;
    let mut velocity_y = speed;
    let mut ticks: i32 = 1i32;
    loop {
        current_y += velocity_y;
        if velocity_y < 0.0f32 && current_y <= dy { break; }
        velocity_y -= gravity;
        if velocity_y < -40.0f32 { velocity_y = -40.0f32; }
        ticks += 1i32;
        if ticks > 4096i32 { break; }
    }
    let rate = 1.0f32 / ticks as f32;
    (dx * rate, speed, dz * rate)
}

pub fn gesso_anm_end(world: &World, index: usize) -> i32 {
    if index >= ENEMY_COUNT { return GESSO_ANM_FALLBACK_ENDS[GESSO_ANM_WAIT as usize]; }
    let anm = world.gesso_state.anm_index[index] as usize;
    if anm >= GESSO_ANM_FALLBACK_ENDS.len() { return GESSO_ANM_FALLBACK_ENDS[GESSO_ANM_WAIT as usize]; }
    let timing = &world.gesso_state.anm_timing;
    if timing.loaded != 0u32 && timing.ends[anm] > 0i32 {
        return timing.ends[anm];
    }
    GESSO_ANM_FALLBACK_ENDS[anm]
}

fn gesso_set_anm(world: &mut World, index: usize, anm: u8) {
    if index >= ENEMY_COUNT { return; }
    world.gesso_state.anm_index[index] = anm;
    world.gesso_state.anm_frame[index] = 0i32;
}

fn gesso_advance_anm(world: &mut World, index: usize) -> bool {
    if index >= ENEMY_COUNT { return false; }
    let end = gesso_anm_end(world, index);
    if world.gesso_state.anm_frame[index] < end {
        world.gesso_state.anm_frame[index] += 1i32;
    }
    world.gesso_state.anm_frame[index] >= end
}

fn gesso_sight_deg(world: &World, index: usize) -> f32 {
    if world.gesso_state.body_state[index] == GESSO_STATE_WANDER { return 0.0f32; }
    if world.gesso_state.stay_flip[index] {
        if world.enemy_base_yaw[index] == 0.0f32
            || (world.enemy_base_yaw[index] - 180.0f32).abs() < 0.001f32
        {
            return 0.0f32;
        }
        return 90.0f32;
    }
    if world.enemy_base_yaw[index] == 0.0f32
        || (world.enemy_base_yaw[index] - 180.0f32).abs() < 0.001f32
    {
        return 180.0f32;
    }
    270.0f32
}

fn gesso_in_sight(world: &World, index: usize, length: f32, angle: f32, aware: f32) -> bool {
    let dx = world.real_x - world.enemy_world_x[index];
    let dz = world.real_z - world.enemy_world_z[index];
    let distance_sq = dx * dx + dz * dz;
    if aware > 0.0f32 && distance_sq < aware * aware { return true; }
    if distance_sq > length * length { return false; }
    if distance_sq <= 0.001f32 { return true; }
    let radians = gesso_sight_deg(world, index) * 0.0174532925f32;
    let forward_x = f32::sin(radians);
    let forward_z = f32::cos(radians);
    let dot = dx * forward_x + dz * forward_z;
    if angle >= 180.0f32 { return dot >= 0.0f32; }
    let half = angle * 0.5f32 * 0.0174532925f32;
    dot >= f32::cos(half) * f32::sqrt(distance_sq)
}

fn gesso_fire_pollution(world: &mut World, index: usize, sfx: &mut crate::sound::Sfx, audible: bool) -> bool {
    let slot = gesso_find_free_shot(world);
    if slot >= GESSO_SHOT_LIMIT { return false; }
    let params = world.gesso_state.params;
    let shot_index = world.gesso_state.counters.pollution_shots;
    let jitter_seed = (index as u32 + 1u32).wrapping_mul(0x9e3779b9u32)
        .wrapping_add(shot_index.wrapping_mul(0x85ebca6bu32));
    let goal_x = world.real_x + gesso_jitter(jitter_seed);
    let goal_z = world.real_z + gesso_jitter(jitter_seed.wrapping_mul(0xc2b2ae35u32));
    let speed = if world.gesso_state.right_side_up[index] {
        params.pollute_obj_speed
    } else {
        0.0f32
    };
    let (vx, vy, vz) = gesso_jump_velocity(
        goal_x - world.enemy_world_x[index],
        world.real_y - world.enemy_world_y[index],
        goal_z - world.enemy_world_z[index],
        speed,
        params.pollute_obj_gravity,
    );
    let yaw = world.enemy_yaw[index];
    let shot = &mut world.gesso_state.shots[slot];
    shot.active = true;
    shot.owner = index as u16;
    shot.x = world.enemy_world_x[index] + scene_deg_sin(yaw) * 100.0f32;
    shot.y = world.enemy_world_y[index];
    shot.z = world.enemy_world_z[index] + scene_deg_cos(yaw) * 100.0f32;
    shot.vx = vx;
    shot.vy = vy;
    shot.vz = vz;
    shot.gravity = params.pollute_obj_gravity;
    world.gesso_state.pollution_timer[index] = 0i32;
    world.gesso_state.nerve[index] = GESSO_NERVE_POLLUTE;
    world.gesso_state.nerve_time[index] = 0i32;
    if world.gesso_state.right_side_up[index] {
        gesso_set_anm(world, index, GESSO_ANM_SPIT);
    } else {
        gesso_set_anm(world, index, 17u8);
    }
    world.gesso_state.counters.pollution_shots =
        world.gesso_state.counters.pollution_shots.saturating_add(1u32);
    if audible {
        gesso_emit(world, index, sfx, crate::sound::SFX_KUKKU_SHOT, true);
    } else {
        world.gesso_state.pending_shot_sound[index] = true;
    }
    true
}

fn gesso_can_attack(world: &World, index: usize) -> bool {
    let params = world.gesso_state.params;
    let scale = world.gesso_state.body_scale[index];
    let dx = world.real_x - world.enemy_world_x[index];
    let dz = world.real_z - world.enemy_world_z[index];
    let dy = if world.real_y > world.enemy_world_y[index] {
        world.real_y - world.enemy_world_y[index]
    } else {
        world.enemy_world_y[index] - world.real_y
    };
    dx * dx + dz * dz <= params.attack_radius * scale * params.attack_radius * scale
        && dy <= params.attack_height * scale
}

fn gesso_can_pollute(world: &World, index: usize) -> bool {
    let params = world.gesso_state.params;
    gesso_in_sight(
        world,
        index,
        params.pollution_length,
        params.search_angle_on_obj,
        0.0f32,
    )
}

fn gesso_punch_hit(
    world: &mut World,
    index: usize,
    sfx: &mut crate::sound::Sfx,
    needs_respawn: &mut bool,
) {
    if world.hurt_cooldown > 0.0f32 || !gesso_can_attack(world, index) { return; }
    if world.real_mode != 0u32 {
        if let Some(rt) = world.stage_rt.as_mut() {
            rt.scene_enemy_touch = rt.scene_enemy_touch.saturating_add(1u32);
        }
    }
    if world.health > 0u32 { world.health = world.health - 1u32; }
    world.water = world.water - 18.0f32;
    if world.water < 0.0f32 { world.water = 0.0f32; }
    world.hurt_cooldown = 1.2f32;
    world.core.hurt_flash = 0.6f32;
    world.core.velocity_y = -260.0f32;
    world.core.grounded = false;
    world.core.jump_played = true;
    let target = world.core.enemy_x[index];
    let center_x = world.core.player_x + PLAYER_SIZE * 0.5f32;
    if target > center_x {
        world.core.player_x = world.core.player_x - 28.0f32;
    } else {
        world.core.player_x = world.core.player_x + 28.0f32;
    }
    crate::sound::hurt(sfx);
    crate::rumble::enqueue_damage(world.player_prm.motor_return);
    if world.health == 0u32 { *needs_respawn = true; }
    world.gesso_state.counters.punch_hits =
        world.gesso_state.counters.punch_hits.saturating_add(1u32);
}

fn gesso_roll_check(world: &World, index: usize) -> u8 {
    if world.gesso_state.attack_cooldown[index] != 0i32 { return 0u8; }
    let params = world.gesso_state.params;
    let dx = world.real_x - world.enemy_world_x[index];
    let dz = world.real_z - world.enemy_world_z[index];
    let distance_sq = dx * dx + dz * dz;
    let vertical_good = if world.gesso_state.right_side_up[index] {
        world.enemy_world_y[index] > world.real_y + 10.0f32
    } else {
        world.enemy_world_y[index] < world.real_y - 10.0f32
    };
    if vertical_good
        && gesso_in_sight(
            world,
            index,
            params.search_length_on_obj,
            params.search_angle_on_obj,
            params.search_aware_on_obj,
        )
    {
        return 1u8;
    }
    if world.gesso_state.right_side_up[index]
        && distance_sq < params.turn_length * params.turn_length
        && !gesso_in_sight(
            world,
            index,
            params.search_length_on_obj,
            params.search_angle_on_obj,
            0.0f32,
        )
    {
        return 2u8;
    }
    0u8
}

fn gesso_start_roll(world: &mut World, index: usize) {
    world.gesso_state.body_state[index] = GESSO_STATE_ROLL;
    world.gesso_state.nerve[index] = GESSO_NERVE_ROLL;
    world.gesso_state.nerve_time[index] = 0i32;
    world.gesso_state.turn_angle[index] = 0.0f32;
    if world.gesso_state.right_side_up[index] {
        gesso_set_anm(world, index, GESSO_ANM_ROLL_UP);
    } else {
        gesso_set_anm(world, index, GESSO_ANM_ROLL_DOWN);
    }
    world.gesso_state.counters.rolls =
        world.gesso_state.counters.rolls.saturating_add(1u32);
}

fn gesso_end_roll(world: &mut World, index: usize) {
    world.gesso_state.right_side_up[index] = !world.gesso_state.right_side_up[index];
    world.gesso_state.body_state[index] = GESSO_STATE_CHILL;
    world.gesso_state.nerve[index] = GESSO_NERVE_WANDER;
    world.gesso_state.nerve_time[index] = 0i32;
    world.gesso_state.velocity_x[index] = 0.0f32;
    world.gesso_state.velocity_y[index] = 0.0f32;
    world.gesso_state.velocity_z[index] = 0.0f32;
    gesso_set_anm(world, index, GESSO_ANM_WAIT);
}

fn gesso_start_turn(world: &mut World, index: usize) {
    world.gesso_state.nerve[index] = GESSO_NERVE_TURN;
    world.gesso_state.nerve_time[index] = 0i32;
    world.gesso_state.turn_angle[index] = 0.0f32;
    gesso_set_anm(world, index, GESSO_ANM_TURN);
    world.gesso_state.counters.turns =
        world.gesso_state.counters.turns.saturating_add(1u32);
}

fn gesso_tick_fall(
    world: &mut World,
    index: usize,
    params: crate::prm::GessoParams,
    anm_end: bool,
) {
    let gravity = if world.gesso_state.right_side_up[index] {
        params.drop_gravity_y * 0.5f32
    } else {
        params.drop_gravity_y
    };
    world.gesso_state.velocity_y[index] -= gravity;
    if world.gesso_state.velocity_y[index] < -40.0f32 {
        world.gesso_state.velocity_y[index] = -40.0f32;
    }
    world.gesso_state.velocity_x[index] *= 0.99f32;
    world.gesso_state.velocity_z[index] *= 0.99f32;
    world.enemy_world_y[index] += world.gesso_state.velocity_y[index];
    let phase = world.gesso_state.fall_phase[index];
    if phase == GESSO_FALL_PHASE_LAND
        && world.enemy_world_y[index] <= world.enemy_ground_y[index]
    {
        world.enemy_world_y[index] = world.enemy_ground_y[index];
        world.gesso_state.velocity_y[index] = 0.0f32;
        world.enemy_airborne[index] = false;
        if gesso_check_ground_water(world, index) {
            gesso_die_in_water(world, index);
            return;
        }
    }
    if phase == GESSO_FALL_PHASE_START {
        world.gesso_state.fall_offset[index] *= 0.8f32;
        if anm_end {
            world.gesso_state.fall_phase[index] = GESSO_FALL_PHASE_DROP;
            gesso_set_anm(world, index, GESSO_ANM_FALL);
        }
        return;
    }
    if phase == GESSO_FALL_PHASE_DROP {
        world.gesso_state.fall_offset[index] *= 0.8f32;
        if world.enemy_world_y[index] <= world.enemy_ground_y[index] {
            world.enemy_world_y[index] = world.enemy_ground_y[index];
            world.gesso_state.velocity_y[index] = 0.0f32;
            world.enemy_airborne[index] = false;
            if anm_end {
                if gesso_check_ground_water(world, index) {
                    gesso_die_in_water(world, index);
                    return;
                }
                world.gesso_state.fall_phase[index] = GESSO_FALL_PHASE_LAND;
                gesso_set_anm(world, index, GESSO_ANM_LAND);
            }
        }
        return;
    }
    world.enemy_yaw[index] *= 0.8f32;
    world.enemy_base_yaw[index] *= 0.8f32;
    if anm_end {
        world.gesso_state.right_side_up[index] = true;
        world.gesso_state.body_state[index] = GESSO_STATE_CHILL;
        world.gesso_state.nerve[index] = GESSO_NERVE_WANDER;
        world.gesso_state.nerve_time[index] = 0i32;
        world.gesso_state.fall_phase[index] = GESSO_FALL_PHASE_START;
        world.gesso_state.fall_offset[index] = 0.0f32;
        world.gesso_state.velocity_x[index] = 0.0f32;
        world.gesso_state.velocity_y[index] = 0.0f32;
        world.gesso_state.velocity_z[index] = 0.0f32;
        world.enemy_airborne[index] = false;
        gesso_set_anm(world, index, GESSO_ANM_WAIT);
    }
}

fn gesso_tick_step(
    world: &mut World,
    index: usize,
    sfx: &mut crate::sound::Sfx,
    audible: bool,
    needs_respawn: &mut bool,
) {
    if index >= ENEMY_COUNT || world.enemy_kind[index] != 11u8 { return; }
    let params = world.gesso_state.params;
    let mut cooldown = world.gesso_state.spray_cooldown[index];
    if cooldown > 0i32 {
        cooldown += 1i32;
        if cooldown > GESSO_SPRAY_COOLDOWN { cooldown = 0i32; }
    }
    world.gesso_state.spray_cooldown[index] = cooldown;
    let mut attack_cooldown = world.gesso_state.attack_cooldown[index];
    if attack_cooldown > 0i32 {
        attack_cooldown += 1i32;
        if attack_cooldown > GESSO_ATTACK_COOLDOWN_LIMIT { attack_cooldown = 0i32; }
    }
    world.gesso_state.attack_cooldown[index] = attack_cooldown;
    world.gesso_state.nerve_time[index] += 1i32;
    world.gesso_state.pollution_timer[index] += 1i32;
    let anm_end = gesso_advance_anm(world, index);
    let nerve = world.gesso_state.nerve[index];
    if nerve == GESSO_NERVE_FREEZE {
        if world.gesso_state.anm_index[index] == GESSO_ANM_FREEZE_START && anm_end {
            gesso_set_anm(world, index, GESSO_ANM_FREEZE_LOOP);
        } else if world.gesso_state.anm_index[index] == GESSO_ANM_FREEZE_LOOP && anm_end
            && world.gesso_state.nerve_time[index] > params.freeze_wait as i32
            && !world.gesso_state.freeze_spray_pending[index]
        {
            gesso_set_anm(world, index, GESSO_ANM_FREEZE_END);
        }
        if world.gesso_state.nerve_time[index] > params.freeze_wait as i32 {
            let extend = world.gesso_state.freeze_spray_pending[index];
            world.gesso_state.freeze_spray_pending[index] = false;
            if !extend {
                world.gesso_state.nerve[index] = GESSO_NERVE_WANDER;
                world.gesso_state.nerve_time[index] = 0i32;
                world.enemy_airborne[index] = false;
                gesso_set_anm(world, index, GESSO_ANM_WAIT);
            }
        }
        return;
    }
    if nerve == GESSO_NERVE_FALL {
        gesso_tick_fall(world, index, params, anm_end);
        return;
    }
    if nerve == GESSO_NERVE_POLLUTE {
        if anm_end {
            world.gesso_state.nerve[index] = GESSO_NERVE_WANDER;
            world.gesso_state.nerve_time[index] = 0i32;
            gesso_set_anm(world, index, GESSO_ANM_WAIT);
        }
        return;
    }
    if nerve == GESSO_NERVE_PUNCH {
        if world.gesso_state.anm_frame[index] == 10i32 && !world.gesso_state.punch_hit[index] {
            world.gesso_state.punch_hit[index] = true;
            gesso_punch_hit(world, index, sfx, needs_respawn);
        }
        if anm_end {
            world.gesso_state.nerve[index] = GESSO_NERVE_WANDER;
            world.gesso_state.nerve_time[index] = 0i32;
            gesso_set_anm(world, index, GESSO_ANM_WAIT);
        }
        return;
    }
    if nerve == GESSO_NERVE_ROLL {
        if world.gesso_state.nerve_time[index] >= 2i32 && anm_end {
            gesso_end_roll(world, index);
        }
        return;
    }
    if nerve == GESSO_NERVE_TURN {
        let mut angle = world.gesso_state.turn_angle[index] + GESSO_TURN_STEP;
        if angle <= GESSO_TURN_LIMIT {
            world.enemy_yaw[index] += GESSO_TURN_STEP;
            world.enemy_base_yaw[index] += GESSO_TURN_STEP;
            world.gesso_state.turn_angle[index] = angle;
        } else if anm_end {
            world.gesso_state.turn_angle[index] = 0.0f32;
            world.gesso_state.stay_flip[index] = !world.gesso_state.stay_flip[index];
            world.gesso_state.nerve[index] = GESSO_NERVE_WANDER;
            world.gesso_state.nerve_time[index] = 0i32;
            gesso_set_anm(world, index, GESSO_ANM_WAIT);
        }
        return;
    }
    let body = world.gesso_state.body_state[index];
    if body != GESSO_STATE_WANDER {
        let check = gesso_roll_check(world, index);
        if check == 1u8 {
            gesso_start_roll(world, index);
            return;
        }
        if check == 2u8 {
            gesso_start_turn(world, index);
            return;
        }
        if world.gesso_state.pollution_timer[index] > params.pollution_interval as i32
            && gesso_can_pollute(world, index)
        {
            gesso_fire_pollution(world, index, sfx, audible);
        }
        return;
    }
    if world.gesso_state.attack_cooldown[index] == 0i32
        && world.gesso_state.nerve_time[index] >= params.attack_wait as i32
        && gesso_can_attack(world, index)
    {
        world.gesso_state.nerve[index] = GESSO_NERVE_PUNCH;
        world.gesso_state.nerve_time[index] = 0i32;
        world.gesso_state.attack_cooldown[index] = 1i32;
        world.gesso_state.punch_hit[index] = false;
        gesso_set_anm(world, index, GESSO_ANM_PUNCH);
        world.gesso_state.counters.punches =
            world.gesso_state.counters.punches.saturating_add(1u32);
        return;
    }
    if world.gesso_state.pollution_timer[index] > params.pollution_interval as i32
        && gesso_can_pollute(world, index)
    {
        gesso_fire_pollution(world, index, sfx, audible);
    }
}

pub fn gesso_tick(world: &mut World, index: usize, sfx: &mut crate::sound::Sfx) {
    let mut needs_respawn = false;
    gesso_tick_step(world, index, sfx, true, &mut needs_respawn);
}

pub fn gesso_spray(world: &mut World, index: usize, sfx: &mut crate::sound::Sfx) {
    if index >= ENEMY_COUNT || world.enemy_kind[index] != 11u8 { return; }
    let distance = world_enemy_sfx_distance(world, index);
    crate::sound::w_hit_ok_at(sfx, distance);
    world.gesso_state.counters.water_feedbacks =
        world.gesso_state.counters.water_feedbacks.saturating_add(1u32);
    world.gesso_state.counters.water_hits =
        world.gesso_state.counters.water_hits.saturating_add(1u32);
    if world.gesso_state.spray_cooldown[index] > 0i32 { return; }
    world.gesso_state.spray_cooldown[index] = 1i32;
    let nerve = world.gesso_state.nerve[index];
    world.gesso_state.freeze_spray_pending[index] = nerve == GESSO_NERVE_FREEZE;
    if nerve == GESSO_NERVE_FALL || nerve == GESSO_NERVE_FREEZE
        || nerve == GESSO_NERVE_POLLUTE || nerve == GESSO_NERVE_PUNCH
    {
        return;
    }
    let away = gesso_away_vector(world, index);
    let body = world.gesso_state.body_state[index];
    if body == GESSO_STATE_CHILL {
        let upright = world.gesso_state.right_side_up[index];
        if upright {
            let mut vx = away.0 * world.gesso_state.params.hit_water_spxz;
            let mut vz = away.1 * world.gesso_state.params.hit_water_spxz;
            if vx.abs() < 5.0f32 { vx = if vx > 0.0f32 { 5.0f32 } else { -5.0f32 }; }
            if vz.abs() < 5.0f32 { vz = if vz > 0.0f32 { 5.0f32 } else { -5.0f32 }; }
            world.gesso_state.velocity_x[index] = vx;
            world.gesso_state.velocity_y[index] = 0.0f32;
            world.gesso_state.velocity_z[index] = vz;
            world.enemy_world_y[index] += 2.0f32;
            world.gesso_state.counters.water_knockbacks =
                world.gesso_state.counters.water_knockbacks.saturating_add(1u32);
        } else {
            world.gesso_state.velocity_x[index] = 0.0f32;
            world.gesso_state.velocity_y[index] = 0.0f32;
            world.gesso_state.velocity_z[index] = 0.0f32;
            world.enemy_world_y[index] -= 200.0f32;
        }
        world.enemy_airborne[index] = true;
        world.gesso_state.body_state[index] = GESSO_STATE_FALL;
        world.gesso_state.nerve[index] = GESSO_NERVE_FALL;
        world.gesso_state.nerve_time[index] = 0i32;
        world.gesso_state.fall_phase[index] = GESSO_FALL_PHASE_START;
        world.gesso_state.fall_offset[index] = 0.0f32;
        if upright {
            gesso_set_anm(world, index, GESSO_ANM_FALL_START_UP);
        } else {
            gesso_set_anm(world, index, GESSO_ANM_FALL_START_DOWN);
        }
        world.gesso_state.counters.falls =
            world.gesso_state.counters.falls.saturating_add(1u32);
        return;
    }
    world.gesso_state.velocity_x[index] = away.0 * 4.0f32;
    world.gesso_state.velocity_y[index] = 5.0f32;
    world.gesso_state.velocity_z[index] = away.1 * 4.0f32;
    world.enemy_world_y[index] += 2.0f32;
    world.enemy_airborne[index] = true;
    if gesso_check_drop_in_water(world, index) {
        gesso_enter_water_fall(world, index);
        return;
    }
    world.gesso_state.nerve[index] = GESSO_NERVE_FREEZE;
    world.gesso_state.nerve_time[index] = 0i32;
    gesso_set_anm(world, index, GESSO_ANM_FREEZE_START);
    world.gesso_state.counters.freezes =
        world.gesso_state.counters.freezes.saturating_add(1u32);
}

pub fn pollution_hit(world: &mut World) {
    world.gesso_state.counters.pollution_hits =
        world.gesso_state.counters.pollution_hits.saturating_add(1u32);
    world.pollution_degree = world.pollution_degree
        .saturating_add(crate::pollution::POLLUTION_HIT_INCREASE);
}

pub fn pollution_spray(world: &mut World, range: f32) {
    if !world.core.spraying || range <= 0.0f32 || world.pollution_clean_cooldown != 0u32 {
        return;
    }
    let inside = match world.stage_rt.as_ref() {
        Some(rt) => crate::pollution::spray_contains(rt.pollution_runtime(), world.real_x, world.real_y, world.real_z, range),
        None => false,
    };
    if inside {
        world.pollution_degree = world.pollution_degree
            .saturating_sub(crate::pollution::POLLUTION_CLEAN_STEP);
        world.pollution_clean_cooldown = crate::pollution::POLLUTION_CLEAN_COOLDOWN;
    }
}

pub fn script_pollution_degree(world: &World) -> u32 {
    world.pollution_degree
}

pub fn gesso_advance_shots(world: &mut World, sfx: &mut crate::sound::Sfx) {
    let mut slot: usize = 0usize;
    while slot < world.gesso_state.shots.len() {
        if world.gesso_state.shots[slot].active {
            let owner = world.gesso_state.shots[slot].owner as usize;
            let hurt_distance = if owner < ENEMY_COUNT {
                world_enemy_sfx_distance(world, owner)
            } else {
                0.0f32
            };
            let shot = &mut world.gesso_state.shots[slot];
            shot.vy -= shot.gravity;
            shot.x += shot.vx;
            shot.y += shot.vy;
            shot.z += shot.vz;
            let dx = if shot.x > world.real_x { shot.x - world.real_x } else { world.real_x - shot.x };
            let dy = if shot.y > world.real_y { shot.y - world.real_y } else { world.real_y - shot.y };
            let dz = if shot.z > world.real_z { shot.z - world.real_z } else { world.real_z - shot.z };
            if dx * dx + dz * dz < 900.0f32 && dy < 90.0f32 {
                shot.active = false;
                pollution_hit(world);
                if world.enemy_count > 0usize {
                    crate::sound::sfx_trigger_at(sfx, crate::sound::SFX_HURT, hurt_distance);
                }
            }
        }
        slot += 1usize;
    }
}

fn gesso_flush_sounds(world: &mut World, sfx: &mut crate::sound::Sfx) {
    let mut index: usize = 0usize;
    while index < ENEMY_COUNT {
        if world.gesso_state.pending_shot_sound[index] {
            world.gesso_state.pending_shot_sound[index] = false;
            gesso_emit(world, index, sfx, crate::sound::SFX_KUKKU_SHOT, true);
        }
        if world.gesso_state.pending_hurt_sound[index] {
            world.gesso_state.pending_hurt_sound[index] = false;
            gesso_emit(world, index, sfx, crate::sound::SFX_HURT, true);
        }
        if world.gesso_state.pending_water_sound[index] {
            world.gesso_state.pending_water_sound[index] = false;
            let distance = world_enemy_sfx_distance(world, index);
            crate::sound::to_water_at(sfx, distance);
        }
        index += 1usize;
    }
}

pub fn update_gesso_system(
    world: &mut World,
    sfx: &mut crate::sound::Sfx,
    step: f32,
    needs_respawn: &mut bool,
) {
    if world.scene_wired == 0u32 || world.real_mode == 0u32 { return; }
    world.gesso_state.acc += step * 60.0f32;
    let mut ticks = world.gesso_state.acc as u32;
    world.gesso_state.acc -= ticks as f32;
    if ticks > 8u32 { ticks = 8u32; }
    let mut tick_index: u32 = 0u32;
    while tick_index < ticks {
        let mut enemy_index: usize = 0usize;
        while enemy_index < world.enemy_count && enemy_index < ENEMY_COUNT {
            if world.enemy_scene[enemy_index] && world.enemy_active[enemy_index]
                && world.enemy_kind[enemy_index] == 11u8
            {
                gesso_tick_step(world, enemy_index, sfx, false, needs_respawn);
            }
            enemy_index += 1usize;
        }
        gesso_advance_shots(world, sfx);
        tick_index += 1u32;
    }
    gesso_flush_sounds(world, sfx);
}

fn pakkun_emit(world: &World, index: usize, sfx: &mut crate::sound::Sfx, sound_id: u32) {
    let distance = world_enemy_sfx_distance(world, index);
    crate::sound::sfx_trigger_at(sfx, sound_id, distance);
}

fn world_pakkun_params(world: &World, index: usize) -> crate::prm::PakkunParams {
    if index < ENEMY_COUNT && world.pakkun_state.stay_enemy[index] {
        return world.pakkun_state.stay_params;
    }
    world.pakkun_state.params
}

fn pakkun_distance_sq(world: &World, index: usize) -> f32 {
    let dx = world.real_x - world.enemy_world_x[index];
    let dz = world.real_z - world.enemy_world_z[index];
    dx * dx + dz * dz
}

fn pakkun_appear_seed(world: &mut World, index: usize) {
    if index >= world.pakkun_state.seeds.len() { return; }
    let seed = &mut world.pakkun_state.seeds[index];
    seed.active = true;
    seed.owner = index as u16;
    seed.state = PAKKUN_SEED_APPEAR;
    seed.x = world.enemy_world_x[index];
    seed.y = world.enemy_world_y[index] - 50.0f32;
    seed.z = world.enemy_world_z[index];
    seed.vx = 0.0f32;
    seed.vy = 0.0f32;
    seed.vz = 0.0f32;
    world.pakkun_state.seed_state[index] = PAKKUN_SEED_APPEAR;
    world.pakkun_state.counters.seed_appears =
        world.pakkun_state.counters.seed_appears.saturating_add(1u32);
}

fn pakkun_set_seed(world: &mut World, index: usize) {
    if index >= world.pakkun_state.seeds.len() { return; }
    let seed = &mut world.pakkun_state.seeds[index];
    seed.active = true;
    seed.state = PAKKUN_SEED_SET;
    seed.x = world.enemy_world_x[index];
    seed.y = world.enemy_world_y[index] - 50.0f32;
    seed.z = world.enemy_world_z[index];
    world.pakkun_state.seed_state[index] = PAKKUN_SEED_SET;
    world.pakkun_state.counters.seed_sets =
        world.pakkun_state.counters.seed_sets.saturating_add(1u32);
}

fn pakkun_hide_seed(world: &mut World, index: usize) {
    if index >= world.pakkun_state.seeds.len() { return; }
    let seed = &mut world.pakkun_state.seeds[index];
    seed.active = false;
    seed.state = PAKKUN_SEED_HIDE;
    seed.vx = 0.0f32;
    seed.vy = PAKKUN_SEED_GROUND_VY;
    seed.vz = 0.0f32;
    seed.rebirths = seed.rebirths.saturating_add(1u32);
    world.pakkun_state.seed_state[index] = PAKKUN_SEED_HIDE;
}

fn pakkun_launch_seed(world: &mut World, index: usize, sfx: &mut crate::sound::Sfx) {
    if index >= world.pakkun_state.seeds.len() { return; }
    let params = world_pakkun_params(world, index);
    let dx = world.real_x - world.enemy_world_x[index];
    let dz = world.real_z - world.enemy_world_z[index];
    let length = f32::sqrt(dx * dx + dz * dz);
    let mut vx = 0.0f32;
    let mut vz = params.seed_speed_s;
    if length > 0.001f32 {
        vx = dx / length * params.seed_speed_s;
        vz = dz / length * params.seed_speed_s;
    }
    let seed = &mut world.pakkun_state.seeds[index];
    seed.active = true;
    seed.state = PAKKUN_SEED_SHOOT;
    seed.x = world.enemy_world_x[index];
    seed.y = world.enemy_world_y[index] - 50.0f32;
    seed.z = world.enemy_world_z[index];
    seed.vx = vx;
    seed.vy = PAKKUN_SEED_LAUNCH_VY;
    seed.vz = vz;
    world.pakkun_state.seed_state[index] = PAKKUN_SEED_SHOOT;
    world.pakkun_state.counters.seed_launches =
        world.pakkun_state.counters.seed_launches.saturating_add(1u32);
    pakkun_emit(world, index, sfx, crate::sound::SFX_PROJECTILE);
}

fn pakkun_advance_seed(world: &mut World, index: usize) {
    if index >= world.pakkun_state.seeds.len() { return; }
    if !world.pakkun_state.seeds[index].active { return; }
    let state = world.pakkun_state.seeds[index].state;
    if state != PAKKUN_SEED_SHOOT && state != PAKKUN_SEED_CIRCLE { return; }
    let params = world_pakkun_params(world, index);
    let gravity = if state == PAKKUN_SEED_CIRCLE {
        params.seed_gravity_c
    } else {
        params.seed_gravity_s
    };
    let seed = &mut world.pakkun_state.seeds[index];
    seed.vy -= gravity;
    seed.x += seed.vx;
    seed.y += seed.vy;
    seed.z += seed.vz;
    if seed.y > world.enemy_ground_y[index] { return; }
    seed.y = world.enemy_ground_y[index];
    let impact = f32::abs(seed.vy);
    if impact < 1.0f32 {
        pakkun_hide_seed(world, index);
        world.pakkun_state.counters.seed_grounds =
            world.pakkun_state.counters.seed_grounds.saturating_add(1u32);
        return;
    }
    if state == PAKKUN_SEED_SHOOT {
        seed.vx *= 0.8f32;
        seed.vz *= 0.8f32;
        seed.vy = 0.1f32 * impact;
    } else {
        seed.vx *= 0.4f32;
        seed.vz *= 0.4f32;
        seed.vy = 0.4f32 * impact;
    }
    world.pakkun_state.counters.seed_bounces =
        world.pakkun_state.counters.seed_bounces.saturating_add(1u32);
}

fn pakkun_set_anm(world: &mut World, index: usize, anm: u8) {
    if index >= ENEMY_COUNT { return; }
    world.pakkun_state.anm_index[index] = anm;
    world.pakkun_state.anm_frame[index] = 0i32;
    if anm == PAKKUN_ANM_SET {
        world.pakkun_state.counters.anm_set_cues =
            world.pakkun_state.counters.anm_set_cues.saturating_add(1u32);
    } else if anm == PAKKUN_ANM_WAIT {
        world.pakkun_state.counters.anm_wait_cues =
            world.pakkun_state.counters.anm_wait_cues.saturating_add(1u32);
    } else if anm == PAKKUN_ANM_HIDE {
        world.pakkun_state.counters.anm_hide_cues =
            world.pakkun_state.counters.anm_hide_cues.saturating_add(1u32);
    } else if anm == PAKKUN_ANM_SHOOT {
        world.pakkun_state.counters.anm_shoot_entries =
            world.pakkun_state.counters.anm_shoot_entries.saturating_add(1u32);
    } else if anm == PAKKUN_ANM_UNK6 {
        world.pakkun_state.counters.anm_unk6_cues =
            world.pakkun_state.counters.anm_unk6_cues.saturating_add(1u32);
    } else if anm == PAKKUN_ANM_UNK4 {
        world.pakkun_state.counters.anm_unk4_cues =
            world.pakkun_state.counters.anm_unk4_cues.saturating_add(1u32);
    } else if anm == PAKKUN_ANM_UNK5 {
        world.pakkun_state.counters.anm_unk5_cues =
            world.pakkun_state.counters.anm_unk5_cues.saturating_add(1u32);
    } else if anm == PAKKUN_ANM_CRUSH_TO_HIDE {
        world.pakkun_state.counters.anm_crush_hide_cues =
            world.pakkun_state.counters.anm_crush_hide_cues.saturating_add(1u32);
    }
}

fn pakkun_anm_entry(world: &mut World, index: usize, nerve: u8) {
    let current = world.pakkun_state.anm_index[index];
    if nerve == PAKKUN_NERVE_APPEAR || nerve == PAKKUN_NERVE_STAY_APPEAR {
        if current != PAKKUN_ANM_SET { pakkun_set_anm(world, index, PAKKUN_ANM_SET); }
    } else if nerve == PAKKUN_NERVE_STAY {
        if current != PAKKUN_ANM_WAIT { pakkun_set_anm(world, index, PAKKUN_ANM_WAIT); }
    } else if nerve == PAKKUN_NERVE_HIDE {
        if current != PAKKUN_ANM_HIDE { pakkun_set_anm(world, index, PAKKUN_ANM_HIDE); }
    } else if nerve == PAKKUN_NERVE_SHOOT {
        if current != PAKKUN_ANM_SHOOT { pakkun_set_anm(world, index, PAKKUN_ANM_SHOOT); }
    } else if nerve == PAKKUN_NERVE_FREEZE {
        if current != PAKKUN_ANM_UNK6 { pakkun_set_anm(world, index, PAKKUN_ANM_UNK6); }
    } else if nerve == PAKKUN_NERVE_STAY_HIDE {
        if current != PAKKUN_ANM_CRUSH_TO_HIDE {
            pakkun_set_anm(world, index, PAKKUN_ANM_HIDE);
        }
    }
}

fn pakkun_advance_freeze_anm(world: &mut World, index: usize) -> bool {
    let anm = world.pakkun_state.anm_index[index];
    let cue_frame = pakkun_anm_cue_frame(world, anm);
    if world.pakkun_state.anm_frame[index] < cue_frame { return false; }
    if world.pakkun_state.freeze_pending[index] {
        world.pakkun_state.freeze_pending[index] = false;
        pakkun_set_anm(world, index, PAKKUN_ANM_UNK4);
        return false;
    }
    if anm == PAKKUN_ANM_UNK6 { return true; }
    if anm == PAKKUN_ANM_UNK4 {
        pakkun_set_anm(world, index, PAKKUN_ANM_UNK5);
        return false;
    }
    if anm == PAKKUN_ANM_UNK5 {
        world.pakkun_state.counters.anm_freeze_cycles =
            world.pakkun_state.counters.anm_freeze_cycles.saturating_add(1u32);
        return true;
    }
    false
}

fn pakkun_enter_stay(world: &mut World, index: usize) {
    world.pakkun_state.nerve[index] = PAKKUN_NERVE_STAY;
    world.pakkun_state.nerve_time[index] = 0i32;
    pakkun_anm_entry(world, index, PAKKUN_NERVE_STAY);
    world.pakkun_state.counters.stays =
        world.pakkun_state.counters.stays.saturating_add(1u32);
}

fn pakkun_tick_step(world: &mut World, index: usize, sfx: &mut crate::sound::Sfx) {
    if index >= ENEMY_COUNT || world.enemy_kind[index] != 12u8 { return; }
    let params = world_pakkun_params(world, index);
    let mut cooldown = world.pakkun_state.spray_cooldown[index];
    if cooldown > 0i32 {
        cooldown += 1i32;
        if cooldown > PAKKUN_SPRAY_COOLDOWN { cooldown = 0i32; }
    }
    world.pakkun_state.spray_cooldown[index] = cooldown;
    world.pakkun_state.nerve_time[index] += 1i32;
    let anm = world.pakkun_state.anm_index[index];
    let frame_limit = pakkun_anm_frame_limit(world, anm);
    if world.pakkun_state.anm_frame[index] < frame_limit {
        world.pakkun_state.anm_frame[index] += 1i32;
    }
    let time = world.pakkun_state.nerve_time[index];
    let nerve = world.pakkun_state.nerve[index];
    let anm_frame = world.pakkun_state.anm_frame[index];
    if nerve == PAKKUN_NERVE_FREEZE {
        let freeze_done = pakkun_advance_freeze_anm(world, index);
        pakkun_advance_seed(world, index);
        if freeze_done { pakkun_enter_stay(world, index); }
        return;
    }
    if nerve == PAKKUN_NERVE_STAY_HIDE {
        if world.pakkun_state.hide_timer[index] > 0i32 {
            world.pakkun_state.hide_timer[index] -= 1i32;
        }
        if world.pakkun_state.hide_timer[index] == 0i32 {
            world.pakkun_state.nerve[index] = PAKKUN_NERVE_STAY_APPEAR;
            world.pakkun_state.nerve_time[index] = 0i32;
            pakkun_anm_entry(world, index, PAKKUN_NERVE_STAY_APPEAR);
        }
        pakkun_advance_seed(world, index);
        return;
    }
    if nerve == PAKKUN_NERVE_STAY_APPEAR {
        if time >= PAKKUN_STAY_APPEAR_FRAMES { pakkun_enter_stay(world, index); }
        pakkun_advance_seed(world, index);
        return;
    }
    if nerve == PAKKUN_NERVE_GENERATE {
        if time == 1i32 { pakkun_appear_seed(world, index); }
        if time % PAKKUN_GENERATE_MOD == 0i32
            && world.pakkun_state.seed_state[index] == PAKKUN_SEED_APPEAR
            && pakkun_distance_sq(world, index)
                < params.generate_seed_dist * params.generate_seed_dist
        {
            pakkun_set_seed(world, index);
        }
        if world.pakkun_state.seed_state[index] == PAKKUN_SEED_SET
            && time >= PAKKUN_STAY_APPEAR_FRAMES + 1i32
        {
            pakkun_hide_seed(world, index);
        }
        if world.pakkun_state.seed_state[index] == PAKKUN_SEED_HIDE
            && time >= PAKKUN_STAY_APPEAR_FRAMES + 1i32
        {
            world.pakkun_state.nerve[index] = PAKKUN_NERVE_APPEAR;
            world.pakkun_state.nerve_time[index] = 0i32;
            world.pakkun_state.counters.appears =
                world.pakkun_state.counters.appears.saturating_add(1u32);
            pakkun_anm_entry(world, index, PAKKUN_NERVE_APPEAR);
        }
        pakkun_advance_seed(world, index);
        return;
    }
    if nerve == PAKKUN_NERVE_APPEAR {
        if time >= PAKKUN_STAY_APPEAR_FRAMES { pakkun_enter_stay(world, index); }
        pakkun_advance_seed(world, index);
        return;
    }
    if nerve == PAKKUN_NERVE_HIDE {
        if time >= PAKKUN_STAY_APPEAR_FRAMES {
            world.pakkun_state.nerve[index] = PAKKUN_NERVE_APPEAR;
            world.pakkun_state.nerve_time[index] = 0i32;
            world.pakkun_state.counters.appears =
                world.pakkun_state.counters.appears.saturating_add(1u32);
            pakkun_anm_entry(world, index, PAKKUN_NERVE_APPEAR);
        }
        pakkun_advance_seed(world, index);
        return;
    }
    if nerve == PAKKUN_NERVE_SHOOT {
        if anm_frame == PAKKUN_SHOOT_IN_FRAME {
            pakkun_appear_seed(world, index);
            pakkun_set_seed(world, index);
            world.pakkun_state.counters.anm_shoot_in_cues =
                world.pakkun_state.counters.anm_shoot_in_cues.saturating_add(1u32);
        }
        if anm_frame == PAKKUN_SHOOT_FRAME {
            pakkun_launch_seed(world, index, sfx);
            world.pakkun_state.counters.anm_shoot_fire_cues =
                world.pakkun_state.counters.anm_shoot_fire_cues.saturating_add(1u32);
        } else {
            pakkun_advance_seed(world, index);
        }
        if time >= PAKKUN_SHOOT_FRAME + PAKKUN_STAY_APPEAR_FRAMES {
            pakkun_enter_stay(world, index);
        }
        return;
    }
    if world.pakkun_state.force_shoot[index]
        || (time >= params.ready_time as i32
            && world.pakkun_state.seed_state[index] == PAKKUN_SEED_HIDE
            && pakkun_distance_sq(world, index)
                < params.shoot_range * params.shoot_range)
    {
        world.pakkun_state.nerve[index] = PAKKUN_NERVE_SHOOT;
        world.pakkun_state.nerve_time[index] = 0i32;
        world.pakkun_state.force_shoot[index] = false;
        world.pakkun_state.counters.shoots =
            world.pakkun_state.counters.shoots.saturating_add(1u32);
        pakkun_anm_entry(world, index, PAKKUN_NERVE_SHOOT);
    }
    pakkun_advance_seed(world, index);
}

pub fn pakkun_tick(world: &mut World, index: usize, sfx: &mut crate::sound::Sfx) {
    pakkun_tick_step(world, index, sfx);
}

pub fn pakkun_water_hit(world: &mut World, index: usize, sfx: &mut crate::sound::Sfx) {
    if index >= ENEMY_COUNT || world.enemy_kind[index] != 12u8 { return; }
    pakkun_emit(world, index, sfx, crate::sound::SFX_W_HIT_OK);
    world.pakkun_state.counters.water_feedbacks =
        world.pakkun_state.counters.water_feedbacks.saturating_add(1u32);
    world.pakkun_state.counters.water_hits =
        world.pakkun_state.counters.water_hits.saturating_add(1u32);
    world.pakkun_state.spray_cooldown[index] = 0i32;
    if world.real_y <= world.enemy_ground_y[index] + PAKKUN_WATER_IGNORE_HEIGHT { return; }
    world.pakkun_state.force_shoot[index] = true;
    world.pakkun_state.freeze_pending[index] = true;
    let health = world.core.enemy_health[index];
    if health > 5.0f32 {
        world.core.enemy_health[index] = health - 4.0f32;
        world.pakkun_state.counters.water_damage =
            world.pakkun_state.counters.water_damage.saturating_add(1u32);
    }
    let nerve = world.pakkun_state.nerve[index];
    if nerve == PAKKUN_NERVE_FREEZE || nerve == PAKKUN_NERVE_STAY_APPEAR
        || nerve == PAKKUN_NERVE_STAY_HIDE
    {
        return;
    }
    if world.pakkun_state.seed_state[index] == PAKKUN_SEED_HIDE {
        pakkun_hide_seed(world, index);
    }
    world.pakkun_state.nerve[index] = PAKKUN_NERVE_FREEZE;
    world.pakkun_state.nerve_time[index] = 0i32;
    world.pakkun_state.counters.freezes =
        world.pakkun_state.counters.freezes.saturating_add(1u32);
    pakkun_anm_entry(world, index, PAKKUN_NERVE_FREEZE);
}

pub fn pakkun_trample(world: &mut World, index: usize) {
    if index >= ENEMY_COUNT || world.enemy_kind[index] != 12u8 { return; }
    let nerve = world.pakkun_state.nerve[index];
    if nerve == PAKKUN_NERVE_STAY_APPEAR || nerve == PAKKUN_NERVE_STAY_HIDE { return; }
    world.pakkun_state.nerve[index] = PAKKUN_NERVE_STAY_HIDE;
    world.pakkun_state.nerve_time[index] = 0i32;
    pakkun_set_anm(world, index, PAKKUN_ANM_CRUSH_TO_HIDE);
    world.pakkun_state.hide_timer[index] = world_pakkun_params(world, index).damage_hide_time as i32;
    world.pakkun_state.counters.stomp_survives =
        world.pakkun_state.counters.stomp_survives.saturating_add(1u32);
}

pub fn update_pakkun_system(world: &mut World, sfx: &mut crate::sound::Sfx, step: f32) {
    if world.scene_wired == 0u32 || world.real_mode == 0u32 { return; }
    world.pakkun_state.acc += step * 60.0f32;
    let mut ticks = world.pakkun_state.acc as u32;
    world.pakkun_state.acc -= ticks as f32;
    if ticks > 8u32 { ticks = 8u32; }
    let mut tick_index: u32 = 0u32;
    while tick_index < ticks {
        let mut enemy_index: usize = 0usize;
        while enemy_index < world.enemy_count && enemy_index < ENEMY_COUNT {
            if world.enemy_scene[enemy_index] && world.enemy_active[enemy_index]
                && world.enemy_kind[enemy_index] == 12u8
            {
                pakkun_tick_step(world, enemy_index, sfx);
            }
            enemy_index += 1usize;
        }
        tick_index += 1u32;
    }
}

pub fn update_scene_enemy_behavior(world: &mut World, step: f32) {
    if world.scene_wired == 0u32 || world.real_mode == 0u32 { return; }
    let mut index = 0usize;
    while index < world.enemy_count && index < ENEMY_COUNT {
        if world.enemy_scene[index] && world.enemy_active[index] {
            let kind = world.enemy_kind[index];
            let tick_value = step * 60.0f32 + world.enemy_fade_acc[index];
            let ticks = tick_value as u32;
            world.enemy_fade_acc[index] = tick_value - ticks as f32;
            if kind == 4u8 && world.enemy_state[index] == 0u8 {
                advance_modoki_imitate(world, index, ticks);
            } else if scene_is_telesa_kind(kind) {
                advance_telesa_velocity(world, index, ticks);
                advance_telesa_ai(world, index, ticks);
                advance_telesa_flight(world, index, ticks);
                advance_telesa_motion(world, index, ticks);
                if world.enemy_telesa_state[index] == TELESA_STATE_FROZEN
                    && world.enemy_fly_height[index] <= 0.0f32
                    && f32::abs(world.enemy_bob_offset[index]) <= 0.001f32
                    && f32::abs(world.enemy_velocity_x[index]) <= 0.001f32
                    && f32::abs(world.enemy_velocity_y[index]) <= 0.001f32
                    && f32::abs(world.enemy_velocity_z[index]) <= 0.001f32
                    && !world.enemy_airborne[index]
                {
                    world.enemy_telesa_state[index] = TELESA_STATE_NORMAL;
                }
                let telesa_type = world.enemy_telesa_type[index];
                if kind == 1u8 && telesa_type == TELESA_TYPE_NORMAL
                    && world.enemy_fade_state[index] == FADE_STATE_INVISIBLE
                    && scene_modoki_near(world, index)
                {
                    world.enemy_fade_state[index] = FADE_STATE_FADE_IN;
                    world.enemy_fade_loop_timer[index] = 0.0f32;
                }
                advance_telesa_fade(world, index, ticks);
                if kind == 4u8 && world.enemy_state[index] == 0u8 {
                    world.enemy_aux.enemy_visible[index] = true;
                } else {
                    world.enemy_aux.enemy_visible[index] =
                        world.enemy_fade_state[index] != FADE_STATE_INVISIBLE;
                }
            } else if kind == 11u8 {
                world.enemy_aux.enemy_phase[index] = world.enemy_aux.enemy_phase[index] + step;
                world.core.enemy_dir[index] = if scene_deg_cos(world.enemy_yaw[index]) >= 0.0f32 {
                    1.0f32
                } else {
                    -1.0f32
                };
                world.enemy_state[index] = 0u8;
                world.enemy_aux.enemy_visible[index] = true;
            } else if kind == 12u8 {
                world.enemy_aux.enemy_phase[index] = world.enemy_aux.enemy_phase[index] + step;
                world.core.enemy_dir[index] = if scene_deg_cos(world.enemy_yaw[index]) >= 0.0f32 {
                    1.0f32
                } else {
                    -1.0f32
                };
                let pakkun_nerve = world.pakkun_state.nerve[index];
                world.enemy_state[index] = 0u8;
                world.enemy_aux.enemy_visible[index] = pakkun_nerve != PAKKUN_NERVE_HIDE
                    && pakkun_nerve != PAKKUN_NERVE_STAY_HIDE;
            } else if kind == 9u8 && !scene_kukku_wandering(world, index) {
                world.enemy_aux.enemy_phase[index] = world.enemy_aux.enemy_phase[index] + step;
                world.core.enemy_dir[index] = if scene_deg_cos(world.enemy_yaw[index]) >= 0.0f32 {
                    1.0f32
                } else {
                    -1.0f32
                };
                world.enemy_state[index] = 0u8;
                world.enemy_aux.enemy_visible[index] = true;
            } else if !advance_scene_graph_motion(world, index, step) {
                let pose = scene_enemy_pose(world, index, step);
                world.enemy_aux.enemy_phase[index] = pose.0;
                world.core.enemy_dir[index] = if pose.1 >= 0.0f32 { 1.0f32 } else { -1.0f32 };
                world.enemy_yaw[index] = pose.2;
                world.enemy_state[index] = 0u8;
                world.enemy_aux.enemy_visible[index] = true;
                if kind != 3u8 && kind != 5u8 && kind != 6u8 && kind != 7u8 {
                    world.enemy_world_x[index] = world.enemy_home_x[index] + pose.1 * pose.3;
                    world.enemy_world_z[index] = world.enemy_home_z[index] + pose.1 * pose.3 * 0.25f32;
                }
            }
        }
        index += 1usize;
    }
    world_hamu_advance_serial(world);
    world_hamu_advance_search(world);
}

pub fn world_hamu_collect_search_candidates(
    rt: &crate::stage::StageRuntime,
) -> crate::hamukuri::HamuSearchTargetList {
    let mut candidates = crate::hamukuri::hamu_search_target_list_create();
    let mut index: usize = 0usize;
    while index < rt.scene_objects.len() && candidates.count < crate::hamukuri::HAMU_SEARCH_SLOTS {
        let object = &rt.scene_objects[index];
        let name = &object.name[0..object.name_len as usize];
        if crate::stage::scene_is_football(name) {
            let active = object.actor != 0xffffu16 && object.kind != 0u8;
            crate::hamukuri::hamu_search_target_add(
                &mut candidates,
                active,
                true,
                object.x,
                object.y,
                object.z,
            );
        }
        index += 1usize;
    }
    candidates
}

pub fn world_hamu_advance_search(world: &mut World) {
    let mut index: usize = 0usize;
    while index < world.enemy_count && index < ENEMY_COUNT {
        if world.enemy_scene[index] && world.enemy_active[index]
            && world.enemy_kind[index] == 10u8 && !world.enemy_airborne[index]
            && !world.hamu_state.serial.wall_die[index]
            && !world.hamu_state.serial.jitabata[index]
        {
            let found = crate::hamukuri::hamu_search_tick(
                &mut world.hamu_state.serial,
                world.hamu_state.params,
                index,
                world.enemy_world_x[index],
                world.enemy_world_y[index],
                world.enemy_world_z[index],
            );
            if found.acquired != 0u32 {
                world.hamu_state.search_acquisitions =
                    world.hamu_state.search_acquisitions.saturating_add(1u32);
                world.hamu_state.last_search_target = found.target;
                world.hamu_state.last_search_goal_x = found.x;
                world.hamu_state.last_search_goal_y = found.y;
                world.hamu_state.last_search_goal_z = found.z;
                world.enemy_aux.enemy_target_x[index] = found.x;
                world.enemy_aux.enemy_target_y[index] = found.y;
                world.enemy_aux.enemy_target_z[index] = found.z;
            }
        }
        index += 1usize;
    }
}

fn world_hamu_advance_serial(world: &mut World) {
    let hamu_output = crate::hamukuri::hamu_serial_tick(
        &mut world.hamu_state.serial,
        world.hamu_state.params,
    );
    if hamu_output.spawn == 0u32 { return; }
    world.hamu_state.serial_spawns = world.hamu_state.serial_spawns.saturating_add(1u32);
    world.hamu_state.last_spawn_x = hamu_output.x;
    world.hamu_state.last_spawn_y = hamu_output.y;
    world.hamu_state.last_spawn_z = hamu_output.z;
}

fn scene_kukku_wandering(world: &World, index: usize) -> bool {
    world.kukku_state.nerve[index] == KUKKU_NERVE_WANDER
}

fn scene_kukku_find_mario(world: &World, index: usize) -> bool {
    if world.real_mode == 0u32 { return false; }
    let dx = world.real_x - world.enemy_world_x[index];
    let dz = world.real_z - world.enemy_world_z[index];
    let range = world.kukku_state.params.search_range;
    dx * dx + dz * dz < range * range
}

fn scene_kukku_free_ball(world: &World, index: usize) -> usize {
    let base = index * KUKKU_BALLS_PER_ENEMY;
    let mut offset: usize = 0usize;
    while offset < KUKKU_BALLS_PER_ENEMY {
        let slot = base + offset;
        if !world.kukku_state.balls[slot].active { return slot; }
        offset += 1usize;
    }
    KUKKU_BALL_TOTAL
}

fn kill_kukku_ball(world: &mut World, slot: usize) {
    if !world.kukku_state.balls[slot].active { return; }
    world.kukku_state.balls[slot].active = false;
    world.kukku_state.balls[slot].owner = 0xffffu16;
    world.kukku_state.counters.stamps = world.kukku_state.counters.stamps.saturating_add(1);
    world.kukku_state.counters.ball_stamps =
        world.kukku_state.counters.ball_stamps.saturating_add(1u32);
    world.kukku_state.counters.ball_stamp_radius = KUKKU_BALL_STAMP_RADIUS;
}

pub fn kukku_kill_ball(world: &mut World, slot: usize) {
    if slot >= world.kukku_state.balls.len() { return; }
    kill_kukku_ball(world, slot);
}

fn kukku_scene_total(world: &World) -> usize {
    let total = world.scene_coin_count as usize + world.scene_hidden_coin_count as usize;
    if total > COIN_COUNT { COIN_COUNT } else { total }
}

fn kukku_coin_slot_valid(world: &World, index: usize) -> bool {
    if index >= COIN_COUNT { return false; }
    if index < kukku_scene_total(world) { return true; }
    world.kukku_state.loose_active[index]
}

pub fn kukku_oneup_entry_visible(world: &World, slot: usize) -> bool {
    if slot >= COIN_COUNT { return true; }
    if world.coin_kind[slot] != COIN_KIND_ONEUP { return true; }
    if !world.kukku_state.loose_active[slot] { return true; }
    if world.kukku_state.loose_state_frames[slot] >= KUKKU_ONEUP_BLINK_FRAMES { return true; }
    (world.move_tick_count % KUKKU_ONEUP_BLINK_MOD) <= 2u32
}

fn kukku_free_coin_slot(world: &World) -> usize {
    let mut slot = kukku_scene_total(world);
    while slot < COIN_COUNT {
        if !world.kukku_state.loose_active[slot] && !world.coin_taken[slot] { return slot; }
        slot += 1usize;
    }
    COIN_COUNT
}

fn kukku_place_loose_item(
    world: &mut World,
    owner: usize,
    kind: u8,
    vx: f32,
    vy: f32,
    vz: f32,
) -> bool {
    let slot = kukku_free_coin_slot(world);
    if slot >= COIN_COUNT { return false; }
    let scale = if kind == COIN_KIND_ONEUP { KUKKU_ONEUP_SCALE } else { 1.0f32 };
    world.coin_world_x[slot] = world.enemy_world_x[owner];
    world.coin_world_y[slot] = world.enemy_world_y[owner];
    world.coin_world_z[slot] = world.enemy_world_z[owner];
    world.coin_scale_x[slot] = scale;
    world.coin_scale_y[slot] = scale;
    world.coin_scale_z[slot] = scale;
    world.coin_kind[slot] = kind;
    world.coin_event[slot] = 0u32;
    world.coin_taken[slot] = false;
    world.hidden_aux.mode[slot] = HIDDEN_COIN_ACTIVE;
    if kind != COIN_KIND_ONEUP {
        coin_item_begin(world, slot, kind);
    } else {
        world.coin_item.flags[slot] = COIN_ITEM_FLAG_UNK10000000;
        world.coin_item.phase[slot] = COIN_ITEM_PHASE_NONE;
        world.coin_item.deadline[slot] = 0u32;
    }
    world.kukku_state.loose_active[slot] = true;
    world.kukku_state.loose_vx[slot] = vx;
    world.kukku_state.loose_vy[slot] = vy;
    world.kukku_state.loose_vz[slot] = vz;
    world.kukku_state.loose_life[slot] = if kind == COIN_KIND_ONEUP {
        KUKKU_ONEUP_LIFE_FRAMES as f32 / 60.0f32
    } else {
        8.0f32
    };
    world.kukku_state.loose_state_frames[slot] = if kind == COIN_KIND_ONEUP {
        KUKKU_ONEUP_LIFE_FRAMES
    } else {
        0i32
    };
    world.kukku_state.loose_owner[slot] = owner as u16;
    world.kukku_state.loose_age[slot] = 0i32;
    world.kukku_state.loose_picked[slot] = false;
    world.kukku_state.loose_grounded[slot] = false;
    true
}

pub fn telesa_drop_coin_kind(id: i32) -> u8 {
    if id >= 0i32 && id < 0x32i32 { return COIN_KIND_BLUE; }
    if id == 200i32 { return COIN_KIND_RED; }
    COIN_KIND_GOLD
}

fn telesa_drop_event(id: i32) -> u32 {
    if id >= 0i32 && id < 0x32i32 { return id as u32; }
    0u32
}

fn telesa_drop_coin(
    world: &mut World,
    index: usize,
    kind: u8,
    event: u32,
    vx: f32,
    vy: f32,
    vz: f32,
    dx: f32,
    dz: f32,
) -> bool {
    let slot = kukku_free_coin_slot(world);
    if slot >= COIN_COUNT { return false; }
    if !kukku_place_loose_item(world, index, kind, vx, vy, vz) { return false; }
    world.coin_world_x[slot] = world.coin_world_x[slot] + dx;
    world.coin_world_z[slot] = world.coin_world_z[slot] + dz;
    world.coin_event[slot] = event;
    true
}

pub fn telesa_gen_event_coin(world: &mut World, index: usize) {
    if index >= ENEMY_COUNT { return; }
    if world.telesa_ai.drop_done[index] { return; }
    world.telesa_ai.drop_done[index] = true;
    let id = world.enemy_aux.enemy_param0[index] as i32;
    let kind = telesa_drop_coin_kind(id);
    let event = telesa_drop_event(id);
    let mut vx = 0.0f32;
    let mut vy = 20.0f32;
    let mut vz = 0.0f32;
    let mut dx = 0.0f32;
    let mut dz = 0.0f32;
    if kind == COIN_KIND_GOLD && id != 100i32 {
        // TSmallEnemy::genEventCoin uses the generic-coin loop when no event
        // coin was registered by loadAfter(). Its one-coin offset is rotated
        // by mRotation.y, with velocity (offset.x * 4, 8..16, offset.z * 4).
        dx = scene_deg_sin(world.enemy_yaw[index]);
        dz = scene_deg_cos(world.enemy_yaw[index]);
        vx = dx * 4.0f32;
        vz = dz * 4.0f32;
        let seed = world.move_tick_count.wrapping_mul(1664525u32)
            .wrapping_add((index as u32 + 1u32).wrapping_mul(1013904223u32));
        vy = 8.0f32 + 8.0f32 * prm_fraction(seed);
    }
    if !telesa_drop_coin(world, index, kind, event, vx, vy, vz, dx, dz) { return; }
    world.telesa_ai.counters.event_coins_dropped =
        world.telesa_ai.counters.event_coins_dropped.saturating_add(1u32);
    if kind == COIN_KIND_BLUE {
        world.telesa_ai.counters.blue_coins_dropped =
            world.telesa_ai.counters.blue_coins_dropped.saturating_add(1u32);
    } else if kind == COIN_KIND_RED {
        world.telesa_ai.counters.red_coins_dropped =
            world.telesa_ai.counters.red_coins_dropped.saturating_add(1u32);
    } else {
        world.telesa_ai.counters.gold_coins_dropped =
            world.telesa_ai.counters.gold_coins_dropped.saturating_add(1u32);
    }
}

fn kukku_drop_group(seed: u32) -> u32 {
    let scaled = (4.0f32 * prm_fraction(seed)) as i32;
    if scaled < 1i32 { 1u32 } else if scaled > 3i32 { 3u32 } else { scaled as u32 }
}

fn kukku_drop_count(group: u32) -> u32 {
    if group == 1u32 { 3u32 } else if group == 2u32 { 1u32 } else { 2u32 }
}

pub fn kukku_drop_burst(world: &mut World, index: usize) {
    if index >= ENEMY_COUNT || world.enemy_kind[index] != 9u8 { return; }
    let dropped = world.kukku_state.dropped_coins[index];
    if dropped > KUKKU_DROP_LIMIT { return; }
    let seed = world.kukku_state.drop_seed[index];
    world.kukku_state.drop_seed[index] = seed.wrapping_mul(1664525u32).wrapping_add(1013904223u32);
    if dropped == KUKKU_DROP_LIMIT {
        if kukku_place_loose_item(world, index, COIN_KIND_ONEUP, 0.0f32, 0.0f32, 0.0f32) {
            world.kukku_state.dropped_coins[index] = dropped + 1u32;
            world.kukku_state.counters.one_ups =
                world.kukku_state.counters.one_ups.saturating_add(1u32);
        }
        return;
    }
    let params = world.kukku_state.params;
    let total = kukku_drop_count(kukku_drop_group(seed));
    let yaw = world.enemy_yaw[index] * KUKKU_PI / 180.0f32;
    let mut vx = f32::sin(yaw) * params.drop_speed;
    let mut vz = f32::cos(yaw) * params.drop_speed;
    let tilt = KUKKU_PI * params.drop_angle_x;
    let tilt_c = f32::cos(tilt);
    let tilt_s = f32::sin(tilt);
    let mut vy = -vz * tilt_s;
    vz = vz * tilt_c;
    let step = 2.0f32 * KUKKU_PI / total as f32;
    let step_c = f32::cos(step);
    let step_s = f32::sin(step);
    let mut spawned = 0u32;
    while spawned < total {
        if !kukku_place_loose_item(world, index, COIN_KIND_GOLD, vx, vy, vz) { break; }
        world.kukku_state.dropped_coins[index] =
            world.kukku_state.dropped_coins[index].saturating_add(1u32);
        world.kukku_state.counters.coins_dropped =
            world.kukku_state.counters.coins_dropped.saturating_add(1u32);
        if world.kukku_state.dropped_coins[index] == KUKKU_DROP_LIMIT { break; }
        let old_vx = vx;
        vx = old_vx * step_c + vz * step_s;
        vz = vz * step_c - old_vx * step_s;
        spawned += 1u32;
    }
}

fn kukku_floor_y(world: &World, index: usize, x: f32, z: f32) -> f32 {
    if let Some(rt) = world.stage_rt.as_ref() {
        if let Some(value) = crate::stage::col_floor_y(rt, x, z) { return value; }
    }
    world.enemy_ground_y[index]
}

pub fn kukku_habataki(
    params: crate::prm::KukkuParams,
    vx: f32,
    vy: f32,
    vz: f32,
) -> (f32, f32, f32, bool) {
    let mut next_x = vx * params.air_fric;
    let mut next_y = vy * params.air_fric + params.upper_velocity_y;
    let mut next_z = vz * params.air_fric;
    let stopped = KUKKU_FLAP_STOP < next_y;
    if stopped { next_y = 0.0f32; }
    (next_x, next_y, next_z, stopped)
}

fn kukku_die(world: &mut World, index: usize) {
    world.kukku_state.nerve[index] = KUKKU_NERVE_DIE;
    world.kukku_state.nerve_time[index] = 0i32;
    world.kukku_state.velocity_x[index] = 0.0f32;
    world.kukku_state.velocity_y[index] = 0.0f32;
    world.kukku_state.velocity_z[index] = 0.0f32;
    world.enemy_airborne[index] = false;
    world.enemy_active[index] = false;
    world.enemy_aux.enemy_visible[index] = false;
    world.core.cleared = world.core.cleared.saturating_add(1u32);
    world.kukku_state.counters.deaths =
        world.kukku_state.counters.deaths.saturating_add(1u32);
    world.kukku_state.counters.death_stamps =
        world.kukku_state.counters.death_stamps.saturating_add(1u32);
    world.kukku_state.counters.death_stamp_radius = KUKKU_DEATH_STAMP_RADIUS;
}

fn kukku_bind_fall(world: &mut World, index: usize, vx: f32, vy: f32, vz: f32) {
    let next_x = world.enemy_world_x[index] + vx;
    let next_y = world.enemy_world_y[index] + vy;
    let next_z = world.enemy_world_z[index] + vz;
    let floor = kukku_floor_y(world, index, next_x, next_z);
    world.enemy_world_x[index] = next_x;
    world.enemy_world_z[index] = next_z;
    if next_y <= floor + 1.05f32 {
        world.enemy_world_y[index] = floor + 1.05f32;
        world.enemy_airborne[index] = false;
    } else {
        world.enemy_world_y[index] = next_y;
        world.enemy_airborne[index] = true;
    }
}

fn kukku_advance_fall(world: &mut World, index: usize) {
    let params = world.kukku_state.params;
    let time = world.kukku_state.nerve_time[index];
    if time == 0i32 {
        world.kukku_state.velocity_x[index] = 0.0f32;
        world.kukku_state.velocity_y[index] = -params.water_power_y;
        world.kukku_state.velocity_z[index] = 0.0f32;
        kukku_drop_burst(world, index);
    }
    if !world.enemy_airborne[index] {
        world.kukku_state.nerve[index] = KUKKU_NERVE_DIE;
        world.kukku_state.nerve_time[index] = 0i32;
        return;
    }
    let vx = world.kukku_state.velocity_x[index];
    let vy = world.kukku_state.velocity_y[index];
    let vz = world.kukku_state.velocity_z[index];
    let flap = kukku_habataki(params, vx, vy, vz);
    world.kukku_state.velocity_x[index] = flap.0;
    world.kukku_state.velocity_y[index] = flap.1;
    world.kukku_state.velocity_z[index] = flap.2;
    world.kukku_state.counters.flaps =
        world.kukku_state.counters.flaps.saturating_add(1u32);
    kukku_bind_fall(world, index, flap.0, flap.1, flap.2);
    if flap.3 {
        world.kukku_state.nerve[index] = KUKKU_NERVE_RECOVER;
        world.kukku_state.nerve_time[index] = 0i32;
    } else {
        world.kukku_state.nerve_time[index] = time + 1i32;
    }
}

fn kukku_advance_recover(world: &mut World, index: usize) {
    let params = world.kukku_state.params;
    let time = world.kukku_state.nerve_time[index];
    if time == 0i32 {
        world.kukku_state.velocity_x[index] = 0.0f32;
        world.kukku_state.velocity_y[index] = 0.0f32;
        world.kukku_state.velocity_z[index] = 0.0f32;
        world.enemy_airborne[index] = false;
    }
    if params.habataki_timer < time {
        world.kukku_state.nerve[index] = KUKKU_NERVE_WANDER;
        world.kukku_state.nerve_time[index] = 0i32;
        world.kukku_state.ignore_time[index] = 0i32;
        world.kukku_state.counters.recoveries =
            world.kukku_state.counters.recoveries.saturating_add(1u32);
        return;
    }
    scene_telesa_target(world, index);
    let dx = world.enemy_aux.enemy_target_x[index] - world.enemy_world_x[index];
    let dz = world.enemy_aux.enemy_target_z[index] - world.enemy_world_z[index];
    let distance = f32::sqrt(dx * dx + dz * dz);
    if distance > 0.001f32 {
        let desired = scene_atan2_degrees(dx, dz);
        let amount = params.turn_speed;
        let mut delta = scene_angle_delta(desired, world.enemy_yaw[index]);
        if delta > amount { delta = amount; }
        if delta < -amount { delta = -amount; }
        world.enemy_yaw[index] = scene_wrap_degrees(world.enemy_yaw[index] + delta);
        let move_amount = if params.march_speed < distance { params.march_speed } else { distance };
        world.enemy_world_x[index] = world.enemy_world_x[index]
            + scene_deg_sin(world.enemy_yaw[index]) * move_amount;
        world.enemy_world_z[index] = world.enemy_world_z[index]
            + scene_deg_cos(world.enemy_yaw[index]) * move_amount;
    }
    world.core.enemy_dir[index] = if scene_deg_cos(world.enemy_yaw[index]) >= 0.0f32 {
        1.0f32
    } else {
        -1.0f32
    };
    world.kukku_state.nerve_time[index] = time + 1i32;
}

pub fn kukku_water_hit(world: &mut World, index: usize, sfx: &mut crate::sound::Sfx) {
    if index >= ENEMY_COUNT || !world.enemy_scene[index] || !world.enemy_active[index] { return; }
    if world.enemy_kind[index] != 9u8 || world.scene_wired == 0u32 || world.real_mode == 0u32 { return; }
    let distance = world_enemy_sfx_distance(world, index);
    crate::sound::w_hit_ok_at(sfx, distance);
    world.kukku_state.counters.water_feedbacks =
        world.kukku_state.counters.water_feedbacks.saturating_add(1u32);
    if world.kukku_state.spray_cooldown[index] > 0i32 { return; }
    world.kukku_state.spray_cooldown[index] = 1i32;
    world.kukku_state.counters.water_hits =
        world.kukku_state.counters.water_hits.saturating_add(1u32);
    let health = world.core.enemy_health[index];
    let next_health = if health > 1.0f32 { health - 1.0f32 } else { 0.0f32 };
    world.core.enemy_health[index] = next_health;
    world.kukku_state.counters.water_damage =
        world.kukku_state.counters.water_damage.saturating_add(1u32);
    let nerve = world.kukku_state.nerve[index];
    if nerve == KUKKU_NERVE_FALL || nerve == KUKKU_NERVE_POST_FALL
        || nerve == KUKKU_NERVE_RECOVER || nerve == KUKKU_NERVE_DIE
    {
        return;
    }
    world.kukku_state.nerve[index] = KUKKU_NERVE_FALL;
    world.kukku_state.nerve_time[index] = 0i32;
    world.kukku_state.counters.knockdowns =
        world.kukku_state.counters.knockdowns.saturating_add(1u32);
}

pub fn kukku_trample(world: &mut World, index: usize) -> bool {
    if index >= ENEMY_COUNT || !world.enemy_scene[index] || !world.enemy_active[index] { return false; }
    if world.enemy_kind[index] != 9u8 || world.scene_wired == 0u32 || world.real_mode == 0u32 { return false; }
    if world.kukku_state.nerve[index] == KUKKU_NERVE_DIE { return false; }
    world.core.enemy_health[index] = 0.0f32;
    world.kukku_state.nerve[index] = KUKKU_NERVE_DIE;
    world.kukku_state.nerve_time[index] = 0i32;
    world.kukku_state.counters.tramples =
        world.kukku_state.counters.tramples.saturating_add(1u32);
    true
}

pub fn kukku_tick(
    world: &mut World,
    index: usize,
    sfx: &mut crate::sound::Sfx,
    needs_respawn: &mut bool,
) {
    let _ = sfx;
    let _ = needs_respawn;
    if index >= ENEMY_COUNT || !world.enemy_scene[index] || !world.enemy_active[index] { return; }
    if world.enemy_kind[index] != 9u8 || world.scene_wired == 0u32 || world.real_mode == 0u32 { return; }
    if world.kukku_state.ignore_time[index] > 0i32 {
        world.kukku_state.ignore_time[index] = world.kukku_state.ignore_time[index] - 1i32;
    }
    if world.kukku_state.spray_cooldown[index] > 0i32 {
        let next_cooldown = world.kukku_state.spray_cooldown[index] + 1i32;
        if next_cooldown > 30i32 {
            world.kukku_state.spray_cooldown[index] = 0i32;
        } else {
            world.kukku_state.spray_cooldown[index] = next_cooldown;
        }
    }
    let nerve = world.kukku_state.nerve[index];
    if nerve == KUKKU_NERVE_FALL {
        kukku_advance_fall(world, index);
    } else if nerve == KUKKU_NERVE_DIE && world.kukku_state.nerve_time[index] == 0i32 {
        kukku_die(world, index);
    } else if nerve == KUKKU_NERVE_RECOVER {
        kukku_advance_recover(world, index);
    } else if nerve == KUKKU_NERVE_POST_FALL {
        let time = world.kukku_state.nerve_time[index] + 1i32;
        world.kukku_state.nerve_time[index] = time;
        if world.kukku_state.params.habataki_timer < time {
            world.kukku_state.nerve[index] = KUKKU_NERVE_WANDER;
            world.kukku_state.nerve_time[index] = 0i32;
            world.kukku_state.counters.recoveries =
                world.kukku_state.counters.recoveries.saturating_add(1u32);
        }
    }
}

fn advance_loose_coins(world: &mut World, step: f32) {
    let frames = step * 60.0f32;
    let gravity = KUKKU_BALL_GRAVITY * frames;
    let mut slot = kukku_scene_total(world);
    while slot < COIN_COUNT {
        if world.kukku_state.loose_active[slot] {
            if world.coin_kind[slot] == COIN_KIND_ONEUP
                && world.kukku_state.loose_state_frames[slot] > 0i32
            {
                world.kukku_state.loose_state_frames[slot] =
                    world.kukku_state.loose_state_frames[slot] - 1i32;
            }
            if world.coin_kind[slot] == COIN_KIND_ONEUP
                && world.kukku_state.loose_picked[slot]
            {
                let trail_time = KUKKU_ONEUP_TRAIL_FRAMES - world.kukku_state.loose_age[slot];
                if trail_time < 0i32 {
                    world.kukku_state.loose_active[slot] = false;
                    world.kukku_state.loose_life[slot] = 0.0f32;
                    world.coin_taken[slot] = true;
                    world.hidden_aux.mode[slot] = HIDDEN_COIN_EXPIRED;
                } else {
                    let angle = KUKKU_ONEUP_TRAIL_STEP * trail_time as f32
                        * KUKKU_PI / 180.0f32;
                    world.coin_world_x[slot] = world.real_x
                        + KUKKU_ONEUP_TRAIL_RADIUS * f32::cos(angle);
                    world.coin_world_y[slot] = world.real_y + KUKKU_ONEUP_TRAIL_HEIGHT;
                    world.coin_world_z[slot] = world.real_z
                        + KUKKU_ONEUP_TRAIL_RADIUS * f32::sin(angle);
                    world.kukku_state.loose_vx[slot] = 0.0f32;
                    world.kukku_state.loose_vy[slot] = 0.0f32;
                    world.kukku_state.loose_vz[slot] = 0.0f32;
                    world.kukku_state.loose_age[slot] = world.kukku_state.loose_age[slot] + 1i32;
                }
            } else {
                let age = world.kukku_state.loose_age[slot] + 1i32;
                world.kukku_state.loose_age[slot] = age;
                let life = world.kukku_state.loose_life[slot] - step;
                let item_managed = world.coin_item.phase[slot] != COIN_ITEM_PHASE_NONE;
                if (!item_managed && life <= 0.0f32)
                    || (world.coin_kind[slot] == COIN_KIND_ONEUP
                        && age >= KUKKU_ONEUP_LIFE_FRAMES)
                {
                    world.kukku_state.loose_active[slot] = false;
                    world.kukku_state.loose_life[slot] = 0.0f32;
                    if world.coin_kind[slot] == COIN_KIND_ONEUP {
                        world.coin_taken[slot] = true;
                    }
                    world.hidden_aux.mode[slot] = HIDDEN_COIN_EXPIRED;
                } else {
                    let owner = world.kukku_state.loose_owner[slot] as usize;
                    let mut vx = world.kukku_state.loose_vx[slot];
                    let mut vy = world.kukku_state.loose_vy[slot] - gravity;
                    let mut vz = world.kukku_state.loose_vz[slot];
                    let mut x = world.coin_world_x[slot] + vx * frames;
                    let mut z = world.coin_world_z[slot] + vz * frames;
                    let floor = kukku_floor_y(world, owner, x, z);
                    let mut y = world.coin_world_y[slot] + vy * frames;
                    if y <= floor + 20.0f32 {
                        y = floor + 20.0f32;
                        vy = 0.0f32;
                        vx = vx * 0.8f32;
                        vz = vz * 0.8f32;
                        if world.coin_kind[slot] == COIN_KIND_ONEUP {
                            world.kukku_state.loose_grounded[slot] = true;
                        }
                    }
                    if world.coin_kind[slot] == COIN_KIND_ONEUP
                        && world.kukku_state.loose_grounded[slot]
                    {
                        let mut away_x = x - world.real_x;
                        let mut away_z = z - world.real_z;
                        let mut away_len = f32::sqrt(away_x * away_x + away_z * away_z);
                        if away_len < 0.0001f32 {
                            away_x = 1.0f32;
                            away_z = 0.0f32;
                            away_len = 1.0f32;
                        }
                        x = x + away_x / away_len * 3.8f32 * frames;
                        z = z + away_z / away_len * 3.8f32 * frames;
                        vx = 0.0f32;
                        vz = 0.0f32;
                    }
                    world.coin_world_x[slot] = x;
                    world.coin_world_y[slot] = y;
                    world.coin_world_z[slot] = z;
                    world.kukku_state.loose_vx[slot] = vx;
                    world.kukku_state.loose_vy[slot] = vy;
                    world.kukku_state.loose_vz[slot] = vz;
                    world.kukku_state.loose_life[slot] = life;
                }
            }
        }
        slot += 1usize;
    }
}

fn kukku_hurt(
    world: &mut World,
    sfx: &mut crate::sound::Sfx,
    needs_respawn: &mut bool,
    ball_x: f32,
) {
    if world.hurt_cooldown > 0.0f32 { return; }
    if world.health > 0u32 { world.health = world.health - 1u32; }
    world.water = world.water - 12.0f32;
    if world.water < 0.0f32 { world.water = 0.0f32; }
    world.hurt_cooldown = 1.2f32;
    world.core.hurt_flash = 0.6f32;
    world.core.grounded = false;
    world.core.jump_played = true;
    if world.real_mode != 0u32 {
        world.real_vy = -260.0f32;
        if ball_x > world.real_x {
            world.real_x = world.real_x - 28.0f32;
        } else {
            world.real_x = world.real_x + 28.0f32;
        }
    } else {
        world.core.velocity_y = -260.0f32;
        if ball_x > world.core.player_x {
            world.core.player_x = world.core.player_x - 28.0f32;
        } else {
            world.core.player_x = world.core.player_x + 28.0f32;
        }
    }
    crate::sound::hurt(sfx);
    crate::rumble::enqueue_damage(world.player_prm.motor_return);
    if world.health == 0u32 { *needs_respawn = true; }
}

fn advance_kukku_shots(world: &mut World, sfx: &mut crate::sound::Sfx) {
    let mut index: usize = 0usize;
    while index < world.enemy_count && index < ENEMY_COUNT {
        if world.enemy_scene[index] && world.enemy_active[index]
            && world.enemy_kind[index] == 9u8
            && scene_kukku_wandering(world, index)
            && scene_kukku_find_mario(world, index)
        {
            if world.kukku_state.shoot_timer[index] >= 0i32 {
                world.kukku_state.shoot_timer[index] = world.kukku_state.shoot_timer[index] - 1i32;
            } else {
                let slot = scene_kukku_free_ball(world, index);
                if slot < KUKKU_BALL_TOTAL {
                    let ball = &mut world.kukku_state.balls[slot];
                    ball.active = true;
                    ball.owner = index as u16;
                    ball.x = world.enemy_world_x[index];
                    ball.y = world.enemy_world_y[index];
                    ball.z = world.enemy_world_z[index];
                    ball.vx = 0.0f32;
                    ball.vy = world.kukku_state.params.shoot_speed;
                    ball.vz = 0.0f32;
                    world.kukku_state.shoot_timer[index] = world.kukku_state.params.shoot_interval;
                    world.kukku_state.counters.fired = world.kukku_state.counters.fired.saturating_add(1u32);
                    crate::sound::kukku_shot_at(sfx, world_enemy_sfx_distance(world, index));
                }
            }
        }
        index += 1usize;
    }
}

fn advance_kukku_balls(
    world: &mut World,
    sfx: &mut crate::sound::Sfx,
    needs_respawn: &mut bool,
) {
    let mut slot: usize = 0usize;
    while slot < world.kukku_state.balls.len() {
        if world.kukku_state.balls[slot].active {
            let owner = world.kukku_state.balls[slot].owner as usize;
            let hit_dx = world.real_x - world.kukku_state.balls[slot].x;
            let hit_dy = world.real_y - world.kukku_state.balls[slot].y;
            let hit_dz = world.real_z - world.kukku_state.balls[slot].z;
            if hit_dx * hit_dx < KUKKU_BALL_RADIUS * KUKKU_BALL_RADIUS
                && hit_dy * hit_dy < KUKKU_BALL_HEIGHT * KUKKU_BALL_HEIGHT
                && hit_dz * hit_dz < KUKKU_BALL_RADIUS * KUKKU_BALL_RADIUS
            {
                let ball_x = world.kukku_state.balls[slot].x;
                kill_kukku_ball(world, slot);
                world.kukku_state.counters.hits = world.kukku_state.counters.hits.saturating_add(1u32);
                kukku_hurt(world, sfx, needs_respawn, ball_x);
            } else {
                world.kukku_state.balls[slot].vy = world.kukku_state.balls[slot].vy - KUKKU_BALL_GRAVITY;
                world.kukku_state.balls[slot].vx = world.kukku_state.balls[slot].vx * KUKKU_BALL_DRAG;
                world.kukku_state.balls[slot].vy = world.kukku_state.balls[slot].vy * KUKKU_BALL_DRAG;
                world.kukku_state.balls[slot].vz = world.kukku_state.balls[slot].vz * KUKKU_BALL_DRAG;
                let next_x = world.kukku_state.balls[slot].x + world.kukku_state.balls[slot].vx;
                let next_y = world.kukku_state.balls[slot].y + world.kukku_state.balls[slot].vy;
                let next_z = world.kukku_state.balls[slot].z + world.kukku_state.balls[slot].vz;
                let mut ground_y = world.enemy_ground_y[owner];
                let mut bound_x = next_x;
                let mut bound_z = next_z;
                if let Some(rt) = world.stage_rt.as_mut() {
                    if let Some(gy) = crate::stage::col_floor_y(rt, next_x, next_z) {
                        ground_y = gy;
                    }
                    let wall = crate::stage::col_resolve_wall(
                        rt,
                        next_x,
                        next_z,
                        KUKKU_BALL_RADIUS,
                    );
                    bound_x = wall.0;
                    bound_z = wall.1;
                }
                if next_y <= ground_y + 1.05f32 {
                    kill_kukku_ball(world, slot);
                    world.kukku_state.counters.ground_kills =
                        world.kukku_state.counters.ground_kills.saturating_add(1u32);
                } else {
                    world.kukku_state.balls[slot].x = bound_x;
                    world.kukku_state.balls[slot].y = next_y;
                    world.kukku_state.balls[slot].z = bound_z;
                }
            }
        }
        slot += 1usize;
    }
}

pub fn update_kukku_system(
    world: &mut World,
    sfx: &mut crate::sound::Sfx,
    step: f32,
    needs_respawn: &mut bool,
) {
    if world.scene_wired == 0u32 || world.real_mode == 0u32 { return; }
    world.kukku_state.acc = world.kukku_state.acc + step * 60.0f32;
    let ticks = world.kukku_state.acc as u32;
    world.kukku_state.acc = world.kukku_state.acc - ticks as f32;
    let mut tick_index: u32 = 0u32;
    while tick_index < ticks && tick_index < 8u32 {
        let mut enemy_index: usize = 0usize;
        while enemy_index < world.enemy_count && enemy_index < ENEMY_COUNT {
            if world.enemy_scene[enemy_index] && world.enemy_active[enemy_index]
                && world.enemy_kind[enemy_index] == 9u8
            {
                kukku_tick(world, enemy_index, sfx, needs_respawn);
            }
            enemy_index += 1usize;
        }
        advance_kukku_shots(world, sfx);
        advance_kukku_balls(world, sfx, needs_respawn);
        tick_index += 1u32;
    }
    advance_loose_coins(world, step);
}

fn sync_scene_actors(world: &mut World) {
    if world.scene_wired == 0u32 || world.real_mode == 0u32 { return; }
    let mut index = 0usize;
    while index < world.enemy_count && index < ENEMY_COUNT {
        if world.enemy_scene[index] {
            let actor = world.enemy_aux.enemy_actor[index];
            let alpha = scene_actor_alpha(world, index);
            let px = world.enemy_world_x[index];
            let py = world.enemy_world_y[index];
            let pz = world.enemy_world_z[index];
            let yaw = world.enemy_yaw[index];
            let state = world.enemy_state[index];
            let kind = world.enemy_kind[index];
            let disguise = world.enemy_aux.enemy_disguise_geo[index];
            let reveal = world.enemy_aux.enemy_reveal_geo[index];
            if actor != 0xffffu16 {
                if let Some(rt) = world.stage_rt.as_mut() {
                    if (actor as usize) < rt.actor_inst_count as usize {
                        let inst = &mut rt.actor_instances[actor as usize];
                        inst.x = px; inst.y = py; inst.z = pz;
                        inst.ry = yaw;
                        inst.alpha = alpha;
                        if kind == 4u8 && state != 0u8 && reveal != 0xffffu16 {
                            inst.geo = reveal;
                        } else if disguise != 0xffffu16 {
                            inst.geo = disguise;
                        }
                    }
                }
            }
        }
        index += 1usize;
    }
}

fn reveal_modoki(world: &mut World, index: usize) -> bool {
    if world.enemy_kind[index] != 4u8 || world.enemy_state[index] != 0u8 { return false; }
    if !scene_modoki_stage(world) { return false; }
    if world.telesa_ai.modoki_mode[index] == TELESA_MODOKI_INERT { return false; }
    let seed = scene_modoki_seed(index);
    world.enemy_state[index] = 1u8;
    world.telesa_ai.modoki_mode[index] = TELESA_MODOKI_REVEALED;
    world.telesa_ai.modoki_reset[index] = false;
    world.telesa_ai.modoki_sound[index] = true;
    world.telesa_ai.mode[index] = TELESA_AI_WANDER;
    world.telesa_ai.timer[index] = 0.0f32;
    world.enemy_telesa_state[index] = TELESA_STATE_NORMAL;
    world.enemy_fade_state[index] = FADE_STATE_VISIBLE;
    world.enemy_fade_alpha[index] = 1.0f32;
    world.enemy_fade_timer[index] = 0.0f32;
    world.enemy_fade_loop_timer[index] = 0.0f32;
    world.enemy_aux.enemy_visible[index] = true;
    world.enemy_fly_height[index] = 0.0f32;
    world.enemy_fly_target[index] = prm_telesa_fly_height(world.telesa, seed);
    world.enemy_bob_phase[index] = 0.0f32;
    world.enemy_bob_amplitude[index] = prm_telesa_fly_amplitude(
        world.telesa,
        seed ^ 0x9e3779b9u32,
    );
    world.enemy_bob_frequency[index] = prm_telesa_fly_frequency(
        world.telesa,
        seed ^ 0x85ebca6bu32,
    );
    world.enemy_bob_offset[index] = 0.0f32;
    true
}

fn flush_modoki_reveal_sound(world: &mut World, sfx: &mut crate::sound::Sfx) {
    let mut index = 0usize;
    while index < ENEMY_COUNT {
        if world.telesa_ai.modoki_sound[index] {
            world.telesa_ai.modoki_sound[index] = false;
            crate::sound::telsa_reveal_at(sfx, world_enemy_sfx_distance(world, index));
        }
        index += 1usize;
    }
}

pub fn episode_kind(episode: u32) -> u32 {
    if episode == 0 {
        0
    } else if episode == 1 {
        1
    } else if episode == 2 {
        2
    } else if episode == 3 {
        1
    } else if episode == 4 {
        0
    } else if episode == 5 {
        2
    } else if episode == 6 {
        1
    } else if episode == 7 {
        2
    } else {
        (episode - 8) % 3
    }
}

fn episode_phase(episode: u32) -> i32 {
    if episode < 8 {
        0
    } else {
        ((episode - 8) % 4) as i32
    }
}

fn world_core_create(
    progress: &crate::save::Progress,
    heart_u: [f32; HEART_COUNT],
    heart_v: [f32; HEART_COUNT],
) -> WorldCore {
    WorldCore {
        player_x: 0.0,
        player_y: 0.0,
        velocity_x: 0.0,
        velocity_y: 0.0,
        camera_x: 0.0,
        camera_y: 0.0,
        level_width: 0.0,
        grounded: false,
        coin_u: [0.0f32; COIN_COUNT],
        coin_v: [0.0f32; COIN_COUNT],
        cleared: 0,
        heart_u: heart_u,
        heart_v: heart_v,
        heart_cooldown: [0.0; HEART_COUNT],
        spraying: false,
        spray_held: false,
        nozzle: 0,
        spray_state: SPRAY_STATE_INACTIVE,
        spray_timer: 0i32,
        trigger_pressure: 0.0f32,
        cycle_held: false,
        hazard_x: 0.0,
        hazard_y: 0.0,
        hazard_health: 100.0,
        refill_x: 0.0,
        refill_y: 0.0,
        refill_active: true,
        refill_cooldown: 0.0,
        projectile_x: 0.0,
        projectile_y: 0.0,
        projectile_vx: 0.0,
        projectile_vy: 0.0,
        projectile_active: false,
        projectile_cooldown: PROJECTILE_COOLDOWN,
        enemy_x: [0.0f32; ENEMY_COUNT],
        enemy_dir: [1.0f32; ENEMY_COUNT],
        enemy_health: [100.0f32; ENEMY_COUNT],
        goal_active: false,
        goal_x: 0.0,
        goal_y: 0.0,
        goal_z: 0.0,
        checkpoint: 0,
        hurt_flash: 0.0,
        visual_time: 0.0,
        celebrated: false,
        ready: false,
        jump_played: false,
        jet_played: false,
        mission_kind: episode_kind(progress.episode),
        stage_loaded: 0,
        bmd_gpu_ready: 0u32,
        bmd_gpu_vertex: 0u64,
        bmd_gpu_index: 0u64,
        bmd_gpu_uniform: 0u64,
        bmd_gpu_index_count: 0u32,
        scene_view_cx: 0.0f32,
        scene_view_cy: 0.0f32,
        enemy_y: [0.0f32; ENEMY_COUNT],
    }
}

fn world_enemy_state_create() -> WorldEnemyState {
    WorldEnemyState {
        enemy_param0: [0u32; ENEMY_COUNT],
        enemy_param1: [0u32; ENEMY_COUNT],
        enemy_actor: [0xffffu16; ENEMY_COUNT],
        enemy_disguise_geo: [0xffffu16; ENEMY_COUNT],
        enemy_reveal_geo: [0xffffu16; ENEMY_COUNT],
        enemy_phase: [0.0f32; ENEMY_COUNT],
        enemy_ral_prev: [0xffffu16; ENEMY_COUNT],
        enemy_target_x: [0.0f32; ENEMY_COUNT],
        enemy_target_y: [0.0f32; ENEMY_COUNT],
        enemy_target_z: [0.0f32; ENEMY_COUNT],
        enemy_zigzag_pitch: [0.0f32; ENEMY_COUNT],
        enemy_ground_damp_speed: [0.0f32; ENEMY_COUNT],
        enemy_visible: [true; ENEMY_COUNT],
    }
}

fn world_telesa_state_create() -> WorldTelesaState {
    WorldTelesaState {
        mode: [0u8; ENEMY_COUNT],
        timer: [0.0f32; ENEMY_COUNT],
        modoki_mode: [TELESA_MODOKI_DISGUISED; ENEMY_COUNT],
        modoki_timer: [0.0f32; ENEMY_COUNT],
        modoki_reset: [false; ENEMY_COUNT],
        modoki_sound: [false; ENEMY_COUNT],
        drop_done: [false; ENEMY_COUNT],
        counters: WorldTelesaCounters {
            finds: 0u32,
            escapes: 0u32,
            switches: 0u32,
            giveups: 0u32,
            resigns: 0u32,
            event_coins_dropped: 0u32,
            blue_coins_dropped: 0u32,
            red_coins_dropped: 0u32,
            gold_coins_dropped: 0u32,
        },
    }
}

fn world_hidden_coin_state_create(
    zero_values: [f32; COIN_COUNT],
    zero_modes: [u8; COIN_COUNT],
) -> WorldHiddenCoinState {
    WorldHiddenCoinState {
        mode: zero_modes,
        vx: zero_values,
        vy: zero_values,
        vz: zero_values,
        timer: zero_values,
        yaw: zero_values,
        speed: zero_values,
        y_speed: zero_values,
        duration: zero_values,
        trigger: [HIDDEN_TRIGGER_UNCLASSIFIED; COIN_COUNT],
        frame: 0u32,
        untouchable: [0u32; COIN_COUNT],
        counters: WorldHiddenCoinCounters {
            reveals: 0u32,
            untouchable_blocks: 0u32,
            pickups: 0u32,
        },
    }
}

fn world_coin_item_state_create() -> WorldCoinItemState {
    WorldCoinItemState {
        flags: [COIN_ITEM_FLAG_UNK10000000; COIN_COUNT],
        phase: [COIN_ITEM_PHASE_NONE; COIN_COUNT],
        deadline: [0u32; COIN_COUNT],
        counters: WorldCoinItemCounters {
            untouchable_blocks: 0u32,
            disappearances: 0u32,
        },
    }
}

fn coin_item_begin(world: &mut World, index: usize, kind: u8) {
    if index >= COIN_COUNT { return; }
    world.coin_item.flags[index] = COIN_ITEM_FLAG_UNK10000000;
    if kind == COIN_KIND_GOLD {
        world.coin_item.flags[index] &= !COIN_ITEM_FLAG_UNK10000000;
    }
    world.coin_item.phase[index] = COIN_ITEM_PHASE_UNTOUCHABLE;
    world.coin_item.deadline[index] = world.hidden_aux.frame
        .wrapping_add(COIN_ITEM_UNTOUCHABLE_FRAMES);
}

fn coin_item_expire(world: &mut World, index: usize) {
    if index >= COIN_COUNT { return; }
    world.coin_item.flags[index] &= !COIN_ITEM_FLAG_DISAPPEARING;
    world.coin_item.phase[index] = COIN_ITEM_PHASE_DEAD;
    world.coin_taken[index] = true;
    world.hidden_aux.mode[index] = HIDDEN_COIN_EXPIRED;
    world.kukku_state.loose_active[index] = false;
    world.coin_item.counters.disappearances =
        world.coin_item.counters.disappearances.saturating_add(1u32);
}

fn coin_item_tick(world: &mut World) {
    let frame = world.hidden_aux.frame;
    let mut index = 0usize;
    while index < COIN_COUNT {
        let phase = world.coin_item.phase[index];
        if phase == COIN_ITEM_PHASE_UNTOUCHABLE {
            if frame < world.coin_item.deadline[index] {
                index += 1usize;
                continue;
            }
            if (world.coin_item.flags[index] & COIN_ITEM_FLAG_UNK10000000) != 0u32 {
                world.coin_item.phase[index] = COIN_ITEM_PHASE_PERSISTENT;
                world.coin_item.deadline[index] = 0u32;
            } else {
                world.coin_item.flags[index] |= COIN_ITEM_FLAG_DISAPPEARING;
                world.coin_item.phase[index] = COIN_ITEM_PHASE_DISAPPEARING;
                world.coin_item.deadline[index] = frame
                    .wrapping_add(COIN_DEFAULT_DISAPPEAR_FRAMES);
            }
        } else if phase == COIN_ITEM_PHASE_DISAPPEARING
            && frame >= world.coin_item.deadline[index]
        {
            coin_item_expire(world, index);
        }
        index += 1usize;
    }
}

fn coin_item_blocks_pickup(world: &mut World, index: usize) -> bool {
    if index >= COIN_COUNT { return true; }
    let phase = world.coin_item.phase[index];
    if phase == COIN_ITEM_PHASE_NONE { return false; }
    if phase == COIN_ITEM_PHASE_DEAD { return true; }
    if phase == COIN_ITEM_PHASE_UNTOUCHABLE
        && world.hidden_aux.frame < world.coin_item.deadline[index]
    {
        world.coin_item.counters.untouchable_blocks =
            world.coin_item.counters.untouchable_blocks.saturating_add(1u32);
        return true;
    }
    world.coin_item.phase[index] = COIN_ITEM_PHASE_DEAD;
    false
}

fn coin_item_state_reset(world: &mut World) {
    let mut index: usize = 0usize;
    while index < COIN_COUNT {
        world.coin_item.flags[index] = COIN_ITEM_FLAG_UNK10000000;
        world.coin_item.phase[index] = COIN_ITEM_PHASE_NONE;
        world.coin_item.deadline[index] = 0u32;
        index += 1usize;
    }
    world.coin_item.counters.untouchable_blocks = 0u32;
    world.coin_item.counters.disappearances = 0u32;
}

fn world_kukku_state_create(
    state_params: crate::prm::KukkuParams,
    state_balls: Vec<WorldKukkuBall>,
) -> WorldKukkuState {
    WorldKukkuState {
        params: state_params,
        balls: state_balls,
        shoot_timer: [0i32; ENEMY_COUNT],
        nerve: [KUKKU_NERVE_WANDER; ENEMY_COUNT],
        nerve_time: [0i32; ENEMY_COUNT],
        ignore_time: [0i32; ENEMY_COUNT],
        spray_cooldown: [0i32; ENEMY_COUNT],
        velocity_x: [0.0f32; ENEMY_COUNT],
        velocity_y: [0.0f32; ENEMY_COUNT],
        velocity_z: [0.0f32; ENEMY_COUNT],
        dropped_coins: [0u32; ENEMY_COUNT],
        drop_seed: [0u32; ENEMY_COUNT],
        loose_active: [false; COIN_COUNT],
        loose_vx: [0.0f32; COIN_COUNT],
        loose_vy: [0.0f32; COIN_COUNT],
        loose_vz: [0.0f32; COIN_COUNT],
        loose_life: [0.0f32; COIN_COUNT],
        loose_state_frames: [0i32; COIN_COUNT],
        loose_owner: [0xffffu16; COIN_COUNT],
        loose_age: [0i32; COIN_COUNT],
        loose_picked: [false; COIN_COUNT],
        loose_grounded: [false; COIN_COUNT],
        acc: 0.0f32,
        counters: WorldKukkuCounters {
            fired: 0u32,
            hits: 0u32,
            ground_kills: 0u32,
            stamps: 0u32,
            knockdowns: 0u32,
            flaps: 0u32,
            recoveries: 0u32,
            coins_dropped: 0u32,
            one_ups: 0u32,
            deaths: 0u32,
            ball_stamps: 0u32,
            death_stamps: 0u32,
            ball_stamp_radius: 0.0f32,
            death_stamp_radius: 0.0f32,
            water_feedbacks: 0u32,
            water_hits: 0u32,
            water_damage: 0u32,
            tramples: 0u32,
        },
    }
}

fn world_hamu_state_create(state_params: crate::prm::HamuKuriParams) -> WorldHamuState {
    WorldHamuState {
        params: state_params,
        serial: crate::hamukuri::hamu_serial_state_create(),
        serial_spawns: 0u32,
        last_spawn_x: 0.0f32,
        last_spawn_y: 0.0f32,
        last_spawn_z: 0.0f32,
        trample_spawns: 0u32,
        last_trample_x: 0.0f32,
        last_trample_y: 0.0f32,
        last_trample_z: 0.0f32,
        search_acquisitions: 0u32,
        last_search_target: 0xffffu16,
        last_search_goal_x: 0.0f32,
        last_search_goal_y: 0.0f32,
        last_search_goal_z: 0.0f32,
    }
}

pub fn world_hamu_params(world: &World) -> crate::prm::HamuKuriParams {
    world.hamu_state.params
}

pub fn world_hamu_serial_timer(world: &World) -> i32 {
    world.hamu_state.serial.serial_timer
}

pub fn world_hamu_search_acquisitions(world: &World) -> u32 {
    world.hamu_state.search_acquisitions
}

pub fn world_hamu_last_search_goal(world: &World) -> crate::hamukuri::HamuSearchResult {
    crate::hamukuri::HamuSearchResult {
        acquired: world.hamu_state.search_acquisitions,
        target: world.hamu_state.last_search_target,
        x: world.hamu_state.last_search_goal_x,
        y: world.hamu_state.last_search_goal_y,
        z: world.hamu_state.last_search_goal_z,
    }
}

pub fn world_hamu_serial_spawns(world: &World) -> u32 {
    world.hamu_state.serial_spawns
}

pub fn world_hamu_last_spawn(world: &World) -> crate::hamukuri::HamuSerialSpawn {
    crate::hamukuri::HamuSerialSpawn {
        spawn: world.hamu_state.serial_spawns,
        x: world.hamu_state.last_spawn_x,
        y: world.hamu_state.last_spawn_y,
        z: world.hamu_state.last_spawn_z,
    }
}

pub fn world_hamu_report_wall_die(
    world: &mut World,
    index: usize,
    crash_ready: bool,
    x: f32,
    y: f32,
    z: f32,
) {
    if index >= ENEMY_COUNT || world.enemy_kind[index] != 10u8 || !world.enemy_active[index] {
        return;
    }
    crate::hamukuri::hamu_serial_enter_wall_die(
        &mut world.hamu_state.serial,
        index,
        crash_ready,
        x,
        y,
        z,
    );
}

pub fn world_hamu_clear_wall_die(world: &mut World, index: usize) {
    if index >= ENEMY_COUNT || world.enemy_kind[index] != 10u8 { return; }
    crate::hamukuri::hamu_serial_exit_wall_die(&mut world.hamu_state.serial, index);
}

pub fn world_hamu_report_jitabata(world: &mut World, index: usize) {
    if index >= ENEMY_COUNT || world.enemy_kind[index] != 10u8 || !world.enemy_active[index] {
        return;
    }
    crate::hamukuri::hamu_serial_enter_jitabata(&mut world.hamu_state.serial, index);
}

pub fn world_hamu_clear_jitabata(world: &mut World, index: usize) {
    if index >= ENEMY_COUNT || world.enemy_kind[index] != 10u8 { return; }
    crate::hamukuri::hamu_serial_exit_jitabata(&mut world.hamu_state.serial, index);
}

pub fn world_hamu_is_jitabata(world: &World, index: usize) -> bool {
    if index >= ENEMY_COUNT || world.enemy_kind[index] != 10u8 { return false; }
    crate::hamukuri::hamu_serial_is_jitabata(&world.hamu_state.serial, index)
}

pub fn world_hamu_trample_spawns(world: &World) -> u32 {
    world.hamu_state.trample_spawns
}

pub fn world_hamu_last_trample_spawn(world: &World) -> crate::hamukuri::HamuSerialKill {
    crate::hamukuri::HamuSerialKill {
        spawn: world.hamu_state.trample_spawns,
        killed_count: 0u32,
        killed: [false; crate::hamukuri::HAMU_SERIAL_SLOTS],
        x: world.hamu_state.last_trample_x,
        y: world.hamu_state.last_trample_y,
        z: world.hamu_state.last_trample_z,
    }
}

pub fn world_hamu_request_serial_kill(world: &mut World, index: usize) -> crate::hamukuri::HamuSerialKill {
    if index >= ENEMY_COUNT || world.enemy_kind[index] != 10u8 || !world.enemy_active[index] {
        return crate::hamukuri::hamu_serial_kill_empty();
    }
    let response = crate::hamukuri::hamu_request_serial_kill(
        &mut world.hamu_state.serial,
        world.hamu_state.params,
        index,
        world.enemy_world_x[index],
        world.enemy_world_y[index],
        world.enemy_world_z[index],
    );
    let mut kill_index = 0usize;
    while kill_index < ENEMY_COUNT {
        if response.killed[kill_index]
            && world.enemy_active[kill_index]
            && world.enemy_kind[kill_index] == 10u8
        {
            world.enemy_active[kill_index] = false;
            world.core.enemy_health[kill_index] = 0.0f32;
            world.core.cleared = world.core.cleared.saturating_add(1u32);
        }
        kill_index += 1usize;
    }
    if response.spawn != 0u32 {
        world.hamu_state.trample_spawns = world.hamu_state.trample_spawns.saturating_add(1u32);
        world.hamu_state.last_trample_x = response.x;
        world.hamu_state.last_trample_y = response.y;
        world.hamu_state.last_trample_z = response.z;
    }
    response
}

fn world_gesso_state_create(state_params: crate::prm::GessoParams) -> WorldGessoState {
    let mut shots: Vec<WorldGessoShot> = Vec::new();
    let mut slot: usize = 0usize;
    while slot < GESSO_SHOT_LIMIT {
        { let __push_value = WorldGessoShot {
            active: false,
            owner: 0xffffu16,
            x: 0.0f32,
            y: 0.0f32,
            z: 0.0f32,
            vx: 0.0f32,
            vy: 0.0f32,
            vz: 0.0f32,
            gravity: 0.0f32,
        }; let __push_at = shots.len(); shots.resize(__push_at + 1usize, __push_value.clone()); shots[__push_at] = __push_value; };
        slot += 1usize;
    }
    WorldGessoState {
        params: state_params,
        shots: shots,
        body_state: [GESSO_STATE_CHILL; ENEMY_COUNT],
        nerve: [GESSO_NERVE_WANDER; ENEMY_COUNT],
        nerve_time: [0i32; ENEMY_COUNT],
        pollution_timer: [0i32; ENEMY_COUNT],
        spray_cooldown: [0i32; ENEMY_COUNT],
        attack_cooldown: [0i32; ENEMY_COUNT],
        velocity_x: [0.0f32; ENEMY_COUNT],
        velocity_y: [0.0f32; ENEMY_COUNT],
        velocity_z: [0.0f32; ENEMY_COUNT],
        right_side_up: [true; ENEMY_COUNT],
        stay_flip: [false; ENEMY_COUNT],
        body_scale: [1.0f32; ENEMY_COUNT],
        anm_timing: crate::stage::empty_gesso_timing(),
        anm_index: [GESSO_ANM_WAIT; ENEMY_COUNT],
        anm_frame: [0i32; ENEMY_COUNT],
        fall_phase: [GESSO_FALL_PHASE_START; ENEMY_COUNT],
        fall_offset: [0.0f32; ENEMY_COUNT],
        turn_angle: [0.0f32; ENEMY_COUNT],
        punch_hit: [false; ENEMY_COUNT],
        pending_shot_sound: [false; ENEMY_COUNT],
        pending_hurt_sound: [false; ENEMY_COUNT],
        pending_water_sound: [false; ENEMY_COUNT],
        freeze_spray_pending: [false; ENEMY_COUNT],
        acc: 0.0f32,
        counters: WorldGessoCounters {
            freezes: 0u32,
            punches: 0u32,
            punch_hits: 0u32,
            pollution_shots: 0u32,
            pollution_hits: 0u32,
            water_knockbacks: 0u32,
            rolls: 0u32,
            turns: 0u32,
            falls: 0u32,
            deaths: 0u32,
            water_feedbacks: 0u32,
            water_hits: 0u32,
        },
    }
}

fn world_pakkun_state_create(state_params: crate::prm::PakkunParams) -> WorldPakkunState {
    let mut seeds: Vec<WorldPakkunSeed> = Vec::new();
    let mut slot: usize = 0usize;
    while slot < PAKKUN_SEED_LIMIT {
        { let __push_value = WorldPakkunSeed {
            active: false,
            owner: 0xffffu16,
            state: PAKKUN_SEED_HIDE,
            x: 0.0f32,
            y: 0.0f32,
            z: 0.0f32,
            vx: 0.0f32,
            vy: 0.0f32,
            vz: 0.0f32,
            rebirths: 0u32,
        }; let __push_at = seeds.len(); seeds.resize(__push_at + 1usize, __push_value.clone()); seeds[__push_at] = __push_value; };
        slot += 1usize;
    }
    WorldPakkunState {
        params: state_params,
        stay_params: crate::prm::pakkun_defaults(),
        anm_timing: crate::stage::empty_pakkun_timing(),
        stay_enemy: [false; ENEMY_COUNT],
        seeds: seeds,
        nerve: [PAKKUN_NERVE_GENERATE; ENEMY_COUNT],
        nerve_time: [0i32; ENEMY_COUNT],
        seed_state: [PAKKUN_SEED_HIDE; ENEMY_COUNT],
        spray_cooldown: [0i32; ENEMY_COUNT],
        hide_timer: [0i32; ENEMY_COUNT],
        force_shoot: [false; ENEMY_COUNT],
        freeze_pending: [false; ENEMY_COUNT],
        anm_index: [PAKKUN_ANM_WAIT; ENEMY_COUNT],
        anm_frame: [0i32; ENEMY_COUNT],
        acc: 0.0f32,
        counters: WorldPakkunCounters {
            generates: 0u32,
            appears: 0u32,
            stays: 0u32,
            hides: 0u32,
            shoots: 0u32,
            seed_appears: 0u32,
            seed_sets: 0u32,
            seed_launches: 0u32,
            seed_grounds: 0u32,
            seed_bounces: 0u32,
            freezes: 0u32,
            water_feedbacks: 0u32,
            water_hits: 0u32,
            water_damage: 0u32,
            stomp_survives: 0u32,
            anm_set_cues: 0u32,
            anm_wait_cues: 0u32,
            anm_hide_cues: 0u32,
            anm_shoot_entries: 0u32,
            anm_shoot_in_cues: 0u32,
            anm_shoot_fire_cues: 0u32,
            anm_unk6_cues: 0u32,
            anm_unk4_cues: 0u32,
            anm_unk5_cues: 0u32,
            anm_crush_hide_cues: 0u32,
            anm_freeze_cycles: 0u32,
        },
    }
}

pub fn world_create(progress: &crate::save::Progress) -> World {
    let mut heart_u = [0.35f32, 0.67f32];
    let mut heart_v = [0.72f32, 0.70f32];
    if progress.episode == 1 {
        heart_u = [0.32, 0.71];
        heart_v = [0.70, 0.66];
    } else if progress.episode == 2 {
        heart_u = [0.38, 0.63];
        heart_v = [0.66, 0.72];
    } else if progress.episode == 3 {
        heart_u = [0.34, 0.69];
        heart_v = [0.68, 0.74];
    } else if progress.episode == 4 {
        heart_u = [0.36, 0.65];
        heart_v = [0.71, 0.67];
    } else if progress.episode == 5 {
        heart_u = [0.31, 0.72];
        heart_v = [0.65, 0.73];
    } else if progress.episode == 6 {
        heart_u = [0.39, 0.62];
        heart_v = [0.69, 0.71];
    } else if progress.episode == 7 {
        heart_u = [0.33, 0.70];
        heart_v = [0.64, 0.69];
    } else if progress.episode >= 8 {
        let phase = episode_phase(progress.episode);
        if phase == 0 {
            heart_u = [0.34, 0.68];
            heart_v = [0.66, 0.72];
        } else if phase == 1 {
            heart_u = [0.36, 0.64];
            heart_v = [0.68, 0.70];
        } else if phase == 2 {
            heart_u = [0.32, 0.71];
            heart_v = [0.65, 0.73];
        } else {
            heart_u = [0.37, 0.63];
            heart_v = [0.67, 0.71];
        }
    }
    let telesa_default = crate::prm::telesa_defaults();
    let npc_default = crate::prm::npc_defaults();
    let kukku_default = crate::prm::kukku_defaults();
    let hamu_default = crate::prm::hamukuri_defaults();
    let gesso_default = crate::prm::gesso_defaults();
    let pakkun_default = crate::prm::pakkun_defaults();
    let player_default = crate::prm::player_defaults();
    let camera_default = crate::prm::camera_defaults();
    let zero_coin = [0.0f32; COIN_COUNT];
    let one_coin = [1.0f32; COIN_COUNT];
    let zero_coin_u8 = [0u8; COIN_COUNT];
    let zero_coin_u32 = [0u32; COIN_COUNT];
    let zero_enemy = [0.0f32; ENEMY_COUNT];
    let zero_enemy_u8 = [0u8; ENEMY_COUNT];
    let false_coin = [false; COIN_COUNT];
    let false_enemy = [false; ENEMY_COUNT];
    let true_enemy = [true; ENEMY_COUNT];
    let one_enemy = [1.0f32; ENEMY_COUNT];
    let health_enemy = [100.0f32; ENEMY_COUNT];
    let mut kukku_balls: Vec<WorldKukkuBall> = Vec::new();
    let mut kukku_ball_slot: usize = 0usize;
    while kukku_ball_slot < KUKKU_BALL_TOTAL {
        { let __push_value = WorldKukkuBall {
            active: false,
            owner: 0xffffu16,
            x: 0.0f32,
            y: 0.0f32,
            z: 0.0f32,
            vx: 0.0f32,
            vy: 0.0f32,
            vz: 0.0f32,
        }; let __push_at = kukku_balls.len(); kukku_balls.resize(__push_at + 1usize, __push_value.clone()); kukku_balls[__push_at] = __push_value; };
        kukku_ball_slot += 1usize;
    }
    let mut result = World {
        core: world_core_create(progress, heart_u, heart_v),
        camera_look_x: 0.0f32,
        camera_look_y: 0.0f32,
        camera_look_z: 0.0f32,
        camera_eye_x: 0.0f32,
        camera_eye_z: 0.0f32,
        facing: 1,
        coin_taken: false_coin,
        collected: progress.collected,
        mario_one_ups: 0u32,
        heart_active: [true; HEART_COUNT],
        water: prm_water_capacity(player_default),
        hazard_active: true,
        enemy_count: 2usize,
        enemy_active: [true; ENEMY_COUNT],
        enemy_kind: [0u8; ENEMY_COUNT],
        enemy_yaw: [0.0f32; ENEMY_COUNT],
        enemy_base_yaw: [0.0f32; ENEMY_COUNT],
        enemy_graph: [0u16; ENEMY_COUNT],
        enemy_aux: world_enemy_state_create(),
        enemy_state: [0u8; ENEMY_COUNT],
        enemy_march_speed: [0.0f32; ENEMY_COUNT],
        enemy_fly_height: [0.0f32; ENEMY_COUNT],
        enemy_fly_target: [0.0f32; ENEMY_COUNT],
        enemy_bob_phase: [0.0f32; ENEMY_COUNT],
        enemy_bob_amplitude: [0.0f32; ENEMY_COUNT],
        enemy_bob_frequency: [1.0f32; ENEMY_COUNT],
        enemy_bob_offset: [0.0f32; ENEMY_COUNT],
        enemy_ral_graph: [0xffffu16; ENEMY_COUNT],
        enemy_ral_node: [0xffffu16; ENEMY_COUNT],
        enemy_turn_speed: [0.0f32; ENEMY_COUNT],
        enemy_npc_mode: [0u8; ENEMY_COUNT],
        enemy_npc_timer: [0.0f32; ENEMY_COUNT],
        enemy_npc_frame_limit: [1.0f32; ENEMY_COUNT],
        enemy_npc_target_speed: [0.0f32; ENEMY_COUNT],
        enemy_fade_acc: [0.0f32; ENEMY_COUNT],
        enemy_fade_timer: [0.0f32; ENEMY_COUNT],
        enemy_fade_loop_timer: [0.0f32; ENEMY_COUNT],
        enemy_fade_alpha: [0.0f32; ENEMY_COUNT],
        enemy_fade_state: [0u8; ENEMY_COUNT],
        enemy_telesa_type: [0u8; ENEMY_COUNT],
        enemy_telesa_state: [0u8; ENEMY_COUNT],
        telesa_ai: world_telesa_state_create(),
        enemy_attacker: [false; ENEMY_COUNT],
        enemy_airborne: [false; ENEMY_COUNT],
        enemy_ground_y: [0.0f32; ENEMY_COUNT],
        enemy_velocity_x: [0.0f32; ENEMY_COUNT],
        enemy_velocity_y: [0.0f32; ENEMY_COUNT],
        enemy_velocity_z: [0.0f32; ENEMY_COUNT],
        enemy_home_x: [0.0f32; ENEMY_COUNT],
        enemy_home_y: [0.0f32; ENEMY_COUNT],
        enemy_home_z: [0.0f32; ENEMY_COUNT],
        switch_active: false,
        checkpoint_x: 0.0,
        checkpoint_y: 0.0,
        checkpoint_z: 0.0,
        checkpoint_yaw: 0.0,
        mario_pos_index: 0u32,
        health: MAX_HEALTH,
        hurt_cooldown: 0.0,
        complete: false,
        last_time: 0,
        move_tick_count: 0u32,
        details: false,
        episode: progress.episode,
        stage: progress.stage,
        scenario: progress.scenario,
        shine_event: 0xffffu32,
        stage_rt: None,
        script: crate::script_runtime::ScriptRuntime::empty(),
        script_talk_msg: 0u32,
        script_force_talk: 0u32,
        script_bgm_start: crate::script_runtime::SCRIPT_NONE,
        script_bgm_stop: crate::script_runtime::SCRIPT_NONE,
        script_se_ids: [0u32; 4usize],
        script_se_count: 0u32,
        script_hide_npc: 0u32,
        script_red_coin_counter: 0u32,
        script_jet_balloon_mask: 0u32,
        script_jet_balloon_counts: [0u32; crate::script_runtime::SCRIPT_JET_BALLOON_CAP],
        script_killed_shine_scene: 0u32,
        script_requested_stage: crate::script_runtime::SCRIPT_STAGE_NONE,
        script_requested_scenario: 0xffu32,
        telesa: crate::prm::telesa_defaults(),
        npc_prm: crate::prm::npc_defaults(),
        kukku_state: world_kukku_state_create(kukku_default, kukku_balls),
        hamu_state: world_hamu_state_create(hamu_default),
        gesso_state: world_gesso_state_create(gesso_default),
        pollution_degree: 0u32,
        pollution_clean_cooldown: 0u32,
        pakkun_state: world_pakkun_state_create(pakkun_default),
        player_prm: crate::prm::player_defaults(),
        slip_prm: crate::prm::slip_defaults(),
        slip_kind: 0u32,
        camera_prm: crate::prm::camera_defaults(),
        camera_start_ratio_valid: 0u32,
        camera_start_ratio: 0.0f32,
        camera_start_yaw_valid: 0u32,
        camera_start_yaw: 0.0f32,
        real_mode: 0u32,
        real_x: 0.0f32,
        real_y: 0.0f32,
        real_z: 0.0f32,
        real_vy: 0.0f32,
        real_yaw: 0.0f32,
        real_flags: 0u32,
        bmd_draw_ok: 0u32,
        scene_wired: 0u32,
        scene_coin_count: 0u32,
        scene_hidden_coin_count: 0u32,
        scene_enemy_count: 0u32,
        scene_goal_count: 0u32,
        scene_view_sc: 0.0001f32,
        coin_world_x: zero_coin,
        coin_world_y: zero_coin,
        coin_world_z: zero_coin,
        coin_scale_x: one_coin,
        coin_scale_y: one_coin,
        coin_scale_z: one_coin,
        coin_kind: zero_coin_u8,
        coin_event: zero_coin_u32,
        hidden_aux: world_hidden_coin_state_create(zero_coin, zero_coin_u8),
        coin_item: world_coin_item_state_create(),
        gold_coin_count: progress.gold_coin_count,
        red_coin_count: progress.red_coin_count,
        red_coin_switch_count: 0u32,
        red_coin_switch_x: [0.0f32; RED_COIN_SWITCH_SLOTS],
        red_coin_switch_y: [0.0f32; RED_COIN_SWITCH_SLOTS],
        red_coin_switch_z: [0.0f32; RED_COIN_SWITCH_SLOTS],
        red_coin_switch_timer: 0u32,
        red_coin_switch_timers: [0u32; RED_COIN_SWITCH_SLOTS],
        red_coin_switch_pressed: false,
        red_coin_switch_pressed_flags: [false; RED_COIN_SWITCH_SLOTS],
        red_coin_switch_hidden: false,
        red_coin_switch_hidden_flags: [false; RED_COIN_SWITCH_SLOTS],
        red_coin_switch_activated: false,
        red_coin_switch_activated_flags: [false; RED_COIN_SWITCH_SLOTS],
        red_coin_switch_spawned: false,
        red_coin_switch_spawned_flags: [false; RED_COIN_SWITCH_SLOTS],
        red_coin_switch_spawned_count: 0u32,
        red_coin_switch_spawned_counts: [0u32; RED_COIN_SWITCH_SLOTS],
        red_coin_switch_countdown: 0u32,
        red_coin_switch_event_ids: [0xffffu16; RED_COIN_SWITCH_SLOTS],
        red_coin_switch_pressed_flag: 0u32,
        red_coin_switch_system_flag: 0u32,
        coin_record: progress.coin_record,
        blue_coin_flags: progress.blue_coin_flags,
        shine_flags: progress.shine_flags,
        hundred_coin_shine_event: 0xffffu32,
        hundred_coin_shine_ready: 0u32,
        hundred_coin_shine_x: 0.0f32,
        hundred_coin_shine_y: 0.0f32,
        hundred_coin_shine_z: 0.0f32,
        enemy_world_x: [0.0f32; ENEMY_COUNT],
        enemy_world_y: [0.0f32; ENEMY_COUNT],
        enemy_world_z: [0.0f32; ENEMY_COUNT],
        enemy_scene: [false; ENEMY_COUNT],
        goal_world_x: 0.0f32,
        goal_world_y: 0.0f32,
        goal_world_z: 0.0f32,
    };
    init_scene_enemy_arrays(&mut result);
    let coin_bits = progress.coin_taken_mask | ((progress.mask & MASK_COINS) as u64);
    let mut index = 0usize;
    while index < COIN_COUNT {
        let bit = 1u64 << (index as u32);
        result.coin_taken[index] = (coin_bits & bit) != 0u64;
        index += 1usize;
    }
    let mut index = 0usize;
    while index < SYNTHETIC_COIN_COUNT {
        let mut base_u = 0.16 + index as f32 * 0.115;
        let mut base_v = 0.78;
        if (index & 1) != 0 {
            base_v = 0.84;
        }
        if result.episode == 1 {
            base_u = 0.14 + index as f32 * 0.125;
            if (index & 1) == 0 {
                base_v = 0.84;
            } else {
                base_v = 0.76;
            }
        } else if result.episode == 2 {
            base_u = 0.18 + index as f32 * 0.108;
            if index == 1 || index == 4 {
                base_v = 0.68;
            } else if (index & 1) == 0 {
                base_v = 0.82;
            } else {
                base_v = 0.76;
            }
        } else if result.episode == 3 {
            base_u = 0.15 + index as f32 * 0.120;
            if index == 0 || index == 3 {
                base_v = 0.70;
            } else if (index & 1) == 0 {
                base_v = 0.83;
            } else {
                base_v = 0.77;
            }
        } else if result.episode == 4 {
            base_u = 0.17 + index as f32 * 0.112;
            if index == 2 || index == 5 {
                base_v = 0.69;
            } else if (index & 1) == 0 {
                base_v = 0.81;
            } else {
                base_v = 0.75;
            }
        } else if result.episode == 5 {
            base_u = 0.13 + index as f32 * 0.122;
            if index == 1 || index == 3 {
                base_v = 0.67;
            } else if (index & 1) == 0 {
                base_v = 0.84;
            } else {
                base_v = 0.76;
            }
        } else if result.episode == 6 {
            base_u = 0.19 + index as f32 * 0.105;
            if index == 0 || index == 4 {
                base_v = 0.71;
            } else if (index & 1) == 0 {
                base_v = 0.80;
            } else {
                base_v = 0.74;
            }
        } else if result.episode == 7 {
            base_u = 0.16 + index as f32 * 0.114;
            if index == 2 || index == 4 {
                base_v = 0.66;
            } else if (index & 1) == 0 {
                base_v = 0.83;
            } else {
                base_v = 0.77;
            }
        } else if result.episode >= 8 {
            let phase = episode_phase(result.episode);
            if phase == 0 {
                base_u = 0.15 + index as f32 * 0.116;
                if index == 1 || index == 4 {
                    base_v = 0.68;
                } else if (index & 1) == 0 {
                    base_v = 0.82;
                } else {
                    base_v = 0.76;
                }
            } else if phase == 1 {
                base_u = 0.17 + index as f32 * 0.112;
                if index == 0 || index == 3 {
                    base_v = 0.67;
                } else if (index & 1) == 0 {
                    base_v = 0.84;
                } else {
                    base_v = 0.75;
                }
            } else if phase == 2 {
                base_u = 0.14 + index as f32 * 0.118;
                if index == 2 || index == 5 {
                    base_v = 0.69;
                } else if (index & 1) == 0 {
                    base_v = 0.81;
                } else {
                    base_v = 0.74;
                }
            } else {
                base_u = 0.18 + index as f32 * 0.108;
                if index == 0 || index == 3 {
                    base_v = 0.70;
                } else if (index & 1) == 0 {
                    base_v = 0.84;
                } else {
                    base_v = 0.75;
                }
            }
        }
        if base_u > 0.94f32 { base_u = 0.94f32; }
        if base_u < 0.04f32 { base_u = 0.04f32; }
        if base_v > 0.90f32 { base_v = 0.90f32; }
        if base_v < 0.52f32 { base_v = 0.52f32; }
        result.core.coin_u[index] = base_u;
        result.core.coin_v[index] = base_v;
        index += 1;
    }
    let mut enemy_slot = 0usize;
    while enemy_slot < ENEMY_COUNT {
        let enemy_bit = 1u64 << (enemy_slot as u32);
        if (progress.enemy_mask & enemy_bit) != 0 {
            result.enemy_active[enemy_slot] = false;
            result.core.enemy_health[enemy_slot] = 0.0f32;
            if enemy_slot < result.enemy_count { result.core.cleared += 1; }
        }
        enemy_slot += 1usize;
    }
    if (progress.mask & MASK_CHECKPOINT2) != 0 {
        result.core.checkpoint = 2;
    } else if (progress.mask & MASK_CHECKPOINT1) != 0 {
        result.core.checkpoint = 1;
    }
    if (progress.mask & MASK_SWITCH) != 0 {
        result.switch_active = true;
        result.hazard_active = false;
        result.core.hazard_health = 0.0;
    }
    if (progress.mask & MASK_COMPLETE) != 0 {
        result.complete = true;
        result.core.celebrated = true;
    }
    let mut goal_ready = false;
    let kind = result.core.mission_kind;
    if kind == 0 {
        if result.switch_active {
            goal_ready = true;
        }
    } else if kind == 1 {
        if result.collected >= world_coin_limit(&result) as u32 {
            goal_ready = true;
        }
    } else if result.switch_active && result.collected >= world_coin_limit(&result) as u32 {
        goal_ready = true;
    }
    if result.complete || goal_ready {
        result.core.goal_active = true;
    }
    result
}

pub fn fresh_world(episode: u32) -> World {
    let coords = crate::progression::legacy_coords(episode);
    let progress = crate::save::Progress {
        mask: 0u32,
        collected: 0u32,
        episode: episode,
        shines: 0u32,
        enemy_mask: 0u64,
        shine_flags: 0u128,
        stage: coords.0,
        scenario: coords.1,
        flags: 0u32,
        movie_flags: 0u32,
        gold_coin_count: 0u32,
        red_coin_count: 0u32,
        coin_record: [0u32; 9usize],
        blue_coin_flags: [0u64; 8usize],
        coin_taken_mask: 0u64,
    };
    world_create(&progress)
}

pub fn fresh_world_at(stage: u32, scenario: u32, shine_flags: u128) -> World {
    let mut result = fresh_world(scenario);
    result.stage = stage;
    result.scenario = scenario;
    result.episode = scenario;
    result.core.mission_kind = episode_kind(scenario);
    let _ = shine_flags;
    result
}

fn apply_scene_objects(world: &mut World, width: i32, height: i32) {
    if world.scene_wired == 0u32 { return; }
    if world.real_mode != 0u32 {
        let p = scene_project(world, world.real_x, world.real_y, world.real_z, width, height);
        world.core.player_x = p.0;
        world.core.player_y = p.1;
        world.core.camera_x = 0.0f32;
        world.core.camera_y = world.real_z;
    }
    let mut ci: usize = 0usize;
    let ccount = world.scene_coin_count as usize + world.scene_hidden_coin_count as usize;
    while ci < ccount && ci < COIN_COUNT {
        let p = scene_project(world, world.coin_world_x[ci], world.coin_world_y[ci], world.coin_world_z[ci], width, height);
        world.core.coin_u[ci] = p.0 / (world.core.level_width);
        world.core.coin_v[ci] = p.1 / (height as f32);
        ci += 1usize;
    }
    while ci < COIN_COUNT {
        if world.kukku_state.loose_active[ci] {
            let p = scene_project(world, world.coin_world_x[ci], world.coin_world_y[ci], world.coin_world_z[ci], width, height);
            world.core.coin_u[ci] = p.0 / (world.core.level_width);
            world.core.coin_v[ci] = p.1 / (height as f32);
        }
        ci += 1usize;
    }
    if world.scene_goal_count != 0u32 {
        let p = scene_project(world, world.goal_world_x, world.goal_world_y, world.goal_world_z, width, height);
        world.core.goal_x = p.0;
        world.core.goal_y = p.1;
    }
    let mut ei: usize = 0usize;
    let ecount = world.scene_enemy_count as usize;
    while ei < ecount && ei < ENEMY_COUNT {
        let p = scene_project(world, world.enemy_world_x[ei], world.enemy_world_y[ei], world.enemy_world_z[ei], width, height);
        world.core.enemy_x[ei] = p.0;
        world.core.enemy_y[ei] = p.1;
        ei += 1usize;
    }
}

fn scene_enemy_slot(rt: &crate::stage::StageRuntime, object_index: usize) -> Option<usize> {
    if object_index >= rt.scene_objects.len() || rt.scene_objects[object_index].kind != 5u8 {
        return None;
    }
    let mut slot = 0usize;
    let mut index = 0usize;
    while index < object_index {
        if rt.scene_objects[index].kind == 5u8 {
            slot += 1usize;
        }
        index += 1usize;
    }
    if slot < ENEMY_COUNT {
        Some(slot)
    } else {
        None
    }
}

fn scene_coin_slot(world: &World, object_index: usize) -> Option<usize> {
    let rt = match world.stage_rt.as_ref() {
        Some(value) => value,
        None => return None,
    };
    if object_index >= rt.scene_objects.len() || rt.scene_objects[object_index].kind != 3u8 {
        return None;
    }
    let hidden = rt.scene_objects[object_index].hidden_coin != 0u8;
    let mut slot = if hidden { world.scene_coin_count as usize } else { 0usize };
    let mut index = 0usize;
    while index < object_index {
        let candidate = &rt.scene_objects[index];
        if candidate.kind == 3u8 && (candidate.hidden_coin != 0u8) == hidden {
            slot += 1usize;
        }
        index += 1usize;
    }
    if slot < COIN_COUNT {
        Some(slot)
    } else {
        None
    }
}

fn scene_red_coin_switch_slot(world: &World, object_index: usize) -> Option<usize> {
    let rt = match world.stage_rt.as_ref() {
        Some(value) => value,
        None => return None,
    };
    if object_index >= rt.scene_objects.len() {
        return None;
    }
    let object = &rt.scene_objects[object_index];
    if object.red_coin_switch == 0u8 || object.red_coin_switch_slot == 0xffffu16 {
        return None;
    }
    let slot = object.red_coin_switch_slot as usize;
    if slot < RED_COIN_SWITCH_SLOTS && slot < world.red_coin_switch_count as usize {
        Some(slot)
    } else {
        None
    }
}

fn scene_goal_selected(world: &World, object_index: usize) -> bool {
    let rt = match world.stage_rt.as_ref() {
        Some(value) => value,
        None => return false,
    };
    if object_index >= rt.scene_objects.len() || world.scene_goal_count == 0u32 {
        return false;
    }
    let object = &rt.scene_objects[object_index];
    if object.kind != 4u8 {
        return false;
    }
    if world.shine_event < 120u32 && object.shine_event == world.shine_event {
        return true;
    }
    if object.hundred_coin != 0u8
        && world.hundred_coin_shine_event < 120u32
        && object.shine_event == world.hundred_coin_shine_event
    {
        return true;
    }
    let mut fallback = None;
    let mut index = 0usize;
    while index < rt.scene_objects.len() {
        let candidate = &rt.scene_objects[index];
        if candidate.kind == 4u8 {
            fallback = Some(index);
            break;
        }
        index += 1usize;
    }
    fallback == Some(object_index)
}

fn refresh_script_registry(world: &mut World) {
    if let Some(index) = crate::name_registry::name_registry_resolve_name(
        &world.script.registry,
        &crate::name_registry::NAME_REGISTRY_MARIO_NAME,
    ) {
        crate::name_registry::name_registry_set_position(
            &mut world.script.registry,
            index,
            world.real_x,
            world.real_y,
            world.real_z,
        );
    }
    let mut entry = 0usize;
    while entry < world.script.registry.count {
        let scene_index = world.script.registry.entries[entry].scene_index;
        if scene_index != 0xffffu16 {
            let mut position = None;
            if let Some(rt) = world.stage_rt.as_ref() {
                let object_index = scene_index as usize;
                if object_index < rt.scene_objects.len() {
                    if let Some(slot) = scene_enemy_slot(rt, object_index) {
                        if slot < ENEMY_COUNT && world.enemy_scene[slot] {
                            position = Some((
                                world.enemy_world_x[slot],
                                world.enemy_world_y[slot],
                                world.enemy_world_z[slot],
                            ));
                        }
                    }
                    if position.is_none() {
                        if let Some(slot) = scene_coin_slot(world, object_index) {
                            position = Some((
                                world.coin_world_x[slot],
                                world.coin_world_y[slot],
                                world.coin_world_z[slot],
                            ));
                        } else if let Some(slot) = scene_red_coin_switch_slot(world, object_index) {
                            position = Some((
                                world.red_coin_switch_x[slot],
                                world.red_coin_switch_y[slot],
                                world.red_coin_switch_z[slot],
                            ));
                        } else if scene_goal_selected(world, object_index) {
                            position = Some((
                                world.goal_world_x,
                                world.goal_world_y,
                                world.goal_world_z,
                            ));
                        }
                    }
                    if position.is_none() {
                        let object = &rt.scene_objects[object_index];
                        position = Some((object.x, object.y, object.z));
                    }
                }
            }
            if let Some((x, y, z)) = position {
                crate::name_registry::name_registry_set_position(
                    &mut world.script.registry,
                    entry,
                    x,
                    y,
                    z,
                );
            }
        }
        entry += 1usize;
    }
}

fn apply_script_outcome(
    world: &mut World,
    outcome: &crate::script_runtime::ScriptOutcome,
    needs_respawn: &mut bool,
) {
    world.script_talk_msg = outcome.talk_msg;
    world.script_force_talk = outcome.force_talk;
    world.script_bgm_start = outcome.bgm_start;
    world.script_bgm_stop = outcome.bgm_stop;
    world.script_se_count = 0u32;
    let mut se_slot = 0usize;
    while se_slot < outcome.se_ids.len() && se_slot < world.script_se_ids.len() {
        world.script_se_ids[se_slot] = outcome.se_ids[se_slot];
        se_slot += 1usize;
    }
    world.script_se_count = outcome.se_count;
    if world.script_se_count > world.script_se_ids.len() as u32 {
        world.script_se_count = world.script_se_ids.len() as u32;
    }
    world.script_hide_npc = outcome.hide_npc;
    world.script_red_coin_counter = outcome.red_coin_counter;
    world.script_jet_balloon_mask = outcome.jet_balloon_mask;
    world.script_jet_balloon_counts = outcome.jet_balloon_counts;
    world.script_requested_stage = outcome.requested_stage;
    world.script_requested_scenario = outcome.requested_scenario;

    if outcome.warp_request != 0u32 {
        world.real_x = outcome.warp_x;
        world.real_y = outcome.warp_y;
        world.real_z = outcome.warp_z;
        world.real_yaw = outcome.warp_angle * 0.0174532925f32;
        world.real_vy = 0.0f32;
    }
    if outcome.force_close_talk != 0u32 {
        world.script_talk_msg = 0u32;
        world.script_force_talk = 0u32;
    }
    if outcome.place_actor != crate::script_runtime::SCRIPT_STAGE_NONE {
        let object_index = outcome.place_actor as usize - 1usize;
        let mut enemy_slot = None;
        let mut coin_slot = None;
        let mut switch_slot = None;
        let mut goal_selected = false;
        if let Some(rt) = world.stage_rt.as_ref() {
            if object_index < rt.scene_objects.len() {
                let kind = rt.scene_objects[object_index].kind;
                if kind == 5u8 {
                    enemy_slot = scene_enemy_slot(rt, object_index);
                } else if kind == 3u8 {
                    coin_slot = scene_coin_slot(world, object_index);
                } else if rt.scene_objects[object_index].red_coin_switch != 0u8 {
                    switch_slot = scene_red_coin_switch_slot(world, object_index);
                } else if kind == 4u8 && scene_goal_selected(world, object_index) {
                    goal_selected = true;
                }
            }
        }
        if let Some(rt) = world.stage_rt.as_mut() {
            if object_index < rt.scene_objects.len() {
                let object = &mut rt.scene_objects[object_index];
                object.x = outcome.place_actor_x;
                object.y = outcome.place_actor_y;
                object.z = outcome.place_actor_z;
                object.ry = outcome.place_actor_rot_y;
            }
            if let Some(slot) = switch_slot {
                if slot < RED_COIN_SWITCH_SLOTS {
                    rt.red_coin_switch_x[slot] = outcome.place_actor_x;
                    rt.red_coin_switch_y[slot] = outcome.place_actor_y;
                    rt.red_coin_switch_z[slot] = outcome.place_actor_z;
                }
            }
        }
        if let Some(slot) = enemy_slot {
            world.enemy_world_x[slot] = outcome.place_actor_x;
            world.enemy_world_y[slot] = outcome.place_actor_y;
            world.enemy_world_z[slot] = outcome.place_actor_z;
        }
        if let Some(slot) = coin_slot {
            world.coin_world_x[slot] = outcome.place_actor_x;
            world.coin_world_y[slot] = outcome.place_actor_y;
            world.coin_world_z[slot] = outcome.place_actor_z;
        }
        if let Some(slot) = switch_slot {
            world.red_coin_switch_x[slot] = outcome.place_actor_x;
            world.red_coin_switch_y[slot] = outcome.place_actor_y;
            world.red_coin_switch_z[slot] = outcome.place_actor_z;
        }
        if goal_selected {
            world.goal_world_x = outcome.place_actor_x;
            world.goal_world_y = outcome.place_actor_y;
            world.goal_world_z = outcome.place_actor_z;
            world.core.goal_x = outcome.place_actor_x;
            world.core.goal_y = outcome.place_actor_y;
            world.core.goal_z = outcome.place_actor_z;
        }
        refresh_script_registry(world);
    }

    if outcome.kill_shine_scene != crate::script_runtime::SCRIPT_NONE {
        let object_index = outcome.kill_shine_scene as usize - 1usize;
        if let Some(rt) = world.stage_rt.as_ref() {
            if object_index < rt.scene_objects.len() {
                let event = rt.scene_objects[object_index].shine_event;
                if world.shine_event == event {
                    world.shine_event = crate::script_runtime::SCRIPT_NONE;
                }
                world.core.goal_active = false;
                world.script_killed_shine_scene = outcome.kill_shine_scene;
            }
        }
    }
    if outcome.shine_target_scene != crate::script_runtime::SCRIPT_NONE
        && outcome.shine_target_scene != world.script_killed_shine_scene
    {
        let object_index = outcome.shine_target_scene as usize - 1usize;
        if let Some(rt) = world.stage_rt.as_ref() {
            if object_index < rt.scene_objects.len() {
                let object = &rt.scene_objects[object_index];
                if object.kind == 4u8
                    && object.shine_event < 120u32
                    && !crate::progression::is_shine_set(world.shine_flags, object.shine_event)
                {
                    world.shine_event = object.shine_event;
                    world.core.goal_active = true;
                    world.core.goal_x = object.x;
                    world.core.goal_y = object.y;
                    world.core.goal_z = object.z;
                    world.goal_world_x = object.x;
                    world.goal_world_y = object.y;
                    world.goal_world_z = object.z;
                }
            }
        }
    }

    if outcome.shine_event < 120u32
        && !crate::progression::is_shine_set(world.shine_flags, outcome.shine_event)
    {
        world.shine_event = outcome.shine_event;
        let mut goal_x = world.real_x;
        let mut goal_y = world.real_y;
        let mut goal_z = world.real_z;
        let mut found = false;
        if let Some(rt) = world.stage_rt.as_ref() {
            let mut index = 0usize;
            while index < rt.scene_objects.len() {
                let object = &rt.scene_objects[index];
                if object.kind == 4u8
                    && object.shine_event == outcome.shine_event
                    && (index + 1usize) as u32 != world.script_killed_shine_scene
                {
                    goal_x = object.x;
                    goal_y = object.y;
                    goal_z = object.z;
                    found = true;
                    break;
                }
                index += 1usize;
            }
        }
        let _ = found;
        world.core.goal_active = true;
        world.core.goal_x = goal_x;
        world.core.goal_y = goal_y;
        world.core.goal_z = goal_z;
    }
    // setEventID targets a named object. In the scanned retail scripts this is
    // the manievent Shine, and the event ID is a child index on that object. It
    // must not activate the global Shine state.
    if outcome.event_id < 120u32
        && outcome.event_target_scene != crate::script_runtime::SCRIPT_NONE
    {
        let object_index = outcome.event_target_scene as usize - 1usize;
        if let Some(rt) = world.stage_rt.as_mut() {
            if object_index < rt.scene_objects.len() {
                rt.scene_objects[object_index].shine_event = outcome.event_id;
            }
        }
    }
    if outcome.start_miss != 0u32 || outcome.game_over != 0u32 {
        world.health = 0u32;
        *needs_respawn = true;
    }
    if outcome.red_coin_timer != crate::script_runtime::SCRIPT_NONE
        && outcome.red_coin_timer > 0u32
        && world.red_coin_switch_count > 0u32
    {
        let timer = outcome.red_coin_timer;
        if world.red_coin_switch_timer == 0u32 {
            world.red_coin_switch_timer = timer;
        }
        let mut si: usize = 0usize;
        while si < RED_COIN_SWITCH_SLOTS && si < world.red_coin_switch_count as usize {
            if world.red_coin_switch_timers[si] == 0u32 {
                world.red_coin_switch_timers[si] = timer;
            }
            si += 1usize;
        }
        if !world.red_coin_switch_spawned && world.red_coin_switch_countdown == 0u32 {
            world.red_coin_switch_countdown = timer;
        }
        if outcome.red_coin_spawn_count > 0u32 {
            world.red_coin_switch_spawned = true;
            world.red_coin_switch_spawned_count = 0u32;
            si = 0usize;
            while si < RED_COIN_SWITCH_SLOTS && si < world.red_coin_switch_count as usize {
                world.red_coin_switch_spawned_flags[si] = true;
                world.red_coin_switch_spawned_counts[si] = outcome.red_coin_spawn_count;
                world.red_coin_switch_spawned_count = world
                    .red_coin_switch_spawned_count
                    .saturating_add(outcome.red_coin_spawn_count);
                si += 1usize;
            }
        }
    }
    if outcome.timer_stop != 0u32 && outcome.timer_stop_red_coin != 0u32 {
        world.red_coin_switch_countdown = 0u32;
        world.red_coin_switch_timer = 0u32;
        let mut si: usize = 0usize;
        while si < RED_COIN_SWITCH_SLOTS {
            world.red_coin_switch_timers[si] = 0u32;
            si += 1usize;
        }
    }
    if outcome.hide_npc != 0u32 {
        let mut si: usize = 0usize;
        while si < RED_COIN_SWITCH_SLOTS && si < world.red_coin_switch_count as usize {
            world.red_coin_switch_hidden_flags[si] = true;
            si += 1usize;
        }
    }
    if outcome.hide_npc != 0u32 || outcome.red_coin_spawn_count > 0u32 {
        sync_red_coin_switch_aggregates(world);
    }
}

pub fn world_update(
    world: &mut World,
    particles: &mut crate::particle::ParticleSystem,
    sfx: &mut crate::sound::Sfx,
    actions: &crate::controls::Actions,
    now: u64,
    width: i32,
    height: i32,
) {
    if !world.core.ready {
        let start_floor = height as f32 - 88.0;
        world.core.level_width = width as f32 * 2.0;
        world.core.player_x = width as f32 * 0.10;
        world.core.player_y = start_floor - PLAYER_SIZE;
        world.checkpoint_x = world.core.player_x;
        world.checkpoint_y = world.core.player_y;
        world.core.camera_x = 0.0;
        if world.real_mode != 0u32 {
            world.core.player_x = world.real_x;
            world.core.player_y = world.real_y;
            world.checkpoint_x = world.real_x;
            world.checkpoint_y = world.real_y;
            world.checkpoint_z = world.real_z;
            world.checkpoint_yaw = world.real_yaw;
            world.core.camera_x = world.real_x;
            world.core.camera_y = world.real_z;
        }
        world.core.enemy_x[0] = world.core.level_width * 0.34;
        world.core.enemy_x[1] = world.core.level_width * 0.52;
        world.core.enemy_dir[0] = 1.0;
        world.core.enemy_dir[1] = -1.0;
        if world.episode == 1 {
            world.core.enemy_x[0] = world.core.level_width * 0.30;
            world.core.enemy_x[1] = world.core.level_width * 0.58;
        } else if world.episode == 2 {
            world.core.enemy_x[0] = world.core.level_width * 0.28;
            world.core.enemy_x[1] = world.core.level_width * 0.60;
        } else if world.episode == 3 {
            world.core.enemy_x[0] = world.core.level_width * 0.31;
            world.core.enemy_x[1] = world.core.level_width * 0.57;
        } else if world.episode == 4 {
            world.core.enemy_x[0] = world.core.level_width * 0.33;
            world.core.enemy_x[1] = world.core.level_width * 0.55;
        } else if world.episode == 5 {
            world.core.enemy_x[0] = world.core.level_width * 0.30;
            world.core.enemy_x[1] = world.core.level_width * 0.58;
        } else if world.episode == 6 {
            world.core.enemy_x[0] = world.core.level_width * 0.29;
            world.core.enemy_x[1] = world.core.level_width * 0.59;
        } else if world.episode == 7 {
            world.core.enemy_x[0] = world.core.level_width * 0.26;
            world.core.enemy_x[1] = world.core.level_width * 0.62;
        } else if world.episode >= 8 {
            let phase = episode_phase(world.episode);
            if phase == 0 {
                world.core.enemy_x[0] = world.core.level_width * 0.30;
                world.core.enemy_x[1] = world.core.level_width * 0.58;
            } else if phase == 1 {
                world.core.enemy_x[0] = world.core.level_width * 0.28;
                world.core.enemy_x[1] = world.core.level_width * 0.60;
            } else if phase == 2 {
                world.core.enemy_x[0] = world.core.level_width * 0.32;
                world.core.enemy_x[1] = world.core.level_width * 0.56;
            } else {
                world.core.enemy_x[0] = world.core.level_width * 0.27;
                world.core.enemy_x[1] = world.core.level_width * 0.61;
            }
        }
        world.core.hazard_x = world.core.level_width * 0.25;
        world.core.hazard_y = height as f32 - 112.0;
        if world.episode == 1 {
            world.core.hazard_x = world.core.level_width * 0.84;
        } else if world.episode == 2 {
            world.core.hazard_x = world.core.level_width * 0.90;
        } else if world.episode == 3 {
            world.core.hazard_x = world.core.level_width * 0.84;
        } else if world.episode == 4 {
            world.core.hazard_x = world.core.level_width * 0.87;
        } else if world.episode == 5 {
            world.core.hazard_x = world.core.level_width * 0.91;
        } else if world.episode == 6 {
            world.core.hazard_x = world.core.level_width * 0.85;
        } else if world.episode == 7 {
            world.core.hazard_x = world.core.level_width * 0.92;
        } else if world.episode >= 8 {
            let phase = episode_phase(world.episode);
            if phase == 0 {
                world.core.hazard_x = world.core.level_width * 0.84;
            } else if phase == 1 {
                world.core.hazard_x = world.core.level_width * 0.88;
            } else if phase == 2 {
                world.core.hazard_x = world.core.level_width * 0.90;
            } else {
                world.core.hazard_x = world.core.level_width * 0.86;
            }
        }
        world.core.hazard_health = 30.0;
        if world.episode == 1 {
            world.core.hazard_health = 100.0;
        } else if world.episode == 2 {
            world.core.hazard_health = 130.0;
        } else if world.episode == 3 {
            world.core.hazard_health = 150.0;
        } else if world.episode == 4 {
            world.core.hazard_health = 90.0;
        } else if world.episode == 5 {
            world.core.hazard_health = 160.0;
        } else if world.episode == 6 {
            world.core.hazard_health = 145.0;
        } else if world.episode == 7 {
            world.core.hazard_health = 170.0;
        } else if world.episode >= 8 {
            let phase = episode_phase(world.episode);
            if phase == 0 {
                world.core.hazard_health = 80.0;
            } else if phase == 1 {
                world.core.hazard_health = 120.0;
            } else if phase == 2 {
                world.core.hazard_health = 140.0;
            } else {
                world.core.hazard_health = 110.0;
            }
        }
        world.core.refill_x = world.core.level_width * 0.62;
        world.core.refill_y = start_floor - 26.0;
        if world.episode == 1 {
            world.core.refill_x = world.core.level_width * 0.56;
        } else if world.episode == 2 {
            world.core.refill_x = world.core.level_width * 0.66;
        } else if world.episode == 3 {
            world.core.refill_x = world.core.level_width * 0.60;
        } else if world.episode == 4 {
            world.core.refill_x = world.core.level_width * 0.64;
        } else if world.episode == 5 {
            world.core.refill_x = world.core.level_width * 0.58;
        } else if world.episode == 6 {
            world.core.refill_x = world.core.level_width * 0.68;
        } else if world.episode == 7 {
            world.core.refill_x = world.core.level_width * 0.61;
        } else if world.episode >= 8 {
            let phase = episode_phase(world.episode);
            if phase == 0 {
                world.core.refill_x = world.core.level_width * 0.57;
            } else if phase == 1 {
                world.core.refill_x = world.core.level_width * 0.65;
            } else if phase == 2 {
                world.core.refill_x = world.core.level_width * 0.63;
            } else {
                world.core.refill_x = world.core.level_width * 0.59;
            }
        }
        world.core.refill_active = true;
        world.core.refill_cooldown = 0.0;
        world.core.projectile_active = false;
        world.core.projectile_cooldown = PROJECTILE_COOLDOWN;
        if world.episode == 2 {
            world.core.projectile_cooldown = 2.2;
        } else if world.episode == 3 {
            world.core.projectile_cooldown = 1.9;
        } else if world.episode == 4 {
            world.core.projectile_cooldown = 2.3;
        } else if world.episode == 5 {
            world.core.projectile_cooldown = 1.8;
        } else if world.episode == 6 {
            world.core.projectile_cooldown = 2.1;
        } else if world.episode == 7 {
            world.core.projectile_cooldown = 1.7;
        } else if world.episode >= 8 {
            let phase = episode_phase(world.episode);
            if phase == 0 {
                world.core.projectile_cooldown = 2.3;
            } else if phase == 1 {
                world.core.projectile_cooldown = 1.9;
            } else if phase == 2 {
                world.core.projectile_cooldown = 2.1;
            } else {
                world.core.projectile_cooldown = 2.0;
            }
        }
        world.core.goal_x = world.core.level_width - 80.0;
        world.core.goal_y = start_floor - 48.0;
        if world.episode == 1 {
            world.core.goal_x = world.core.level_width - 96.0;
            world.core.goal_y = start_floor - 56.0;
        } else if world.episode == 2 {
            world.core.goal_x = world.core.level_width - 72.0;
            world.core.goal_y = start_floor - 64.0;
        } else if world.episode == 3 {
            world.core.goal_x = world.core.level_width - 88.0;
            world.core.goal_y = start_floor - 60.0;
        } else if world.episode == 4 {
            world.core.goal_x = world.core.level_width - 76.0;
            world.core.goal_y = start_floor - 52.0;
        } else if world.episode == 5 {
            world.core.goal_x = world.core.level_width - 84.0;
            world.core.goal_y = start_floor - 68.0;
        } else if world.episode == 6 {
            world.core.goal_x = world.core.level_width - 92.0;
            world.core.goal_y = start_floor - 58.0;
        } else if world.episode == 7 {
            world.core.goal_x = world.core.level_width - 68.0;
            world.core.goal_y = start_floor - 66.0;
        } else if world.episode >= 8 {
            let phase = episode_phase(world.episode);
            if phase == 0 {
                world.core.goal_x = world.core.level_width - 90.0;
                world.core.goal_y = start_floor - 56.0;
            } else if phase == 1 {
                world.core.goal_x = world.core.level_width - 78.0;
                world.core.goal_y = start_floor - 60.0;
            } else if phase == 2 {
                world.core.goal_x = world.core.level_width - 74.0;
                world.core.goal_y = start_floor - 64.0;
            } else {
                world.core.goal_x = world.core.level_width - 90.0;
                world.core.goal_y = start_floor - 56.0;
            }
        }
        apply_scene_objects(world, width, height);
        world.last_time = now;
        world.core.ready = true;
        return;
    }
    let mut elapsed = 0u64;
    if now > world.last_time {
        elapsed = now - world.last_time;
    }
    world.last_time = now;
    if elapsed > 50000000u64 {
        elapsed = 50000000u64;
    }
    let step = elapsed as f32 / 1000000000.0f32;
    particles.advance_particles(step);
    world.move_tick_count = world.move_tick_count.wrapping_add(1u32);
    if world.pollution_clean_cooldown != 0u32 {
        world.pollution_clean_cooldown = world.pollution_clean_cooldown.saturating_sub(1u32);
    }
    update_scene_enemy_behavior(world, step);
    let floor = height as f32 - 88.0;
    let stage_width = world.core.level_width;
    world.core.visual_time = world.core.visual_time + step;
    if world.episode == 1 {
        world.core.hazard_x = stage_width * 0.84;
    } else if world.episode == 2 {
        world.core.hazard_x = stage_width * 0.90;
    } else if world.episode == 3 {
        world.core.hazard_x = stage_width * 0.86;
    } else if world.episode == 4 {
        world.core.hazard_x = stage_width * 0.87;
    } else if world.episode == 5 {
        world.core.hazard_x = stage_width * 0.91;
    } else if world.episode == 6 {
        world.core.hazard_x = stage_width * 0.85;
    } else if world.episode == 7 {
        world.core.hazard_x = stage_width * 0.92;
    } else if world.episode >= 8 {
        let phase = episode_phase(world.episode);
        if phase == 0 {
            world.core.hazard_x = stage_width * 0.84;
        } else if phase == 1 {
            world.core.hazard_x = stage_width * 0.88;
        } else if phase == 2 {
            world.core.hazard_x = stage_width * 0.90;
        } else {
            world.core.hazard_x = stage_width * 0.86;
        }
    } else {
        world.core.hazard_x = stage_width * 0.25;
    }
    world.core.hazard_y = floor - 24.0;
    if world.episode == 1 {
        world.core.goal_x = stage_width - 96.0;
        world.core.goal_y = floor - 56.0;
    } else if world.episode == 2 {
        world.core.goal_x = stage_width - 72.0;
        world.core.goal_y = floor - 64.0;
    } else if world.episode == 3 {
        world.core.goal_x = stage_width - 88.0;
        world.core.goal_y = floor - 60.0;
    } else if world.episode == 4 {
        world.core.goal_x = stage_width - 76.0;
        world.core.goal_y = floor - 52.0;
    } else if world.episode == 5 {
        world.core.goal_x = stage_width - 84.0;
        world.core.goal_y = floor - 68.0;
    } else if world.episode == 6 {
        world.core.goal_x = stage_width - 92.0;
        world.core.goal_y = floor - 58.0;
    } else if world.episode == 7 {
        world.core.goal_x = stage_width - 68.0;
        world.core.goal_y = floor - 66.0;
    } else if world.episode >= 8 {
        let phase = episode_phase(world.episode);
        if phase == 0 {
            world.core.goal_x = stage_width - 90.0;
            world.core.goal_y = floor - 56.0;
        } else if phase == 1 {
            world.core.goal_x = stage_width - 78.0;
            world.core.goal_y = floor - 60.0;
        } else if phase == 2 {
            world.core.goal_x = stage_width - 74.0;
            world.core.goal_y = floor - 64.0;
        } else {
            world.core.goal_x = stage_width - 90.0;
            world.core.goal_y = floor - 56.0;
        }
    } else {
        world.core.goal_x = stage_width - 80.0;
        world.core.goal_y = floor - 48.0;
    }
    if world.hurt_cooldown > 0.0 {
        world.hurt_cooldown = world.hurt_cooldown - step;
        if world.hurt_cooldown < 0.0 {
            world.hurt_cooldown = 0.0;
        }
    }
    if world.core.hurt_flash > 0.0 {
        world.core.hurt_flash = world.core.hurt_flash - step;
        if world.core.hurt_flash < 0.0 {
            world.core.hurt_flash = 0.0;
        }
    }
    if world.core.refill_cooldown > 0.0 {
        world.core.refill_cooldown = world.core.refill_cooldown - step;
        if world.core.refill_cooldown <= 0.0 {
            world.core.refill_cooldown = 0.0;
            world.core.refill_active = true;
        }
    }
    if world.core.projectile_cooldown > 0.0 {
        world.core.projectile_cooldown = world.core.projectile_cooldown - step;
        if world.core.projectile_cooldown < 0.0 {
            world.core.projectile_cooldown = 0.0;
        }
    }
    let mut heart_index = 0usize;
    while heart_index < HEART_COUNT {
        if world.core.heart_cooldown[heart_index] > 0.0 {
            world.core.heart_cooldown[heart_index] = world.core.heart_cooldown[heart_index] - step;
            if world.core.heart_cooldown[heart_index] <= 0.0 {
                world.core.heart_cooldown[heart_index] = 0.0;
                world.heart_active[heart_index] = true;
            }
        }
        heart_index += 1;
    }

    if actions.cycle && !world.core.cycle_held {
        world.core.nozzle = (world.core.nozzle + 1) % 3;
        reset_nozzle_trigger(world);
        crate::sound::nozzle(sfx);
    }
    world.core.cycle_held = actions.cycle;
    advance_nozzle_trigger(world, actions);

    let water_cap = prm_water_capacity(world.player_prm);
    let spray_cost = prm_spray_rate(world.player_prm) + world.core.nozzle as f32 * 6.0f32;
    let refill_rate = prm_refill_rate(world.player_prm);
    let trigger_emitting = nozzle_trigger_active(world);
    let wants_spray = if world.core.nozzle == 0u32 {
        actions.action
    } else {
        trigger_emitting
    };
    if wants_spray && world.water > 0.0 {
        world.core.spraying = true;
        world.water = world.water - spray_cost * step;
        if world.water < 0.0 {
            world.water = 0.0;
        }
        if !world.core.spray_held {
            crate::sound::spray(sfx);
        }
    } else {
        world.core.spraying = false;
        world.water = world.water + refill_rate * step;
        if world.water > water_cap {
            world.water = water_cap;
        }
    }
    world.core.spray_held = wants_spray;

    let move_speed = prm_move_speed(world.player_prm);
    let flat_jump_speed = prm_jump_speed_flat(world.player_prm);
    let gravity_step = prm_gravity(world.player_prm) * step;
    let hover_cost = prm_hover_rate(world.player_prm);
    let rocket_cost = prm_rocket_rate(world.player_prm);
    let hover_scale = world.player_prm.hover_accel * 12.5f32;
    if actions.left && !actions.right {
        world.core.velocity_x = -move_speed;
        world.facing = -1;
    } else if actions.right && !actions.left {
        world.core.velocity_x = move_speed;
        world.facing = 1;
    } else {
        world.core.velocity_x = 0.0;
    }
    if actions.jump && world.core.grounded && !world.core.jump_played {
        world.core.velocity_y = -flat_jump_speed;
        world.core.grounded = false;
        world.core.jump_played = true;
        crate::sound::jump(sfx);
    }
    if !actions.jump {
        world.core.jump_played = false;
    }
    world.core.velocity_y = world.core.velocity_y + gravity_step;
    if world.core.spraying && actions.jump && world.core.nozzle == 1 {
        world.core.velocity_y = world.core.velocity_y * hover_scale;
        world.water = world.water - hover_cost * step;
        if world.water < 0.0 {
            world.water = 0.0;
        }
    }
    if world.core.spraying && actions.jump && world.core.nozzle == 2 {
        world.core.velocity_y = -flat_jump_speed * 0.9767442f32;
        world.water = world.water - rocket_cost * step;
        if world.water < 0.0 {
            world.water = 0.0;
        }
        if !world.core.jet_played {
            crate::sound::rocket(sfx);
        }
        world.core.jet_played = true;
    } else {
        world.core.jet_played = false;
    }
    let before_y = world.core.player_y;
    let was_grounded = world.core.grounded;
    let mut landing_vy = 0.0f32;
    let mut suppress_landing_rumble = false;
    if world.real_mode != 0u32 {
        // Real stage-driven movement: camera-relative XZ, yaw from right stick,
        // Y from gravity and map.col ground.
        world.real_flags = world.real_flags & !REAL_MARIO_FLAG_WATER_MASK;
        let active_slip = slip_profile_for(world.slip_prm, world.slip_kind);
        let active_decision = slip_decision(active_slip);
        let mut spd = prm_move_speed(world.player_prm) * active_decision.speed_scale;
        if actions.action && world.water > 0.0f32 { spd = spd * 0.875f32; }
        world.real_yaw = world.real_yaw + actions.turn * prm_turn_speed(world.player_prm) * step;
        while world.real_yaw > 6.2831853f32 { world.real_yaw -= 6.2831853f32; }
        while world.real_yaw < -6.2831853f32 { world.real_yaw += 6.2831853f32; }
        let yaw_c = f32::cos(world.real_yaw);
        let yaw_s = f32::sin(world.real_yaw);
        let mut strafe = 0.0f32;
        let mut advance = 0.0f32;
        if actions.left { strafe -= 1.0f32; }
        if actions.right { strafe += 1.0f32; }
        if actions.forward { advance += 1.0f32; }
        if actions.back { advance -= 1.0f32; }
        let dx = (strafe * yaw_c + advance * yaw_s) * spd * step;
        let dz = (advance * yaw_c - strafe * yaw_s) * spd * step;
        if dx * dx + dz * dz > 1.0f32 {
            if dx >= 0.0f32 { world.facing = 1; } else { world.facing = -1; }
        }
        if actions.jump && world.core.grounded && !world.core.jump_played && active_decision.jump_allowed {
            world.real_vy = prm_jump_speed(world.player_prm);
            world.core.grounded = false;
            world.core.jump_played = true;
            crate::sound::jump(sfx);
        }
        world.real_x += dx;
        world.real_z += dz;
        if let Some(rt) = world.stage_rt.as_mut() {
            let (nx,nz,wh) = crate::stage::col_resolve_wall(rt, world.real_x, world.real_z, 40.0f32);
            world.real_x = nx; world.real_z = nz;
            if wh { rt.col_flag_wall_hits = rt.col_flag_wall_hits.saturating_add(1); }
        }
        world.real_vy -= prm_real_gravity(world.player_prm) * step;
        let terminal_speed = prm_terminal_speed(world.player_prm);
        if world.real_vy < -terminal_speed { world.real_vy = -terminal_speed; }
        landing_vy = world.real_vy;
        world.real_y += world.real_vy * step;
        let mut ground: Option<f32> = None;
        let mut respawn_pending = false;
        let mut respawn_x = 0.0f32;
        let mut respawn_y = 2440.0f32;
        let mut respawn_z = 0.0f32;
        if let Some(rt) = world.stage_rt.as_mut() {
            if let Some(ch) = crate::stage::col_ceil_hit(rt, world.real_x, world.real_y + 120.0f32, world.real_z) {
                if world.real_y + 120.0f32 >= ch.y && world.real_vy > 0.0f32 { world.real_y = ch.y - 120.0f32; world.real_vy = 0.0f32; }
                if crate::stage::bg_base(ch.flags) != 0u16 { rt.col_special_hits = rt.col_special_hits.saturating_add(1); }
            }
            if let Some(hit) = crate::stage::col_floor_hit(rt, world.real_x, world.real_y, world.real_z) {
                ground = Some(hit.y);
                let f = hit.flags as u32;
                let g = hit.group as u32;
                world.slip_kind = slip_surface_kind(
                    hit.flags,
                    hit.ny,
                    world.pollution_degree,
                    world.slip_prm.slip_start,
                );
                let base = crate::stage::bg_base(hit.flags);
                let water = crate::stage::bg_is_water_surface(hit.flags);
                let warp = crate::stage::bg_is_warp(hit.flags);
                let map_change = crate::stage::bg_is_map_change(hit.flags);
                let phase = crate::stage::bg_is_phase(hit.flags);
                let hydrophobic = crate::stage::bg_is_hydrophobic(hit.flags);
                let oob = crate::stage::bg_is_oob(hit.flags);
                let wet = crate::stage::bg_is_wet_ground(hit.flags);
                let bounce = crate::stage::bg_is_bounce(hit.flags);
                let sand = crate::stage::bg_is_sand(hit.flags);
                let death = crate::stage::bg_is_death(hit.flags);
                if base != 0u16 || g != 0u32 { rt.col_flag_floor_hits = rt.col_flag_floor_hits.saturating_add(1); rt.col_special_hits = rt.col_special_hits.saturating_add(1); }
                if hit.ny < 0.45 { rt.col_special_hits = rt.col_special_hits.saturating_add(1); world.real_vy -= 120.0f32 * step; }
                if base == 0u16 { rt.col_flag_c0 = rt.col_flag_c0.saturating_add(1); }
                else if water { rt.col_flag_c1 = rt.col_flag_c1.saturating_add(1); }
                else { rt.col_flag_c2 = rt.col_flag_c2.saturating_add(1); }
                if base == 0u16 { rt.col_bg_normal = rt.col_bg_normal.saturating_add(1); }
                if water { rt.col_bg_water = rt.col_bg_water.saturating_add(1); }
                if warp { rt.col_bg_warp = rt.col_bg_warp.saturating_add(1); }
                if map_change { rt.col_bg_map_change = rt.col_bg_map_change.saturating_add(1); }
                if phase { rt.col_bg_phase = rt.col_bg_phase.saturating_add(1); }
                if hydrophobic { rt.col_bg_hydrophobic = rt.col_bg_hydrophobic.saturating_add(1); }
                if oob { rt.col_bg_oob = rt.col_bg_oob.saturating_add(1); }
                if wet { rt.col_bg_wet = rt.col_bg_wet.saturating_add(1); }
                if bounce { rt.col_bg_bounce = rt.col_bg_bounce.saturating_add(1); }
                if sand { rt.col_bg_sand = rt.col_bg_sand.saturating_add(1); }
                if death { rt.col_bg_death = rt.col_bg_death.saturating_add(1); }
                if g != 0u32 { rt.col_bg_custom = rt.col_bg_custom.saturating_add(1); }
                if crate::stage::bg_is_shadow(hit.flags) { rt.col_bg_shadow = rt.col_bg_shadow.saturating_add(1); }
                if crate::stage::bg_is_camera_skip(hit.flags) { rt.col_bg_camera_skip = rt.col_bg_camera_skip.saturating_add(1); }
                if rt.col_contact_flag == 0u32 { rt.col_contact_flag = f; rt.col_contact_group = g; }
                else if f != rt.col_contact_flag || g != rt.col_contact_group { rt.col_contact_flag2 = f; rt.col_contact_group2 = g; }
                if death || oob {
                    respawn_pending = true;
                    if rt.scene_spawn_found != 0u32 {
                        respawn_x = rt.scene_spawn_x as f32;
                        respawn_y = rt.scene_spawn_y as f32;
                        respawn_z = rt.scene_spawn_z as f32;
                    } else {
                        respawn_x = rt.spawn_x as f32;
                        respawn_y = rt.spawn_y as f32;
                        respawn_z = rt.spawn_z as f32;
                    }
                }
                if sand {
                    world.real_x = world.real_x - dx * 0.35f32;
                    world.real_z = world.real_z - dz * 0.35f32;
                    rt.col_resp_oth = rt.col_resp_oth.saturating_add(1);
                } else if water {
                    world.real_x = world.real_x - dx * 0.25f32;
                    world.real_z = world.real_z - dz * 0.25f32;
                    world.real_flags = world.real_flags | REAL_MARIO_FLAG_IN_SHALLOW_WATER;
                    rt.col_resp_1668_1670 = rt.col_resp_1668_1670.saturating_add(1);
                } else if warp || map_change {
                    rt.col_resp_1030_1050 = rt.col_resp_1030_1050.saturating_add(1);
                } else if phase {
                    rt.col_resp_1030_1024 = rt.col_resp_1030_1024.saturating_add(1);
                } else {
                    rt.col_resp_oth = rt.col_resp_oth.saturating_add(1);
                }
            } else {
                ground = stage_floor_y(rt, world.real_x, world.real_z);
            }
        }
        if respawn_pending {
            suppress_landing_rumble = true;
            world.real_x = respawn_x;
            world.real_y = respawn_y + 40.0f32;
            world.real_z = respawn_z;
            world.real_vy = 0.0f32;
            camera_reset(world);
        }
        if let Some(gy) = ground {
            if world.real_y <= gy + 20.0f32 && world.real_vy <= 0.0f32 {
                world.real_y = gy + 20.0f32;
                world.real_vy = 0.0f32;
                world.core.grounded = true;
            } else {
                world.core.grounded = false;
            }
        } else {
            if world.real_y < -5000.0f32 { world.real_y = -5000.0f32; world.real_vy = 0.0f32; world.core.grounded = true; }
        }
        world.core.player_x = world.real_x;
        world.core.player_y = world.real_y;
        world.core.camera_x = world.real_x;
        world.core.camera_y = world.real_z;
        camera_follow(world, step);
        apply_scene_objects(world, width, height);
    } else {
        world.core.player_x = world.core.player_x + world.core.velocity_x * step;
        world.core.player_y = world.core.player_y + world.core.velocity_y * step;

        let min_x = 8.0;
        let mut max_x = stage_width - PLAYER_SIZE - 8.0;
        if max_x < min_x {
            max_x = min_x;
        }
        if world.core.player_x < min_x {
            world.core.player_x = min_x;
        }
        if world.core.player_x > max_x {
            world.core.player_x = max_x;
        }
        let mut camera = world.core.player_x - width as f32 * 0.35;
        if camera < 0.0 {
            camera = 0.0;
        }
        let camera_max = stage_width - width as f32;
        if camera > camera_max {
            camera = camera_max;
        }
        world.core.camera_x = camera;

        let mut move_wave = (world.core.visual_time * 70.0) % 220.0;
        if move_wave > 110.0 {
            move_wave = 220.0 - move_wave;
        }
        let moving_offset = move_wave - 55.0;
        let mut landed = false;
        let mut platform_index = 0usize;
        while platform_index < PLATFORM_COUNT {
            let mut platform_x = platform_u(world.episode, platform_index) * stage_width;
            let platform_width = platform_span(world.episode, platform_index) * stage_width;
            let platform_y = platform_v(world.episode, platform_index) * height as f32;
            if platform_index == 1 {
                platform_x = platform_x + moving_offset;
            }
            let on_platform = world.core.velocity_y >= 0.0
                && before_y + PLAYER_SIZE <= platform_y
                && world.core.player_y + PLAYER_SIZE >= platform_y
                && world.core.player_x + PLAYER_SIZE > platform_x
                && world.core.player_x < platform_x + platform_width;
            if on_platform {
                world.core.player_y = platform_y - PLAYER_SIZE;
                world.core.velocity_y = 0.0;
                landed = true;
            }
            platform_index += 1;
        }
        if landed {
            world.core.grounded = true;
        } else if world.core.player_y + PLAYER_SIZE >= floor {
            world.core.player_y = floor - PLAYER_SIZE;
            world.core.velocity_y = 0.0;
            world.core.grounded = true;
        } else {
            world.core.grounded = false;
        }
    }
    if !was_grounded && world.core.grounded && !suppress_landing_rumble {
        crate::rumble::enqueue_landing(world.player_prm.motor_wall / 2u32);
    }
    update_red_coin_switch(world, sfx, was_grounded, landing_vy, before_y);
    let grounded_now = world.core.grounded;
    update_woodbox_hidden_coins(world, grounded_now, was_grounded, landing_vy, before_y);

    let center_x = world.core.player_x + PLAYER_SIZE * 0.5;
    let center_y = world.core.player_y + PLAYER_SIZE * 0.5;
    let mut needs_respawn = false;
    update_kukku_system(world, sfx, step, &mut needs_respawn);
    update_gesso_system(world, sfx, step, &mut needs_respawn);
    update_pakkun_system(world, sfx, step);
    if world.core.refill_active && world.water < water_cap {
        let refill_dx = if center_x > world.core.refill_x {
            center_x - world.core.refill_x
        } else {
            world.core.refill_x - center_x
        };
        let refill_dy = if center_y > world.core.refill_y {
            center_y - world.core.refill_y
        } else {
            world.core.refill_y - center_y
        };
        if refill_dx * refill_dx < 1024.0 && refill_dy * refill_dy < 1024.0 {
            world.water = water_cap;
            world.core.refill_active = false;
            world.core.refill_cooldown = REFILL_COOLDOWN;
            crate::sound::refill(sfx);
        }
    }
    if world.hazard_active && world.core.projectile_cooldown <= 0.0 {
        let launch_dx = if center_x > world.core.hazard_x {
            center_x - world.core.hazard_x
        } else {
            world.core.hazard_x - center_x
        };
        let launch_dy = if center_y > world.core.hazard_y {
            center_y - world.core.hazard_y
        } else {
            world.core.hazard_y - center_y
        };
        if launch_dx * launch_dx < 640000.0 && launch_dy < 520.0 {
            world.core.projectile_x = world.core.hazard_x;
            world.core.projectile_y = world.core.hazard_y;
            let mut speed = 210.0;
            let mut lift = -170.0;
            if world.episode == 1 {
                speed = 190.0;
                lift = -155.0;
            } else if world.episode >= 2 {
                speed = 235.0;
                lift = -185.0;
            }
            world.core.projectile_vx = if center_x >= world.core.hazard_x {
                speed
            } else {
                -speed
            };
            world.core.projectile_vy = lift;
            world.core.projectile_active = true;
            if world.episode == 2 {
                world.core.projectile_cooldown = 2.2;
            } else if world.episode >= 3 {
                world.core.projectile_cooldown = 1.9;
            } else {
                world.core.projectile_cooldown = PROJECTILE_COOLDOWN;
            }
            crate::sound::projectile(sfx);
        }
    }
    let mut checkpoint_index = 1usize;
    while checkpoint_index < CHECKPOINT_COUNT {
        if world.real_mode == 0u32 && world.core.grounded && world.core.checkpoint < checkpoint_index as u32 {
            let flag_x = CHECKPOINT_U[checkpoint_index] * stage_width;
            let flag_y = CHECKPOINT_V[checkpoint_index] * height as f32;
            let flag_dx = if center_x > flag_x {
                center_x - flag_x
            } else {
                flag_x - center_x
            };
            let flag_dy = if center_y > flag_y {
                center_y - flag_y
            } else {
                flag_y - center_y
            };
            if flag_dx * flag_dx < 4096.0 && flag_dy * flag_dy < 2304.0 {
                world.core.checkpoint = checkpoint_index as u32;
                if world.real_mode != 0u32 {
                    world.checkpoint_x = world.real_x;
                    world.checkpoint_y = world.real_y;
                    world.checkpoint_z = world.real_z;
                    world.checkpoint_yaw = world.real_yaw;
                } else {
                    world.checkpoint_x = flag_x - PLAYER_SIZE * 0.5;
                    world.checkpoint_y = flag_y - PLAYER_SIZE;
                }
                world.health = MAX_HEALTH;
                world.water = water_cap;
                crate::sound::checkpoint_at(sfx, world_sfx_distance(world, flag_x, flag_y, world.real_z));
            }
        }
        checkpoint_index += 1;
    }

    let spray_range = prm_spray_reach(world.player_prm) + world.core.nozzle as f32 * 45.0f32;
    pollution_spray(world, spray_range);
    update_hidden_coins(world, spray_range, step);
    if world.core.spraying && world.hazard_active {
        if world.episode == 0 {
            world.core.hazard_health = 0.0;
            world.hazard_active = false;
            crate::sound::problem_solved_at(sfx, world_sfx_distance(world, world.core.hazard_x, world.core.hazard_y, world.real_z));
        } else {
            let dx = if world.core.hazard_x > center_x {
                world.core.hazard_x - center_x
            } else {
                center_x - world.core.hazard_x
            };
            let dy = if world.core.hazard_y > center_y {
                world.core.hazard_y - center_y
            } else {
                center_y - world.core.hazard_y
            };
            if dx * dx + dy * dy < spray_range * spray_range {
                world.core.hazard_health =
                    world.core.hazard_health - (38.0 + world.core.nozzle as f32 * 16.0) * step;
                if world.core.hazard_health <= 0.0 {
                    world.core.hazard_health = 0.0;
                    world.hazard_active = false;
                    crate::sound::problem_solved_at(sfx, world_sfx_distance(world, world.core.hazard_x, world.core.hazard_y, world.real_z));
                }
            }
        }
    }
    if world.hazard_active && world.hurt_cooldown <= 0.0 {
        let hazard_dx = if center_x > world.core.hazard_x {
            center_x - world.core.hazard_x
        } else {
            world.core.hazard_x - center_x
        };
        let hazard_dy = if center_y > world.core.hazard_y {
            center_y - world.core.hazard_y
        } else {
            world.core.hazard_y - center_y
        };
        if hazard_dx * hazard_dx < 2304.0 && hazard_dy * hazard_dy < 1600.0 {
            if world.health > 0 {
                world.health = world.health - 1;
            }
            world.hurt_cooldown = 1.2;
            world.core.hurt_flash = 0.6;
            world.core.velocity_y = -260.0;
            world.core.grounded = false;
            world.core.jump_played = true;
            if world.core.hazard_x > center_x {
                world.core.player_x = world.core.player_x - 28.0;
            } else {
                world.core.player_x = world.core.player_x + 28.0;
            }
            crate::sound::hurt(sfx);
            crate::rumble::enqueue_damage(world.player_prm.motor_return);
            if world.health == 0 {
                needs_respawn = true;
            }
        }
    }
    if world.core.projectile_active {
        world.core.projectile_vy = world.core.projectile_vy + 520.0 * step;
        world.core.projectile_x = world.core.projectile_x + world.core.projectile_vx * step;
        world.core.projectile_y = world.core.projectile_y + world.core.projectile_vy * step;
        if world.core.projectile_x < -40.0 || world.core.projectile_x > stage_width + 40.0 {
            world.core.projectile_active = false;
            world.core.projectile_cooldown = 1.2;
        } else if world.core.projectile_y >= floor - 8.0 {
            world.core.projectile_active = false;
            world.core.projectile_cooldown = 1.2;
        } else {
            let shot_dx = if center_x > world.core.projectile_x {
                center_x - world.core.projectile_x
            } else {
                world.core.projectile_x - center_x
            };
            let shot_dy = if center_y > world.core.projectile_y {
                center_y - world.core.projectile_y
            } else {
                world.core.projectile_y - center_y
            };
            let shot_toward = if world.facing > 0 {
                world.core.projectile_x >= center_x - 12.0
            } else {
                world.core.projectile_x <= center_x + 12.0
            };
            if world.core.spraying
                && shot_toward
                && shot_dx * shot_dx + shot_dy * shot_dy < spray_range * spray_range
            {
                world.core.projectile_active = false;
                world.core.projectile_cooldown = PROJECTILE_COOLDOWN;
                crate::sound::nozzle(sfx);
            } else if world.hurt_cooldown <= 0.0
                && shot_dx * shot_dx < 1024.0
                && shot_dy * shot_dy < 1024.0
            {
                if world.health > 0 {
                    world.health = world.health - 1;
                }
                world.water = world.water - 12.0;
                if world.water < 0.0 {
                    world.water = 0.0;
                }
                world.hurt_cooldown = 1.2;
                world.core.hurt_flash = 0.6;
                world.core.velocity_y = -260.0;
                world.core.grounded = false;
                world.core.jump_played = true;
                if world.core.projectile_x > center_x {
                    world.core.player_x = world.core.player_x - 24.0;
                } else {
                    world.core.player_x = world.core.player_x + 24.0;
                }
                world.core.projectile_active = false;
                world.core.projectile_cooldown = PROJECTILE_COOLDOWN;
                crate::sound::hurt(sfx);
                crate::rumble::enqueue_damage(world.player_prm.motor_return);
                if world.health == 0 {
                    needs_respawn = true;
                }
            }
        }
    }

    let enemy_min = stage_width * 0.30;
    let enemy_max = stage_width * 0.70;
    let enemy_y = floor - 30.0;
    let mut enemy_speed = 46.0;
    if world.episode == 1 {
        enemy_speed = 40.0;
    } else if world.episode == 2 {
        enemy_speed = 58.0;
    } else if world.episode >= 3 {
        enemy_speed = 64.0;
    }
    let mut enemy_cleared = false;
    let mut enemy_index = 0usize;
    while enemy_index < world.enemy_count {
        if world.enemy_active[enemy_index] {
            let kind = world.enemy_kind[enemy_index];
            let scene_actor = world.scene_wired != 0u32 && world.real_mode != 0u32;
            let mut passive = scene_actor && crate::stage::scene_enemy_passive(kind);
            if scene_actor && kind == 4u8
                && world.telesa_ai.modoki_mode[enemy_index] == TELESA_MODOKI_INERT
            {
                passive = true;
            }
            let hidden = scene_actor && !world.enemy_aux.enemy_visible[enemy_index];
            let box_enemy = scene_actor && kind == 3u8;
            let modoki_enemy = scene_actor && kind == 4u8;
            let mut target_enemy_y = enemy_y;
            if world.real_mode != 0u32 && world.enemy_scene[enemy_index] {
                target_enemy_y = world.core.enemy_y[enemy_index];
            }
            if !world.enemy_scene[enemy_index] {
                world.core.enemy_x[enemy_index] =
                    world.core.enemy_x[enemy_index] + world.core.enemy_dir[enemy_index] * enemy_speed * step;
                if world.core.enemy_x[enemy_index] < enemy_min {
                    world.core.enemy_x[enemy_index] = enemy_min;
                    world.core.enemy_dir[enemy_index] = 1.0;
                }
                if world.core.enemy_x[enemy_index] > enemy_max {
                    world.core.enemy_x[enemy_index] = enemy_max;
                    world.core.enemy_dir[enemy_index] = -1.0;
                }
            }
            let mut contact_radius = 32.0f32;
            let mut stomp_low = 12.0f32;
            let mut stomp_high = 8.0f32;
            let mut attack_radius = 18.0f32;
            let mut attack_height = 18.0f32;
            if scene_actor {
                let telesa_kind = scene_is_telesa_kind(kind);
                let mut body_radius = scene_enemy_radius(kind);
                let mut body_height = 60.0f32;
                if telesa_kind {
                    let body_scale = world.telesa.body_scale_low;
                    body_radius = world.telesa.damage_radius * body_scale;
                    body_height = world.telesa.damage_height * body_scale;
                    attack_radius = world.telesa.attack_radius * body_scale * 0.108f32;
                    attack_height = world.telesa.attack_height * body_scale * 0.108f32;
                }
                contact_radius = body_radius * 0.108f32;
                stomp_low = body_height * 0.108f32;
                stomp_high = body_height * 0.108f32;
            }
            let contact_sq = contact_radius * contact_radius;
            let attack_sq = attack_radius * attack_radius;
            if !passive && !hidden && world.core.velocity_y > 0.0 {
                let target = world.core.enemy_x[enemy_index];
                let stomp_dx = if center_x > target {
                    center_x - target
                } else {
                    target - center_x
                };
                let player_bottom = world.core.player_y + PLAYER_SIZE;
                if stomp_dx * stomp_dx < contact_sq
                    && player_bottom >= target_enemy_y - stomp_low
                    && player_bottom <= target_enemy_y + stomp_high
                {
                    let revealed = modoki_enemy && reveal_modoki(world, enemy_index);
                    let kukku_stomp = scene_actor && kind == 9u8 && world.enemy_scene[enemy_index];
                    let pakkun_stomp = scene_actor && kind == 12u8 && world.enemy_scene[enemy_index];
                    if kukku_stomp {
                        kukku_trample(world, enemy_index);
                    }
                    if pakkun_stomp {
                        pakkun_trample(world, enemy_index);
                    }
                    if !revealed && !kukku_stomp && !pakkun_stomp {
                        if kind == 10u8 && world_hamu_is_jitabata(world, enemy_index) {
                            world_hamu_request_serial_kill(world, enemy_index);
                        }
                        if scene_actor && scene_is_telesa_kind(kind)
                            && !world.enemy_attacker[enemy_index]
                        {
                            telesa_gen_event_coin(world, enemy_index);
                        }
                        world.enemy_active[enemy_index] = false;
                        world.core.enemy_health[enemy_index] = 0.0;
                        world.core.cleared += 1;
                        enemy_cleared = true;
                    }
                    world.core.velocity_y = -330.0;
                    world.core.grounded = false;
                    world.core.jump_played = true;
                    world.core.player_y = target_enemy_y - PLAYER_SIZE - 2.0;
                    crate::sound::stomp_at(sfx, world_enemy_sfx_distance(world, enemy_index));
                    crate::rumble::enqueue_stomp(world.player_prm.motor_trample);
                }
            }
            if !passive && !hidden && world.core.spraying {
                let target = world.core.enemy_x[enemy_index];
                let dx = if target > center_x {
                    target - center_x
                } else {
                    center_x - target
                };
                let dy = if target_enemy_y > center_y {
                    target_enemy_y - center_y
                } else {
                    center_y - target_enemy_y
                };
                let toward = if world.facing > 0 {
                    target >= center_x - 12.0
                } else {
                    target <= center_x + 12.0
                };
                if toward && dx * dx + dy * dy < spray_range * spray_range {
                    let revealed = modoki_enemy && reveal_modoki(world, enemy_index);
                    let telesa_kind = scene_actor && scene_is_telesa_kind(kind);
                    if telesa_kind {
                        if !revealed && world.enemy_telesa_state[enemy_index] == TELESA_STATE_NORMAL {
                            telesa_water_knockback(world, enemy_index);
                        }
                    } else if kind == 9u8 {
                        kukku_water_hit(world, enemy_index, sfx);
                    } else if kind == 11u8 {
                        gesso_spray(world, enemy_index, sfx);
                    } else if kind == 12u8 {
                        pakkun_water_hit(world, enemy_index, sfx);
                    } else if kind == 10u8 {
                        world_hamu_report_jitabata(world, enemy_index);
                    } else if !box_enemy && !revealed {
                        world.core.enemy_health[enemy_index] = world.core.enemy_health[enemy_index]
                            - (44.0 + world.core.nozzle as f32 * 18.0) * step;
                        if world.core.enemy_health[enemy_index] <= 0.0 {
                            world.core.enemy_health[enemy_index] = 0.0;
                            world.enemy_active[enemy_index] = false;
                            world.core.cleared += 1;
                            enemy_cleared = true;
                        }
                    }
                }
            }
            if !passive && !hidden && world.enemy_active[enemy_index] && world.hurt_cooldown <= 0.0 {
                let target = world.core.enemy_x[enemy_index];
                let hit_dx = if target > center_x {
                    target - center_x
                } else {
                    center_x - target
                };
                let hit_dy = if target_enemy_y > center_y {
                    target_enemy_y - center_y
                } else {
                    center_y - target_enemy_y
                };
                if hit_dx * hit_dx < attack_sq && hit_dy < attack_height {
                    if world.real_mode != 0u32 { if let Some(rt)=world.stage_rt.as_mut() { rt.scene_enemy_touch = rt.scene_enemy_touch.saturating_add(1); } }
                    if world.health > 0 {
                        world.health = world.health - 1;
                    }
                    world.water = world.water - 18.0;
                    if world.water < 0.0 {
                        world.water = 0.0;
                    }
                    world.hurt_cooldown = 1.2;
                    world.core.hurt_flash = 0.6;
                    world.core.velocity_y = -260.0;
                    world.core.grounded = false;
                    world.core.jump_played = true;
                    if target > center_x {
                        world.core.player_x = world.core.player_x - 28.0;
                    } else {
                        world.core.player_x = world.core.player_x + 28.0;
                    }
                    crate::sound::hurt(sfx);
                    crate::rumble::enqueue_damage(world.player_prm.motor_return);
                    if world.health == 0 {
                        needs_respawn = true;
                    }
                }
            }
        }
        enemy_index += 1;
    }
    if enemy_cleared {
        crate::sound::problem_solved(sfx);
    }
    flush_modoki_reveal_sound(world, sfx);
    sync_scene_actors(world);
    let mut any_enemy_active = false;
    let mut switch_index = 0usize;
    while switch_index < world.enemy_count {
        let kind = world.enemy_kind[switch_index];
        let passive = world.scene_wired != 0u32 && crate::stage::scene_enemy_passive(kind);
        if world.enemy_active[switch_index] && !passive {
            any_enemy_active = true;
        }
        switch_index += 1usize;
    }
    if !world.switch_active && !world.hazard_active && !any_enemy_active {
        world.switch_active = true;
        crate::sound::problem_solved(sfx);
    }

    coin_item_tick(world);
    let coin_limit = world_coin_limit(world);
    let mut index = 0usize;
    while index < coin_limit {
        let coin_mode = world.hidden_aux.mode[index];
        if kukku_coin_slot_valid(world, index)
            && !world.coin_taken[index]
            && !world.kukku_state.loose_picked[index]
            && coin_mode != HIDDEN_COIN_WAITING
            && coin_mode != HIDDEN_COIN_EXPIRED
        {
            let mut take_it = false;
            let mut coin_x = world.coin_world_x[index];
            let mut coin_y = world.coin_world_y[index];
            let mut coin_z = world.coin_world_z[index];
            if world.scene_wired != 0u32 && world.real_mode != 0u32 {
                if world.coin_kind[index] == COIN_KIND_BLUE
                    && blue_coin_collected(world, world.coin_event[index])
                {
                    world.coin_taken[index] = true;
                } else {
                    let dx = if world.real_x > coin_x {
                        world.real_x - coin_x
                    } else {
                        coin_x - world.real_x
                    };
                    let dz = if world.real_z > coin_z {
                        world.real_z - coin_z
                    } else {
                        coin_z - world.real_z
                    };
                    let dy = if world.real_y > coin_y {
                        world.real_y - coin_y
                    } else {
                        coin_y - world.real_y
                    };
                    let horizontal = if world.coin_scale_x[index] > world.coin_scale_z[index] {
                        70.0f32 * world.coin_scale_x[index]
                    } else {
                        70.0f32 * world.coin_scale_z[index]
                    };
                    let vertical = 100.0f32 * world.coin_scale_y[index];
                    if dx * dx + dz * dz < horizontal * horizontal && dy < vertical {
                        take_it = true;
                    }
                }
            } else {
                let target_x = world.core.coin_u[index] * stage_width;
                let target_y = world.core.coin_v[index] * height as f32;
                let dx = if center_x > target_x {
                    center_x - target_x
                } else {
                    target_x - center_x
                };
                let dy = if center_y > target_y {
                    center_y - target_y
                } else {
                    target_y - center_y
                };
                if dx * dx + dy * dy < 625.0f32 {
                    coin_x = target_x;
                    coin_y = target_y;
                    take_it = true;
                }
            }
            if take_it {
                let oneup_slot = if world.coin_kind[index] == COIN_KIND_ONEUP
                    && world.kukku_state.loose_active[index]
                    && !world.kukku_state.loose_picked[index]
                {
                    index
                } else {
                    COIN_COUNT
                };
                if oneup_slot < COIN_COUNT {
                    if world.kukku_state.loose_age[oneup_slot] >= KUKKU_ONEUP_ARM_FRAMES {
                        take_kukku_oneup_at(
                            world,
                            sfx,
                            oneup_slot,
                            coin_x,
                            coin_y,
                            coin_z,
                        );
                    }
                } else {
                    take_coin_at(world, particles, sfx, index, coin_x, coin_y, coin_z);
                    if world.kukku_state.loose_active[index] && world.coin_taken[index] {
                        world.kukku_state.loose_active[index] = false;
                        world.hidden_aux.mode[index] = HIDDEN_COIN_EXPIRED;
                    }
                }
            }
        }
        index += 1;
    }
    advance_hidden_coin_frames(world, step);
    heart_index = 0usize;
    while heart_index < HEART_COUNT {
        if world.heart_active[heart_index] && world.health > 0 && world.health < MAX_HEALTH {
            let heart_x = world.core.heart_u[heart_index] * stage_width;
            let heart_y = world.core.heart_v[heart_index] * height as f32;
            let heart_dx = if center_x > heart_x {
                center_x - heart_x
            } else {
                heart_x - center_x
            };
            let heart_dy = if center_y > heart_y {
                center_y - heart_y
            } else {
                heart_y - center_y
            };
            if heart_dx * heart_dx + heart_dy * heart_dy < 625.0 {
                world.heart_active[heart_index] = false;
                world.core.heart_cooldown[heart_index] = HEART_COOLDOWN;
                world.health = world.health + 1;
                crate::sound::heal(sfx);
            }
        }
        heart_index += 1;
    }
    refresh_script_registry(world);
    let mut script_input = crate::script_runtime::ScriptInput::empty();
    script_input.red_coin_count = world.red_coin_switch_system_flag;
    script_input.gold_coin_count = world.gold_coin_count;
    script_input.shine_count = crate::progression::shine_count(world.shine_flags);
    script_input.talk_mode = world.script_force_talk;
    script_input.switch_pressed = if world.red_coin_switch_pressed_flag != 0u32 {
        1u32
    } else {
        0u32
    };
    script_input.red_coin_switch_timer = world.red_coin_switch_countdown;
    if world.shine_event < 120u32 {
        script_input.scene_shine_event = world.shine_event;
    } else if world.red_coin_switch_count > 0u32
        && world.red_coin_switch_event_ids[0usize] != 0xffffu16
    {
        script_input.scene_shine_event = world.red_coin_switch_event_ids[0usize] as u32;
    }
    script_input.step = step;
    script_input.hero_x = world.real_x;
    script_input.hero_y = world.real_y;
    script_input.hero_z = world.real_z;
    script_input.hero_angle = world.real_yaw * 57.2957795f32;
    script_input.pollution_degree = script_pollution_degree(world);
    script_input.talk_ui_mode = 0u32;
    script_input.talk_selected = 0i32;
    let script_outcome = world.script.tick(&script_input);
    apply_script_outcome(world, &script_outcome, &mut needs_respawn);
    let mut goal_ready = false;
    let kind = world.core.mission_kind;
    if kind == 0 {
        if world.switch_active {
            goal_ready = true;
        }
    } else if kind == 1 {
        if world.collected >= world_coin_limit(world) as u32 {
            goal_ready = true;
        }
    } else if world.switch_active && world.collected >= world_coin_limit(world) as u32 {
        goal_ready = true;
    }
    if goal_ready && !world.core.goal_active {
        world.core.goal_active = true;
    }
    if world.core.goal_active && !world.complete {
        let shine_dx = if center_x > world.core.goal_x {
            center_x - world.core.goal_x
        } else {
            world.core.goal_x - center_x
        };
        let shine_target_y = world.core.goal_y + 20.0;
        let shine_dy = if center_y > shine_target_y {
            center_y - shine_target_y
        } else {
            shine_target_y - center_y
        };
        if shine_dx * shine_dx + shine_dy * shine_dy < 1600.0 {
            world.complete = true;
            if world.real_mode != 0u32 { if let Some(rt)=world.stage_rt.as_mut() { rt.scene_goal_touch = rt.scene_goal_touch.saturating_add(1); } }
            crate::sound::complete_at(sfx, world_sfx_distance(world, world.core.goal_x, world.core.goal_y, world.core.goal_z));
        }
    }
    if needs_respawn {
        crate::world::world_respawn(world, sfx, width);
    }
    world.core.celebrated = world.complete;
}

pub fn world_respawn(world: &mut World, sfx: &mut crate::sound::Sfx, width: i32) {
    crate::rumble::cancel();
    world.core.player_x = world.checkpoint_x;
    world.core.player_y = world.checkpoint_y;
    world.core.velocity_x = 0.0;
    world.core.velocity_y = 0.0;
    world.core.grounded = false;
    world.health = MAX_HEALTH;
    world.water = prm_water_capacity(world.player_prm);
    world.hurt_cooldown = 1.8;
    world.core.hurt_flash = 1.0;
    world.core.jump_played = true;
    world.core.jet_played = true;
    world.core.camera_x = world.core.player_x - width as f32 * 0.35;
    if world.core.camera_x < 0.0 {
        world.core.camera_x = 0.0;
    }
    let camera_max = world.core.level_width - width as f32;
    if world.core.camera_x > camera_max {
        world.core.camera_x = camera_max;
    }
    if world.real_mode != 0u32 {
        let mut rx = world.checkpoint_x;
        let mut ry = world.checkpoint_y;
        let mut rz = world.checkpoint_z;
        let mut ryaw = world.checkpoint_yaw;
        if let Some(rt) = world.stage_rt.as_ref() {
            if let Some(pos) = stage_mario_pos(rt, world.mario_pos_index) {
                rx = pos.0;
                ry = pos.1;
                rz = pos.2;
                ryaw = pos.3;
            }
        }
        world.real_x = rx;
        world.real_y = ry;
        world.real_z = rz;
        world.real_vy = 0.0f32;
        world.real_yaw = ryaw;
        camera_reset(world);
    }
    coin_item_state_reset(world);
    crate::sound::respawn(sfx);
}

pub fn save_enemy_mask(world: &World) -> u64 {
    let mut mask = 0u64;
    let mut index = 0usize;
    while index < world.enemy_count {
        if !world.enemy_active[index] {
            mask = mask | (1u64 << (index as u32));
        }
        index += 1;
    }
    mask
}

pub fn save_mask(world: &World) -> u32 {
    let mut mask = 0u32;
    let mut index = 0usize;
    while index < SYNTHETIC_COIN_COUNT {
        if world.coin_taken[index] {
            mask = mask | (1u32 << (index as u32));
        }
        index += 1;
    }
    if !world.enemy_active[0] {
        mask = mask | MASK_ENEMY0;
    }
    if !world.enemy_active[1] {
        mask = mask | MASK_ENEMY1;
    }
    if !world.enemy_active[2] {
        mask = mask | MASK_ENEMY2;
    }
    if world.switch_active {
        mask = mask | MASK_SWITCH;
    }
    if world.complete {
        mask = mask | MASK_COMPLETE;
    }
    if world.core.checkpoint >= 1 {
        mask = mask | MASK_CHECKPOINT1;
    }
    if world.core.checkpoint >= 2 {
        mask = mask | MASK_CHECKPOINT2;
    }
    mask
}

pub fn save_coin_mask(world: &World) -> u64 {
    let mut mask = 0u64;
    let mut index = 0usize;
    while index < COIN_COUNT {
        if world.coin_taken[index] {
            mask = mask | (1u64 << (index as u32));
        }
        index += 1usize;
    }
    mask
}

pub fn world_draw(
    frame: &mut crate::render::Frame,
    world: &mut World,
    particles: &mut crate::particle::ParticleSystem,
    palette: &crate::render::Palette,
    scene: &mut crate::render::SceneLayer,
    avatar: u64,
    width: i32,
    height: i32,
) {
    let floor = height - 88;
    let camera = world.core.camera_x;
    let stage_width = world.core.level_width;
    crate::render::rect(frame, palette.sea, 0, floor, width, 88);
    let drew_native = world_draw_native(world, particles, scene, width, height);
    let state_pass_blocked = match &world.stage_rt {
        Some(rt) => rt.bmd_draw_err == 2u32 || rt.bmd_draw_err == 17u32,
        None => false,
    };
    if !drew_native && !state_pass_blocked { draw_bmd_projected(frame, world, palette, width, height); }
    if drew_native { crate::render::text(frame, palette.gold, 8, height - 120, 2, b"BMD DRAWIDX"); }
    let mut move_wave = (world.core.visual_time * 70.0) % 220.0;
    if move_wave > 110.0 {
        move_wave = 220.0 - move_wave;
    }
    let moving_offset = move_wave - 55.0;
    let mut platform_index = 0usize;
    while platform_index < PLATFORM_COUNT {
        let mut platform_x = platform_u(world.episode, platform_index) * stage_width;
        if platform_index == 1 {
            platform_x = platform_x + moving_offset;
        }
        let draw_platform_x = (platform_x - camera) as i32;
        let draw_platform_width =
            (platform_span(world.episode, platform_index) * stage_width) as i32;
        let draw_platform_y = (platform_v(world.episode, platform_index) * height as f32) as i32;
        crate::render::rect(
            frame,
            palette.foam,
            draw_platform_x,
            draw_platform_y,
            draw_platform_width,
            8,
        );
        platform_index += 1;
    }
    let mut flag_index = 0usize;
    while flag_index < CHECKPOINT_COUNT {
        let flag_x = (CHECKPOINT_U[flag_index] * stage_width - camera) as i32;
        let flag_y = (CHECKPOINT_V[flag_index] * height as f32) as i32;
        if flag_index <= world.core.checkpoint as usize {
            crate::render::rect(frame, palette.foam, flag_x - 2, flag_y - 40, 4, 40);
            crate::render::rect(frame, palette.water, flag_x + 2, flag_y - 38, 22, 12);
            crate::render::write_number(
                frame,
                palette.panel,
                flag_x + 8,
                flag_y - 36,
                1,
                flag_index as u64,
            );
        } else {
            crate::render::rect(frame, palette.panel, flag_x - 2, flag_y - 40, 4, 40);
            crate::render::rect(frame, palette.panel, flag_x + 2, flag_y - 38, 22, 12);
        }
        flag_index += 1;
    }
    let hazard_x = (world.core.hazard_x - camera) as i32;
    let hazard_y = world.core.hazard_y as i32;
    if world.hazard_active {
        crate::render::rect(frame, palette.dirt, hazard_x - 22, hazard_y - 18, 44, 36);
        crate::render::text(frame, palette.ink, hazard_x - 12, hazard_y - 8, 2, b"!");
    } else {
        crate::render::rect(frame, palette.foam, hazard_x - 12, hazard_y - 12, 24, 24);
    }
    let refill_x = (world.core.refill_x - camera) as i32;
    let refill_y = world.core.refill_y as i32;
    if world.core.refill_active {
        crate::render::rect(frame, palette.panel, refill_x - 18, refill_y - 18, 36, 36);
        crate::render::rect(frame, palette.water, refill_x - 14, refill_y - 14, 28, 28);
        crate::render::rect(frame, palette.ink, refill_x - 3, refill_y - 12, 6, 24);
        crate::render::rect(frame, palette.ink, refill_x - 12, refill_y - 3, 24, 6);
    } else {
        crate::render::rect(frame, palette.panel, refill_x - 18, refill_y - 18, 36, 36);
        crate::render::rect(frame, palette.foam, refill_x - 12, refill_y - 12, 24, 24);
        crate::render::write_number(
            frame,
            palette.panel,
            refill_x - 8,
            refill_y - 6,
            1,
            world.core.refill_cooldown as u64,
        );
    }
    if world.core.projectile_active {
        let shot_x = (world.core.projectile_x - camera) as i32;
        let shot_y = world.core.projectile_y as i32;
        crate::render::rect(frame, palette.dirt, shot_x - 12, shot_y - 12, 24, 24);
        crate::render::rect(frame, palette.red, shot_x - 7, shot_y - 7, 14, 14);
    }
    if world.scene_wired != 0u32 && world.real_mode != 0u32 {
        let mut ball_slot: usize = 0usize;
        while ball_slot < world.kukku_state.balls.len() {
            if world.kukku_state.balls[ball_slot].active {
                let ball = &world.kukku_state.balls[ball_slot];
                let p = scene_project(world, ball.x, ball.y, ball.z, width, height);
                let ball_x = p.0 as i32;
                let ball_y = p.1 as i32;
                crate::render::rect(frame, palette.dirt, ball_x - 9, ball_y - 9, 18, 18);
                crate::render::rect(frame, palette.red, ball_x - 5, ball_y - 5, 10, 10);
            }
            ball_slot += 1usize;
        }
        let mut seed_slot: usize = 0usize;
        while seed_slot < world.pakkun_state.seeds.len() {
            if world.pakkun_state.seeds[seed_slot].active {
                let seed = &world.pakkun_state.seeds[seed_slot];
                let p = scene_project(world, seed.x, seed.y, seed.z, width, height);
                let seed_x = p.0 as i32;
                let seed_y = p.1 as i32;
                crate::render::rect(frame, palette.dirt, seed_x - 6, seed_y - 6, 12, 12);
                crate::render::rect(frame, palette.gold, seed_x - 3, seed_y - 3, 6, 6);
            }
            seed_slot += 1usize;
        }
    }
    let mut enemy_index = 0usize;
    while enemy_index < world.enemy_count {
        if world.enemy_active[enemy_index] {
            let hidden = world.scene_wired != 0u32 && world.real_mode != 0u32
                && !world.enemy_aux.enemy_visible[enemy_index];
            if !hidden {
                let draw_enemy_x = (world.core.enemy_x[enemy_index] - camera) as i32;
                let mut draw_enemy_y = floor - 42;
                if world.real_mode != 0u32 && world.enemy_scene[enemy_index] {
                    draw_enemy_y = world.core.enemy_y[enemy_index] as i32;
                }
                crate::render::rect(frame, palette.red, draw_enemy_x - 16, draw_enemy_y, 32, 28);
                crate::render::text(
                    frame,
                    palette.ink,
                    draw_enemy_x - 5,
                    draw_enemy_y + 6,
                    2,
                    b"G",
                );
                let enemy_bar = (world.core.enemy_health[enemy_index] * 0.32) as i32;
                if enemy_bar > 0 {
                    crate::render::rect(
                        frame,
                        palette.panel,
                        draw_enemy_x - 16,
                        draw_enemy_y - 6,
                        32,
                        4,
                    );
                    crate::render::rect(
                        frame,
                        palette.gold,
                        draw_enemy_x - 16,
                        draw_enemy_y - 6,
                        enemy_bar,
                        4,
                    );
                }
            }
        }
        enemy_index += 1;
    }
    let coin_limit = world_coin_limit(world);
    let mut index = 0usize;
    while index < coin_limit {
        let coin_mode = world.hidden_aux.mode[index];
        if kukku_coin_slot_valid(world, index)
            && !world.coin_taken[index]
            && kukku_oneup_entry_visible(world, index)
            && coin_mode != HIDDEN_COIN_WAITING
            && coin_mode != HIDDEN_COIN_EXPIRED
        {
            let target_x = (world.core.coin_u[index] * stage_width - camera) as i32;
            let target_y = (world.core.coin_v[index] * height as f32) as i32;
            let coin_color = if world.coin_kind[index] == COIN_KIND_RED {
                palette.red
            } else if world.coin_kind[index] == COIN_KIND_BLUE {
                palette.water
            } else {
                palette.gold
            };
            crate::render::rect(frame, coin_color, target_x - 8, target_y - 8, 16, 16);
        }
        index += 1;
    }
    let mut heart_index = 0usize;
    while heart_index < HEART_COUNT {
        if world.heart_active[heart_index] {
            let heart_x = (world.core.heart_u[heart_index] * stage_width - camera) as i32;
            let heart_y = (world.core.heart_v[heart_index] * height as f32) as i32;
            crate::render::rect(frame, palette.red, heart_x - 10, heart_y - 10, 20, 20);
            crate::render::rect(frame, palette.ink, heart_x - 2, heart_y - 7, 4, 14);
            crate::render::rect(frame, palette.ink, heart_x - 7, heart_y - 2, 14, 4);
        }
        heart_index += 1;
    }
    let draw_x = (world.core.player_x - camera) as i32;
    let draw_y = world.core.player_y as i32;
    let flashing = world.core.hurt_flash > 0.0 && ((world.core.visual_time * 16.0) as u32 & 1) == 1;
    let player_image = if flashing {
        palette.ink
    } else if avatar != 0 {
        avatar
    } else {
        palette.red
    };
    crate::render::rect(
        frame,
        player_image,
        draw_x,
        draw_y,
        PLAYER_SIZE as i32,
        PLAYER_SIZE as i32,
    );
    if world.core.spraying {
        let stream_length = 52 + world.core.nozzle as i32 * 20;
        let wobble = ((world.core.visual_time * 18.0) as i32) % 9;
        let mut droplet = 0i32;
        while droplet < 4 {
            let flow = droplet * stream_length / 4;
            let spray_x = if world.facing > 0 {
                draw_x + PLAYER_SIZE as i32 + 4 + flow
            } else {
                draw_x - 12 - flow
            };
            let spray_y = draw_y + 16 + (droplet * 7 + wobble) % 10;
            crate::render::rect(frame, palette.water, spray_x, spray_y, 10, 6);
            droplet += 1;
        }
    }
    if world.core.goal_active {
        let shine_x = (world.core.goal_x - camera) as i32;
        let shine_y = world.core.goal_y as i32;
        crate::render::rect(frame, palette.gold, shine_x - 4, shine_y - 20, 8, 40);
        crate::render::rect(frame, palette.foam, shine_x - 18, shine_y - 4, 36, 8);
        crate::render::text(frame, palette.gold, shine_x - 12, shine_y - 36, 2, b"SHINE");
    }
    crate::render::text(frame, palette.ink, 24, floor + 8, 2, b"COINS ");
    crate::render::write_number(
        frame,
        palette.gold,
        24 + 6 * 8,
        floor + 8,
        2,
        world.collected as u64,
    );
    crate::render::text(frame, palette.ink, 688, floor + 8, 2, b"ENEMIES ");
    crate::render::write_number(
        frame,
        palette.gold,
        688 + 8 * 8,
        floor + 8,
        2,
        world.core.cleared as u64,
    );
    crate::render::text(frame, palette.ink, 688 + 9 * 8, floor + 8, 2, b"/2");
    crate::render::text(frame, palette.ink, 176, floor + 8, 2, b"HP");
    let mut heart = 0u32;
    while heart < MAX_HEALTH {
        let heart_image = if heart < world.health {
            palette.red
        } else {
            palette.panel
        };
        crate::render::rect(
            frame,
            heart_image,
            208 + heart as i32 * 14,
            floor + 8,
            10,
            10,
        );
        heart += 1;
    }
    crate::render::text(frame, palette.ink, 272, floor + 8, 2, b"CP");
    crate::render::write_number(
        frame,
        palette.gold,
        296,
        floor + 8,
        2,
        world.core.checkpoint as u64,
    );
    crate::render::rect(frame, palette.panel, 24, floor + 26, 144, 12);
    let water_width = (world.water * 1.44) as i32;
    crate::render::rect(frame, palette.water, 24, floor + 26, water_width, 12);
    crate::render::text(frame, palette.ink, 176, floor + 26, 2, b"WATER");
    if world.core.spraying {
        crate::render::rect(frame, palette.foam, 24, floor + 38, water_width, 2);
    }
    if world.core.refill_active {
        crate::render::text(frame, palette.foam, 496, floor + 26, 2, b"REFILL READY");
    } else {
        crate::render::text(frame, palette.red, 496, floor + 26, 2, b"REFILL ");
        crate::render::write_number(
            frame,
            palette.gold,
            496 + 7 * 8,
            floor + 26,
            2,
            world.core.refill_cooldown as u64,
        );
    }
    crate::render::text(frame, palette.ink, 24, floor + 42, 2, b"NOZZLE ");
    crate::render::write_number(
        frame,
        palette.gold,
        24 + 7 * 8,
        floor + 42,
        2,
        world.core.nozzle as u64,
    );
    if world.core.nozzle == 0 {
        crate::render::text(frame, palette.foam, 320, floor + 26, 2, b"SPRAY");
    } else if world.core.nozzle == 1 {
        crate::render::text(frame, palette.foam, 320, floor + 26, 2, b"HOVER");
    } else {
        crate::render::text(frame, palette.foam, 320, floor + 26, 2, b"ROCKET");
    }
    crate::render::text(frame, palette.ink, 176, floor + 42, 2, b"DIST ");
    crate::render::write_number(
        frame,
        palette.gold,
        176 + 5 * 8,
        floor + 42,
        2,
        world.core.player_x as u64,
    );
    crate::render::text(frame, palette.ink, 384, floor + 26, 2, b"EP");
    crate::render::write_number(
        frame,
        palette.gold,
        384 + 3 * 8,
        floor + 26,
        2,
        (world.episode + 1) as u64,
    );
    let kind = world.core.mission_kind;
    if world.complete {
        crate::render::text(frame, palette.gold, 496, floor + 42, 2, b"STAGE CLEAR");
    } else if kind == 0 {
        if world.core.goal_active {
            crate::render::text(frame, palette.foam, 320, floor + 42, 2, b"OBJ 2/2 SHINE");
        } else if world.switch_active {
            crate::render::text(frame, palette.foam, 320, floor + 42, 2, b"OBJ 2/2 SHINE");
        } else if world.hazard_active {
            crate::render::text(frame, palette.red, 320, floor + 42, 2, b"OBJ 1/2 DIRT");
        } else {
            crate::render::text(frame, palette.red, 320, floor + 42, 2, b"OBJ 1/2 GOOP");
        }
    } else if kind == 1 {
        if world.core.goal_active {
            crate::render::text(frame, palette.foam, 320, floor + 42, 2, b"OBJ 2/2 SHINE");
        } else {
            crate::render::text(frame, palette.red, 320, floor + 42, 2, b"OBJ 1/2 COINS");
        }
    } else {
        if world.core.goal_active {
            crate::render::text(frame, palette.foam, 320, floor + 42, 2, b"OBJ 3/3 SHINE");
        } else if !world.switch_active {
            if world.hazard_active {
                crate::render::text(frame, palette.red, 320, floor + 42, 2, b"OBJ 1/3 DIRT");
            } else {
                crate::render::text(frame, palette.red, 320, floor + 42, 2, b"OBJ 1/3 GOOP");
            }
        } else if world.collected < world_coin_limit(world) as u32 {
            crate::render::text(frame, palette.red, 320, floor + 42, 2, b"OBJ 2/3 COINS");
        } else {
            crate::render::text(frame, palette.foam, 320, floor + 42, 2, b"OBJ 3/3 SHINE");
        }
    }
}


fn scene_obj_has(o: &crate::stage::SceneObj, pat: &[u8]) -> bool {
    let n = o.name_len as usize;
    if pat.is_empty() || n < pat.len() { return false; }
    let mut i: usize = 0;
    while i + pat.len() <= n {
        let mut j: usize = 0; let mut ok = true;
        while j < pat.len() { if o.name[i+j] != pat[j] { ok=false; break; } j+=1; }
        if ok { return true; }
        i+=1;
    }
    false
}

fn scene_view_from_runtime(rt: &crate::stage::StageRuntime) -> (f32, f32, f32) {
    let mut minx = 1.0e30f32;
    let mut miny = 1.0e30f32;
    let mut maxx = -1.0e30f32;
    let mut maxy = -1.0e30f32;
    let mut minz = 1.0e30f32;
    let mut maxz = -1.0e30f32;
    let mut vertex_count: usize = 0usize;
    let mut i: usize = 0usize;
    while i < rt.bmd_verts.len() {
        let v = &rt.bmd_verts[i];
        if v.x < minx { minx = v.x; }
        if v.x > maxx { maxx = v.x; }
        if v.y < miny { miny = v.y; }
        if v.y > maxy { maxy = v.y; }
        if v.z < minz { minz = v.z; }
        if v.z > maxz { maxz = v.z; }
        vertex_count += 1usize;
        i += 1usize;
    }
    if vertex_count == 0usize {
        i = 0usize;
        while i < rt.col_verts.len() {
            let v = &rt.col_verts[i];
            if v.x < minx { minx = v.x; }
            if v.x > maxx { maxx = v.x; }
            if v.y < miny { miny = v.y; }
            if v.y > maxy { maxy = v.y; }
            if v.z < minz { minz = v.z; }
            if v.z > maxz { maxz = v.z; }
            vertex_count += 1usize;
            i += 1usize;
        }
    }
    if vertex_count == 0usize {
        i = 0usize;
        while i < rt.scene_objects.len() {
            let v = &rt.scene_objects[i];
            if v.x < minx { minx = v.x; }
            if v.x > maxx { maxx = v.x; }
            if v.y < miny { miny = v.y; }
            if v.y > maxy { maxy = v.y; }
            if v.z < minz { minz = v.z; }
            if v.z > maxz { maxz = v.z; }
            vertex_count += 1usize;
            i += 1usize;
        }
    }
    if vertex_count == 0usize { return (0.0f32, 0.0f32, 0.0001f32); }
    let cx = (minx + maxx) * 0.5f32;
    let cy = (miny + maxy) * 0.5f32;
    let ex = (maxx - minx).abs();
    let ey = (maxy - miny).abs();
    let ez = (maxz - minz).abs();
    let mut emax = ex;
    if ey > emax { emax = ey; }
    if ez > emax { emax = ez; }
    if emax < 1.0f32 { emax = 1.0f32; }
    (cx, cy, 1.6f32 / emax)
}

fn scene_project_legacy(world: &World, x: f32, y: f32, z: f32, width: i32, height: i32) -> (f32, f32) {
    let hw = (width as f32) * 0.5f32;
    let hh = (height as f32) * 0.5f32;
    let yaw_c = f32::cos(world.real_yaw);
    let yaw_s = f32::sin(world.real_yaw);
    let dx = x - world.real_x;
    let dz = z - world.real_z;
    let side = dx * yaw_c - dz * yaw_s;
    let ahead = dx * yaw_s + dz * yaw_c;
    let mut view_scale = world.scene_view_sc;
    if view_scale < 0.000001f32 { view_scale = 0.000001f32; }
    let extent = 1.6f32 / view_scale;
    let mut depth = 1.0f32 + ahead / extent;
    if depth < 0.35f32 { depth = 0.35f32; }
    if depth > 3.0f32 { depth = 3.0f32; }
    let px = hw + side * world.scene_view_sc * hw / depth;
    let py = hh - (y - world.core.scene_view_cy + ahead * 0.12f32) * world.scene_view_sc * hh / depth;
    (px, py)
}

fn scene_project_prm(world: &World, x: f32, y: f32, z: f32, width: i32, height: i32) -> (f32, f32) {
    let hw = (width as f32) * 0.5f32;
    let hh = (height as f32) * 0.5f32;
    let params = world.camera_prm;
    let pitch = prm_camera_pitch(params);
    let distance = prm_camera_distance(params);
    let eye_y = world.camera_look_y + f32::sin(pitch) * distance;
    let mut fx = world.camera_look_x - world.camera_eye_x;
    let mut fy = world.camera_look_y - eye_y;
    let mut fz = world.camera_look_z - world.camera_eye_z;
    let mut flen = f32::sqrt(fx * fx + fy * fy + fz * fz);
    if flen < 1.0f32 {
        let yaw = world.real_yaw + prm_camera_yaw_offset(params);
        fx = f32::sin(yaw);
        fy = -f32::sin(pitch);
        fz = f32::cos(yaw);
        flen = f32::sqrt(fx * fx + fy * fy + fz * fz);
    }
    if flen < 0.000001f32 { return (hw, hh); }
    fx = fx / flen;
    fy = fy / flen;
    fz = fz / flen;
    let mut hx = fz;
    let mut hz = -fx;
    let mut hlen = f32::sqrt(hx * hx + hz * hz);
    if hlen < 0.000001f32 {
        hx = f32::cos(world.real_yaw);
        hz = -f32::sin(world.real_yaw);
        hlen = f32::sqrt(hx * hx + hz * hz);
    }
    if hlen < 0.000001f32 { return (hw, hh); }
    hx = hx / hlen;
    hz = hz / hlen;
    let ux = fy * hz;
    let uy = fz * hx - fx * hz;
    let uz = -fy * hx;
    let vx = x - world.camera_eye_x;
    let vy = y - eye_y;
    let vz = z - world.camera_eye_z;
    let side = vx * hx + vz * hz;
    let vertical = vx * ux + vy * uy + vz * uz;
    let mut depth = vx * fx + vy * fy + vz * fz;
    let near_clip = prm_clamp(params.near_clip, 1.0f32, 200.0f32);
    if depth < near_clip { depth = near_clip; }
    if depth > 50000.0f32 { depth = 50000.0f32; }
    let focal = prm_camera_focal(params);
    let px = hw + side * focal * hh / depth;
    let py = hh - vertical * focal * hh / depth;
    (px, py)
}

pub(crate) fn scene_project_raw(world: &World, x: f32, y: f32, z: f32, width: i32, height: i32) -> (f32, f32) {
    if world.camera_prm.loaded != 0u32 && world.real_mode != 0u32 {
        return scene_project_prm(world, x, y, z, width, height);
    }
    scene_project_legacy(world, x, y, z, width, height)
}

// Screen-space extent of one world unit at a particle position. JPA particle
// quads are built in view space, so their pixel size follows the same camera
// projection as the stage geometry instead of the synthetic level bounds.
pub(crate) fn particle_view_scale(world: &World, x: f32, y: f32, z: f32, width: i32, height: i32) -> (f32, f32) {
    let hw = (width as f32) * 0.5f32;
    let hh = (height as f32) * 0.5f32;
    if hw <= 0.0f32 || hh <= 0.0f32 { return (0.0f32, 0.0f32); }
    let yaw = world.real_yaw;
    let mut right_x = f32::cos(yaw);
    let mut right_y = 0.0f32;
    let mut right_z = -f32::sin(yaw);
    let mut up_x = 0.0f32;
    let mut up_y = 1.0f32;
    let mut up_z = 0.0f32;
    if world.camera_prm.loaded != 0u32 && world.real_mode != 0u32 {
        let params = world.camera_prm;
        let pitch = prm_camera_pitch(params);
        let distance = prm_camera_distance(params);
        let eye_y = world.camera_look_y + f32::sin(pitch) * distance;
        let mut fx = world.camera_look_x - world.camera_eye_x;
        let mut fy = world.camera_look_y - eye_y;
        let mut fz = world.camera_look_z - world.camera_eye_z;
        let mut flen = f32::sqrt(fx * fx + fy * fy + fz * fz);
        if flen < 1.0f32 {
            let base_yaw = world.real_yaw + prm_camera_yaw_offset(params);
            fx = f32::sin(base_yaw);
            fy = -f32::sin(pitch);
            fz = f32::cos(base_yaw);
            flen = f32::sqrt(fx * fx + fy * fy + fz * fz);
        }
        if flen >= 0.000001f32 {
            fx = fx / flen;
            fy = fy / flen;
            fz = fz / flen;
            let mut hx = fz;
            let mut hz = -fx;
            let mut hlen = f32::sqrt(hx * hx + hz * hz);
            if hlen < 0.000001f32 {
                hx = f32::cos(world.real_yaw);
                hz = -f32::sin(world.real_yaw);
                hlen = f32::sqrt(hx * hx + hz * hz);
            }
            if hlen >= 0.000001f32 {
                hx = hx / hlen;
                hz = hz / hlen;
                right_x = hx;
                right_y = 0.0f32;
                right_z = hz;
                up_x = fy * hz;
                up_y = fz * hx - fx * hz;
                up_z = -fy * hx;
            }
        }
    }
    let center = scene_project_raw(world, x, y, z, width, height);
    let side_point = scene_project_raw(world, x + right_x, y + right_y, z + right_z, width, height);
    let up_point = scene_project_raw(world, x + up_x, y + up_y, z + up_z, width, height);
    let mut unit_x = side_point.0 - center.0;
    let mut unit_y = center.1 - up_point.1;
    if unit_x < 0.0f32 { unit_x = -unit_x; }
    if unit_y < 0.0f32 { unit_y = -unit_y; }
    if unit_x < 0.0001f32 { unit_x = 0.0001f32; }
    if unit_y < 0.0001f32 { unit_y = 0.0001f32; }
    if unit_x > 1000.0f32 { unit_x = 1000.0f32; }
    if unit_y > 1000.0f32 { unit_y = 1000.0f32; }
    (unit_x, unit_y)
}

fn scene_project(world: &World, x: f32, y: f32, z: f32, width: i32, height: i32) -> (f32, f32) {
    let p = scene_project_raw(world, x, y, z, width, height);
    let mut sx = p.0;
    let mut sy = p.1;
    let minx = 12.0f32;
    let mut maxx = (width as f32) - 12.0f32;
    if maxx < minx { maxx = minx; }
    let miny = 44.0f32;
    let mut maxy = (height as f32) - 104.0f32;
    if maxy < miny { maxy = miny; }
    if sx < minx { sx = minx; }
    if sx > maxx { sx = maxx; }
    if sy < miny { sy = miny; }
    if sy > maxy { sy = maxy; }
    (sx, sy)
}

fn attach_red_coin_switch_state(world: &mut World, rt: &crate::stage::StageRuntime) {
    let switch_count_local = if rt.red_coin_switch_count < RED_COIN_SWITCH_SLOTS as u32 {
        rt.red_coin_switch_count
    } else {
        RED_COIN_SWITCH_SLOTS as u32
    };
    let mut si: usize = 0usize;
    while si < RED_COIN_SWITCH_SLOTS {
        world.red_coin_switch_x[si] = 0.0f32;
        world.red_coin_switch_y[si] = 0.0f32;
        world.red_coin_switch_z[si] = 0.0f32;
        world.red_coin_switch_timers[si] = 0u32;
        world.red_coin_switch_pressed_flags[si] = false;
        world.red_coin_switch_hidden_flags[si] = false;
        world.red_coin_switch_activated_flags[si] = false;
        world.red_coin_switch_spawned_flags[si] = false;
        world.red_coin_switch_spawned_counts[si] = 0u32;
        world.red_coin_switch_event_ids[si] = 0xffffu16;
        if si < switch_count_local as usize {
            world.red_coin_switch_x[si] = rt.red_coin_switch_x[si];
            world.red_coin_switch_y[si] = rt.red_coin_switch_y[si];
            world.red_coin_switch_z[si] = rt.red_coin_switch_z[si];
            world.red_coin_switch_timers[si] = rt.red_coin_switch_timer[si];
            world.red_coin_switch_pressed_flags[si] = rt.red_coin_switch_pressed[si];
            world.red_coin_switch_hidden_flags[si] = rt.red_coin_switch_hidden[si];
            world.red_coin_switch_activated_flags[si] = rt.red_coin_switch_activated[si];
            world.red_coin_switch_event_ids[si] = rt.red_coin_switch_event_id[si];
        }
        si += 1usize;
    }
    world.red_coin_switch_count = switch_count_local;
    world.red_coin_switch_timer = if switch_count_local > 0u32 { rt.red_coin_switch_timer[0] } else { 0u32 };
    world.red_coin_switch_countdown = 0u32;
    sync_red_coin_switch_aggregates(world);
    update_red_coin_eight_flag(world);
}

pub fn attach_stage_runtime(world: &mut World, mut rt: crate::stage::StageRuntime) {
    world.script = std::mem::replace(
        &mut rt.script,
        crate::script_runtime::ScriptRuntime::empty(),
    );
    world.core.stage_loaded = rt.loaded;
    world.pollution_degree = rt.pollution_initial();
    world.pollution_clean_cooldown = 0u32;
    world.shine_event = rt.scene_shine_event;
    let wanted_shine = match crate::progression::get_shine_id(world.stage, world.scenario, false) {
        Some(value) => value as u32,
        None => 0xffffu32,
    };
    world.camera_start_ratio_valid = 0u32;
    world.camera_start_ratio = 0.0f32;
    world.camera_start_yaw_valid = 0u32;
    world.camera_start_yaw = 0.0f32;
    if world.mario_pos_index <= 8u32 {
        let slot = world.mario_pos_index as usize;
        world.camera_start_ratio_valid = rt.start_after_valid[slot];
        world.camera_start_ratio = rt.start_after_pitch_ratio[slot];
        world.camera_start_yaw_valid = rt.start_after_valid[slot];
        world.camera_start_yaw = rt.start_after_yaw[slot];
    }
    let telesa_prm = rt.telesa_prm.clone();
    let npc_prm = rt.npc_prm.clone();
    let kukku_prm = rt.kukku_prm;
    let hamu_prm = rt.hamukuri_prm;
    let gesso_prm = rt.gesso_prm;
    let pakkun_prm = rt.pakkun_prm;
    let stay_pakkun_prm = rt.stay_pakkun_prm;
    let mut sx = rt.spawn_x as f32;
    let mut sy = rt.spawn_y as f32;
    let mut sz = rt.spawn_z as f32;
    if rt.scene_spawn_found == 0 {
        sx = ((rt.min_x + rt.max_x) / 2) as f32;
        sy = rt.max_y as f32;
        sz = ((rt.min_z + rt.max_z) / 2) as f32;
    }
    let mut table_yaw = 0.0f32;
    let mut table_used = false;
    if let Some(pos) = stage_mario_pos(&rt, world.mario_pos_index) {
        sx = pos.0;
        sy = pos.1;
        sz = pos.2;
        table_yaw = pos.3;
        table_used = true;
    }
    world.core.player_x = sx;
    world.core.player_y = sy + 200.0;
    world.core.camera_x = sx;
    world.core.camera_y = sz;
    world.real_x = sx;
    world.real_y = sy + 200.0;
    world.real_z = sz;
    world.real_vy = 0.0f32;
    world.real_yaw = 0.0f32;
    world.real_mode = if rt.col_loaded != 0 { 1u32 } else { 0u32 };
    world.core.bmd_gpu_ready = 0;
    world.core.bmd_gpu_vertex = 0;
    world.core.bmd_gpu_index = 0;
    world.core.bmd_gpu_uniform = 0;
    world.core.bmd_gpu_index_count = 0;
    let view = scene_view_from_runtime(&rt);
    world.core.scene_view_cx = view.0;
    world.core.scene_view_cy = view.1;
    world.scene_view_sc = view.2;
    world.scene_wired = 0u32;
    world.scene_coin_count = 0u32;
    world.scene_hidden_coin_count = 0u32;
    world.scene_enemy_count = 0u32;
    world.scene_goal_count = 0u32;
    attach_red_coin_switch_state(world, &rt);
    let mut hidden_slot = 0usize;
    while hidden_slot < COIN_COUNT {
        world.hidden_aux.mode[hidden_slot] = 0u8;
        world.hidden_aux.timer[hidden_slot] = 0.0f32;
        world.hidden_aux.untouchable[hidden_slot] = 0u32;
        world.hidden_aux.trigger[hidden_slot] = HIDDEN_TRIGGER_UNCLASSIFIED;
        hidden_slot += 1usize;
    }
    world.hidden_aux.counters.reveals = 0u32;
    world.hidden_aux.counters.untouchable_blocks = 0u32;
    world.hidden_aux.counters.pickups = 0u32;
    coin_item_state_reset(world);
    let mut ball_slot: usize = 0usize;
    while ball_slot < world.kukku_state.balls.len() {
        world.kukku_state.balls[ball_slot].active = false;
        world.kukku_state.balls[ball_slot].owner = 0xffffu16;
        world.kukku_state.balls[ball_slot].x = 0.0f32;
        world.kukku_state.balls[ball_slot].y = 0.0f32;
        world.kukku_state.balls[ball_slot].z = 0.0f32;
        world.kukku_state.balls[ball_slot].vx = 0.0f32;
        world.kukku_state.balls[ball_slot].vy = 0.0f32;
        world.kukku_state.balls[ball_slot].vz = 0.0f32;
        ball_slot += 1usize;
    }
    let mut timer_index: usize = 0usize;
    while timer_index < ENEMY_COUNT {
        world.kukku_state.shoot_timer[timer_index] = 0i32;
        world.kukku_state.nerve[timer_index] = KUKKU_NERVE_WANDER;
        world.kukku_state.nerve_time[timer_index] = 0i32;
        world.kukku_state.ignore_time[timer_index] = 0i32;
        world.kukku_state.spray_cooldown[timer_index] = 0i32;
        world.kukku_state.velocity_x[timer_index] = 0.0f32;
        world.kukku_state.velocity_y[timer_index] = 0.0f32;
        world.kukku_state.velocity_z[timer_index] = 0.0f32;
        world.kukku_state.dropped_coins[timer_index] = 0u32;
        world.kukku_state.drop_seed[timer_index] =
            (timer_index as u32 + 1u32).wrapping_mul(0x9e3779b9u32);
        world.gesso_state.body_state[timer_index] = GESSO_STATE_CHILL;
        world.gesso_state.nerve[timer_index] = GESSO_NERVE_WANDER;
        world.gesso_state.nerve_time[timer_index] = 0i32;
        world.gesso_state.pollution_timer[timer_index] = 0i32;
        world.gesso_state.spray_cooldown[timer_index] = 0i32;
        world.gesso_state.attack_cooldown[timer_index] = 0i32;
        world.gesso_state.velocity_x[timer_index] = 0.0f32;
        world.gesso_state.velocity_y[timer_index] = 0.0f32;
        world.gesso_state.velocity_z[timer_index] = 0.0f32;
        world.gesso_state.right_side_up[timer_index] = true;
        world.gesso_state.stay_flip[timer_index] = false;
        world.gesso_state.body_scale[timer_index] =
            gesso_body_scale(world.gesso_state.params, timer_index);
        world.gesso_state.anm_index[timer_index] = GESSO_ANM_WAIT;
        world.gesso_state.anm_frame[timer_index] = 0i32;
        world.gesso_state.fall_phase[timer_index] = GESSO_FALL_PHASE_START;
        world.gesso_state.fall_offset[timer_index] = 0.0f32;
        world.gesso_state.turn_angle[timer_index] = 0.0f32;
        world.gesso_state.punch_hit[timer_index] = false;
        world.gesso_state.pending_shot_sound[timer_index] = false;
        world.gesso_state.pending_hurt_sound[timer_index] = false;
        world.gesso_state.pending_water_sound[timer_index] = false;
        world.gesso_state.freeze_spray_pending[timer_index] = false;
        world.pakkun_state.stay_enemy[timer_index] = false;
        world.pakkun_state.nerve[timer_index] = PAKKUN_NERVE_GENERATE;
        world.pakkun_state.nerve_time[timer_index] = 0i32;
        world.pakkun_state.seed_state[timer_index] = PAKKUN_SEED_HIDE;
        world.pakkun_state.spray_cooldown[timer_index] = 0i32;
        world.pakkun_state.hide_timer[timer_index] = 0i32;
        world.pakkun_state.force_shoot[timer_index] = false;
        timer_index += 1usize;
    }
    let mut loose_index: usize = 0usize;
    while loose_index < COIN_COUNT {
        world.kukku_state.loose_active[loose_index] = false;
        world.kukku_state.loose_vx[loose_index] = 0.0f32;
        world.kukku_state.loose_vy[loose_index] = 0.0f32;
        world.kukku_state.loose_vz[loose_index] = 0.0f32;
        world.kukku_state.loose_life[loose_index] = 0.0f32;
        world.kukku_state.loose_state_frames[loose_index] = 0i32;
        world.kukku_state.loose_owner[loose_index] = 0xffffu16;
        world.kukku_state.loose_age[loose_index] = 0i32;
        world.kukku_state.loose_picked[loose_index] = false;
        world.kukku_state.loose_grounded[loose_index] = false;
        loose_index += 1usize;
    }
    let mut gesso_slot: usize = 0usize;
    while gesso_slot < world.gesso_state.shots.len() {
        world.gesso_state.shots[gesso_slot].active = false;
        world.gesso_state.shots[gesso_slot].owner = 0xffffu16;
        world.gesso_state.shots[gesso_slot].x = 0.0f32;
        world.gesso_state.shots[gesso_slot].y = 0.0f32;
        world.gesso_state.shots[gesso_slot].z = 0.0f32;
        world.gesso_state.shots[gesso_slot].vx = 0.0f32;
        world.gesso_state.shots[gesso_slot].vy = 0.0f32;
        world.gesso_state.shots[gesso_slot].vz = 0.0f32;
        world.gesso_state.shots[gesso_slot].gravity = 0.0f32;
        gesso_slot += 1usize;
    }
    let mut pakkun_slot: usize = 0usize;
    while pakkun_slot < world.pakkun_state.seeds.len() {
        world.pakkun_state.seeds[pakkun_slot].active = false;
        world.pakkun_state.seeds[pakkun_slot].owner = 0xffffu16;
        world.pakkun_state.seeds[pakkun_slot].state = PAKKUN_SEED_HIDE;
        world.pakkun_state.seeds[pakkun_slot].x = 0.0f32;
        world.pakkun_state.seeds[pakkun_slot].y = 0.0f32;
        world.pakkun_state.seeds[pakkun_slot].z = 0.0f32;
        world.pakkun_state.seeds[pakkun_slot].vx = 0.0f32;
        world.pakkun_state.seeds[pakkun_slot].vy = 0.0f32;
        world.pakkun_state.seeds[pakkun_slot].vz = 0.0f32;
        world.pakkun_state.seeds[pakkun_slot].rebirths = 0u32;
        pakkun_slot += 1usize;
    }
    world.pakkun_state.acc = 0.0f32;
    world.pakkun_state.counters.generates = 0u32;
    world.pakkun_state.counters.appears = 0u32;
    world.pakkun_state.counters.stays = 0u32;
    world.pakkun_state.counters.hides = 0u32;
    world.pakkun_state.counters.shoots = 0u32;
    world.pakkun_state.counters.seed_appears = 0u32;
    world.pakkun_state.counters.seed_sets = 0u32;
    world.pakkun_state.counters.seed_launches = 0u32;
    world.pakkun_state.counters.seed_grounds = 0u32;
    world.pakkun_state.counters.seed_bounces = 0u32;
    world.pakkun_state.counters.freezes = 0u32;
    world.pakkun_state.counters.water_feedbacks = 0u32;
    world.pakkun_state.counters.water_hits = 0u32;
    world.pakkun_state.counters.water_damage = 0u32;
    world.pakkun_state.counters.stomp_survives = 0u32;
    world.kukku_state.acc = 0.0f32;
    world.kukku_state.counters.fired = 0u32;
    world.kukku_state.counters.hits = 0u32;
    world.kukku_state.counters.ground_kills = 0u32;
    world.kukku_state.counters.stamps = 0u32;
    world.kukku_state.counters.knockdowns = 0u32;
    world.kukku_state.counters.flaps = 0u32;
    world.kukku_state.counters.recoveries = 0u32;
    world.kukku_state.counters.coins_dropped = 0u32;
    world.kukku_state.counters.one_ups = 0u32;
    world.kukku_state.counters.deaths = 0u32;
    world.kukku_state.counters.ball_stamps = 0u32;
    world.kukku_state.counters.death_stamps = 0u32;
    world.kukku_state.counters.ball_stamp_radius = 0.0f32;
    world.kukku_state.counters.death_stamp_radius = 0.0f32;
    world.kukku_state.counters.water_feedbacks = 0u32;
    world.kukku_state.counters.water_hits = 0u32;
    world.kukku_state.counters.water_damage = 0u32;
    world.kukku_state.counters.tramples = 0u32;
    let mut spawn_yaw = 0.0f32;
    let mut ci: usize = 0usize;
    let mut ei: usize = 0usize;
    let mut goal_set = false;
    let mut matched_goal_set = false;
    let mut matched_goal_x = 0.0f32;
    let mut matched_goal_y = 0.0f32;
    let mut matched_goal_z = 0.0f32;
    let mut fallback_goal_set = false;
    let mut fallback_goal_x = 0.0f32;
    let mut fallback_goal_y = 0.0f32;
    let mut fallback_goal_z = 0.0f32;
    let mut oi: usize = 0usize;
    let on = rt.scene_objects.len();
    while oi < on {
        let o = &rt.scene_objects[oi];
        if o.kind == 2u8 {
            spawn_yaw = o.ry * 0.0174532925f32;
        } else if o.kind == 3u8 && o.hidden_coin == 0u8 && ci < COIN_COUNT {
            world.coin_world_x[ci] = o.x;
            world.coin_world_y[ci] = o.y;
            world.coin_world_z[ci] = o.z;
            world.coin_scale_x[ci] = o.sx;
            world.coin_scale_y[ci] = o.sy;
            world.coin_scale_z[ci] = o.sz;
            world.coin_kind[ci] = o.coin_kind;
            world.coin_event[ci] = o.coin_event;
            world.coin_taken[ci] = false;
            ci += 1usize;
            world.scene_coin_count += 1u32;
        } else if o.kind == 4u8 && o.hundred_coin != 0u8 {
            world.hundred_coin_shine_event = o.shine_event;
            world.hundred_coin_shine_x = o.x;
            world.hundred_coin_shine_y = o.y;
            world.hundred_coin_shine_z = o.z;
            if !fallback_goal_set {
                fallback_goal_x = o.x;
                fallback_goal_y = o.y;
                fallback_goal_z = o.z;
                fallback_goal_set = true;
            }
        } else if o.kind == 4u8 {
            if !fallback_goal_set {
                fallback_goal_x = o.x;
                fallback_goal_y = o.y;
                fallback_goal_z = o.z;
                fallback_goal_set = true;
            }
            if wanted_shine != 0xffffu32 && o.shine_event == wanted_shine {
                matched_goal_x = o.x;
                matched_goal_y = o.y;
                matched_goal_z = o.z;
                matched_goal_set = true;
            }
        } else if o.kind == 5u8 && ei < ENEMY_COUNT {
            let name = &o.name[0..o.name_len as usize];
            let enemy_kind = crate::stage::scene_enemy_type(name);
            let enemy_graph = crate::stage::scene_graph_id(&o.param_name, o.param_name_len);
            let actor_geo = if o.actor != 0xffffu16 && (o.actor as usize) < rt.actor_inst_count as usize {
                rt.actor_instances[o.actor as usize].geo
            } else {
                0xffffu16
            };
            let reveal_geo = if enemy_kind == 4u8 {
                crate::stage::stage_actor_geo_slot(&rt, b"modoki.bmd")
            } else {
                0xffffu16
            };
            world.enemy_world_x[ei] = o.x;
            world.enemy_world_y[ei] = o.y;
            world.enemy_world_z[ei] = o.z;
            world.enemy_home_x[ei] = o.x;
            world.enemy_home_y[ei] = o.y;
            world.enemy_home_z[ei] = o.z;
            world.enemy_scene[ei] = true;
            world.enemy_kind[ei] = enemy_kind;
            if enemy_kind == 11u8 {
                let name = &o.name[0..o.name_len as usize];
                if name == &b"LandGesso"[..] || name == &b"SurfGesso"[..] {
                    world.gesso_state.body_state[ei] = GESSO_STATE_WANDER;
                } else {
                    world.gesso_state.body_state[ei] = GESSO_STATE_CHILL;
                }
                world.gesso_state.nerve[ei] = GESSO_NERVE_WANDER;
                world.gesso_state.right_side_up[ei] = true;
                world.gesso_state.stay_flip[ei] = o.ry < 0.0f32;
                world.gesso_state.body_scale[ei] = gesso_body_scale(gesso_prm, ei);
                world.gesso_state.anm_timing = crate::stage::empty_gesso_timing();
                world.gesso_state.anm_index[ei] = GESSO_ANM_WAIT;
                world.gesso_state.anm_frame[ei] = 0i32;
                world.gesso_state.fall_phase[ei] = GESSO_FALL_PHASE_START;
                world.gesso_state.fall_offset[ei] = 0.0f32;
                world.gesso_state.turn_angle[ei] = 0.0f32;
                world.gesso_state.punch_hit[ei] = false;
                world.gesso_state.velocity_x[ei] = 0.0f32;
                world.gesso_state.velocity_y[ei] = 0.0f32;
                world.gesso_state.velocity_z[ei] = 0.0f32;
                world.gesso_state.freeze_spray_pending[ei] = false;
            }
            if enemy_kind == 12u8 {
                let is_stay = crate::stage::scene_enemy_is_stay_pakkun(name);
                world.pakkun_state.stay_enemy[ei] = is_stay;
                world.pakkun_state.nerve[ei] = PAKKUN_NERVE_GENERATE;
                world.pakkun_state.nerve_time[ei] = 0i32;
                world.pakkun_state.seed_state[ei] = PAKKUN_SEED_HIDE;
                world.pakkun_state.spray_cooldown[ei] = 0i32;
                world.pakkun_state.hide_timer[ei] = 0i32;
                world.pakkun_state.force_shoot[ei] = is_stay;
            }
            world.enemy_yaw[ei] = o.ry;
            world.enemy_base_yaw[ei] = o.ry;
            world.enemy_graph[ei] = enemy_graph;
            world.enemy_aux.enemy_param0[ei] = o.param0;
            world.enemy_aux.enemy_param1[ei] = o.param1;
            world.enemy_aux.enemy_actor[ei] = o.actor;
            world.enemy_aux.enemy_disguise_geo[ei] = actor_geo;
            world.enemy_aux.enemy_reveal_geo[ei] = reveal_geo;
            let ral_graph = crate::stage::scene_ral_graph_index(&rt, &o.param_name, o.param_name_len);
            let ral_node = crate::stage::scene_ral_nearest_node(&rt, ral_graph, o.x, o.y, o.z);
            world.enemy_ral_graph[ei] = ral_graph;
            world.enemy_aux.enemy_ral_prev[ei] = 0xffffu16;
            world.enemy_ral_node[ei] = ral_node;
            world.enemy_telesa_state[ei] = TELESA_STATE_NORMAL;
            world.telesa_ai.mode[ei] = TELESA_AI_WANDER;
            world.telesa_ai.timer[ei] = 0.0f32;
            world.telesa_ai.drop_done[ei] = false;
            world.enemy_attacker[ei] = false;
            if enemy_kind == 9u8 {
                world.enemy_airborne[ei] = true;
            } else {
                world.enemy_airborne[ei] = false;
            }
            world.enemy_ground_y[ei] = o.y;
            world.enemy_aux.enemy_ground_damp_speed[ei] = 0.0f32;
            world.enemy_velocity_x[ei] = 0.0f32;
            world.enemy_velocity_y[ei] = 0.0f32;
            world.enemy_velocity_z[ei] = 0.0f32;
            if let Some(node) = crate::stage::scene_ral_node(&rt, ral_graph, ral_node) {
                world.enemy_aux.enemy_target_x[ei] = node.x;
                world.enemy_aux.enemy_target_y[ei] = node.y;
                world.enemy_aux.enemy_target_z[ei] = node.z;
                world.enemy_aux.enemy_zigzag_pitch[ei] = node.pitch as f32 * (1.0f32 / 65535.0f32);
            }
            world.enemy_state[ei] = 0u8;
            world.enemy_aux.enemy_phase[ei] = ((ei as f32) * 0.137f32 + (enemy_graph % 8u16) as f32 * 0.019f32) % 8.0f32;
            world.enemy_fade_acc[ei] = 0.0f32;
            world.enemy_fade_timer[ei] = 0.0f32;
            world.enemy_fade_loop_timer[ei] = 0.0f32;
            let mut initial_fade = FADE_STATE_VISIBLE;
            let mut initial_alpha = 1.0f32;
            if scene_is_telesa_kind(enemy_kind) {
                let telesa_type = scene_telesa_type(enemy_kind);
                world.enemy_telesa_type[ei] = telesa_type;
                let seed = (ei as u32 + 1u32).wrapping_mul(0x9e3779b9u32)
                    ^ (enemy_graph as u32).wrapping_mul(0x85ebca6bu32)
                    ^ o.param0 ^ o.param1;
                world.enemy_march_speed[ei] = prm_telesa_speed_seeded(telesa_prm, seed);
                world.enemy_turn_speed[ei] = prm_telesa_turn_speed(telesa_prm, seed ^ 0x27d4eb2fu32);
                world.enemy_fly_height[ei] = 0.0f32;
                world.enemy_fly_target[ei] = prm_telesa_fly_height(telesa_prm, seed ^ 0x632be59bu32);
                world.enemy_bob_phase[ei] = 0.0f32;
                world.enemy_bob_amplitude[ei] =
                    prm_telesa_fly_amplitude(telesa_prm, seed ^ 0x9e3779b9u32);
                world.enemy_bob_frequency[ei] =
                    prm_telesa_fly_frequency(telesa_prm, seed ^ 0x85ebca6bu32);
                world.enemy_bob_offset[ei] = 0.0f32;
                if telesa_type == TELESA_TYPE_NORMAL {
                    initial_fade = FADE_STATE_INVISIBLE;
                    initial_alpha = 0.0f32;
                } else if telesa_type == TELESA_TYPE_LOOP {
                    initial_fade = FADE_STATE_FADE_IN;
                    initial_alpha = 0.0f32;
                }
            } else {
                world.enemy_telesa_type[ei] = 255u8;
                if (enemy_kind == 5u8 || enemy_kind == 6u8)
                    && ral_graph != 0xffffu16 && npc_prm.loaded != 0u32
                {
                    let seed = (ei as u32 + 1u32).wrapping_mul(0x9e3779b9u32)
                        ^ (enemy_graph as u32).wrapping_mul(0x85ebca6bu32)
                        ^ o.param0 ^ o.param1;
                    world.enemy_npc_mode[ei] = NPC_MODE_WANDER;
                    world.enemy_npc_timer[ei] = 0.0f32;
                    world.enemy_npc_frame_limit[ei] = prm_npc_frame_limit(
                        npc_prm,
                        seed,
                        npc_prm.wander_min_frame,
                        npc_prm.wander_max_frame,
                    );
                    world.enemy_npc_target_speed[ei] = prm_npc_march_speed(npc_prm, seed ^ 0x632be59bu32);
                    world.enemy_march_speed[ei] = 0.0f32;
                    world.enemy_turn_speed[ei] = prm_clamp(npc_prm.walk_turn_speed, 0.0f32, 90.0f32);
                }
            }
            world.enemy_fade_state[ei] = initial_fade;
            world.enemy_fade_alpha[ei] = initial_alpha;
            world.enemy_aux.enemy_visible[ei] = initial_fade != FADE_STATE_INVISIBLE;
            if world.enemy_active[ei] {
                let health_source = if enemy_kind == 11u8 {
                    gesso_prm.hit_points
                } else if enemy_kind == 12u8 {
                    if crate::stage::scene_enemy_is_stay_pakkun(name) {
                        stay_pakkun_prm.hit_points
                    } else {
                        pakkun_prm.hit_points
                    }
                } else {
                    telesa_prm.hit_points
                };
                world.core.enemy_health[ei] = scene_enemy_health(enemy_kind, health_source);
            }
            ei += 1usize;
            world.scene_enemy_count += 1u32;
        }
        oi += 1usize;
    }
    if matched_goal_set {
        world.goal_world_x = matched_goal_x;
        world.goal_world_y = matched_goal_y;
        world.goal_world_z = matched_goal_z;
        world.shine_event = wanted_shine;
        goal_set = true;
        world.scene_goal_count = 1u32;
    } else if fallback_goal_set {
        world.goal_world_x = fallback_goal_x;
        world.goal_world_y = fallback_goal_y;
        world.goal_world_z = fallback_goal_z;
        goal_set = true;
        world.scene_goal_count = 1u32;
    }
    oi = 0usize;
    while oi < on {
        let o = &rt.scene_objects[oi];
        if o.kind == 3u8 && o.hidden_coin != 0u8 && ci < COIN_COUNT {
            let blue_taken = o.coin_kind == COIN_KIND_BLUE
                && blue_coin_collected(world, o.coin_event);
            world.coin_world_x[ci] = o.x;
            world.coin_world_y[ci] = o.y;
            world.coin_world_z[ci] = o.z;
            world.coin_scale_x[ci] = o.sx;
            world.coin_scale_y[ci] = o.sy;
            world.coin_scale_z[ci] = o.sz;
            world.coin_kind[ci] = o.coin_kind;
            world.coin_event[ci] = o.coin_event;
            world.coin_taken[ci] = false;
            world.hidden_aux.mode[ci] = if blue_taken {
                HIDDEN_COIN_EXPIRED
            } else {
                HIDDEN_COIN_WAITING
            };
            world.hidden_aux.vx[ci] = 0.0f32;
            world.hidden_aux.vy[ci] = 0.0f32;
            world.hidden_aux.vz[ci] = 0.0f32;
            world.hidden_aux.timer[ci] = 0.0f32;
            world.hidden_aux.untouchable[ci] = 0u32;
            world.hidden_aux.yaw[ci] = o.ry * 0.0174532925f32;
            world.hidden_aux.speed[ci] = o.appear_speed;
            world.hidden_aux.y_speed[ci] = o.appear_y_speed;
            world.hidden_aux.duration[ci] = if o.hide_timer == 0u32 {
                HIDDEN_COIN_DEFAULT_TIMER_FRAMES
            } else {
                o.hide_timer
            } as f32;
            world.hidden_aux.trigger[ci] = if scene_obj_has(o, b"WoodBox") {
                HIDDEN_TRIGGER_HIP_DROP
            } else {
                HIDDEN_TRIGGER_SPRAY
            };
            ci += 1usize;
            world.scene_hidden_coin_count += 1u32;
        }
        oi += 1usize;
    }
    if table_used { spawn_yaw = table_yaw; }
    world.real_yaw = spawn_yaw;
    world.checkpoint_x = sx;
    world.checkpoint_y = sy;
    world.checkpoint_z = sz;
    world.checkpoint_yaw = spawn_yaw;
    camera_reset(world);
    world.camera_start_yaw_valid = 0u32;
    world.enemy_count = ei;
    if ci > 0usize || ei > 0usize || goal_set || world.red_coin_switch_count > 0u32 { world.scene_wired = 1u32; }
    world.telesa = telesa_prm;
    world.npc_prm = npc_prm;
    world.kukku_state.params = kukku_prm;
    world.hamu_state.params = hamu_prm;
    world.hamu_state.serial = crate::hamukuri::hamu_serial_state_create();
    world.hamu_state.serial_spawns = 0u32;
    world.hamu_state.last_spawn_x = 0.0f32;
    world.hamu_state.last_spawn_y = 0.0f32;
    world.hamu_state.last_spawn_z = 0.0f32;
    world.hamu_state.trample_spawns = 0u32;
    world.hamu_state.last_trample_x = 0.0f32;
    world.hamu_state.last_trample_y = 0.0f32;
    world.hamu_state.last_trample_z = 0.0f32;
    world.hamu_state.serial.candidates = world_hamu_collect_search_candidates(&rt);
    world.hamu_state.search_acquisitions = 0u32;
    world.hamu_state.last_search_target = 0xffffu16;
    world.hamu_state.last_search_goal_x = 0.0f32;
    world.hamu_state.last_search_goal_y = 0.0f32;
    world.hamu_state.last_search_goal_z = 0.0f32;
    world.gesso_state.params = gesso_prm;
    world.pakkun_state.params = pakkun_prm;
    world.pakkun_state.stay_params = stay_pakkun_prm;
    world.pakkun_state.anm_timing = crate::stage::copy_pakkun_timing(&rt.pakkun_anm);
    world.gesso_state.anm_timing = crate::stage::copy_gesso_timing(&rt.gesso_anm);
    world.pakkun_state.acc = 0.0f32;
    world.gesso_state.acc = 0.0f32;
    world.gesso_state.counters.freezes = 0u32;
    world.gesso_state.counters.punches = 0u32;
    world.gesso_state.counters.punch_hits = 0u32;
    world.gesso_state.counters.pollution_shots = 0u32;
    world.gesso_state.counters.pollution_hits = 0u32;
    world.gesso_state.counters.water_knockbacks = 0u32;
    world.gesso_state.counters.rolls = 0u32;
    world.gesso_state.counters.turns = 0u32;
    world.gesso_state.counters.falls = 0u32;
    world.gesso_state.counters.deaths = 0u32;
    world.gesso_state.counters.water_feedbacks = 0u32;
    world.gesso_state.counters.water_hits = 0u32;
    world.stage_rt = Some(rt);
}

fn stage_floor_y(rt: &crate::stage::StageRuntime, x: f32, z: f32) -> Option<f32> { crate::stage::col_floor_y(rt,x,z) }


fn release_native_draw_resources(uniform: u64, buffers: &[(u64, u64)], white_texture: u64,
                                 textures: &[(u16, u16, u64)], samplers: &[(u64, u64)]) {
    let _ = crate::gamepkg::gpu_release(uniform);
    let mut bi: usize = 0usize;
    while bi < buffers.len() {
        let _ = crate::gamepkg::gpu_release(buffers[bi].0);
        let _ = crate::gamepkg::gpu_release(buffers[bi].1);
        bi += 1usize;
    }
    let _ = crate::gamepkg::gpu_release(white_texture);
    let mut ti: usize = 0usize;
    while ti < textures.len() {
        let _ = crate::gamepkg::gpu_release(textures[ti].2);
        ti += 1usize;
    }
    let mut si: usize = 0usize;
    while si < samplers.len() {
        let _ = crate::gamepkg::gpu_release(samplers[si].1);
        si += 1usize;
    }
}
fn create_white_texture() -> std::result::Result<u64, i32> {
    let id = crate::gamepkg::texture_create(1u32, 1u32, 1u32, 1u32, false)?;
    let region = crate::gamepkg::TextureRegion {
        mip: 0u32, layer: 0u32, x: 0u32, y: 0u32, width: 1u32, height: 1u32,
    };
    let white = [255u8, 255u8, 255u8, 255u8];
    if crate::gamepkg::texture_write(id, region, &white).is_err() {
        let _ = crate::gamepkg::gpu_release(id);
        return Err(-3i32);
    }
    Ok(id)
}
fn actor_world_vertex(inst: &crate::stage::ActorInstance, v: &crate::stage::BmdVert) -> (f32, f32, f32) {
    let radians = inst.ry * 0.0174532925f32;
    let cs = f32::cos(radians);
    let sn = f32::sin(radians);
    let lx = v.x * inst.sx;
    let ly = v.y * inst.sy;
    let lz = v.z * inst.sz;
    (lx * cs + lz * sn + inst.x, ly + inst.y, -lx * sn + lz * cs + inst.z)
}
fn material_states(stage: &crate::stage::StageRuntime, actor_index: u16) -> &[crate::stage::MatState] {
    if actor_index == 0xffffu16 { return &stage.bmd_mat_states; }
    let actor_slot = actor_index as usize;
    if actor_slot >= stage.actor_inst_count as usize || actor_slot >= stage.actor_instances.len() { return &[]; }
    let geo_slot = stage.actor_instances[actor_slot].geo as usize;
    if geo_slot >= stage.actor_geo_count as usize || geo_slot >= stage.actor_geos.len() { return &[]; }
    &stage.actor_geos[geo_slot].states
}
fn tri_material(stage: &crate::stage::StageRuntime, actor_index: u16, tri_index: usize) -> u16 {
    if actor_index == 0xffffu16 {
        if tri_index < stage.bmd_tris.len() { return stage.bmd_tris[tri_index].mat; }
        return 0u16;
    }
    let actor_slot = actor_index as usize;
    if actor_slot >= stage.actor_inst_count as usize || actor_slot >= stage.actor_instances.len() { return 0u16; }
    let geo_slot = stage.actor_instances[actor_slot].geo as usize;
    if geo_slot >= stage.actor_geo_count as usize || geo_slot >= stage.actor_geos.len() { return 0u16; }
    let geometry = &stage.actor_geos[geo_slot];
    if tri_index < geometry.tris.len() { return geometry.tris[tri_index].mat; }
    0u16
}
fn state_key_from_list(states: &[crate::stage::MatState], material_index: u16) -> [u32; 27usize] {
    let defaults = crate::stage::mat_state_default_words();
    if states.is_empty() { return defaults; }
    let material_slot = material_index as usize;
    if material_slot >= states.len() { return defaults; }
    states[material_slot].words
}
fn state_key_for(stage: &crate::stage::StageRuntime, actor_index: u16, tri_index: usize) -> [u32; 27usize] {
    let material_index = tri_material(stage, actor_index, tri_index);
    state_key_from_list(material_states(stage, actor_index), material_index)
}
fn state_run_len(stage: &crate::stage::StageRuntime, actor_index: u16, tri_start: usize, limit: usize) -> usize {
    if limit == 0usize { return 0usize; }
    let base_key = state_key_for(stage, actor_index, tri_start);
    let mut run_length = 1usize;
    while run_length < limit {
        let next_key = state_key_for(stage, actor_index, tri_start.saturating_add(run_length));
        if !crate::stage::mat_state_equal(&base_key, &next_key) { break; }
        run_length += 1usize;
    }
    run_length
}
fn batch_tri<'a>(stage: &'a crate::stage::StageRuntime, actor_index: u16,
                 tri_index: usize) -> Option<&'a crate::stage::BmdTri> {
    if actor_index == 0xffffu16 { return stage.bmd_tris.get(tri_index); }
    let actor_slot = actor_index as usize;
    if actor_slot >= stage.actor_inst_count as usize || actor_slot >= stage.actor_instances.len() { return None; }
    let geo_slot = stage.actor_instances[actor_slot].geo as usize;
    if geo_slot >= stage.actor_geo_count as usize || geo_slot >= stage.actor_geos.len() { return None; }
    stage.actor_geos[geo_slot].tris.get(tri_index)
}
fn texture_lists<'a>(stage: &'a crate::stage::StageRuntime, actor_index: u16)
    -> (&'a [Option<crate::bti::Frame>], &'a [u8], &'a [(u8, u8)]) {
    if actor_index == 0xffffu16 {
        return (&stage.bmd_gpu_frames, &stage.bmd_gpu_filter, &stage.bmd_gpu_wrap);
    }
    let actor_slot = actor_index as usize;
    if actor_slot >= stage.actor_inst_count as usize || actor_slot >= stage.actor_instances.len() {
        return (&stage.bmd_gpu_frames[0usize..0usize], &stage.bmd_gpu_filter[0usize..0usize],
            &stage.bmd_gpu_wrap[0usize..0usize]);
    }
    let geo_slot = stage.actor_instances[actor_slot].geo as usize;
    if geo_slot >= stage.actor_geo_count as usize || geo_slot >= stage.actor_geos.len() {
        return (&stage.bmd_gpu_frames[0usize..0usize], &stage.bmd_gpu_filter[0usize..0usize],
            &stage.bmd_gpu_wrap[0usize..0usize]);
    }
    let geometry = &stage.actor_geos[geo_slot];
    (&geometry.gpu_frames, &geometry.gpu_filter, &geometry.gpu_wrap)
}
fn texture_signature(stage: &crate::stage::StageRuntime, actor_index: u16,
                     tri_index: usize) -> (u16, u8, u8, u8, u8, u8, i8, i8, u8) {
    let tri = match batch_tri(stage, actor_index, tri_index) {
        Some(value) => value,
        None => return (0xffffu16, 0u8, 1u8, 1u8, 0u8, 0u8, 0i8, 0i8, 0u8),
    };
    let slot = tri.tex_slot;
    let slot_index = slot as usize;
    if slot == 0xffffu16 { return (slot, 0u8, 1u8, 1u8, 0u8, 0u8, 0i8, 0i8, 0u8); }
    let lists = texture_lists(stage, actor_index);
    let filter = if slot_index < lists.1.len() { lists.1[slot_index] } else { 0u8 };
    let mut wrap_u = 1u8;
    let mut wrap_v = 1u8;
    if slot_index < lists.2.len() {
        wrap_u = lists.2[slot_index].0;
        wrap_v = lists.2[slot_index].1;
    }
    let mut filter_min = 0u8;
    let mut filter_mag = 0u8;
    let mut lod_lo = 0i8;
    let mut lod_hi = 0i8;
    let mut max_aniso = 0u8;
    if slot_index < lists.0.len() {
        if let Some(ref frame) = lists.0[slot_index] {
            filter_min = frame.filter_min;
            filter_mag = frame.filter_mag;
            lod_lo = frame.lod_lo;
            lod_hi = frame.lod_hi;
            max_aniso = frame.max_aniso;
        }
    }
    (slot, filter, wrap_u, wrap_v, filter_min, filter_mag, lod_lo, lod_hi, max_aniso)
}
fn batch_run_len(stage: &crate::stage::StageRuntime, actor_index: u16, tri_start: usize,
                 limit: usize) -> usize {
    if limit == 0usize { return 0usize; }
    let base_key = state_key_for(stage, actor_index, tri_start);
    let base_texture = texture_signature(stage, actor_index, tri_start);
    let mut run_length = 1usize;
    while run_length < limit {
        let next_index = tri_start.saturating_add(run_length);
        let next_key = state_key_for(stage, actor_index, next_index);
        if !crate::stage::mat_state_equal(&base_key, &next_key) { break; }
        if texture_signature(stage, actor_index, next_index) != base_texture { break; }
        run_length += 1usize;
    }
    run_length
}
fn address_mode(value: u8) -> u32 {
    if value == 1u8 { return 1u32; }
    if value == 2u8 { return 2u32; }
    0u32
}
fn sampler_flags(filter: u8, wrap_u: u8, wrap_v: u8) -> u32 {
    let mut flags = 0u32;
    if filter != 0u8 { flags |= 1u32; }
    flags |= address_mode(wrap_u) << 1u32;
    flags |= address_mode(wrap_v) << 3u32;
    flags
}
fn sampler_address(value: u8) -> u32 {
    if value == 1u8 { return 1u32; }
    if value == 2u8 { return 2u32; }
    0u32
}
fn lod_clip(value: i8) -> f32 {
    let scaled = value as f32 * 0.125f32;
    if scaled < 0.0f32 { return 0.0f32; }
    if scaled > 32.0f32 { return 32.0f32; }
    scaled
}
fn linear_minify(filter: u8) -> bool {
    filter == 1u8 || filter == 3u8 || filter == 5u8
}
fn linear_mipmap(filter: u8) -> bool {
    filter == 4u8 || filter == 5u8
}
fn sampler_key(signature: (u16, u8, u8, u8, u8, u8, i8, i8, u8)) -> u64 {
    let mut key = signature.2 as u64;
    key |= (signature.3 as u64) << 8u32;
    key |= (signature.4 as u64) << 16u32;
    key |= (signature.5 as u64) << 24u32;
    key |= ((signature.6 as u8) as u64) << 32u32;
    key |= ((signature.7 as u8) as u64) << 40u32;
    key |= (signature.8 as u64) << 48u32;
    key
}
fn cached_sampler(cache: &[(u64, u64)], signature: (u16, u8, u8, u8, u8, u8, i8, i8, u8)) -> Option<u64> {
    let key = sampler_key(signature);
    let mut index = 0usize;
    while index < cache.len() {
        if cache[index].0 == key { return Some(cache[index].1); }
        index += 1usize;
    }
    None
}
fn sampler_anisotropy(signature: (u16, u8, u8, u8, u8, u8, i8, i8, u8)) -> u32 {
    if !linear_minify(signature.4) { return 1u32; }
    if signature.5 == 0u8 { return 1u32; }
    if !linear_mipmap(signature.4) { return 1u32; }
    let mut value = 1u32;
    if signature.8 >= 1u8 { value = 2u32; }
    if signature.8 >= 2u8 { value = 4u32; }
    if signature.8 >= 3u8 { value = 8u32; }
    if signature.8 >= 4u8 { value = 16u32; }
    value
}
fn create_texture_sampler(signature: (u16, u8, u8, u8, u8, u8, i8, i8, u8)) -> Option<u64> {
    let lod_a = lod_clip(signature.6);
    let lod_b = lod_clip(signature.7);
    let lod_lo = if lod_a <= lod_b { lod_a } else { lod_b };
    let lod_hi = if lod_a <= lod_b { lod_b } else { lod_a };
    let descriptor = crate::gamepkg::Sampler {
        min_linear: linear_minify(signature.4),
        mag_linear: signature.5 != 0u8,
        mip_linear: linear_mipmap(signature.4),
        address: [sampler_address(signature.2), sampler_address(signature.3), 0u32],
        lod: [lod_lo, lod_hi],
        anisotropy: sampler_anisotropy(signature),
    };
    match crate::gamepkg::sampler_create(&descriptor) {
        Ok(id) => if id == 0u64 { None } else { Some(id) },
        Err(_) => None,
    }
}
fn cached_gpu_texture(cache: &[(u16, u16, u64)], actor_index: u16, slot: u16) -> Option<u64> {
    let mut index = 0usize;
    while index < cache.len() {
        if cache[index].0 == actor_index && cache[index].1 == slot { return Some(cache[index].2); }
        index += 1usize;
    }
    None
}
fn upload_gpu_texture(frame: &crate::bti::Frame) -> Option<u64> {
    let width = frame.width;
    let height = frame.height;
    if width == 0usize || height == 0usize || width > 4096usize || height > 4096usize { return None; }
    let needed = width.saturating_mul(height).saturating_mul(4usize);
    if needed == 0usize || frame.pixels.len() < needed { return None; }
    let available = frame.mip_count as usize;
    let mip_count = if available == 0usize { 1usize } else if available > 16usize { 16usize } else { available };
    let id = match crate::gamepkg::texture_create(width as u32, height as u32, 1u32, mip_count as u32, false) {
        Ok(value) => value,
        Err(_) => return None,
    };
    let region = crate::gamepkg::TextureRegion {
        mip: 0u32, layer: 0u32, x: 0u32, y: 0u32, width: width as u32, height: height as u32,
    };
    if crate::gamepkg::texture_write(id, region, &frame.pixels[0usize..needed]).is_err() {
        let _ = crate::gamepkg::gpu_release(id);
        return None;
    }
    let mut mip_width = width;
    let mut level_height = height;
    let mut mip_at: usize = 0usize;
    let mut level: usize = 1usize;
    while level < mip_count {
        if mip_width == 1usize && level_height == 1usize { break; }
        mip_width = if mip_width > 1usize { mip_width >> 1 } else { 1usize };
        level_height = if level_height > 1usize { level_height >> 1 } else { 1usize };
        let sub_needed = mip_width.saturating_mul(level_height).saturating_mul(4usize);
        let sub_end = mip_at.saturating_add(sub_needed);
        if sub_end > frame.mips.len() {
            let _ = crate::gamepkg::gpu_release(id);
            return None;
        }
        let sub_region = crate::gamepkg::TextureRegion {
            mip: level as u32, layer: 0u32, x: 0u32, y: 0u32,
            width: mip_width as u32, height: level_height as u32,
        };
        if crate::gamepkg::texture_write(id, sub_region, &frame.mips[mip_at..sub_end]).is_err() {
            let _ = crate::gamepkg::gpu_release(id);
            return None;
        }
        mip_at = sub_end;
        level += 1usize;
    }
    Some(id)
}
fn prepare_texture_binding(stage: &crate::stage::StageRuntime, actor_index: u16, tri_start: usize,
                           white_texture: u64, cache: &mut Vec<(u16, u16, u64)>,
                           sampler_cache: &mut Vec<(u64, u64)>) -> (u64, u32, u64) {
    let signature = texture_signature(stage, actor_index, tri_start);
    let slot = signature.0;
    let flags = sampler_flags(signature.1, signature.2, signature.3);
    if slot == 0xffffu16 { return (white_texture, flags, 0u64); }
    let mut sampler_id = cached_sampler(sampler_cache, signature).unwrap_or(0u64);
    if sampler_id == 0u64 && sampler_cache.len() < 256usize {
        let created = create_texture_sampler(signature);
        if let Some(id) = created {
            sampler_id = id;
            { let __push_value = (sampler_key(signature), sampler_id); let __push_at = sampler_cache.len(); sampler_cache.resize(__push_at + 1usize, __push_value.clone()); sampler_cache[__push_at] = __push_value; };
        }
    }
    let cached = cached_gpu_texture(cache, actor_index, slot);
    if let Some(id) = cached { return (id, flags, sampler_id); }
    let frames = texture_lists(stage, actor_index).0;
    let slot_index = slot as usize;
    if slot_index >= frames.len() { return (white_texture, flags, sampler_id); }
    let frame_ref = &frames[slot_index];
    let uploaded = match frame_ref.as_ref() {
        Some(frame) => upload_gpu_texture(frame),
        None => return (white_texture, flags, sampler_id),
    };
    let id = match uploaded {
        Some(id) => id,
        None => return (white_texture, flags, sampler_id),
    };
    { let __push_value = (actor_index, slot, id); let __push_at = cache.len(); cache.resize(__push_at + 1usize, __push_value.clone()); cache[__push_at] = __push_value; };
    (id, flags, sampler_id)
}
fn cached_variant(stage: &crate::stage::StageRuntime, words: &[u32; 27usize]) -> u64 {
    if crate::stage::mat_state_is_default(words) { return 0u64; }
    let mut cache_index = 0usize;
    while cache_index < stage.bmd_state_cache.len() {
        let entry = &stage.bmd_state_cache[cache_index];
        if entry.variant != 0u64 && crate::stage::mat_state_equal(&entry.words, words) {
            return entry.variant;
        }
        cache_index += 1usize;
    }
    0u64
}
fn prepare_variant(stage: &mut crate::stage::StageRuntime, words: &[u32; 27usize]) -> u64 {
    if crate::stage::mat_state_is_default(words) { return 0u64; }
    let ready_variant = cached_variant(stage, words);
    if ready_variant != 0u64 { return ready_variant; }
    let mut cache_index = 0usize;
    while cache_index < stage.bmd_state_cache.len() {
        if crate::stage::mat_state_equal(&stage.bmd_state_cache[cache_index].words, words) {
            let variant_id = stage.bmd_state_cache[cache_index].variant;
            if variant_id == 0u64 {
                stage.state_prepare_failed = 1u32;
                return 0u64;
            }
            if crate::gamepkg::pipeline_poll(variant_id).is_ok() {
                stage.bmd_state_cache[cache_index].ready = 1u32;
            }
            return variant_id;
        }
        cache_index += 1usize;
    }
    if stage.bmd_state_cache.len() >= 128usize {
        stage.state_prepare_failed = 1u32;
        return 0u64;
    }
    let variant_id = match crate::gamepkg::pipeline_prepare(0u32, words) {
        Ok(value) => value,
        Err(_) => {
            stage.state_prepare_failed = 1u32;
            return 0u64;
        },
    };
    if variant_id == 0u64 {
        stage.state_prepare_failed = 1u32;
        return 0u64;
    }
    { let __push_value = crate::stage::StateVariant { words: *words, variant: variant_id, ready: 0u32 }; let __push_at = stage.bmd_state_cache.len(); stage.bmd_state_cache.resize(__push_at + 1usize, __push_value.clone()); stage.bmd_state_cache[__push_at] = __push_value; };
    if crate::gamepkg::pipeline_poll(variant_id).is_ok() {
        let last_index = stage.bmd_state_cache.len().saturating_sub(1usize);
        stage.bmd_state_cache[last_index].ready = 1u32;
    }
    variant_id
}
fn collect_state_words(stage: &crate::stage::StageRuntime, source_list: &mut Vec<[u32; 27usize]>) {
    let mut state_index = 0usize;
    while state_index < stage.bmd_mat_states.len() {
        { let __push_value = stage.bmd_mat_states[state_index].words; let __push_at = source_list.len(); source_list.resize(__push_at + 1usize, __push_value.clone()); source_list[__push_at] = __push_value; };
        state_index += 1usize;
    }
    let mut geo_index = 0usize;
    while geo_index < stage.actor_geos.len() && geo_index < 16usize {
        let mut actor_state_index = 0usize;
        while actor_state_index < stage.actor_geos[geo_index].states.len() {
            { let __push_value = stage.actor_geos[geo_index].states[actor_state_index].words; let __push_at = source_list.len(); source_list.resize(__push_at + 1usize, __push_value.clone()); source_list[__push_at] = __push_value; };
            actor_state_index += 1usize;
        }
        geo_index += 1usize;
    }
}
fn prepare_all_variants(world: &mut World) {
    let mut source_list: Vec<[u32; 27usize]> = Vec::new();
    if let Some(stage) = world.stage_rt.as_ref() { collect_state_words(stage, &mut source_list); }
    let mut source_index = 0usize;
    while source_index < source_list.len() {
        if let Some(stage) = world.stage_rt.as_ref() {
            if stage.state_prepare_failed != 0u32 { break; }
        }
        let word_copy = source_list[source_index];
        if let Some(stage) = world.stage_rt.as_mut() { let _ = prepare_variant(stage, &word_copy); }
        source_index += 1usize;
    }
}
fn bmd_batch_buffers(stage: &crate::stage::StageRuntime, tri_start: usize, want: usize,
                     actor_index: u16, world: &World, width: i32, height: i32,
                     fixed_camera: bool, cx: f32, cy: f32, sc: f32) -> (Vec<u8>, Vec<u8>) {
    let mut vbuf: Vec<u8> = Vec::new();
    vbuf.resize(1usize, 0u8);
    let mut ibuf: Vec<u8> = Vec::new();
    ibuf.resize(1usize, 0u8);
    let (verts, tris) = if actor_index == 0xffffu16 {
        (&stage.bmd_verts, &stage.bmd_tris)
    } else {
        let ai = actor_index as usize;
        if ai >= stage.actor_inst_count as usize { return (vbuf, ibuf); }
        let inst = &stage.actor_instances[ai];
        if inst.geo as usize >= stage.actor_geo_count as usize { return (vbuf, ibuf); }
        let geo = &stage.actor_geos[inst.geo as usize];
        (&geo.verts, &geo.tris)
    };
    let mut actor_alpha = 1.0f32;
    if actor_index != 0xffffu16 {
        actor_alpha = stage.actor_instances[actor_index as usize].alpha;
    }
    if tri_start >= tris.len() { return (vbuf, ibuf); }
    let mut tri_count = want;
    if tri_start.saturating_add(tri_count) > tris.len() {
        tri_count = tris.len().saturating_sub(tri_start);
    }
    if tri_count == 0usize { return (vbuf, ibuf); }
    let corner_total = tri_count.saturating_mul(3usize);
    vbuf.resize(corner_total.saturating_mul(64usize), 0u8);
    ibuf.resize(tri_count.saturating_mul(12usize), 0u8);
    let hw = (width as f32) * 0.5f32;
    let hh = (height as f32) * 0.5f32;
    let mut tri_local: usize = 0usize;
    while tri_local < tri_count {
        let t = &tris[tri_start.saturating_add(tri_local)];
        let ids = [t.a as usize, t.b as usize, t.c as usize];
        let mut k: usize = 0usize;
        while k < 3usize {
            let vertex = &verts[ids[k]];
            let mut vx = vertex.x;
            let mut vy = vertex.y;
            let mut vz = vertex.z;
            if actor_index != 0xffffu16 {
                let inst = &stage.actor_instances[actor_index as usize];
                let p = actor_world_vertex(inst, vertex);
                vx = p.0; vy = p.1; vz = p.2;
            }
            let mut px = (vx - cx) * sc;
            let mut py = (vy - cy) * sc;
            if !fixed_camera {
                let p = scene_project_raw(world, vx, vy, vz, width, height);
                px = (p.0 - hw) / hw;
                py = (hh - p.1) / hh;
            }
            let base = tri_local.saturating_mul(3usize).saturating_add(k).saturating_mul(64usize);
            if base.saturating_add(64usize) <= vbuf.len() {
                let pos = [px, py, 0.5f32, 1.0f32];
                let uv = t.gpu_uv[k];
                let col = t.gpu_color[k];
                let mat = t.gpu_color[k];
                let color = [col[0] as f32 / 255.0f32, col[1] as f32 / 255.0f32,
                    col[2] as f32 / 255.0f32, col[3] as f32 / 255.0f32 * actor_alpha];
                let params = [mat[0] as f32 / 255.0f32, mat[1] as f32 / 255.0f32,
                    mat[2] as f32 / 255.0f32, mat[3] as f32 / 255.0f32 * actor_alpha];
                let mut pj: usize = 0usize;
                while pj < 4usize {
                    let bb = f32::to_le_bytes(pos[pj]);
                    let o = base.saturating_add(pj.saturating_mul(4usize));
                    vbuf[o] = bb[0]; vbuf[o + 1usize] = bb[1]; vbuf[o + 2usize] = bb[2]; vbuf[o + 3usize] = bb[3];
                    pj += 1usize;
                }
                pj = 0usize;
                while pj < 2usize {
                    let bb = f32::to_le_bytes(uv[pj]);
                    let o = base.saturating_add(16usize).saturating_add(pj.saturating_mul(4usize));
                    vbuf[o] = bb[0]; vbuf[o + 1usize] = bb[1]; vbuf[o + 2usize] = bb[2]; vbuf[o + 3usize] = bb[3];
                    pj += 1usize;
                }
                pj = 0usize;
                while pj < 4usize {
                    let bb = f32::to_le_bytes(color[pj]);
                    let o = base.saturating_add(32usize).saturating_add(pj.saturating_mul(4usize));
                    vbuf[o] = bb[0]; vbuf[o + 1usize] = bb[1]; vbuf[o + 2usize] = bb[2]; vbuf[o + 3usize] = bb[3];
                    pj += 1usize;
                }
                pj = 0usize;
                while pj < 4usize {
                    let bb = f32::to_le_bytes(params[pj]);
                    let o = base.saturating_add(48usize).saturating_add(pj.saturating_mul(4usize));
                    vbuf[o] = bb[0]; vbuf[o + 1usize] = bb[1]; vbuf[o + 2usize] = bb[2]; vbuf[o + 3usize] = bb[3];
                    pj += 1usize;
                }
            }
            k += 1usize;
        }
        let mut j: usize = 0usize;
        while j < 3usize {
            let idx = tri_local.saturating_mul(3usize).saturating_add(j) as u32;
            let bb = u32::to_le_bytes(idx);
            let o = tri_local.saturating_mul(12usize).saturating_add(j.saturating_mul(4usize));
            if o.saturating_add(4usize) <= ibuf.len() {
                ibuf[o] = bb[0]; ibuf[o + 1usize] = bb[1]; ibuf[o + 2usize] = bb[2]; ibuf[o + 3usize] = bb[3];
            }
            j += 1usize;
        }
        tri_local += 1usize;
    }
    (vbuf, ibuf)
}
fn queue_bmd_batch<'a>(draws: &mut Vec<crate::gamepkg::IndexedDraw<'a>>,
                       states: &mut Vec<crate::gamepkg::DrawState<'a>>,
                       bufs: &mut Vec<(u64, u64)>,
                       uniform: u64, vbuf: Vec<u8>, ibuf: Vec<u8>, tri_count: usize,
                       width: i32, height: i32, textures: &'a [crate::gamepkg::TextureBinding],
                       samplers: &'a [u64], variant_id: u64) -> bool {
    if tri_count == 0usize { return false; }
    let vb2 = match crate::gamepkg::buffer_create(0u32, &vbuf) {
        Ok(v) => v,
        Err(_) => return false,
    };
    let ib2 = match crate::gamepkg::buffer_create(1u32, &ibuf) {
        Ok(v) => v,
        Err(_) => { let _ = crate::gamepkg::gpu_release(vb2); return false; },
    };
    { let __push_value = (vb2, ib2); let __push_at = bufs.len(); bufs.resize(__push_at + 1usize, __push_value.clone()); bufs[__push_at] = __push_value; };
    { let __push_value = crate::gamepkg::IndexedDraw {
        pipeline: 0u32, vertex: vb2, index: ib2, uniform: uniform,
        first_index: 0u32, index_count: (tri_count as u32).saturating_mul(3u32), base_vertex: 0i32,
        scissor: [0u32, 0u32, width as u32, height as u32], textures: textures,
    }; let __push_at = draws.len(); draws.resize(__push_at + 1usize, __push_value.clone()); draws[__push_at] = __push_value; };
    { let __push_value = crate::gamepkg::DrawState {
        pipeline_variant: variant_id,
        blend_constant: [0.0f32, 0.0f32, 0.0f32, 0.0f32],
        stencil_reference: 0u32,
        samplers: samplers,
    }; let __push_at = states.len(); states.resize(__push_at + 1usize, __push_value.clone()); states[__push_at] = __push_value; };
    true
}
fn draw_bmd_native_try(world: &mut World, particles: &mut crate::particle::ParticleSystem,
                       scene: &mut crate::render::SceneLayer, width: i32, height: i32) -> bool {
    if !scene.target_ready || scene.target == 0 || scene.width == 0 || scene.height == 0 {
        world.bmd_draw_ok = 0u32;
        if let Some(rt) = world.stage_rt.as_mut() { rt.bmd_draw_err = 9u32; }
        return false;
    }
    if world.stage_rt.is_none() {
        world.bmd_draw_ok = 0u32;
        return false;
    }
    prepare_all_variants(world);
    let prepare_failed = match &world.stage_rt {
        Some(rt) => rt.state_prepare_failed != 0u32,
        None => false,
    };
    if prepare_failed {
        world.bmd_draw_ok = 0u32;
        if let Some(rt) = world.stage_rt.as_mut() { rt.bmd_draw_ok = 0u32; rt.bmd_draw_err = 17u32; }
        return false;
    }
    if let Some(rt) = world.stage_rt.as_mut() { rt.bmd_draw_err = 10u32; }
    let (vc, tc) = match &world.stage_rt { Some(r) => (r.bmd_verts.len(), r.bmd_tris.len()), None => return false };
    if vc == 0usize || tc == 0usize {
        world.bmd_draw_ok = 0u32;
        if let Some(rt) = world.stage_rt.as_mut() { rt.bmd_draw_err = 12u32; }
        return false;
    }
    let mut minx = 1.0e30f32; let mut miny = 1.0e30f32; let mut minz = 1.0e30f32;
    let mut maxx = -1.0e30f32; let mut maxy = -1.0e30f32; let mut maxz = -1.0e30f32;
    let stage = match world.stage_rt.as_ref() {
        Some(value) => value,
        None => return false,
    };
    let mut bi2: usize = 0usize;
    while bi2 < vc {
        let v = &stage.bmd_verts[bi2];
        if v.x < minx { minx = v.x; } if v.x > maxx { maxx = v.x; }
        if v.y < miny { miny = v.y; } if v.y > maxy { maxy = v.y; }
        if v.z < minz { minz = v.z; } if v.z > maxz { maxz = v.z; }
        bi2 += 1usize;
    }
    let cx = (minx + maxx) * 0.5f32; let cy = (miny + maxy) * 0.5f32;
    let ex = (maxx - minx).abs(); let ey = (maxy - miny).abs(); let ez = (maxz - minz).abs();
    let mut emax = ex; if ey > emax { emax = ey; } if ez > emax { emax = ez; }
    if emax < 1.0f32 { emax = 1.0f32; }
    let mut sc = 1.6f32 / emax;
    if world.real_mode != 0u32 { sc = world.scene_view_sc; }
    let fixed_camera = world.real_mode == 0u32;
    let mut ubytes = [0u8; 64];
    let one = f32::to_bits(1.0f32);
    let zero = f32::to_bits(0.0f32);
    let umat = [one,one,one,one, zero,zero,zero,zero, zero,zero,zero,zero, zero,zero,zero,zero];
    let mut mi: usize = 0usize;
    while mi < 16usize {
        let bb = u32::to_le_bytes(umat[mi]);
        let o = mi.saturating_mul(4usize);
        ubytes[o] = bb[0]; ubytes[o + 1usize] = bb[1]; ubytes[o + 2usize] = bb[2]; ubytes[o + 3usize] = bb[3];
        mi += 1usize;
    }
    let ub2 = match crate::gamepkg::buffer_create(2u32, &ubytes) {
        Ok(v) => v,
        Err(_) => { if let Some(rt) = world.stage_rt.as_mut() { rt.bmd_draw_err = 15u32; } return false; }
    };
    let white_texture = match create_white_texture() {
        Ok(v) => v,
        Err(_) => {
            let _ = crate::gamepkg::gpu_release(ub2);
            if let Some(rt) = world.stage_rt.as_mut() { rt.bmd_draw_err = 18u32; }
            return false;
        }
    };
    let mut texture_cache: Vec<(u16, u16, u64)> = Vec::new();
    let mut sampler_cache: Vec<(u64, u64)> = Vec::new();
    let mut binding_store: Vec<crate::gamepkg::TextureBinding> = Vec::new();
    binding_store.resize(4096usize, crate::gamepkg::TextureBinding { texture: 0u64, sampler: 0u32 });
    let mut sampler_store: Vec<u64> = Vec::new();
    sampler_store.resize(4096usize, 0u64);
    let mut binding_rest = &mut binding_store[..];
    let mut sampler_rest = &mut sampler_store[..];
    let mut draws: Vec<crate::gamepkg::IndexedDraw> = Vec::new();
    let mut draw_states: Vec<crate::gamepkg::DrawState> = Vec::new();
    let mut bufs: Vec<(u64, u64)> = Vec::new();
    let mut stateful_mask: u64 = 0u64;
    let mut bounded_samplers: bool = false;
    let mut tri_start: usize = 0usize;
    while tri_start < tc {
        let mut tri_end = tri_start.saturating_add(12000usize);
        if tri_end > tc { tri_end = tc; }
        let run_length = batch_run_len(stage, 0xffffu16, tri_start, tri_end.saturating_sub(tri_start));
        tri_end = tri_start.saturating_add(run_length);
        let tri_count = tri_end.saturating_sub(tri_start);
        let word_copy = state_key_for(stage, 0xffffu16, tri_start);
        let variant_id = cached_variant(stage, &word_copy);
        stateful_mask |= variant_id;
        let (vbuf, ibuf) = bmd_batch_buffers(stage, tri_start, tri_count, 0xffffu16,
            world, width, height, fixed_camera, cx, cy, sc);
        let prepared = prepare_texture_binding(stage, 0xffffu16, tri_start, white_texture,
            &mut texture_cache, &mut sampler_cache);
        if prepared.2 != 0u64 { bounded_samplers = true; }
        if draws.len() >= 4096usize {
            release_native_draw_resources(ub2, &bufs, white_texture, &texture_cache, &sampler_cache);
            if let Some(rt) = world.stage_rt.as_mut() { rt.bmd_draw_err = 13u32; }
            return false;
        }
        let (head, tail) = binding_rest.split_at_mut(1usize);
        head[0usize] = crate::gamepkg::TextureBinding { texture: prepared.0, sampler: prepared.1 };
        let (sampler_head, sampler_tail) = sampler_rest.split_at_mut(1usize);
        sampler_head[0usize] = prepared.2;
        if !queue_bmd_batch(&mut draws, &mut draw_states, &mut bufs, ub2, vbuf, ibuf, tri_count,
            width, height, &head[0usize..1usize], &sampler_head[0usize..1usize], variant_id) {
            release_native_draw_resources(ub2, &bufs, white_texture, &texture_cache, &sampler_cache);
            if let Some(rt) = world.stage_rt.as_mut() { rt.bmd_draw_err = 13u32; }
            return false;
        }
        binding_rest = tail;
        sampler_rest = sampler_tail;
        tri_start = tri_end;
    }
    let actor_total = stage.actor_inst_count as usize;
    let mut ai: usize = 0usize;
    while ai < actor_total && ai < 128usize {
        let inst = &stage.actor_instances[ai];
        if inst.alpha <= 0.001f32 { ai += 1usize; continue; }
        if inst.geo as usize >= stage.actor_geo_count as usize { ai += 1usize; continue; }
        let geo = &stage.actor_geos[inst.geo as usize];
        let mut tri_at: usize = 0usize;
        while tri_at < geo.tris.len() {
            let mut tri_end = tri_at.saturating_add(12000usize);
            if tri_end > geo.tris.len() { tri_end = geo.tris.len(); }
            let run_length = batch_run_len(stage, ai as u16, tri_at, tri_end.saturating_sub(tri_at));
            tri_end = tri_at.saturating_add(run_length);
            let tri_count = tri_end.saturating_sub(tri_at);
            let word_copy = state_key_for(stage, ai as u16, tri_at);
            let variant_id = cached_variant(stage, &word_copy);
            stateful_mask |= variant_id;
            let (vbuf, ibuf) = bmd_batch_buffers(stage, tri_at, tri_count, ai as u16,
                world, width, height, fixed_camera, cx, cy, sc);
            let prepared = prepare_texture_binding(stage, ai as u16, tri_at, white_texture,
                &mut texture_cache, &mut sampler_cache);
            if prepared.2 != 0u64 { bounded_samplers = true; }
            if draws.len() >= 4096usize {
                release_native_draw_resources(ub2, &bufs, white_texture, &texture_cache, &sampler_cache);
                if let Some(rt) = world.stage_rt.as_mut() { rt.bmd_draw_err = 16u32; }
                return false;
            }
            let (head, tail) = binding_rest.split_at_mut(1usize);
            head[0usize] = crate::gamepkg::TextureBinding { texture: prepared.0, sampler: prepared.1 };
            let (sampler_head, sampler_tail) = sampler_rest.split_at_mut(1usize);
            sampler_head[0usize] = prepared.2;
            if !queue_bmd_batch(&mut draws, &mut draw_states, &mut bufs, ub2, vbuf, ibuf, tri_count,
                width, height, &head[0usize..1usize], &sampler_head[0usize..1usize], variant_id) {
                release_native_draw_resources(ub2, &bufs, white_texture, &texture_cache, &sampler_cache);
                if let Some(rt) = world.stage_rt.as_mut() { rt.bmd_draw_err = 16u32; }
                return false;
            }
            binding_rest = tail;
            sampler_rest = sampler_tail;
            tri_at = tri_end;
        }
        ai += 1usize;
    }
    if draws.len() < 4096usize {
        let particle_draw = particles.build_draw(world, width, height);
        match particle_draw {
            Some(pd) => {
                let pvb = match crate::gamepkg::buffer_create(0u32, &pd.vbuf) {
                    Ok(value) => value,
                    Err(_) => 0u64,
                };
                if pvb != 0u64 {
                    let pib = match crate::gamepkg::buffer_create(1u32, &pd.ibuf) {
                        Ok(value) => value,
                        Err(_) => {
                            let _ = crate::gamepkg::gpu_release(pvb);
                            0u64
                        }
                    };
                    if pib != 0u64 {
                        { let __push_value = (pvb, pib); let __push_at = bufs.len(); bufs.resize(__push_at + 1usize, __push_value.clone()); bufs[__push_at] = __push_value; };
                        let (phead, _ptail) = binding_rest.split_at_mut(1usize);
                        phead[0usize] = crate::gamepkg::TextureBinding {
                            texture: pd.texture,
                            sampler: pd.sampler_flags,
                        };
                        let (pshead, _pstail) = sampler_rest.split_at_mut(1usize);
                        pshead[0usize] = pd.sampler;
                        { let __push_value = crate::gamepkg::IndexedDraw {
                            pipeline: 0u32,
                            vertex: pvb,
                            index: pib,
                            uniform: ub2,
                            first_index: 0u32,
                            index_count: (pd.tri_count as u32).saturating_mul(3u32),
                            base_vertex: 0i32,
                            scissor: [0u32, 0u32, width as u32, height as u32],
                            textures: &phead[0usize..1usize],
                        }; let __push_at = draws.len(); draws.resize(__push_at + 1usize, __push_value.clone()); draws[__push_at] = __push_value; };
                        { let __push_value = crate::gamepkg::DrawState {
                            pipeline_variant: pd.variant,
                            blend_constant: [0.0f32, 0.0f32, 0.0f32, 0.0f32],
                            stencil_reference: 0u32,
                            samplers: &pshead[0usize..1usize],
                        }; let __push_at = draw_states.len(); draw_states.resize(__push_at + 1usize, __push_value.clone()); draw_states[__push_at] = __push_value; };
                        stateful_mask |= pd.variant;
                        if pd.sampler != 0u64 { bounded_samplers = true; }
                    }
                }
            }
            None => {}
        }
    }
    let dcount = draws.len() as u32;
    let stateful_pass = stateful_mask != 0u64 || bounded_samplers;
    let res = if draws.is_empty() {
        Err(-1)
    } else if !stateful_pass {
        crate::gamepkg::target_pass(scene.target, 3u32, 0x101820ffu32, 1.0f32, &draws, None)
    } else {
        crate::gamepkg::target_pass_state(scene.target, 3u32, 0x101820ffu32, 1.0f32,
            &draws, &draw_states, None)
    };
    release_native_draw_resources(ub2, &bufs, white_texture, &texture_cache, &sampler_cache);
    match res {
        Ok(()) => {
            world.bmd_draw_ok = 1u32;
            if let Some(rt) = world.stage_rt.as_mut() { rt.bmd_draw_ok = 1u32; rt.bmd_draw_err = 0u32; rt.bmd_dbg0 = minx as i32 as u32; rt.bmd_dbg1 = dcount; }
            crate::render::scene_readback_start(scene);
            true
        }
        Err(-2) => {
            world.bmd_draw_ok = 0u32;
            if let Some(rt) = world.stage_rt.as_mut() { rt.bmd_draw_ok = 0u32; rt.bmd_draw_err = 2u32; }
            false
        }
        Err(e) => {
            world.bmd_draw_ok = 0u32;
            let code = if stateful_pass { 17u32 } else { 100u32.saturating_add(((-e) as u32) & 0xffu32) };
            if let Some(rt) = world.stage_rt.as_mut() { rt.bmd_draw_ok = 0u32; rt.bmd_draw_err = code; }
            false
        }
    }
}

pub fn world_draw_native(
    world: &mut World,
    particles: &mut crate::particle::ParticleSystem,
    scene: &mut crate::render::SceneLayer,
    width: i32,
    height: i32,
) -> bool {
    if let Some(rt) = world.stage_rt.as_mut() { rt.bmd_draw_err = 3; }
    let scene_width = if scene.target_ready { scene.width as i32 } else { width };
    let scene_height = if scene.target_ready { scene.height as i32 } else { height };
    let drew_native = draw_bmd_native_try(world, particles, scene, scene_width, scene_height);
    if let Some(rt) = world.stage_rt.as_mut() {
        if drew_native {
            rt.bmd_draw_ok = 1;
        } else if rt.bmd_draw_err == 3 {
            rt.bmd_draw_err = 4;
        }
    }
    drew_native
}

fn draw_bmd_projected(frame: &mut crate::render::Frame, world: &World, palette: &crate::render::Palette, width: i32, height: i32) {
    let rt = match &world.stage_rt { Some(r) => r, None => return };
    if rt.bmd_tcount == 0 { return; }
    let cx = world.real_x;
    let cy = world.real_y + 1200.0f32;
    let cz = world.real_z;
    let scale = (height as f32) * 0.000035f32;
    let hw = (width as f32) * 0.5f32;
    let hh = (height as f32) * 0.35f32;
    let mut ti: u32 = 0;
    let max_t = if rt.bmd_tcount > 2048 { 2048 } else { rt.bmd_tcount };
    while ti < max_t {
        let t = &rt.bmd_tris[ti as usize];
        let a = t.a as usize; let b = t.b as usize; let c = t.c as usize;
        if a < rt.bmd_verts.len() && b < rt.bmd_verts.len() && c < rt.bmd_verts.len() {
            let va = &rt.bmd_verts[a]; let vb = &rt.bmd_verts[b]; let vc = &rt.bmd_verts[c];
            let ax = hw + (va.x - cx) * scale;
            let ay = hh - (va.y - cy) * scale;
            let bx = hw + (vb.x - cx) * scale;
            let by = hh - (vb.y - cy) * scale;
            let ccx = hw + (vc.x - cx) * scale;
            let ccy = hh - (vc.y - cy) * scale;
            let mx = ((ax + bx + ccx) / 3.0f32) as i32;
            let my = ((ay + by + ccy) / 3.0f32) as i32;
            if mx >= -32 && mx < width + 32 && my >= -32 && my < height + 32 {
                let dz = ((va.z + vb.z + vc.z) / 3.0f32 - cz).abs();
                let ink = if dz < 6000.0f32 { palette.foam } else if dz < 14000.0f32 { palette.water } else { palette.dirt };
                crate::render::rect(frame, ink, mx - 1, my - 1, 3, 3);
            }
        }
        ti += 1;
    }
}
