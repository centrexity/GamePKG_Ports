pub struct ParticleDraw {
    pub vbuf: Vec<u8>,
    pub ibuf: Vec<u8>,
    pub tri_count: usize,
    pub variant: u64,
    pub texture: u64,
    pub sampler: u64,
    pub sampler_flags: u32,
}

struct Emitter {
    active: bool,
    first: bool,
    wait: f32,
    timer: f32,
    frames_left: f32,
    volume_type: u8,
    rate: f32,
    rate_rnd: f32,
    volume_size: f32,
    min_radius: f32,
    life: f32,
    life_rnd: f32,
    weight: f32,
    weight_rnd: f32,
    moment: f32,
    moment_rnd: f32,
    air: f32,
    air_rnd: f32,
    vel_omni: f32,
    vel_axis: f32,
    vel_rnd: f32,
    vel_dir: f32,
    accel: f32,
    dir_x: f32,
    dir_y: f32,
    dir_z: f32,
    x: f32,
    y: f32,
    z: f32,
    screen: bool,
    scale_x: f32,
    scale_y: f32,
    scale_z: f32,
}
impl Clone for Emitter {
    fn clone(&self) -> Emitter {
        Emitter { active: self.active.clone(), first: self.first.clone(), wait: self.wait.clone(), timer: self.timer.clone(), frames_left: self.frames_left.clone(), volume_type: self.volume_type.clone(), rate: self.rate.clone(), rate_rnd: self.rate_rnd.clone(), volume_size: self.volume_size.clone(), min_radius: self.min_radius.clone(), life: self.life.clone(), life_rnd: self.life_rnd.clone(), weight: self.weight.clone(), weight_rnd: self.weight_rnd.clone(), moment: self.moment.clone(), moment_rnd: self.moment_rnd.clone(), air: self.air.clone(), air_rnd: self.air_rnd.clone(), vel_omni: self.vel_omni.clone(), vel_axis: self.vel_axis.clone(), vel_rnd: self.vel_rnd.clone(), vel_dir: self.vel_dir.clone(), accel: self.accel.clone(), dir_x: self.dir_x.clone(), dir_y: self.dir_y.clone(), dir_z: self.dir_z.clone(), x: self.x.clone(), y: self.y.clone(), z: self.z.clone(), screen: self.screen.clone(), scale_x: self.scale_x.clone(), scale_y: self.scale_y.clone(), scale_z: self.scale_z.clone() }
    }
}


struct Particle {
    active: bool,
    age: f32,
    life: f32,
    x: f32,
    y: f32,
    z: f32,
    vx: f32,
    vy: f32,
    vz: f32,
    accel: f32,
    air: f32,
    weight: f32,
    base_scale: f32,
    seed: f32,
    screen: bool,
    emitter_scale_x: f32,
    emitter_scale_y: f32,
}
impl Clone for Particle {
    fn clone(&self) -> Particle {
        Particle { active: self.active.clone(), age: self.age.clone(), life: self.life.clone(), x: self.x.clone(), y: self.y.clone(), z: self.z.clone(), vx: self.vx.clone(), vy: self.vy.clone(), vz: self.vz.clone(), accel: self.accel.clone(), air: self.air.clone(), weight: self.weight.clone(), base_scale: self.base_scale.clone(), seed: self.seed.clone(), screen: self.screen.clone(), emitter_scale_x: self.emitter_scale_x.clone(), emitter_scale_y: self.emitter_scale_y.clone() }
    }
}


pub struct ParticleSystem {
    pub loaded: u32,
    jpa: crate::jpa::Jpa,
    texture: u64,
    sampler: u64,
    variant: u64,
    variant_prepared: u32,
    variant_ready: u32,
    variant_failed: u32,
    rng: u32,
    emitters: Vec<Emitter>,
    particles: Vec<Particle>,
}

fn empty_emitter() -> Emitter {
    Emitter {
        active: false, first: true, wait: 0.0f32, timer: 0.0f32, frames_left: 0.0f32,
        volume_type: 4u8, rate: 1.0f32, rate_rnd: 0.0f32,
        volume_size: 0.0f32, min_radius: 0.0f32,
        life: 1.0f32, life_rnd: 0.0f32, weight: 1.0f32, weight_rnd: 0.0f32,
        moment: 0.0f32, moment_rnd: 0.0f32, air: 1.0f32, air_rnd: 0.0f32,
        vel_omni: 0.0f32, vel_axis: 0.0f32, vel_rnd: 0.0f32, vel_dir: 0.0f32,
        accel: 0.0f32, dir_x: 0.0f32, dir_y: 1.0f32, dir_z: 0.0f32,
        x: 0.0f32, y: 0.0f32, z: 0.0f32, screen: false,
        scale_x: 1.0f32, scale_y: 1.0f32, scale_z: 1.0f32,
    }
}

fn empty_particle() -> Particle {
    Particle {
        active: false, age: 0.0f32, life: 1.0f32,
        x: 0.0f32, y: 0.0f32, z: 0.0f32,
        vx: 0.0f32, vy: 0.0f32, vz: 0.0f32, accel: 0.0f32,
        air: 1.0f32, weight: 1.0f32, base_scale: 1.0f32, seed: 0.0f32,
        screen: false, emitter_scale_x: 1.0f32, emitter_scale_y: 1.0f32,
    }
}

impl ParticleSystem {
    pub fn empty() -> ParticleSystem {
        ParticleSystem {
            loaded: 0u32, jpa: crate::jpa::Jpa::empty(),
            texture: 0u64, sampler: 0u64, variant: 0u64,
            variant_prepared: 0u32, variant_ready: 0u32, variant_failed: 0u32,
            rng: 0x13579bdfu32, emitters: Vec::new(), particles: Vec::new(),
        }
    }

    pub fn load(
        img: &mut crate::image::Image,
        table: &crate::fst::Fst,
    ) -> ParticleSystem {
        let mut result = ParticleSystem::empty();
        let packed = match crate::assets::read_all(img, table, b"/data/particle.szs", 0x04000000u64) {
            Ok(value) => value,
            Err(_) => return result,
        };
        let arc = match crate::yaz0::decode(&packed, 0x08000000usize) {
            Ok(value) => value,
            Err(_) => return result,
        };
        let jpa_bytes = match crate::rarc::extract_named_anywhere(&arc, b"ms_coinget_a.jpa", 0x100000usize) {
            Ok(value) => value,
            Err(_) => return result,
        };
        let parsed = crate::jpa::Jpa::parse(&jpa_bytes);
        if !parsed.valid || parsed.textures.is_empty() { return result; }
        let tex_bytes = match parsed.texture_bytes(&jpa_bytes, 0usize) {
            Some(value) => value,
            None => return result,
        };
        let frame = match crate::bti::decode(tex_bytes) {
            Ok(value) => value,
            Err(_) => return result,
        };
        result.texture = upload_texture(&frame);
        if result.texture == 0u64 { return result; }
        result.sampler = create_sampler();
        if result.sampler == 0u64 {
            let _ = crate::gamepkg::gpu_release(result.texture);
            result.texture = 0u64;
            return result;
        }
        result.jpa = parsed;
        result.loaded = 1u32;
        let mut index = 0usize;
        while index < 256usize {
            { let __push_value = empty_particle(); let __push_at = result.particles.len(); result.particles.resize(__push_at + 1usize, __push_value.clone()); result.particles[__push_at] = __push_value; };
            index += 1usize;
        }
        index = 0usize;
        while index < 16usize {
            { let __push_value = empty_emitter(); let __push_at = result.emitters.len(); result.emitters.resize(__push_at + 1usize, __push_value.clone()); result.emitters[__push_at] = __push_value; };
            index += 1usize;
        }
        result
    }

    pub fn release(&mut self) {
        if self.texture != 0u64 {
            let _ = crate::gamepkg::gpu_release(self.texture);
            self.texture = 0u64;
        }
        if self.sampler != 0u64 {
            let _ = crate::gamepkg::gpu_release(self.sampler);
            self.sampler = 0u64;
        }
        self.loaded = 0u32;
        self.variant = 0u64;
        self.variant_prepared = 0u32;
        self.variant_ready = 0u32;
    }

    fn next_rand(&mut self) -> f32 {
        self.rng = self.rng.wrapping_mul(1664525u32).wrapping_add(1013904223u32);
        ((self.rng >> 8u32) as f32) / 16777216.0f32
    }

    fn next_signed(&mut self) -> f32 {
        self.next_rand() * 2.0f32 - 1.0f32
    }

    pub fn emit_coin(&mut self, x: f32, y: f32, z: f32) {
        self.emit_coin_at(x, y, z, false);
    }

    pub fn emit_coin_screen(&mut self, x: f32, y: f32, z: f32) {
        self.emit_coin_at(x, y, z, true);
    }

    fn emit_coin_at(&mut self, x: f32, y: f32, z: f32, screen: bool) {
        if self.loaded == 0u32 || !self.jpa.bem.valid { return; }
        let bem = &self.jpa.bem;
        let slot = self.free_emitter();
        if slot >= self.emitters.len() { return; }
        let emitter = &mut self.emitters[slot];
        emitter.active = true;
        emitter.first = true;
        emitter.wait = bem.start_frame as f32;
        emitter.timer = 0.0f32;
        emitter.frames_left = if bem.max_frame < 0i16 { 240.0f32 } else { bem.max_frame as f32 };
        emitter.volume_type = bem.volume_type;
        emitter.rate = bem.rate;
        emitter.rate_rnd = bem.rate_rnd;
        emitter.volume_size = bem.volume_size as f32;
        emitter.min_radius = bem.min_radius;
        emitter.life = bem.life;
        emitter.life_rnd = bem.life_rnd;
        emitter.weight = bem.weight;
        emitter.weight_rnd = bem.weight_rnd;
        emitter.moment = bem.moment;
        emitter.moment_rnd = bem.moment_rnd;
        emitter.air = bem.air;
        emitter.air_rnd = bem.air_rnd;
        emitter.vel_omni = bem.vel_omni;
        emitter.vel_axis = bem.vel_axis;
        emitter.vel_rnd = bem.vel_rnd;
        emitter.vel_dir = bem.vel_dir;
        emitter.accel = bem.accel;
        emitter.dir_x = bem.dir_x;
        emitter.dir_y = bem.dir_y;
        emitter.dir_z = bem.dir_z;
        emitter.x = x + bem.trans_x * bem.scale_x;
        emitter.y = if screen {
            y - bem.trans_y * bem.scale_y
        } else {
            y + bem.trans_y * bem.scale_y
        };
        emitter.z = z + bem.trans_z * bem.scale_z;
        emitter.screen = screen;
        emitter.scale_x = bem.scale_x;
        emitter.scale_y = bem.scale_y;
        emitter.scale_z = bem.scale_z;
    }

    fn free_emitter(&self) -> usize {
        let mut index = 0usize;
        while index < self.emitters.len() {
            if !self.emitters[index].active { return index; }
            index += 1usize;
        }
        self.emitters.len()
    }

    fn free_particle(&self) -> usize {
        let mut index = 0usize;
        while index < self.particles.len() {
            if !self.particles[index].active { return index; }
            index += 1usize;
        }
        self.particles.len()
    }

    fn spawn_from(&mut self, slot: usize) {
        if slot >= self.emitters.len() { return; }
        let volume_type = self.emitters[slot].volume_type;
        let volume_size = self.emitters[slot].volume_size;
        let min_radius = self.emitters[slot].min_radius;
        let scale_x = self.emitters[slot].scale_x;
        let scale_y = self.emitters[slot].scale_y;
        let scale_z = self.emitters[slot].scale_z;
        let ex = self.emitters[slot].x;
        let ey = self.emitters[slot].y;
        let ez = self.emitters[slot].z;
        let mut lx = 0.0f32;
        let mut ly = 0.0f32;
        let mut lz = 0.0f32;
        if volume_type == 0u8 {
            lx = self.next_signed() * volume_size;
            ly = self.next_signed() * volume_size;
            lz = self.next_signed() * volume_size;
        } else if volume_type == 1u8 || volume_type == 5u8 {
            let u = self.next_signed();
            let theta = self.next_rand() * 6.2831853f32;
            let ring = if u > 1.0f32 || u < -1.0f32 { 0.0f32 } else { 1.0f32 - u * u };
            let ring = ring.sqrt();
            let radius = volume_size * (min_radius + self.next_rand() * (1.0f32 - min_radius));
            lx = ring * theta.cos() * radius;
            ly = if volume_type == 1u8 { u * radius } else { 0.0f32 };
            lz = ring * theta.sin() * radius;
        } else if volume_type == 4u8 {
            lx = 0.0f32; ly = 0.0f32; lz = 0.0f32;
        } else {
            let theta = self.next_rand() * 6.2831853f32;
            let radius = volume_size * (min_radius + self.next_rand() * (1.0f32 - min_radius));
            lx = theta.cos() * radius;
            ly = self.next_signed() * volume_size;
            lz = theta.sin() * radius;
        }
        let particle_slot = self.free_particle();
        if particle_slot >= self.particles.len() { return; }
        let moment = self.emitters[slot].moment;
        let moment_rnd = self.emitters[slot].moment_rnd;
        let dir_x = self.emitters[slot].dir_x;
        let dir_y = self.emitters[slot].dir_y;
        let dir_z = self.emitters[slot].dir_z;
        let vel_dir = self.emitters[slot].vel_dir;
        let vel_axis = self.emitters[slot].vel_axis;
        let vel_omni = self.emitters[slot].vel_omni;
        let vel_rnd = self.emitters[slot].vel_rnd;
        let accel = self.emitters[slot].accel;
        let life = self.emitters[slot].life;
        let life_rnd = self.emitters[slot].life_rnd;
        let air = self.emitters[slot].air;
        let air_rnd = self.emitters[slot].air_rnd;
        let weight = self.emitters[slot].weight;
        let weight_rnd = self.emitters[slot].weight_rnd;
        let random_scale = self.jpa.esp.random_scale;
        let r_moment = self.next_rand();
        let r_omni_x = self.next_signed();
        let r_rnd_x = self.next_signed();
        let r_omni_y = self.next_signed();
        let r_rnd_y = self.next_signed();
        let r_omni_z = self.next_signed();
        let r_rnd_z = self.next_signed();
        let r_life = self.next_rand();
        let r_air = self.next_signed();
        let r_weight = self.next_rand();
        let r_scale = self.next_signed();
        let r_seed = self.next_rand();
        let moment_scale = 1.0f32 + moment * (moment_rnd * r_moment + 1.0f32);
        let mut vx = dir_x * vel_dir + dir_y * vel_axis;
        let mut vy = dir_y * vel_dir + dir_x * vel_axis;
        let mut vz = dir_z * vel_dir + dir_z * vel_axis;
        vx += r_omni_x * vel_omni + r_rnd_x * vel_rnd;
        vy += r_omni_y * vel_omni + r_rnd_y * vel_rnd;
        vz += r_omni_z * vel_omni + r_rnd_z * vel_rnd;
        let particle = &mut self.particles[particle_slot];
        particle.active = true;
        particle.age = 0.0f32;
        particle.life = life * (1.0f32 - life_rnd * r_life);
        if particle.life < 1.0f32 { particle.life = 1.0f32; }
        particle.x = ex + lx * scale_x;
        particle.y = ey + ly * scale_y;
        particle.z = ez + lz * scale_z;
        particle.vx = vx * moment_scale * scale_x;
        particle.vy = vy * moment_scale * scale_y;
        particle.vz = vz * moment_scale * scale_z;
        particle.accel = accel;
        particle.air = air + air_rnd * r_air;
        if particle.air > 1.0f32 { particle.air = 1.0f32; }
        particle.weight = weight * (1.0f32 - weight_rnd * r_weight);
        particle.base_scale = 1.0f32 + random_scale * r_scale;
        if particle.base_scale < 0.1f32 { particle.base_scale = 0.1f32; }
        particle.seed = r_seed;
        particle.screen = self.emitters[slot].screen;
        particle.emitter_scale_x = scale_x;
        particle.emitter_scale_y = scale_y;
    }

    pub fn advance_particles(&mut self, step: f32) {
        if self.loaded == 0u32 { return; }
        let frames = step * 60.0f32;
        if frames <= 0.0f32 || frames > 4.0f32 { return; }
        let mut slot = 0usize;
        while slot < self.emitters.len() {
            if !self.emitters[slot].active {
                slot += 1usize;
                continue;
            }
            let wait = self.emitters[slot].wait;
            let frames_left = self.emitters[slot].frames_left;
            if wait > 0.0f32 {
                self.emitters[slot].wait = wait - frames;
            } else if frames_left > 0.0f32 {
                let timer = self.emitters[slot].timer + frames;
                let first = self.emitters[slot].first;
                if timer >= 1.0f32 || first {
                    let rate = self.emitters[slot].rate;
                    let rate_rnd = self.emitters[slot].rate_rnd;
                    let r_rate = self.next_signed();
                    let mut whole = (rate * (1.0f32 + rate_rnd * r_rate)) as usize;
                    if whole == 0usize && rate > 0.0f32 { whole = 1usize; }
                    if whole > 24usize { whole = 24usize; }
                    let mut n = 0usize;
                    while n < whole {
                        self.spawn_from(slot);
                        n += 1usize;
                    }
                    let rest = timer - 1.0f32;
                    self.emitters[slot].timer = if rest < 0.0f32 { 0.0f32 } else { rest };
                    self.emitters[slot].first = false;
                    self.emitters[slot].frames_left = frames_left - 1.0f32;
                } else {
                    self.emitters[slot].timer = timer;
                }
            }
            if self.emitters[slot].frames_left <= 0.0f32 { self.emitters[slot].active = false; }
            slot += 1usize;
        }
        self.tick_particles(frames);
    }

    fn tick_particles(&mut self, frames: f32) {
        let mut index = 0usize;
        while index < self.particles.len() {
            if !self.particles[index].active {
                index += 1usize;
                continue;
            }
            let age = self.particles[index].age + frames;
            let life = self.particles[index].life;
            if age >= life {
                self.particles[index].active = false;
                index += 1usize;
                continue;
            }
            let progress = age / life;
            let r_mag = self.next_rand();
            let weight = self.particles[index].weight;
            let mut ax = 0.0f32;
            let mut ay = 0.0f32;
            let mut az = 0.0f32;
            let mut dx = 0.0f32;
            let mut dy = 0.0f32;
            let mut dz = 0.0f32;
            let mut f = 0usize;
            while f < self.jpa.fields.len() {
                let field = &self.jpa.fields[f];
                if field.valid && (field.kind == 0u8 || field.kind == 1u8) {
                    let mag = field.mag * (1.0f32 - field.mag_rnd * r_mag);
                    let amount = mag * field_fade(field, progress) * weight;
                    if field.vel_type == 0u8 {
                        ax += field.dir_x * amount;
                        ay += field.dir_y * amount;
                        az += field.dir_z * amount;
                    } else {
                        dx += field.dir_x * amount;
                        dy += field.dir_y * amount;
                        dz += field.dir_z * amount;
                    }
                }
                f += 1usize;
            }
            let p = &mut self.particles[index];
            p.age = age;
            p.vx += ax * frames + dx + p.vx * p.accel * frames;
            p.vy += ay * frames + dy + p.vy * p.accel * frames;
            p.vz += az * frames + dz + p.vz * p.accel * frames;
            let mut damp = 1.0f32 - (1.0f32 - p.air) * frames * 0.25f32;
            if damp < 0.0f32 { damp = 0.0f32; }
            if damp > 1.0f32 { damp = 1.0f32; }
            p.vx *= damp;
            p.vy *= damp;
            p.vz *= damp;
            p.x += p.vx * frames;
            p.y += p.vy * frames;
            p.z += p.vz * frames;
            index += 1usize;
        }
    }

    fn ensure_variant(&mut self) {
        if self.variant_prepared != 0u32 {
            let _ = crate::gamepkg::pipeline_poll(self.variant);
            return;
        }
        if self.variant_failed != 0u32 { return; }
        let mut words = crate::stage::mat_state_default_words();
        let bsp = &self.jpa.bsp;
        words[5usize] = if bsp.z_write { 1u32 } else { 0u32 };
        words[6usize] = if bsp.z_test == 0u8 { 7u32 } else { map_compare(bsp.z_compare) };
        if bsp.blend_mode == 1u8 || bsp.blend_mode == 3u8 {
            let src = map_blend_factor(bsp.blend_src);
            let dst = map_blend_factor(bsp.blend_dst);
            let op = map_blend_op(bsp.blend_op);
            words[20usize] = 1u32;
            words[21usize] = src;
            words[22usize] = dst;
            words[23usize] = op;
            words[24usize] = src;
            words[25usize] = dst;
            words[26usize] = op;
        }
        let variant = match crate::gamepkg::pipeline_prepare(0u32, &words) {
            Ok(value) => value,
            Err(_) => { self.variant_failed = 1u32; return; },
        };
        if variant == 0u64 { self.variant_failed = 1u32; return; }
        self.variant = variant;
        self.variant_prepared = 1u32;
    }

    pub fn build_draw(
        &mut self,
        world: &crate::world::World,
        width: i32,
        height: i32,
    ) -> Option<ParticleDraw> {
        if self.loaded == 0u32 || self.texture == 0u64 { return None; }
        self.ensure_variant();
        if self.variant == 0u64 || self.variant_failed != 0u32 { return None; }
        if crate::gamepkg::pipeline_poll(self.variant).is_ok() { self.variant_ready = 1u32; }
        if self.variant_ready == 0u32 { return None; }
        let mut active = 0usize;
        let mut index = 0usize;
        while index < self.particles.len() {
            if self.particles[index].active { active += 1usize; }
            index += 1usize;
        }
        if active == 0usize { return None; }
        let vbuf_len = active.saturating_mul(4usize).saturating_mul(64usize);
        let ibuf_len = active.saturating_mul(6usize).saturating_mul(4usize);
        let mut vbuf = Vec::with_capacity(vbuf_len);
        let mut ibuf = Vec::with_capacity(ibuf_len);
        vbuf.resize(vbuf_len, 0u8);
        ibuf.resize(ibuf_len, 0u8);
        let hw = (width as f32) * 0.5f32;
        let hh = (height as f32) * 0.5f32;
        if hw <= 0.0f32 || hh <= 0.0f32 { return None; }
        let min_half = 2.0f32 / hw;
        let mut vat = 0usize;
        let mut iat = 0usize;
        index = 0usize;
        while index < self.particles.len() {
            if !self.particles[index].active {
                index += 1usize;
                continue;
            }
            let progress = self.particles[index].age / self.particles[index].life;
            let screen = self.particles[index].screen;
            let px = self.particles[index].x;
            let py = self.particles[index].y;
            let pz = self.particles[index].z;
            let seed = self.particles[index].seed;
            let mut cx = 0.0f32;
            let mut cy = 0.0f32;
            if screen {
                cx = (px - hw) / hw;
                cy = (hh - py) / hh;
            } else {
                let p = crate::world::scene_project_raw(world, px, py, pz, width, height);
                cx = (p.0 - hw) / hw;
                cy = (hh - p.1) / hh;
            }
            let scales = esp_scale(&self.jpa.esp, progress);
            let emitter_x = self.particles[index].emitter_scale_x;
            let emitter_y = self.particles[index].emitter_scale_y;
            let mut hx: f32;
            let mut hy: f32;
            if screen {
                let scene_scale = 10.0f32 / hw;
                hx = self.jpa.bsp.size_x * 0.5f32 * scene_scale * emitter_x
                    * self.particles[index].base_scale * scales.0;
                hy = self.jpa.bsp.size_y * 0.5f32 * scene_scale * emitter_y
                    * self.particles[index].base_scale * scales.1;
            } else {
                let pixels = crate::world::particle_view_scale(world, px, py, pz, width, height);
                hx = self.jpa.bsp.size_x * 25.0f32 * emitter_x
                    * self.particles[index].base_scale * scales.0 * pixels.0 / hw;
                hy = self.jpa.bsp.size_y * 25.0f32 * emitter_y
                    * self.particles[index].base_scale * scales.1 * pixels.1 / hw;
            }
            if hx > 0.25f32 { hx = 0.25f32; }
            if hy > 0.25f32 { hy = 0.25f32; }
            if hx < min_half { hx = min_half; }
            if hy < min_half { hy = min_half; }
            let mut alpha = esp_alpha(&self.jpa.esp, progress) * (0.75f32 + seed * 0.25f32);
            if alpha < 0.0f32 { alpha = 0.0f32; }
            if alpha > 1.0f32 { alpha = 1.0f32; }
            let env_sample = self.jpa.bsp.env_table.sample(progress);
            let prm = self.jpa.bsp.prm_table.sample(progress);
            let ref_scale = if self.jpa.bsp.alpha_comp0 == 7u8 { 1.0f32 } else { self.jpa.bsp.alpha_ref0 as f32 / 255.0f32 };
            let color = [
                env_sample.r as f32 / 255.0f32 * prm.r as f32 / 255.0f32,
                env_sample.g as f32 / 255.0f32 * prm.g as f32 / 255.0f32,
                env_sample.b as f32 / 255.0f32 * prm.b as f32 / 255.0f32,
                alpha * ref_scale,
            ];
            let base_index = (vat / 64usize) as u32;
            let corners = [[-1.0f32, -1.0f32], [1.0f32, -1.0f32], [1.0f32, 1.0f32], [-1.0f32, 1.0f32]];
            let uvs = [[0.0f32, 0.0f32], [1.0f32, 0.0f32], [1.0f32, 1.0f32], [0.0f32, 1.0f32]];
            let mut corner = 0usize;
            while corner < 4usize {
                let position = [cx + corners[corner][0usize] * hx, cy + corners[corner][1usize] * hy, 0.5f32, 1.0f32];
                let uv = [uvs[corner][0usize], uvs[corner][1usize]];
                write_vertex(&mut vbuf, vat, position, uv, color);
                vat += 64usize;
                corner += 1usize;
            }
            let indices = [base_index, base_index + 1u32, base_index + 2u32,
                base_index, base_index + 2u32, base_index + 3u32];
            let mut k = 0usize;
            while k < 6usize {
                let base = iat.saturating_add(k.saturating_mul(4usize));
                let bytes = u32::to_le_bytes(indices[k]);
                if base.saturating_add(4usize) <= ibuf.len() {
                    ibuf[base] = bytes[0usize];
                    ibuf[base + 1usize] = bytes[1usize];
                    ibuf[base + 2usize] = bytes[2usize];
                    ibuf[base + 3usize] = bytes[3usize];
                }
                k += 1usize;
            }
            iat += 24usize;
            index += 1usize;
        }
        if vat == 0usize || iat == 0usize { return None; }
        Some(ParticleDraw {
            vbuf: vbuf, ibuf: ibuf, tri_count: iat / 12usize,
            variant: self.variant, texture: self.texture,
            sampler: self.sampler, sampler_flags: 1u32,
        })
    }
}

fn field_fade(field: &crate::jpa::Fld, progress: f32) -> f32 {
    if (field.flags & 0x08u16) == 0u16 { return 1.0f32; }
    if progress < field.fade_in_start || progress > field.fade_out_end { return 0.0f32; }
    if progress < field.fade_in_end {
        if field.fade_in_start >= field.fade_in_end { return 1.0f32; }
        return (progress - field.fade_in_start) / (field.fade_in_end - field.fade_in_start);
    }
    if progress > field.fade_out_start {
        if field.fade_out_end <= field.fade_out_start { return 1.0f32; }
        return (field.fade_out_end - progress) / (field.fade_out_end - field.fade_out_start);
    }
    1.0f32
}

fn esp_alpha(esp: &crate::jpa::Esp, progress: f32) -> f32 {
    if esp.alpha_enable == 0u8 { return 1.0f32; }
    if progress < esp.alpha_in_timing {
        return esp.alpha_in_value + esp.alpha_increase * progress;
    }
    if progress > esp.alpha_out_timing {
        return esp.alpha_base_value + esp.alpha_decrease * (progress - esp.alpha_out_timing);
    }
    esp.alpha_base_value
}

fn scale_curve(progress: f32, in_timing: f32, out_timing: f32,
               in_value: f32, out_value: f32, increase: f32, decrease: f32) -> f32 {
    if progress < in_timing { return increase * progress + in_value; }
    if progress > out_timing { return decrease * (progress - out_timing) + 1.0f32; }
    1.0f32
}

fn esp_scale(esp: &crate::jpa::Esp, progress: f32) -> (f32, f32) {
    if esp.scale_enable == 0u8 { return (1.0f32, 1.0f32); }
    let sx = scale_curve(progress, esp.scale_in_timing, esp.scale_out_timing,
        esp.scale_in_x, esp.scale_out_x, esp.scale_increase_x, esp.scale_decrease_x);
    let sy = if (esp.scale_anm_flags & 0x02u8) == 0u8 {
        sx
    } else {
        scale_curve(progress, esp.scale_in_timing, esp.scale_out_timing,
            esp.scale_in_y, esp.scale_out_y, esp.scale_increase_y, esp.scale_decrease_y)
    };
    let mut rx = sx;
    let mut ry = sy;
    if rx < 0.0f32 { rx = 0.0f32; }
    if ry < 0.0f32 { ry = 0.0f32; }
    (rx, ry)
}

fn map_blend_factor(value: u8) -> u32 {
    if value == 2u8 || value == 4u8 { return 2u32; }
    if value == 3u8 || value == 5u8 { return 3u32; }
    if value == 6u8 { return 4u32; }
    if value == 7u8 { return 5u32; }
    if value == 8u8 { return 8u32; }
    if value == 9u8 { return 9u32; }
    if value <= 1u8 { return value as u32; }
    1u32
}

fn map_compare(value: u8) -> u32 {
    if value == 2u8 { return 3u32; }
    if value == 3u8 { return 2u32; }
    if value == 4u8 { return 5u32; }
    if value == 5u8 { return 4u32; }
    if value == 6u8 { return 6u32; }
    if value == 7u8 { return 7u32; }
    value as u32
}

fn map_blend_op(value: u8) -> u32 {
    if value == 2u8 { return 1u32; }
    if value == 3u8 { return 2u32; }
    0u32
}

fn write_vertex(buf: &mut [u8], base: usize, position: [f32; 4usize], uv: [f32; 2usize], color: [f32; 4usize]) {
    let mut i = 0usize;
    while i < 4usize {
        let bytes = f32::to_le_bytes(position[i]);
        let at = base.saturating_add(i.saturating_mul(4usize));
        if at.saturating_add(4usize) <= buf.len() {
            buf[at] = bytes[0usize]; buf[at + 1usize] = bytes[1usize];
            buf[at + 2usize] = bytes[2usize]; buf[at + 3usize] = bytes[3usize];
        }
        i += 1usize;
    }
    i = 0usize;
    while i < 2usize {
        let bytes = f32::to_le_bytes(uv[i]);
        let at = base.saturating_add(16usize).saturating_add(i.saturating_mul(4usize));
        if at.saturating_add(4usize) <= buf.len() {
            buf[at] = bytes[0usize]; buf[at + 1usize] = bytes[1usize];
            buf[at + 2usize] = bytes[2usize]; buf[at + 3usize] = bytes[3usize];
        }
        i += 1usize;
    }
    i = 0usize;
    while i < 4usize {
        let bytes = f32::to_le_bytes(color[i]);
        let at = base.saturating_add(32usize).saturating_add(i.saturating_mul(4usize));
        if at.saturating_add(4usize) <= buf.len() {
            buf[at] = bytes[0usize]; buf[at + 1usize] = bytes[1usize];
            buf[at + 2usize] = bytes[2usize]; buf[at + 3usize] = bytes[3usize];
        }
        i += 1usize;
    }
    i = 0usize;
    while i < 4usize {
        let bytes = f32::to_le_bytes(color[i]);
        let at = base.saturating_add(48usize).saturating_add(i.saturating_mul(4usize));
        if at.saturating_add(4usize) <= buf.len() {
            buf[at] = bytes[0usize]; buf[at + 1usize] = bytes[1usize];
            buf[at + 2usize] = bytes[2usize]; buf[at + 3usize] = bytes[3usize];
        }
        i += 1usize;
    }
}

fn upload_texture(frame: &crate::bti::Frame) -> u64 {
    let width = frame.width;
    let height = frame.height;
    if width == 0usize || height == 0usize || width > 4096usize || height > 4096usize { return 0u64; }
    let needed = width.saturating_mul(height).saturating_mul(4usize);
    if frame.pixels.len() < needed { return 0u64; }
    let id = match crate::gamepkg::texture_create(width as u32, height as u32, 1u32, 1u32, false) {
        Ok(value) => value,
        Err(_) => return 0u64,
    };
    if id == 0u64 { return 0u64; }
    let region = crate::gamepkg::TextureRegion {
        mip: 0u32, layer: 0u32, x: 0u32, y: 0u32,
        width: width as u32, height: height as u32,
    };
    if crate::gamepkg::texture_write(id, region, &frame.pixels[0usize..needed]).is_err() {
        let _ = crate::gamepkg::gpu_release(id);
        return 0u64;
    }
    id
}

fn create_sampler() -> u64 {
    let descriptor = crate::gamepkg::Sampler {
        min_linear: true, mag_linear: true, mip_linear: false,
        address: [0u32, 0u32, 0u32], lod: [0.0f32, 32.0f32], anisotropy: 1u32,
    };
    match crate::gamepkg::sampler_create(&descriptor) {
        Ok(value) => value,
        Err(_) => 0u64,
    }
}
