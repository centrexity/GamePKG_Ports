pub struct PrmEntry {
    pub key: u16,
    pub size: u32,
    pub value: u32,
}
impl Clone for PrmEntry {
    fn clone(&self) -> PrmEntry {
        PrmEntry { key: self.key.clone(), size: self.size.clone(), value: self.value.clone() }
    }
}


pub struct PrmFile {
    pub loaded: u32,
    pub count: u32,
    pub entries: Vec<PrmEntry>,
}

struct PrmRawRecord {
    key: u16,
    name: Vec<u8>,
    size: u32,
    value: u32,
    payload: Vec<u8>,
}
impl Clone for PrmRawRecord {
    fn clone(&self) -> PrmRawRecord {
        PrmRawRecord { key: self.key.clone(), name: self.name.clone(), size: self.size.clone(), value: self.value.clone(), payload: self.payload.clone() }
    }
}


pub struct PlayerParams {
    pub loaded: u32,
    pub records: u32,
    pub hp_max: f32,
    pub running_max: f32,
    pub dash_max: f32,
    pub dash_acc: f32,
    pub dash_brake: f32,
    pub invincible_time: f32,
    pub damage_radius: f32,
    pub gravity: f32,
    pub spin_gravity: f32,
    pub jumping_max: f32,
    pub jump_speed_brake: f32,
    pub jump_accel_control: f32,
    pub jump_slide_control: f32,
    pub turn_jump_force: f32,
    pub broad_jump_force: f32,
    pub broad_jump_force_y: f32,
    pub sec_jump_force: f32,
    pub ultra_jump_force: f32,
    pub max_speed: f32,
    pub vel_minus_brake: f32,
    pub add_base: f32,
    pub add_vel_div: f32,
    pub dec_brake: f32,
    pub dash_rot_sp: f32,
    pub analog_zero: f32,
    pub analog_mid: f32,
    pub analog_max: f32,
    pub analog_mid_level: f32,
    pub length_mult_times: f32,
    pub length_mult: f32,
    pub hover_rot_sp: f32,
    pub hover_accel: f32,
    pub hover_brake: f32,
    pub rocket_height: f32,
    pub hhover_height: f32,
    pub nozzle_angle_y_speed: f32,
    pub nozzle_angle_y_brake: f32,
    pub hover_smooth: f32,
    pub spray_amount_max: f32,
    pub spray_hit_radius: f32,
    pub hover_amount_max: f32,
    pub rocket_amount_max: f32,
    pub spray_damage_loss: f32,
    pub rocket_damage_loss: f32,
    pub hover_trigger_dec: f32,
    pub hover_trigger_max: f32,
    pub hover_trigger_time: u32,
    pub rocket_trigger_dec: f32,
    pub rocket_trigger_max: f32,
    pub rocket_trigger_time: u32,
    pub motor_return: u32,
    pub motor_trample: u32,
    pub motor_hip_drop: u32,
    pub motor_wall: u32,
}

pub struct CameraParams {
    pub loaded: u32,
    pub records: u32,
    pub fovy: f32,
    pub near_clip: f32,
    pub dist_min: f32,
    pub dist_max: f32,
    pub cushion_min: f32,
    pub cushion_max: f32,
    pub at_offset_y: f32,
    pub offset_look_xz: f32,
    pub offset_angle_x: f32,
    pub offset_angle_y: f32,
    pub x_angle_min: f32,
    pub x_angle_max: f32,
    pub x_rot_start: f32,
    pub x_rot_ratio_at_offset_y: f32,
    pub pos_chase_rate_xz: f32,
    pub pos_chase_rate_y: f32,
    pub at_chase_rate_xz: f32,
    pub at_chase_rate_y: f32,
    pub min_cushion_xz: f32,
    pub wall_check_radius: f32,
    pub hold_dist_chase: f32,
}

pub struct NpcParams {
    pub loaded: u32,
    pub records: u32,
    pub wander_min_frame: f32,
    pub wander_max_frame: f32,
    pub wait_min_frame: f32,
    pub wait_max_frame: f32,
    pub min_march_speed: f32,
    pub max_march_speed: f32,
    pub max_run_speed: f32,
    pub run_accel: f32,
    pub march_accel: f32,
    pub march_decrease: f32,
    pub walk_turn_speed: f32,
    pub wait_turn_speed: f32,
    pub u_turn_speed: f32,
    pub body_height: f32,
}

pub struct TelesaParams {
    pub loaded: u32,
    pub records: u32,
    pub hit_points: f32,
    pub damage_radius: f32,
    pub damage_height: f32,
    pub attack_radius: f32,
    pub attack_height: f32,
    pub body_scale_low: f32,
    pub body_scale_high: f32,
    pub attack_wait: f32,
    pub freeze_wait: f32,
    pub wait_time: f32,
    pub fade_in_time: f32,
    pub appear_time: f32,
    pub fade_out_time: f32,
    pub loop_appear_time: f32,
    pub loop_hide_time: f32,
    pub fly_height_max: f32,
    pub fly_height_min: f32,
    pub fly_amplitude_max: f32,
    pub fly_amplitude_min: f32,
    pub fly_frequency_max: f32,
    pub fly_frequency_min: f32,
    pub gravity_y: f32,
    pub gen_attacker_time: f32,
    pub attack_gravity_y: f32,
    pub power_by_water: f32,
    pub zigzag_cycle: f32,
    pub zigzag_angle: f32,
    pub march_speed_low: f32,
    pub march_speed_high: f32,
    pub turn_speed_low: f32,
    pub turn_speed_high: f32,
    pub search_length: f32,
    pub search_height: f32,
    pub search_angle: f32,
    pub search_aware: f32,
    pub give_up_length: f32,
    pub give_up_height: f32,
}

pub struct KukkuParams {
    pub loaded: u32,
    pub records: u32,
    pub march_speed: f32,
    pub turn_speed: f32,
    pub water_power_y: f32,
    pub shoot_speed: f32,
    pub shoot_interval: i32,
    pub search_range: f32,
    pub habataki_timer: i32,
    pub air_fric: f32,
    pub upper_velocity_y: f32,
    pub drop_speed: f32,
    pub drop_angle_x: f32,
}

impl Clone for KukkuParams {
    fn clone(&self) -> KukkuParams {
        KukkuParams {
            loaded: self.loaded,
            records: self.records,
            march_speed: self.march_speed,
            turn_speed: self.turn_speed,
            water_power_y: self.water_power_y,
            shoot_speed: self.shoot_speed,
            shoot_interval: self.shoot_interval,
            search_range: self.search_range,
            habataki_timer: self.habataki_timer,
            air_fric: self.air_fric,
            upper_velocity_y: self.upper_velocity_y,
            drop_speed: self.drop_speed,
            drop_angle_x: self.drop_angle_x,
        }
    }
}
impl Copy for KukkuParams {}

pub struct GessoParams {
    pub loaded: u32,
    pub records: u32,
    pub hit_points: f32,
    pub instance_num: f32,
    pub active_enemy_num: f32,
    pub search_length: f32,
    pub search_height: f32,
    pub search_aware: f32,
    pub search_angle: f32,
    pub give_up_length: f32,
    pub give_up_height: f32,
    pub attack_wait: f32,
    pub freeze_wait: f32,
    pub damage_radius: f32,
    pub damage_height: f32,
    pub attack_radius: f32,
    pub attack_height: f32,
    pub wait_time: f32,
    pub march_speed_low: f32,
    pub march_speed_high: f32,
    pub turn_speed_low: f32,
    pub turn_speed_high: f32,
    pub body_scale_low: f32,
    pub body_scale_high: f32,
    pub search_length_on_obj: f32,
    pub search_angle_on_obj: f32,
    pub search_aware_on_obj: f32,
    pub pollution_length: f32,
    pub pollution_interval: f32,
    pub pollute_obj_gravity: f32,
    pub pollute_obj_speed: f32,
    pub pollute_obj_linear_speed: f32,
    pub pollute_obj_linear_gravity: f32,
    pub drop_gravity_y: f32,
    pub body_ang_max: f32,
    pub pollute_model_scale: f32,
    pub turn_length: f32,
    pub hit_water_spxz: f32,
    pub hit_water_spy: f32,
}

impl Clone for GessoParams {
    fn clone(&self) -> GessoParams {
        GessoParams {
            loaded: self.loaded,
            records: self.records,
            hit_points: self.hit_points,
            instance_num: self.instance_num,
            active_enemy_num: self.active_enemy_num,
            search_length: self.search_length,
            search_height: self.search_height,
            search_aware: self.search_aware,
            search_angle: self.search_angle,
            give_up_length: self.give_up_length,
            give_up_height: self.give_up_height,
            attack_wait: self.attack_wait,
            freeze_wait: self.freeze_wait,
            damage_radius: self.damage_radius,
            damage_height: self.damage_height,
            attack_radius: self.attack_radius,
            attack_height: self.attack_height,
            wait_time: self.wait_time,
            march_speed_low: self.march_speed_low,
            march_speed_high: self.march_speed_high,
            turn_speed_low: self.turn_speed_low,
            turn_speed_high: self.turn_speed_high,
            body_scale_low: self.body_scale_low,
            body_scale_high: self.body_scale_high,
            search_length_on_obj: self.search_length_on_obj,
            search_angle_on_obj: self.search_angle_on_obj,
            search_aware_on_obj: self.search_aware_on_obj,
            pollution_length: self.pollution_length,
            pollution_interval: self.pollution_interval,
            pollute_obj_gravity: self.pollute_obj_gravity,
            pollute_obj_speed: self.pollute_obj_speed,
            pollute_obj_linear_speed: self.pollute_obj_linear_speed,
            pollute_obj_linear_gravity: self.pollute_obj_linear_gravity,
            drop_gravity_y: self.drop_gravity_y,
            body_ang_max: self.body_ang_max,
            pollute_model_scale: self.pollute_model_scale,
            turn_length: self.turn_length,
            hit_water_spxz: self.hit_water_spxz,
            hit_water_spy: self.hit_water_spy,
        }
    }
}
impl Copy for GessoParams {}

pub struct PakkunParams {
    pub loaded: u32,
    pub records: u32,
    pub head_height: f32,
    pub body_radius: f32,
    pub wall_radius: f32,
    pub clip_radius: f32,
    pub far_clip: f32,
    pub hit_points: f32,
    pub instance_num: f32,
    pub active_enemy_num: f32,
    pub jump_force: f32,
    pub search_length: f32,
    pub search_height: f32,
    pub search_aware: f32,
    pub search_angle: f32,
    pub give_up_length: f32,
    pub give_up_height: f32,
    pub attack_wait: f32,
    pub freeze_wait: f32,
    pub damage_radius: f32,
    pub damage_height: f32,
    pub attack_radius: f32,
    pub attack_height: f32,
    pub turn_speed_low: f32,
    pub turn_speed_high: f32,
    pub body_scale_low: f32,
    pub body_scale_high: f32,
    pub gen_item_rate: f32,
    pub gen_egg_rate: f32,
    pub pollute_range: f32,
    pub wait_time: f32,
    pub pollute_r_min: f32,
    pub pollute_r_max: f32,
    pub pollute_cycle: f32,
    pub stamp_range: f32,
    pub pollute_interval: f32,
    pub change_time: f32,
    pub ready_time: f32,
    pub shoot_range: f32,
    pub seed_gravity_s: f32,
    pub seed_speed_s: f32,
    pub seed_gravity_c: f32,
    pub seed_speed_c: f32,
    pub mario_circle: f32,
    pub limit_move: f32,
    pub move_dist: f32,
    pub generate_seed_time: f32,
    pub generate_seed_dist: f32,
    pub damage_hide_time: f32,
}

impl Clone for PakkunParams {
    fn clone(&self) -> PakkunParams {
        PakkunParams {
            loaded: self.loaded,
            records: self.records,
            head_height: self.head_height,
            body_radius: self.body_radius,
            wall_radius: self.wall_radius,
            clip_radius: self.clip_radius,
            far_clip: self.far_clip,
            hit_points: self.hit_points,
            instance_num: self.instance_num,
            active_enemy_num: self.active_enemy_num,
            jump_force: self.jump_force,
            search_length: self.search_length,
            search_height: self.search_height,
            search_aware: self.search_aware,
            search_angle: self.search_angle,
            give_up_length: self.give_up_length,
            give_up_height: self.give_up_height,
            attack_wait: self.attack_wait,
            freeze_wait: self.freeze_wait,
            damage_radius: self.damage_radius,
            damage_height: self.damage_height,
            attack_radius: self.attack_radius,
            attack_height: self.attack_height,
            turn_speed_low: self.turn_speed_low,
            turn_speed_high: self.turn_speed_high,
            body_scale_low: self.body_scale_low,
            body_scale_high: self.body_scale_high,
            gen_item_rate: self.gen_item_rate,
            gen_egg_rate: self.gen_egg_rate,
            pollute_range: self.pollute_range,
            wait_time: self.wait_time,
            pollute_r_min: self.pollute_r_min,
            pollute_r_max: self.pollute_r_max,
            pollute_cycle: self.pollute_cycle,
            stamp_range: self.stamp_range,
            pollute_interval: self.pollute_interval,
            change_time: self.change_time,
            ready_time: self.ready_time,
            shoot_range: self.shoot_range,
            seed_gravity_s: self.seed_gravity_s,
            seed_speed_s: self.seed_speed_s,
            seed_gravity_c: self.seed_gravity_c,
            seed_speed_c: self.seed_speed_c,
            mario_circle: self.mario_circle,
            limit_move: self.limit_move,
            move_dist: self.move_dist,
            generate_seed_time: self.generate_seed_time,
            generate_seed_dist: self.generate_seed_dist,
            damage_hide_time: self.damage_hide_time,
        }
    }
}
impl Copy for PakkunParams {}

pub struct HamuKuriParams {
    pub loaded: u32,
    pub records: u32,
    pub search_actor_timer: i32,
    pub can_search_dist: f32,
    pub trample_bonus_num: i32,
    pub crash_bonus_num: i32,
    pub serial_crash_frame: i32,
}

impl Clone for HamuKuriParams {
    fn clone(&self) -> HamuKuriParams {
        HamuKuriParams {
            loaded: self.loaded,
            records: self.records,
            search_actor_timer: self.search_actor_timer,
            can_search_dist: self.can_search_dist,
            trample_bonus_num: self.trample_bonus_num,
            crash_bonus_num: self.crash_bonus_num,
            serial_crash_frame: self.serial_crash_frame,
        }
    }
}
impl Copy for HamuKuriParams {}

impl Clone for PlayerParams {
    fn clone(&self) -> PlayerParams {
        PlayerParams {
            loaded: self.loaded,
            records: self.records,
            hp_max: self.hp_max,
            running_max: self.running_max,
            dash_max: self.dash_max,
            dash_acc: self.dash_acc,
            dash_brake: self.dash_brake,
            invincible_time: self.invincible_time,
            damage_radius: self.damage_radius,
            gravity: self.gravity,
            spin_gravity: self.spin_gravity,
            jumping_max: self.jumping_max,
            jump_speed_brake: self.jump_speed_brake,
            jump_accel_control: self.jump_accel_control,
            jump_slide_control: self.jump_slide_control,
            turn_jump_force: self.turn_jump_force,
            broad_jump_force: self.broad_jump_force,
            broad_jump_force_y: self.broad_jump_force_y,
            sec_jump_force: self.sec_jump_force,
            ultra_jump_force: self.ultra_jump_force,
            max_speed: self.max_speed,
            vel_minus_brake: self.vel_minus_brake,
            add_base: self.add_base,
            add_vel_div: self.add_vel_div,
            dec_brake: self.dec_brake,
            dash_rot_sp: self.dash_rot_sp,
            analog_zero: self.analog_zero,
            analog_mid: self.analog_mid,
            analog_max: self.analog_max,
            analog_mid_level: self.analog_mid_level,
            length_mult_times: self.length_mult_times,
            length_mult: self.length_mult,
            hover_rot_sp: self.hover_rot_sp,
            hover_accel: self.hover_accel,
            hover_brake: self.hover_brake,
            rocket_height: self.rocket_height,
            hhover_height: self.hhover_height,
            nozzle_angle_y_speed: self.nozzle_angle_y_speed,
            nozzle_angle_y_brake: self.nozzle_angle_y_brake,
            hover_smooth: self.hover_smooth,
            spray_amount_max: self.spray_amount_max,
            spray_hit_radius: self.spray_hit_radius,
            hover_amount_max: self.hover_amount_max,
            rocket_amount_max: self.rocket_amount_max,
            spray_damage_loss: self.spray_damage_loss,
            rocket_damage_loss: self.rocket_damage_loss,
            hover_trigger_dec: self.hover_trigger_dec,
            hover_trigger_max: self.hover_trigger_max,
            hover_trigger_time: self.hover_trigger_time,
            rocket_trigger_dec: self.rocket_trigger_dec,
            rocket_trigger_max: self.rocket_trigger_max,
            rocket_trigger_time: self.rocket_trigger_time,
            motor_return: self.motor_return,
            motor_trample: self.motor_trample,
            motor_hip_drop: self.motor_hip_drop,
            motor_wall: self.motor_wall,
        }
    }
}
impl Copy for PlayerParams {}

pub struct SlipProfile {
    pub loaded: u32,
    pub records: u32,
    pub slip_accel: f32,
    pub slip_friction: f32,
    pub slope_accel_up: f32,
    pub slope_accel_down: f32,
    pub slide_accel_up: f32,
    pub slide_accel_down: f32,
    pub slide_stop_normal: f32,
    pub slide_stop_catch: f32,
    pub jump_enable: u32,
    pub miss_jump: u32,
    pub slide_angle_y_sp: u32,
    pub stick_slide_mult: f32,
    pub slip_anm_time: u32,
    pub slip_anm_speed: u32,
}
impl Clone for SlipProfile {
    fn clone(&self) -> SlipProfile {
        SlipProfile {
            loaded: self.loaded,
            records: self.records,
            slip_accel: self.slip_accel,
            slip_friction: self.slip_friction,
            slope_accel_up: self.slope_accel_up,
            slope_accel_down: self.slope_accel_down,
            slide_accel_up: self.slide_accel_up,
            slide_accel_down: self.slide_accel_down,
            slide_stop_normal: self.slide_stop_normal,
            slide_stop_catch: self.slide_stop_catch,
            jump_enable: self.jump_enable,
            miss_jump: self.miss_jump,
            slide_angle_y_sp: self.slide_angle_y_sp,
            stick_slide_mult: self.stick_slide_mult,
            slip_anm_time: self.slip_anm_time,
            slip_anm_speed: self.slip_anm_speed,
        }
    }
}
impl Copy for SlipProfile {}

pub struct SlipParams {
    pub loaded: u32,
    pub records: u32,
    pub slip_start: f32,
    pub force_slip_angle: f32,
    pub was_on_water_slip: f32,
    pub normal: SlipProfile,
    pub oil: SlipProfile,
    pub all: SlipProfile,
    pub slider: SlipProfile,
    pub water_ground: SlipProfile,
    pub water_slope: SlipProfile,
    pub yoshi: SlipProfile,
    pub steep: SlipProfile,
}
impl Clone for SlipParams {
    fn clone(&self) -> SlipParams {
        SlipParams {
            loaded: self.loaded,
            records: self.records,
            slip_start: self.slip_start,
            force_slip_angle: self.force_slip_angle,
            was_on_water_slip: self.was_on_water_slip,
            normal: self.normal.clone(),
            oil: self.oil.clone(),
            all: self.all.clone(),
            slider: self.slider.clone(),
            water_ground: self.water_ground.clone(),
            water_slope: self.water_slope.clone(),
            yoshi: self.yoshi.clone(),
            steep: self.steep.clone(),
        }
    }
}
impl Copy for SlipParams {}

pub fn player_defaults() -> PlayerParams {
    PlayerParams {
        loaded: 0u32,
        records: 0u32,
        hp_max: 8.0f32,
        running_max: 80.0f32,
        dash_max: 80.0f32,
        dash_acc: 0.5f32,
        dash_brake: 0.1f32,
        invincible_time: 300.0f32,
        damage_radius: 42.0f32,
        gravity: 1.0f32,
        spin_gravity: 0.35f32,
        jumping_max: 80.0f32,
        jump_speed_brake: 0.999f32,
        jump_accel_control: 0.008f32,
        jump_slide_control: 0.3f32,
        turn_jump_force: 70.0f32,
        broad_jump_force: 60.0f32,
        broad_jump_force_y: 70.0f32,
        sec_jump_force: 52.0f32,
        ultra_jump_force: 75.0f32,
        max_speed: 32.0f32,
        vel_minus_brake: 1.1f32,
        add_base: 1.1f32,
        add_vel_div: 0.0232558139f32,
        dec_brake: 5.0f32,
        dash_rot_sp: 60.0f32,
        analog_zero: 10.0f32,
        analog_mid: 60.0f32,
        analog_max: 150.0f32,
        analog_mid_level: 0.5f32,
        length_mult_times: 2.0f32,
        length_mult: 0.78f32,
        hover_rot_sp: 200.0f32,
        hover_accel: 0.02f32,
        hover_brake: 0.985f32,
        rocket_height: 100.0f32,
        hhover_height: 230.0f32,
        nozzle_angle_y_speed: 100.0f32,
        nozzle_angle_y_brake: 0.99f32,
        hover_smooth: 0.03f32,
        spray_amount_max: 10000.0f32,
        spray_hit_radius: 80.0f32,
        hover_amount_max: 10000.0f32,
        rocket_amount_max: 2100.0f32,
        spray_damage_loss: 250.0f32,
        rocket_damage_loss: 250.0f32,
        hover_trigger_dec: 0.0f32,
        hover_trigger_max: 1.0f32,
        hover_trigger_time: 360u32,
        rocket_trigger_dec: 105.0f32,
        rocket_trigger_max: 8000.0f32,
        rocket_trigger_time: 5u32,
        motor_return: 25u32,
        motor_trample: 8u32,
        motor_hip_drop: 15u32,
        motor_wall: 6u32,
    }
}

impl Clone for CameraParams {
    fn clone(&self) -> CameraParams {
        CameraParams {
            loaded: self.loaded,
            records: self.records,
            fovy: self.fovy,
            near_clip: self.near_clip,
            dist_min: self.dist_min,
            dist_max: self.dist_max,
            cushion_min: self.cushion_min,
            cushion_max: self.cushion_max,
            at_offset_y: self.at_offset_y,
            offset_look_xz: self.offset_look_xz,
            offset_angle_x: self.offset_angle_x,
            offset_angle_y: self.offset_angle_y,
            x_angle_min: self.x_angle_min,
            x_angle_max: self.x_angle_max,
            x_rot_start: self.x_rot_start,
            x_rot_ratio_at_offset_y: self.x_rot_ratio_at_offset_y,
            pos_chase_rate_xz: self.pos_chase_rate_xz,
            pos_chase_rate_y: self.pos_chase_rate_y,
            at_chase_rate_xz: self.at_chase_rate_xz,
            at_chase_rate_y: self.at_chase_rate_y,
            min_cushion_xz: self.min_cushion_xz,
            wall_check_radius: self.wall_check_radius,
            hold_dist_chase: self.hold_dist_chase,
        }
    }
}
impl Copy for CameraParams {}

pub fn camera_defaults() -> CameraParams {
    CameraParams {
        loaded: 0u32,
        records: 0u32,
        fovy: 60.0f32,
        near_clip: 10.0f32,
        dist_min: 200.0f32,
        dist_max: 200.0f32,
        cushion_min: 200.0f32,
        cushion_max: 600.0f32,
        at_offset_y: 150.0f32,
        offset_look_xz: -72.0215f32,
        offset_angle_x: 2306.0f32,
        offset_angle_y: -489.0f32,
        x_angle_min: -12800.0f32,
        x_angle_max: 10000.0f32,
        x_rot_start: 0.0f32,
        x_rot_ratio_at_offset_y: 0.0f32,
        pos_chase_rate_xz: 0.1f32,
        pos_chase_rate_y: 0.08f32,
        at_chase_rate_xz: 0.1f32,
        at_chase_rate_y: 0.08f32,
        min_cushion_xz: 300.0f32,
        wall_check_radius: 150.0f32,
        hold_dist_chase: 0.02f32,
    }
}

impl Clone for TelesaParams {
    fn clone(&self) -> TelesaParams {
        TelesaParams {
            loaded: self.loaded,
            records: self.records,
            hit_points: self.hit_points,
            damage_radius: self.damage_radius,
            damage_height: self.damage_height,
            attack_radius: self.attack_radius,
            attack_height: self.attack_height,
            body_scale_low: self.body_scale_low,
            body_scale_high: self.body_scale_high,
            attack_wait: self.attack_wait,
            freeze_wait: self.freeze_wait,
            wait_time: self.wait_time,
            fade_in_time: self.fade_in_time,
            appear_time: self.appear_time,
            fade_out_time: self.fade_out_time,
            loop_appear_time: self.loop_appear_time,
            loop_hide_time: self.loop_hide_time,
            fly_height_max: self.fly_height_max,
            fly_height_min: self.fly_height_min,
            fly_amplitude_max: self.fly_amplitude_max,
            fly_amplitude_min: self.fly_amplitude_min,
            fly_frequency_max: self.fly_frequency_max,
            fly_frequency_min: self.fly_frequency_min,
            gravity_y: self.gravity_y,
            gen_attacker_time: self.gen_attacker_time,
            attack_gravity_y: self.attack_gravity_y,
            power_by_water: self.power_by_water,
            zigzag_cycle: self.zigzag_cycle,
            zigzag_angle: self.zigzag_angle,
            march_speed_low: self.march_speed_low,
            march_speed_high: self.march_speed_high,
            turn_speed_low: self.turn_speed_low,
            turn_speed_high: self.turn_speed_high,
            search_length: self.search_length,
            search_height: self.search_height,
            search_angle: self.search_angle,
            search_aware: self.search_aware,
            give_up_length: self.give_up_length,
            give_up_height: self.give_up_height,
        }
    }
}
impl Copy for TelesaParams {}

pub fn telesa_defaults() -> TelesaParams {
    TelesaParams {
        loaded: 0u32,
        records: 0u32,
        hit_points: 1.0f32,
        damage_radius: 80.0f32,
        damage_height: 60.0f32,
        attack_radius: 80.0f32,
        attack_height: 80.0f32,
        body_scale_low: 1.0f32,
        body_scale_high: 1.0f32,
        attack_wait: 120.0f32,
        freeze_wait: 300.0f32,
        wait_time: 100.0f32,
        fade_in_time: 60.0f32,
        appear_time: 60.0f32,
        fade_out_time: 60.0f32,
        loop_appear_time: 100.0f32,
        loop_hide_time: 100.0f32,
        fly_height_max: 200.0f32,
        fly_height_min: 100.0f32,
        fly_amplitude_max: 100.0f32,
        fly_amplitude_min: 100.0f32,
        fly_frequency_max: 200.0f32,
        fly_frequency_min: 100.0f32,
        gravity_y: 0.1f32,
        gen_attacker_time: 500.0f32,
        attack_gravity_y: 0.01f32,
        power_by_water: 40.0f32,
        zigzag_cycle: 1000.0f32,
        zigzag_angle: 30.0f32,
        march_speed_low: 0.8f32,
        march_speed_high: 1.5f32,
        turn_speed_low: 3.0f32,
        turn_speed_high: 5.0f32,
        search_length: 800.0f32,
        search_height: 600.0f32,
        search_angle: 90.0f32,
        search_aware: 400.0f32,
        give_up_length: 2000.0f32,
        give_up_height: 650.0f32,
    }
}

pub fn keycode(name: &[u8]) -> u16 {
    let mut result: u16 = 0u16;
    let mut index: usize = 0usize;
    while index < name.len() {
        result = result.wrapping_mul(3u16).wrapping_add(name[index] as u16);
        index += 1usize;
    }
    result
}

pub fn parse(data: &[u8]) -> PrmFile {
    let mut result = PrmFile { loaded: 0u32, count: 0u32, entries: Vec::new() };
    if data.len() < 4usize { return result; }
    let declared = crate::bytes::be32(data, 0usize);
    if declared == 0u64 || declared > 4096u64 { return result; }
    let expected = declared as usize;
    let mut pos: usize = 4usize;
    let mut index: usize = 0usize;
    while index < expected {
        if pos + 8usize > data.len() { break; }
        let entry_key = crate::bytes::be16(data, pos) as u16;
        let field_name_len = crate::bytes::be16(data, pos + 2usize) as usize;
        pos = pos + 4usize;
        if field_name_len == 0usize || field_name_len > 64usize || pos + field_name_len + 4usize > data.len() { break; }
        let name = &data[pos..pos + field_name_len];
        pos = pos + field_name_len;
        let payload = crate::bytes::be32(data, pos) as usize;
        pos = pos + 4usize;
        if payload == 1usize || payload == 2usize || payload == 4usize || payload == 12usize {
            if payload > data.len() - pos { break; }
            let packed: u32 = if payload == 1usize {
                data[pos] as u32
            } else if payload == 2usize {
                crate::bytes::be16(data, pos) as u32
            } else {
                crate::bytes::be32(data, pos) as u32
            };
            if entry_key == keycode(name) {
                { let __push_value = PrmEntry { key: entry_key, size: payload as u32, value: packed }; let __push_at = result.entries.len(); result.entries.resize(__push_at + 1usize, __push_value.clone()); result.entries[__push_at] = __push_value; };
            }
        } else if payload > data.len() - pos {
            break;
        }
        pos = pos + payload;
        index += 1usize;
    }
    // Retail PRM files are record-counted; trailing padding or unrelated bytes
    // after the declared records do not invalidate the parsed parameters.
    if index == expected && pos <= data.len() {
        result.loaded = 1u32;
        result.count = index as u32;
    } else {
        result.entries.clear();
    }
    result
}

fn copy_raw_record(source: &PrmRawRecord) -> PrmRawRecord {
    PrmRawRecord {
        key: source.key,
        name: source.name.to_vec(),
        size: source.size,
        value: source.value,
        payload: source.payload.to_vec(),
    }
}

fn raw_records(data: &[u8]) -> Vec<PrmRawRecord> {
    let mut records: Vec<PrmRawRecord> = Vec::new();
    if data.len() < 4usize { return records; }
    let declared = crate::bytes::be32(data, 0usize);
    if declared == 0u64 || declared > 4096u64 { return records; }
    let expected = declared as usize;
    let mut cursor: usize = 4usize;
    let mut seen: usize = 0usize;
    while seen < expected {
        if cursor + 4usize > data.len() { break; }
        let record_key = crate::bytes::be16(data, cursor) as u16;
        let name_length = crate::bytes::be16(data, cursor + 2usize) as usize;
        cursor = cursor + 4usize;
        if name_length == 0usize || name_length > 64usize || cursor + name_length + 4usize > data.len() { break; }
        let record_name = data[cursor..cursor + name_length].to_vec();
        cursor = cursor + name_length;
        let payload_size = crate::bytes::be32(data, cursor) as usize;
        cursor = cursor + 4usize;
        if payload_size > data.len() - cursor { break; }
        let supported = payload_size == 1usize || payload_size == 2usize
            || payload_size == 4usize || payload_size == 12usize;
        if supported {
            let raw_payload = data[cursor..cursor + payload_size].to_vec();
            let packed: u32 = if payload_size == 1usize {
                raw_payload[0] as u32
            } else if payload_size == 2usize {
                crate::bytes::be16(&raw_payload, 0usize) as u32
            } else {
                crate::bytes::be32(&raw_payload, 0usize) as u32
            };
            if record_key == keycode(&record_name) {
                { let __push_value = PrmRawRecord {
                    key: record_key,
                    name: record_name,
                    size: payload_size as u32,
                    value: packed,
                    payload: raw_payload,
                }; let __push_at = records.len(); records.resize(__push_at + 1usize, __push_value.clone()); records[__push_at] = __push_value; };
            }
        }
        cursor = cursor + payload_size;
        seen += 1usize;
    }
    if seen == expected { records } else { Vec::new() }
}

fn put_be16(output: &mut [u8], at: usize, value: u16) {
    output[at] = (value >> 8) as u8;
    output[at + 1usize] = value as u8;
}

fn put_be32(output: &mut [u8], at: usize, value: u32) {
    output[at] = (value >> 24) as u8;
    output[at + 1usize] = (value >> 16) as u8;
    output[at + 2usize] = (value >> 8) as u8;
    output[at + 3usize] = value as u8;
}

fn serialize_records(records: &[PrmRawRecord]) -> Vec<u8> {
    let mut total: usize = 4usize;
    let mut record_index: usize = 0usize;
    while record_index < records.len() {
        total = total + 8usize + records[record_index].name.len() + records[record_index].payload.len();
        record_index += 1usize;
    }
    let mut output: Vec<u8> = Vec::new();
    output.resize(total, 0u8);
    put_be32(&mut output, 0usize, records.len() as u32);
    let mut at: usize = 4usize;
    record_index = 0usize;
    while record_index < records.len() {
        let record = &records[record_index];
        put_be16(&mut output, at, record.key);
        at = at + 2usize;
        put_be16(&mut output, at, record.name.len() as u16);
        at = at + 2usize;
        let mut name_index: usize = 0usize;
        while name_index < record.name.len() {
            output[at] = record.name[name_index];
            at = at + 1usize;
            name_index += 1usize;
        }
        put_be32(&mut output, at, record.size);
        at = at + 4usize;
        let mut payload_index: usize = 0usize;
        while payload_index < record.payload.len() {
            output[at] = record.payload[payload_index];
            at = at + 1usize;
            payload_index += 1usize;
        }
        record_index += 1usize;
    }
    output
}

pub fn merge_data(base: &[u8], overlay: &[u8]) -> Vec<u8> {
    let mut merged = raw_records(base);
    if merged.len() == 0usize { return overlay.to_vec(); }
    let overrides = raw_records(overlay);
    let mut override_index: usize = 0usize;
    while override_index < overrides.len() {
        let mut replaced = false;
        let mut record_index: usize = 0usize;
        while record_index < merged.len() {
            if merged[record_index].key == overrides[override_index].key {
                merged[record_index] = copy_raw_record(&overrides[override_index]);
                replaced = true;
                break;
            }
            record_index += 1usize;
        }
        if !replaced {
            { let __push_value = copy_raw_record(&overrides[override_index]); let __push_at = merged.len(); merged.resize(__push_at + 1usize, __push_value.clone()); merged[__push_at] = __push_value; };
        }
        override_index += 1usize;
    }
    serialize_records(&merged)
}

fn find_entry(entries: &[PrmEntry], name: &[u8], size: u32) -> Option<u32> {
    let wanted = keycode(name);
    let mut index: usize = 0usize;
    while index < entries.len() {
        if entries[index].key == wanted && entries[index].size == size {
            return Some(entries[index].value);
        }
        index += 1usize;
    }
    None
}

fn int_param(entries: &[PrmEntry], name: &[u8], fallback: f32) -> f32 {
    match find_entry(entries, name, 4u32) {
        Some(value) => (value as i32) as f32,
        None => fallback,
    }
}

fn float_param(entries: &[PrmEntry], name: &[u8], fallback: f32) -> f32 {
    match find_entry(entries, name, 4u32) {
        Some(value) => f32::from_bits(value),
        None => fallback,
    }
}

fn byte_param(entries: &[PrmEntry], name: &[u8], fallback: f32) -> f32 {
    match find_entry(entries, name, 1u32) {
        Some(value) => value as f32,
        None => fallback,
    }
}

fn short_param(entries: &[PrmEntry], name: &[u8], fallback: f32) -> f32 {
    match find_entry(entries, name, 2u32) {
        Some(value) => value as f32,
        None => fallback,
    }
}

fn signed_short_param(entries: &[PrmEntry], name: &[u8], fallback: f32) -> f32 {
    match find_entry(entries, name, 2u32) {
        Some(value) => (value as i16) as f32,
        None => fallback,
    }
}

pub fn slip_profile_default() -> SlipProfile {
    SlipProfile {
        loaded: 0u32,
        records: 0u32,
        slip_accel: 0.0f32,
        slip_friction: 1.0f32,
        slope_accel_up: 0.0f32,
        slope_accel_down: 0.0f32,
        slide_accel_up: 0.0f32,
        slide_accel_down: 0.0f32,
        slide_stop_normal: 1.0f32,
        slide_stop_catch: 1.0f32,
        jump_enable: 1u32,
        miss_jump: 0u32,
        slide_angle_y_sp: 100u32,
        stick_slide_mult: 0.0f32,
        slip_anm_time: 0u32,
        slip_anm_speed: 0u32,
    }
}

pub fn slip_defaults() -> SlipParams {
    SlipParams {
        loaded: 0u32,
        records: 0u32,
        slip_start: 0.4f32,
        force_slip_angle: 0.4f32,
        was_on_water_slip: 0.985f32,
        normal: slip_profile_default(),
        oil: slip_profile_default(),
        all: slip_profile_default(),
        slider: slip_profile_default(),
        water_ground: slip_profile_default(),
        water_slope: slip_profile_default(),
        yoshi: slip_profile_default(),
        steep: slip_profile_default(),
    }
}

fn read_slip_profile(entries: &[PrmEntry], out: &mut SlipProfile) {
    out.slip_accel = float_param(entries, b"mSlipAccele", out.slip_accel);
    out.slip_friction = float_param(entries, b"mSlipFriction", out.slip_friction);
    out.slope_accel_up = float_param(entries, b"mSlopeAcceleUp", out.slope_accel_up);
    out.slope_accel_down = float_param(entries, b"mSlopeAcceleDown", out.slope_accel_down);
    out.slide_accel_up = float_param(entries, b"mSlideAcceleUp", out.slide_accel_up);
    out.slide_accel_down = float_param(entries, b"mSlideAcceleDown", out.slide_accel_down);
    out.slide_stop_normal = float_param(entries, b"mSlideStopNormal", out.slide_stop_normal);
    out.slide_stop_catch = float_param(entries, b"mSlideStopCatch", out.slide_stop_catch);
    out.jump_enable = byte_param(entries, b"mJumpEnable", out.jump_enable as f32) as u32;
    out.miss_jump = byte_param(entries, b"mMissJump", out.miss_jump as f32) as u32;
    out.slide_angle_y_sp = short_param(entries, b"mSlideAngleYSp", out.slide_angle_y_sp as f32) as u32;
    out.stick_slide_mult = float_param(entries, b"mStickSlideMult", out.stick_slide_mult);
    out.slip_anm_time = byte_param(entries, b"mSlipAnmTime", out.slip_anm_time as f32) as u32;
    out.slip_anm_speed = byte_param(entries, b"mSlipAnmSpeed", out.slip_anm_speed as f32) as u32;
}

pub fn slip_profile(data: &[u8]) -> SlipProfile {
    let parsed = parse(data);
    if parsed.loaded == 0u32 {
        return slip_profile_default();
    }
    let mut result = slip_profile_default();
    result.loaded = 1u32;
    result.records = parsed.count;
    read_slip_profile(&parsed.entries, &mut result);
    result
}

pub fn slip_params(
    mario_data: &[u8],
    normal_data: &[u8],
    oil_data: &[u8],
    all_data: &[u8],
    slider_data: &[u8],
    water_ground_data: &[u8],
    water_slope_data: &[u8],
    yoshi_data: &[u8],
    steep_data: &[u8],
) -> SlipParams {
    let mut result = slip_defaults();
    let mario_entries = parse(mario_data);
    if mario_entries.loaded != 0u32 {
        result.loaded = 1u32;
        result.records = mario_entries.count;
        result.slip_start = float_param(&mario_entries.entries, b"mSlipStart", result.slip_start);
        result.force_slip_angle = float_param(&mario_entries.entries, b"mForceSlipAngle", result.force_slip_angle);
        result.was_on_water_slip = float_param(&mario_entries.entries, b"mWasOnWaterSlip", result.was_on_water_slip);
    }
    result.normal = slip_profile(normal_data);
    result.oil = slip_profile(oil_data);
    result.all = slip_profile(all_data);
    result.slider = slip_profile(slider_data);
    result.water_ground = slip_profile(water_ground_data);
    result.water_slope = slip_profile(water_slope_data);
    result.yoshi = slip_profile(yoshi_data);
    result.steep = slip_profile(steep_data);
    result.records = result.records
        + result.normal.records
        + result.oil.records
        + result.all.records
        + result.slider.records
        + result.water_ground.records
        + result.water_slope.records
        + result.yoshi.records
        + result.steep.records;
    result
}

fn read_player_mario(entries: &[PrmEntry], out: &mut PlayerParams) {
    out.hp_max = short_param(entries, b"mHPMax", out.hp_max);
    out.running_max = float_param(entries, b"mRunningMax", out.running_max);
    out.dash_max = float_param(entries, b"mDashMax", out.dash_max);
    out.dash_acc = float_param(entries, b"mDashAcc", out.dash_acc);
    out.dash_brake = float_param(entries, b"mDashBrake", out.dash_brake);
    out.invincible_time = short_param(entries, b"mInvincibleTime", out.invincible_time);
    out.damage_radius = float_param(entries, b"mDamageRadius", out.damage_radius);
}

fn read_player_jump(entries: &[PrmEntry], out: &mut PlayerParams) {
    out.gravity = float_param(entries, b"mGravity", out.gravity);
    out.spin_gravity = float_param(entries, b"mSpinJumpGravity", out.spin_gravity);
    out.jumping_max = float_param(entries, b"mJumpingMax", out.jumping_max);
    out.jump_speed_brake = float_param(entries, b"mJumpSpeedBrake", out.jump_speed_brake);
    out.jump_accel_control = float_param(entries, b"mJumpAccelControl", out.jump_accel_control);
    out.jump_slide_control = float_param(entries, b"mJumpSlideControl", out.jump_slide_control);
    out.turn_jump_force = float_param(entries, b"mTurnJumpForce", out.turn_jump_force);
    out.broad_jump_force = float_param(entries, b"mBroadJumpForce", out.broad_jump_force);
    out.broad_jump_force_y = float_param(entries, b"mBroadJumpForceY", out.broad_jump_force_y);
    out.sec_jump_force = float_param(entries, b"mSecJumpForce", out.sec_jump_force);
    out.ultra_jump_force = float_param(entries, b"mUltraJumpForce", out.ultra_jump_force);
}

fn read_player_run(entries: &[PrmEntry], out: &mut PlayerParams) {
    out.max_speed = float_param(entries, b"mMaxSpeed", out.max_speed);
    out.vel_minus_brake = float_param(entries, b"mVelMinusBrake", out.vel_minus_brake);
    out.add_base = float_param(entries, b"mAddBase", out.add_base);
    out.add_vel_div = float_param(entries, b"mAddVelDiv", out.add_vel_div);
    out.dec_brake = float_param(entries, b"mDecBrake", out.dec_brake);
    out.dash_rot_sp = short_param(entries, b"mDashRotSp", out.dash_rot_sp);
}

fn read_player_controller(entries: &[PrmEntry], out: &mut PlayerParams) {
    out.analog_zero = byte_param(entries, b"mAnalogLRToZeroVal", out.analog_zero);
    out.analog_mid = byte_param(entries, b"mAnalogLRToMiddleVal", out.analog_mid);
    out.analog_max = byte_param(entries, b"mAnalogLRToMaxVal", out.analog_max);
    out.analog_mid_level = float_param(entries, b"mAnalogLRMiddleLevel", out.analog_mid_level);
    out.length_mult_times = short_param(entries, b"mLengthMultTimes", out.length_mult_times);
    out.length_mult = float_param(entries, b"mLengthMult", out.length_mult);
}

fn read_player_motor(entries: &[PrmEntry], out: &mut PlayerParams) {
    out.motor_return = short_param(entries, b"mMotorReturn", out.motor_return as f32) as u32;
    out.motor_trample = short_param(entries, b"mMotorTrample", out.motor_trample as f32) as u32;
    out.motor_hip_drop = short_param(entries, b"mMotorHipDrop", out.motor_hip_drop as f32) as u32;
    out.motor_wall = short_param(entries, b"mMotorWall", out.motor_wall as f32) as u32;
}

fn read_player_hover(entries: &[PrmEntry], out: &mut PlayerParams) {
    out.hover_rot_sp = short_param(entries, b"mRotSp", out.hover_rot_sp);
    out.hover_accel = float_param(entries, b"mAccelRate", out.hover_accel);
    out.hover_brake = float_param(entries, b"mBrake", out.hover_brake);
}

fn read_player_watergun(entries: &[PrmEntry], out: &mut PlayerParams) {
    out.rocket_height = float_param(entries, b"mRocketHeight", out.rocket_height);
    out.hhover_height = float_param(entries, b"mHHoverHeight", out.hhover_height);
    out.nozzle_angle_y_speed = float_param(entries, b"mNozzleAngleYSpeed", out.nozzle_angle_y_speed);
    out.nozzle_angle_y_brake = float_param(entries, b"mNozzleAngleYBrake", out.nozzle_angle_y_brake);
    out.hover_smooth = float_param(entries, b"mHoverSmooth", out.hover_smooth);
}

fn read_player_nozzle(entries: &[PrmEntry], slot: u32, out: &mut PlayerParams) {
    if slot == 0u32 {
        out.spray_amount_max = int_param(entries, b"mAmountMax", out.spray_amount_max);
        out.spray_hit_radius = float_param(entries, b"mHitRadius", out.spray_hit_radius);
        out.spray_damage_loss = int_param(entries, b"mDamageLoss", out.spray_damage_loss);
    } else if slot == 1u32 {
        out.hover_amount_max = int_param(entries, b"mAmountMax", out.hover_amount_max);
        out.hover_trigger_dec = float_param(entries, b"mInsidePressureDec", out.hover_trigger_dec);
        out.hover_trigger_max = float_param(entries, b"mInsidePressureMax", out.hover_trigger_max);
        out.hover_trigger_time =
            short_param(entries, b"mTriggerTime", out.hover_trigger_time as f32) as u32;
    } else if slot == 2u32 {
        out.rocket_amount_max = int_param(entries, b"mAmountMax", out.rocket_amount_max);
        out.rocket_damage_loss = int_param(entries, b"mDamageLoss", out.rocket_damage_loss);
        out.rocket_trigger_dec = float_param(entries, b"mInsidePressureDec", out.rocket_trigger_dec);
        out.rocket_trigger_max = float_param(entries, b"mInsidePressureMax", out.rocket_trigger_max);
        out.rocket_trigger_time =
            short_param(entries, b"mTriggerTime", out.rocket_trigger_time as f32) as u32;
    }
}

fn read_camera_normal(entries: &[PrmEntry], out: &mut CameraParams) {
    out.x_rot_start = float_param(entries, b"mXRotStart", out.x_rot_start);
    out.min_cushion_xz = float_param(entries, b"mSLMinCushionXZ", out.min_cushion_xz);
    out.wall_check_radius = float_param(entries, b"mSLWallCheckRadius", out.wall_check_radius);
    out.hold_dist_chase = float_param(entries, b"mSLHoldDistChase", out.hold_dist_chase);
}

fn read_camera_kindlnormal(entries: &[PrmEntry], out: &mut CameraParams) {
    out.fovy = float_param(entries, b"mSLFovy", out.fovy);
    out.near_clip = float_param(entries, b"mSLNearClip", out.near_clip);
    out.dist_min = float_param(entries, b"mSLDistMin", out.dist_min);
    out.dist_max = float_param(entries, b"mSLDistMax", out.dist_max);
    out.cushion_min = float_param(entries, b"mSLCushionMin", out.cushion_min);
    out.cushion_max = float_param(entries, b"mSLCushionMax", out.cushion_max);
    out.at_offset_y = float_param(entries, b"mSLAtOffsetY", out.at_offset_y);
    out.offset_look_xz = float_param(entries, b"mSLOffsetLookatXZ", out.offset_look_xz);
    out.offset_angle_x = signed_short_param(entries, b"mSLOffsetAngleX", out.offset_angle_x);
    out.offset_angle_y = signed_short_param(entries, b"mSLOffsetAngleY", out.offset_angle_y);
    out.x_angle_min = signed_short_param(entries, b"mSLXAngleMin", out.x_angle_min);
    out.x_angle_max = signed_short_param(entries, b"mSLXAngleMax", out.x_angle_max);
    out.x_rot_ratio_at_offset_y = float_param(entries, b"mSLXRotRatioAtOffsetY", out.x_rot_ratio_at_offset_y);
    out.pos_chase_rate_xz = float_param(entries, b"mSLPosChaseRateXZ", out.pos_chase_rate_xz);
    out.pos_chase_rate_y = float_param(entries, b"mSLPosChaseRateY", out.pos_chase_rate_y);
    out.at_chase_rate_xz = float_param(entries, b"mSLAtChaseRateXZ", out.at_chase_rate_xz);
    out.at_chase_rate_y = float_param(entries, b"mSLAtChaseRateY", out.at_chase_rate_y);
}

pub fn camera_params(normal_data: &[u8], kind_data: &[u8]) -> CameraParams {
    let mut result = camera_defaults();
    let normal_prm = parse(normal_data);
    if normal_prm.loaded == 0u32 { return result; }
    result.loaded = 1u32;
    result.records = normal_prm.count;
    read_camera_normal(&normal_prm.entries, &mut result);
    let kind_prm = parse(kind_data);
    if kind_prm.loaded != 0u32 {
        read_camera_kindlnormal(&kind_prm.entries, &mut result);
    }
    result
}

impl Clone for NpcParams {
    fn clone(&self) -> NpcParams {
        NpcParams {
            loaded: self.loaded,
            records: self.records,
            wander_min_frame: self.wander_min_frame,
            wander_max_frame: self.wander_max_frame,
            wait_min_frame: self.wait_min_frame,
            wait_max_frame: self.wait_max_frame,
            min_march_speed: self.min_march_speed,
            max_march_speed: self.max_march_speed,
            max_run_speed: self.max_run_speed,
            run_accel: self.run_accel,
            march_accel: self.march_accel,
            march_decrease: self.march_decrease,
            walk_turn_speed: self.walk_turn_speed,
            wait_turn_speed: self.wait_turn_speed,
            u_turn_speed: self.u_turn_speed,
            body_height: self.body_height,
        }
    }
}
impl Copy for NpcParams {}

pub fn npc_defaults() -> NpcParams {
    NpcParams {
        loaded: 0u32,
        records: 0u32,
        wander_min_frame: 300.0f32,
        wander_max_frame: 3000.0f32,
        wait_min_frame: 100.0f32,
        wait_max_frame: 1200.0f32,
        min_march_speed: 0.2f32,
        max_march_speed: 3.0f32,
        max_run_speed: 6.0f32,
        run_accel: 0.08f32,
        march_accel: 0.02f32,
        march_decrease: 0.1f32,
        walk_turn_speed: 5.0f32,
        wait_turn_speed: 1.0f32,
        u_turn_speed: 3.0f32,
        body_height: 200.0f32,
    }
}

fn read_npc_normal(entries: &[PrmEntry], out: &mut NpcParams) {
    out.wander_min_frame = short_param(entries, b"mSLGraphWanderMinFrame", out.wander_min_frame);
    out.wander_max_frame = short_param(entries, b"mSLGraphWanderMaxFrame", out.wander_max_frame);
    out.wait_min_frame = short_param(entries, b"mSLGraphWaitMinFrame", out.wait_min_frame);
    out.wait_max_frame = short_param(entries, b"mSLGraphWaitMaxFrame", out.wait_max_frame);
}

fn read_npc_monte(entries: &[PrmEntry], out: &mut NpcParams) {
    out.min_march_speed = float_param(entries, b"mSLMinMarchSpeed", out.min_march_speed);
    out.max_march_speed = float_param(entries, b"mMaxMarchSpeed", out.max_march_speed);
    out.max_run_speed = float_param(entries, b"mSLMaxRunSpeed", out.max_run_speed);
    out.run_accel = float_param(entries, b"mSLRunAccel", out.run_accel);
    out.march_accel = float_param(entries, b"mMarchAccel", out.march_accel);
    out.march_decrease = float_param(entries, b"mMarchDecrease", out.march_decrease);
    out.walk_turn_speed = float_param(entries, b"mWalkTurnSpeed", out.walk_turn_speed);
    out.wait_turn_speed = float_param(entries, b"mWaitTurnSpeed", out.wait_turn_speed);
    out.u_turn_speed = float_param(entries, b"mUTurnSpeed", out.u_turn_speed);
    out.body_height = float_param(entries, b"mSLBodyHeight", out.body_height);
}

pub fn npc_params(normal_data: &[u8], monte_data: &[u8]) -> NpcParams {
    let mut result = npc_defaults();
    let normal_prm = parse(normal_data);
    let monte_prm = parse(monte_data);
    if normal_prm.loaded == 0u32 && monte_prm.loaded == 0u32 { return result; }
    result.loaded = 1u32;
    result.records = normal_prm.count + monte_prm.count;
    if normal_prm.loaded != 0u32 {
        read_npc_normal(&normal_prm.entries, &mut result);
    }
    if monte_prm.loaded != 0u32 {
        read_npc_monte(&monte_prm.entries, &mut result);
    }
    result
}

fn read_telesa_combat(entries: &[PrmEntry], out: &mut TelesaParams) {
    out.hit_points = byte_param(entries, b"mSLHitPointMax", out.hit_points);
    out.damage_radius = int_param(entries, b"mSLDamageRadius", out.damage_radius);
    out.damage_height = int_param(entries, b"mSLDamageHeight", out.damage_height);
    out.attack_radius = int_param(entries, b"mSLAttackRadius", out.attack_radius);
    out.attack_height = int_param(entries, b"mSLAttackHeight", out.attack_height);
    out.body_scale_low = float_param(entries, b"mSLBodyScaleLow", out.body_scale_low);
    out.body_scale_high = float_param(entries, b"mSLBodyScaleHigh", out.body_scale_high);
    out.attack_wait = int_param(entries, b"mSLAttackWait", out.attack_wait);
    out.freeze_wait = int_param(entries, b"mSLFreezeWait", out.freeze_wait);
    out.wait_time = int_param(entries, b"mSLWaitTime", out.wait_time);
    out.power_by_water = float_param(entries, b"mSLTelesaPowerByWater", out.power_by_water);
}

fn read_telesa_visibility(entries: &[PrmEntry], out: &mut TelesaParams) {
    out.fade_in_time = int_param(entries, b"mSLFadeInTime", out.fade_in_time);
    out.appear_time = int_param(entries, b"mSLAppearTime", out.appear_time);
    out.fade_out_time = int_param(entries, b"mSLFadeOutTime", out.fade_out_time);
    out.loop_appear_time = int_param(entries, b"mSLLoopAppearTime", out.loop_appear_time);
    out.loop_hide_time = int_param(entries, b"mSLLoopHideTime", out.loop_hide_time);
}

fn read_telesa_motion(entries: &[PrmEntry], out: &mut TelesaParams) {
    out.fly_height_max = float_param(entries, b"mSLFlyHeightMax", out.fly_height_max);
    out.fly_height_min = float_param(entries, b"mSLFlyHeightMin", out.fly_height_min);
    out.fly_amplitude_max = float_param(entries, b"mSLFlyAmplitudeMax", out.fly_amplitude_max);
    out.fly_amplitude_min = float_param(entries, b"mSLFlyAmplitudeMin", out.fly_amplitude_min);
    out.fly_frequency_max = float_param(entries, b"mSLFlyFrequencyMax", out.fly_frequency_max);
    out.fly_frequency_min = float_param(entries, b"mSLFlyFrequencyMin", out.fly_frequency_min);
    out.gravity_y = float_param(entries, b"mSLTelesaGravityY", out.gravity_y);
    out.gen_attacker_time = int_param(entries, b"mSLGenAttackerTime", out.gen_attacker_time);
    out.attack_gravity_y = float_param(entries, b"mSLTelesaAttackGravityY", out.attack_gravity_y);
    out.zigzag_cycle = float_param(entries, b"mSLZigzagCycle", out.zigzag_cycle);
    out.zigzag_angle = float_param(entries, b"mSLZigzagAngle", out.zigzag_angle);
    out.march_speed_low = float_param(entries, b"mSLMarchSpeedLow", out.march_speed_low);
    out.march_speed_high = float_param(entries, b"mSLMarchSpeedHigh", out.march_speed_high);
    out.turn_speed_low = float_param(entries, b"mSLTurnSpeedLow", out.turn_speed_low);
    out.turn_speed_high = float_param(entries, b"mSLTurnSpeedHigh", out.turn_speed_high);
}

fn read_telesa_search(entries: &[PrmEntry], out: &mut TelesaParams) {
    out.search_length = float_param(entries, b"mSLSearchLength", out.search_length);
    out.search_height = float_param(entries, b"mSLSearchHeight", out.search_height);
    out.search_angle = float_param(entries, b"mSLSearchAngle", out.search_angle);
    out.search_aware = float_param(entries, b"mSLSearchAware", out.search_aware);
    out.give_up_length = float_param(entries, b"mSLGiveUpLength", out.give_up_length);
    out.give_up_height = float_param(entries, b"mSLGiveUpHeight", out.give_up_height);
}

pub fn player_params(
    mario_data: &[u8],
    jump_data: &[u8],
    run_data: &[u8],
    controller_data: &[u8],
    hover_data: &[u8],
    watergun_data: &[u8],
    spray_data: &[u8],
    hover_nozzle_data: &[u8],
    rocket_data: &[u8],
    motor_data: &[u8],
) -> PlayerParams {
    let mut result = player_defaults();
    let mario_prm = parse(mario_data);
    if mario_prm.loaded == 0u32 { return result; }
    result.loaded = 1u32;
    result.records = mario_prm.count;
    read_player_mario(&mario_prm.entries, &mut result);
    let jump_prm = parse(jump_data);
    if jump_prm.loaded != 0u32 {
        read_player_jump(&jump_prm.entries, &mut result);
    }
    let run_prm = parse(run_data);
    if run_prm.loaded != 0u32 {
        read_player_run(&run_prm.entries, &mut result);
    }
    let controller_prm = parse(controller_data);
    if controller_prm.loaded != 0u32 {
        read_player_controller(&controller_prm.entries, &mut result);
    }
    let hover_prm = parse(hover_data);
    if hover_prm.loaded != 0u32 {
        read_player_hover(&hover_prm.entries, &mut result);
    }
    let watergun_prm = parse(watergun_data);
    if watergun_prm.loaded != 0u32 {
        read_player_watergun(&watergun_prm.entries, &mut result);
    }
    let spray_prm = parse(spray_data);
    if spray_prm.loaded != 0u32 {
        read_player_nozzle(&spray_prm.entries, 0u32, &mut result);
    }
    let hover_nozzle_prm = parse(hover_nozzle_data);
    if hover_nozzle_prm.loaded != 0u32 {
        read_player_nozzle(&hover_nozzle_prm.entries, 1u32, &mut result);
    }
    let rocket_prm = parse(rocket_data);
    if rocket_prm.loaded != 0u32 {
        read_player_nozzle(&rocket_prm.entries, 2u32, &mut result);
    }
    let motor_prm = parse(motor_data);
    if motor_prm.loaded != 0u32 {
        read_player_motor(&motor_prm.entries, &mut result);
    }
    result
}

pub fn telesa_params(data: &[u8]) -> TelesaParams {
    let parsed_prm = parse(data);
    let mut result = telesa_defaults();
    if parsed_prm.loaded == 0u32 { return result; }
    result.loaded = 1u32;
    result.records = parsed_prm.count;
    let entries = &parsed_prm.entries;
    read_telesa_combat(entries, &mut result);
    read_telesa_visibility(entries, &mut result);
    read_telesa_motion(entries, &mut result);
    read_telesa_search(entries, &mut result);
    result
}

pub fn kukku_defaults() -> KukkuParams {
    KukkuParams {
        loaded: 0u32,
        records: 0u32,
        march_speed: 3.0f32,
        turn_speed: 0.2f32,
        water_power_y: 12.0f32,
        shoot_speed: 1.0f32,
        shoot_interval: 60i32,
        search_range: 800.0f32,
        habataki_timer: 45i32,
        air_fric: 0.97f32,
        upper_velocity_y: 0.0f32,
        drop_speed: 5.0f32,
        drop_angle_x: -0.25f32,
    }
}

fn read_kukku_params(entries: &[PrmEntry], out: &mut KukkuParams) {
    out.march_speed = float_param(entries, b"mMarchSpeed", out.march_speed);
    out.turn_speed = float_param(entries, b"mTurnSpeed", out.turn_speed);
    out.water_power_y = float_param(entries, b"mWaterPowerY", out.water_power_y);
    out.shoot_speed = float_param(entries, b"mShootSpeed", out.shoot_speed);
    out.shoot_interval = int_param(entries, b"mShootInterval", out.shoot_interval as f32) as i32;
    out.search_range = float_param(entries, b"mSearchRange", out.search_range);
    out.habataki_timer = int_param(entries, b"mHabatakiTimer", out.habataki_timer as f32) as i32;
    out.air_fric = float_param(entries, b"mAirFric", out.air_fric);
    out.upper_velocity_y = float_param(entries, b"mUpperVelocityY", out.upper_velocity_y);
    out.drop_speed = float_param(entries, b"mDropSpeed", out.drop_speed);
    out.drop_angle_x = float_param(entries, b"mDropAngleX", out.drop_angle_x);
}

pub fn kukku_params(data: &[u8]) -> KukkuParams {
    let parsed_prm = parse(data);
    let mut result = kukku_defaults();
    if parsed_prm.loaded == 0u32 { return result; }
    result.loaded = 1u32;
    result.records = parsed_prm.count;
    read_kukku_params(&parsed_prm.entries, &mut result);
    result
}

pub fn gesso_defaults() -> GessoParams {
    GessoParams {
        loaded: 0u32,
        records: 0u32,
        hit_points: 1.0f32,
        instance_num: 16.0f32,
        active_enemy_num: 16.0f32,
        search_length: 800.0f32,
        search_height: 600.0f32,
        search_aware: 400.0f32,
        search_angle: 90.0f32,
        give_up_length: 2000.0f32,
        give_up_height: 650.0f32,
        attack_wait: 120.0f32,
        freeze_wait: 300.0f32,
        damage_radius: 80.0f32,
        damage_height: 60.0f32,
        attack_radius: 80.0f32,
        attack_height: 60.0f32,
        wait_time: 100.0f32,
        march_speed_low: 1.0f32,
        march_speed_high: 1.0f32,
        turn_speed_low: 0.7f32,
        turn_speed_high: 1.2f32,
        body_scale_low: 1.1f32,
        body_scale_high: 1.1f32,
        search_length_on_obj: 500.0f32,
        search_angle_on_obj: 180.0f32,
        search_aware_on_obj: 500.0f32,
        pollution_length: 200.0f32,
        pollution_interval: 300.0f32,
        pollute_obj_gravity: 0.01f32,
        pollute_obj_speed: 5.0f32,
        pollute_obj_linear_speed: 5.0f32,
        pollute_obj_linear_gravity: 0.01f32,
        drop_gravity_y: 0.1f32,
        body_ang_max: 40.0f32,
        pollute_model_scale: 2.0f32,
        turn_length: 300.0f32,
        hit_water_spxz: 12.0f32,
        hit_water_spy: 5.0f32,
    }
}

fn read_gesso_params(entries: &[PrmEntry], out: &mut GessoParams) {
    out.hit_points = byte_param(entries, b"mSLHitPointMax", out.hit_points);
    out.instance_num = byte_param(entries, b"mSLInstanceNum", out.instance_num);
    out.active_enemy_num = byte_param(entries, b"mSLActiveEnemyNum", out.active_enemy_num);
    out.search_length = float_param(entries, b"mSLSearchLength", out.search_length);
    out.search_height = float_param(entries, b"mSLSearchHeight", out.search_height);
    out.search_aware = float_param(entries, b"mSLSearchAware", out.search_aware);
    out.search_angle = float_param(entries, b"mSLSearchAngle", out.search_angle);
    out.give_up_length = float_param(entries, b"mSLGiveUpLength", out.give_up_length);
    out.give_up_height = float_param(entries, b"mSLGiveUpHeight", out.give_up_height);
    out.attack_wait = int_param(entries, b"mSLAttackWait", out.attack_wait);
    out.freeze_wait = int_param(entries, b"mSLFreezeWait", out.freeze_wait);
    out.damage_radius = int_param(entries, b"mSLDamageRadius", out.damage_radius);
    out.damage_height = int_param(entries, b"mSLDamageHeight", out.damage_height);
    out.attack_radius = int_param(entries, b"mSLAttackRadius", out.attack_radius);
    out.attack_height = int_param(entries, b"mSLAttackHeight", out.attack_height);
    out.wait_time = int_param(entries, b"mSLWaitTime", out.wait_time);
    out.march_speed_low = float_param(entries, b"mSLMarchSpeedLow", out.march_speed_low);
    out.march_speed_high = float_param(entries, b"mSLMarchSpeedHigh", out.march_speed_high);
    out.turn_speed_low = float_param(entries, b"mSLTurnSpeedLow", out.turn_speed_low);
    out.turn_speed_high = float_param(entries, b"mSLTurnSpeedHigh", out.turn_speed_high);
    out.body_scale_low = float_param(entries, b"mSLBodyScaleLow", out.body_scale_low);
    out.body_scale_high = float_param(entries, b"mSLBodyScaleHigh", out.body_scale_high);
    out.search_length_on_obj = float_param(entries, b"mSLSearchLengthOnObj", out.search_length_on_obj);
    out.search_angle_on_obj = float_param(entries, b"mSLSearchAngleOnObj", out.search_angle_on_obj);
    out.search_aware_on_obj = float_param(entries, b"mSLSearchAwareOnObj", out.search_aware_on_obj);
    out.pollution_length = float_param(entries, b"mSLPollutionLength", out.pollution_length);
    out.pollution_interval = int_param(entries, b"mSLPollutionInterval", out.pollution_interval);
    out.pollute_obj_gravity = float_param(entries, b"mSLPolluteObjGravity", out.pollute_obj_gravity);
    out.pollute_obj_speed = float_param(entries, b"mSLPolluteObjSpeed", out.pollute_obj_speed);
    out.pollute_obj_linear_speed = float_param(entries, b"mSLPolluteObjLinerSp", out.pollute_obj_linear_speed);
    out.pollute_obj_linear_gravity = float_param(entries, b"mSLPolluteObjLinerG", out.pollute_obj_linear_gravity);
    out.drop_gravity_y = float_param(entries, b"mSLDropGravityY", out.drop_gravity_y);
    out.body_ang_max = float_param(entries, b"mSLBodyAngMax", out.body_ang_max);
    out.pollute_model_scale = float_param(entries, b"mSLPolluteModelScale", out.pollute_model_scale);
    out.turn_length = float_param(entries, b"mSLTurnLength", out.turn_length);
    out.hit_water_spxz = float_param(entries, b"mSLHitWaterSpXZ", out.hit_water_spxz);
    out.hit_water_spy = float_param(entries, b"mSLHitWaterSpY", out.hit_water_spy);
}

pub fn gesso_params(data: &[u8]) -> GessoParams {
    let parsed_prm = parse(data);
    let mut result = gesso_defaults();
    if parsed_prm.loaded == 0u32 { return result; }
    result.loaded = 1u32;
    result.records = parsed_prm.count;
    read_gesso_params(&parsed_prm.entries, &mut result);
    result
}

pub fn pakkun_defaults() -> PakkunParams {
    PakkunParams {
        loaded: 0u32,
        records: 0u32,
        head_height: 120.0f32,
        body_radius: 30.0f32,
        wall_radius: 50.0f32,
        clip_radius: 300.0f32,
        far_clip: 10000.0f32,
        hit_points: 1.0f32,
        instance_num: 100.0f32,
        active_enemy_num: 10.0f32,
        jump_force: 10.0f32,
        search_length: 800.0f32,
        search_height: 600.0f32,
        search_aware: 400.0f32,
        search_angle: 90.0f32,
        give_up_length: 2000.0f32,
        give_up_height: 650.0f32,
        attack_wait: 120.0f32,
        freeze_wait: 300.0f32,
        damage_radius: 80.0f32,
        damage_height: 60.0f32,
        attack_radius: 80.0f32,
        attack_height: 60.0f32,
        turn_speed_low: 3.0f32,
        turn_speed_high: 5.0f32,
        body_scale_low: 0.108f32,
        body_scale_high: 0.11f32,
        gen_item_rate: 50.0f32,
        gen_egg_rate: 10.0f32,
        pollute_range: 5.0f32,
        wait_time: 100.0f32,
        pollute_r_min: 1.0f32,
        pollute_r_max: 3.0f32,
        pollute_cycle: 300.0f32,
        stamp_range: 5.0f32,
        pollute_interval: 60.0f32,
        change_time: 300.0f32,
        ready_time: 100.0f32,
        shoot_range: 1000.0f32,
        seed_gravity_s: 0.01f32,
        seed_speed_s: 5.0f32,
        seed_gravity_c: 0.01f32,
        seed_speed_c: 10.0f32,
        mario_circle: 400.0f32,
        limit_move: 1000.0f32,
        move_dist: 1200.0f32,
        generate_seed_time: 300.0f32,
        generate_seed_dist: 300.0f32,
        damage_hide_time: 300.0f32,
    }
}

fn read_pakkun_params(entries: &[PrmEntry], out: &mut PakkunParams) {
    out.head_height = float_param(entries, b"mSLHeadHeight", out.head_height);
    out.body_radius = float_param(entries, b"mSLBodyRadius", out.body_radius);
    out.wall_radius = float_param(entries, b"mSLWallRadius", out.wall_radius);
    out.clip_radius = float_param(entries, b"mSLClipRadius", out.clip_radius);
    out.far_clip = float_param(entries, b"mSLFarClip", out.far_clip);
    out.hit_points = byte_param(entries, b"mSLHitPointMax", out.hit_points);
    out.instance_num = byte_param(entries, b"mSLInstanceNum", out.instance_num);
    out.active_enemy_num = byte_param(entries, b"mSLActiveEnemyNum", out.active_enemy_num);
    out.jump_force = float_param(entries, b"mSLJumpForce", out.jump_force);
    out.search_length = float_param(entries, b"mSLSearchLength", out.search_length);
    out.search_height = float_param(entries, b"mSLSearchHeight", out.search_height);
    out.search_aware = float_param(entries, b"mSLSearchAware", out.search_aware);
    out.search_angle = float_param(entries, b"mSLSearchAngle", out.search_angle);
    out.give_up_length = float_param(entries, b"mSLGiveUpLength", out.give_up_length);
    out.give_up_height = float_param(entries, b"mSLGiveUpHeight", out.give_up_height);
    out.attack_wait = int_param(entries, b"mSLAttackWait", out.attack_wait);
    out.freeze_wait = int_param(entries, b"mSLFreezeWait", out.freeze_wait);
    out.damage_radius = int_param(entries, b"mSLDamageRadius", out.damage_radius);
    out.damage_height = int_param(entries, b"mSLDamageHeight", out.damage_height);
    out.attack_radius = int_param(entries, b"mSLAttackRadius", out.attack_radius);
    out.attack_height = int_param(entries, b"mSLAttackHeight", out.attack_height);
    out.turn_speed_low = float_param(entries, b"mSLTurnSpeedLow", out.turn_speed_low);
    out.turn_speed_high = float_param(entries, b"mSLTurnSpeedHigh", out.turn_speed_high);
    out.body_scale_low = float_param(entries, b"mSLBodyScaleLow", out.body_scale_low);
    out.body_scale_high = float_param(entries, b"mSLBodyScaleHigh", out.body_scale_high);
    out.gen_item_rate = float_param(entries, b"mSLGenItemRate", out.gen_item_rate);
    out.gen_egg_rate = float_param(entries, b"mSLGenEggRate", out.gen_egg_rate);
    out.pollute_range = byte_param(entries, b"mSLPolluteRange", out.pollute_range);
    out.wait_time = int_param(entries, b"mSLWaitTime", out.wait_time);
    out.pollute_r_min = int_param(entries, b"mSLPolluteRMin", out.pollute_r_min);
    out.pollute_r_max = int_param(entries, b"mSLPolluteRMax", out.pollute_r_max);
    out.pollute_cycle = int_param(entries, b"mSLPolluteCycle", out.pollute_cycle);
    out.stamp_range = byte_param(entries, b"mSLStampRange", out.stamp_range);
    out.pollute_interval = int_param(entries, b"mSLPolluteInterval", out.pollute_interval);
    out.change_time = int_param(entries, b"mSLChangeTime", out.change_time);
    out.ready_time = int_param(entries, b"mSLReadyTime", out.ready_time);
    out.shoot_range = float_param(entries, b"mSLShootRange", out.shoot_range);
    out.seed_gravity_s = float_param(entries, b"mSLSeedGravityS", out.seed_gravity_s);
    out.seed_speed_s = float_param(entries, b"mSLSeedSpeedS", out.seed_speed_s);
    out.seed_gravity_c = float_param(entries, b"mSLSeedGravityC", out.seed_gravity_c);
    out.seed_speed_c = float_param(entries, b"mSLSeedSpeedC", out.seed_speed_c);
    out.mario_circle = float_param(entries, b"mSLMarioCircle", out.mario_circle);
    out.limit_move = float_param(entries, b"mSLLimitMove", out.limit_move);
    out.move_dist = float_param(entries, b"mSLMoveDist", out.move_dist);
    out.generate_seed_time = int_param(entries, b"mSLGenerateSeedTime", out.generate_seed_time);
    out.generate_seed_dist = float_param(entries, b"mSLGenerateSeedDist", out.generate_seed_dist);
    out.damage_hide_time = int_param(entries, b"mSLDamageHideTime", out.damage_hide_time);
}

pub fn pakkun_params(data: &[u8]) -> PakkunParams {
    let parsed_prm = parse(data);
    let mut result = pakkun_defaults();
    if parsed_prm.loaded == 0u32 { return result; }
    result.loaded = 1u32;
    result.records = parsed_prm.count;
    read_pakkun_params(&parsed_prm.entries, &mut result);
    result
}

pub fn hamukuri_defaults() -> HamuKuriParams {
    HamuKuriParams {
        loaded: 0u32,
        records: 0u32,
        search_actor_timer: 500i32,
        can_search_dist: 800.0f32,
        trample_bonus_num: 3i32,
        crash_bonus_num: 3i32,
        serial_crash_frame: 15i32,
    }
}

fn read_hamukuri_params(entries: &[PrmEntry], out: &mut HamuKuriParams) {
    out.search_actor_timer = int_param(
        entries, b"mSLSearchActorTimer", out.search_actor_timer as f32) as i32;
    out.can_search_dist = float_param(
        entries, b"mSLCanSearchDist", out.can_search_dist);
    out.trample_bonus_num = int_param(
        entries, b"mSLTrampleBonusNum", out.trample_bonus_num as f32) as i32;
    out.crash_bonus_num = int_param(
        entries, b"mSLCrashBonusNum", out.crash_bonus_num as f32) as i32;
    out.serial_crash_frame = int_param(
        entries, b"mSLSerialCrashFrame", out.serial_crash_frame as f32) as i32;
}

pub fn hamukuri_params(data: &[u8]) -> HamuKuriParams {
    let parsed_prm = parse(data);
    let mut result = hamukuri_defaults();
    if parsed_prm.loaded == 0u32 { return result; }
    result.loaded = 1u32;
    result.records = parsed_prm.count;
    read_hamukuri_params(&parsed_prm.entries, &mut result);
    result
}
