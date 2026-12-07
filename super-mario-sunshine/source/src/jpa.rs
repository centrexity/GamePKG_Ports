pub const TAG_BEM1: u32 = 0x42454d31u32;
pub const TAG_BSP1: u32 = 0x42535031u32;
pub const TAG_ESP1: u32 = 0x45535031u32;
pub const TAG_FLD1: u32 = 0x464c4431u32;
pub const TAG_TEX1: u32 = 0x54455831u32;
pub const TAG_KFA1: u32 = 0x4b464131u32;
pub const TAG_SSP1: u32 = 0x53535031u32;
pub const TAG_ETX1: u32 = 0x45545831u32;

pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Clone for Color {
    fn clone(&self) -> Color {
        Color { r: self.r, g: self.g, b: self.b, a: self.a }
    }
}
impl Copy for Color {}

pub struct ColorTable {
    pub colors: [Color; 64usize],
    pub count: usize,
}

impl Clone for ColorTable {
    fn clone(&self) -> ColorTable {
        ColorTable { colors: self.colors, count: self.count }
    }
}
impl Copy for ColorTable {}

pub struct Chunk {
    pub tag: u32,
    pub offset: usize,
    pub length: usize,
}
impl Clone for Chunk {
    fn clone(&self) -> Chunk {
        Chunk { tag: self.tag.clone(), offset: self.offset.clone(), length: self.length.clone() }
    }
}


pub struct Bem {
    pub valid: bool,
    pub scale_x: f32,
    pub scale_y: f32,
    pub scale_z: f32,
    pub trans_x: f32,
    pub trans_y: f32,
    pub trans_z: f32,
    pub rot_x: i16,
    pub rot_y: i16,
    pub rot_z: i16,
    pub volume_type: u8,
    pub interval: u8,
    pub subdivision: u16,
    pub rate: f32,
    pub rate_rnd: f32,
    pub max_frame: i16,
    pub start_frame: i16,
    pub volume_size: u16,
    pub sweep: f32,
    pub min_radius: f32,
    pub life: f32,
    pub life_rnd: f32,
    pub weight: f32,
    pub weight_rnd: f32,
    pub moment: f32,
    pub moment_rnd: f32,
    pub air: f32,
    pub air_rnd: f32,
    pub vel_omni: f32,
    pub vel_axis: f32,
    pub vel_rnd: f32,
    pub vel_dir: f32,
    pub accel: f32,
    pub dir_x: f32,
    pub dir_y: f32,
    pub dir_z: f32,
    pub spread: f32,
    pub flags: u32,
    pub key_mask: u32,
}

pub struct Bsp {
    pub valid: bool,
    pub shape_type: u8,
    pub size_y: f32,
    pub size_x: f32,
    pub tev: u8,
    pub blend_mode: u8,
    pub blend_src: u8,
    pub blend_dst: u8,
    pub blend_op: u8,
    pub alpha_comp0: u8,
    pub alpha_ref0: u8,
    pub alpha_op: u8,
    pub alpha_comp1: u8,
    pub alpha_ref1: u8,
    pub z_comp_loc: u8,
    pub z_test: u8,
    pub z_compare: u8,
    pub z_write: bool,
    pub flags: u8,
    pub texture_anm_count: u8,
    pub texture_index: u8,
    pub color_max: u16,
    pub color_calc: u8,
    pub prm_flags: u8,
    pub env_flags: u8,
    pub prm_color: Color,
    pub env_color: Color,
    pub prm_table: ColorTable,
    pub env_table: ColorTable,
}

pub struct Esp {
    pub valid: bool,
    pub alpha_in_timing: f32,
    pub alpha_out_timing: f32,
    pub alpha_in_value: f32,
    pub alpha_base_value: f32,
    pub alpha_end_value: f32,
    pub alpha_enable: u8,
    pub alpha_wave_enable: u8,
    pub wave_type: u8,
    pub wave_param0: f32,
    pub wave_param1: f32,
    pub wave_param2: f32,
    pub alpha_wave_random: f32,
    pub random_scale: f32,
    pub scale_enable: u8,
    pub scale_anm_flags: u8,
    pub scale_in_timing: f32,
    pub scale_out_timing: f32,
    pub scale_in_x: f32,
    pub scale_in_y: f32,
    pub scale_out_x: f32,
    pub scale_out_y: f32,
    pub scale_increase_x: f32,
    pub scale_increase_y: f32,
    pub scale_decrease_x: f32,
    pub scale_decrease_y: f32,
    pub alpha_increase: f32,
    pub alpha_decrease: f32,
    pub rotate_enable: u8,
    pub rotate_angle: f32,
    pub rotate_speed: f32,
    pub rotate_random_angle: f32,
    pub rotate_random_speed: f32,
    pub rotate_direction: f32,
}

pub struct Fld {
    pub valid: bool,
    pub kind: u8,
    pub vel_type: u8,
    pub cycle: u8,
    pub status: u8,
    pub flags: u16,
    pub mag: f32,
    pub mag_rnd: f32,
    pub max_dist: f32,
    pub pos_x: f32,
    pub pos_y: f32,
    pub pos_z: f32,
    pub dir_x: f32,
    pub dir_y: f32,
    pub dir_z: f32,
    pub param0: f32,
    pub param1: f32,
    pub param2: u32,
    pub fade_in_end: f32,
    pub fade_out_start: f32,
    pub fade_in_start: f32,
    pub fade_out_end: f32,
}
impl Clone for Fld {
    fn clone(&self) -> Fld {
        Fld { valid: self.valid.clone(), kind: self.kind.clone(), vel_type: self.vel_type.clone(), cycle: self.cycle.clone(), status: self.status.clone(), flags: self.flags.clone(), mag: self.mag.clone(), mag_rnd: self.mag_rnd.clone(), max_dist: self.max_dist.clone(), pos_x: self.pos_x.clone(), pos_y: self.pos_y.clone(), pos_z: self.pos_z.clone(), dir_x: self.dir_x.clone(), dir_y: self.dir_y.clone(), dir_z: self.dir_z.clone(), param0: self.param0.clone(), param1: self.param1.clone(), param2: self.param2.clone(), fade_in_end: self.fade_in_end.clone(), fade_out_start: self.fade_out_start.clone(), fade_in_start: self.fade_in_start.clone(), fade_out_end: self.fade_out_end.clone() }
    }
}


pub struct Tex {
    pub name: [u8; 20usize],
    pub data_offset: usize,
    pub data_length: usize,
}
impl Clone for Tex {
    fn clone(&self) -> Tex {
        Tex { name: self.name.clone(), data_offset: self.data_offset.clone(), data_length: self.data_length.clone() }
    }
}


pub struct Jpa {
    pub valid: bool,
    pub chunk_count: usize,
    pub chunks: Vec<Chunk>,
    pub bem: Bem,
    pub bsp: Bsp,
    pub esp: Esp,
    pub fields: Vec<Fld>,
    pub textures: Vec<Tex>,
}

fn be16(data: &[u8], at: usize) -> u16 {
    if at.saturating_add(2usize) > data.len() { return 0u16; }
    ((data[at] as u16) << 8u32) | data[at + 1usize] as u16
}

fn be32(data: &[u8], at: usize) -> u32 {
    if at.saturating_add(4usize) > data.len() { return 0u32; }
    ((data[at] as u32) << 24u32)
        | ((data[at + 1usize] as u32) << 16u32)
        | ((data[at + 2usize] as u32) << 8u32)
        | data[at + 3usize] as u32
}

fn s16_at(data: &[u8], at: usize) -> i16 {
    be16(data, at) as i16
}

fn f32_at(data: &[u8], at: usize) -> f32 {
    f32::from_bits(be32(data, at))
}

fn fixed(value: i16) -> f32 {
    if value == 0x7fff { return 1.0f32; }
    let raw = value as f32 * 100000.0f32 / 32768.0f32;
    raw.round() / 100000.0f32
}

fn fixed_at(data: &[u8], at: usize) -> f32 {
    fixed(s16_at(data, at))
}

fn jpa_color_at(data: &[u8], at: usize) -> Color {
    Color {
        r: *data.get(at).unwrap_or(&0u8),
        g: *data.get(at + 1usize).unwrap_or(&0u8),
        b: *data.get(at + 2usize).unwrap_or(&0u8),
        a: *data.get(at + 3usize).unwrap_or(&0u8),
    }
}

fn clamp_u8(value: f32) -> u8 {
    if value <= 0.0f32 { return 0u8; }
    if value >= 255.0f32 { return 255u8; }
    value as u8
}

fn empty_table(fallback: Color) -> ColorTable {
    ColorTable { colors: [fallback; 64usize], count: 1usize }
}

fn read_table(chunk: &[u8], offset: usize, key_count: u8, max_frame: u16, fallback: Color) -> ColorTable {
    let mut table = empty_table(fallback);
    let key_limit = key_count as usize;
    if key_limit == 0usize || key_limit > 16usize { return table; }
    let mut colors = [fallback; 16usize];
    let mut indices = [0usize; 16usize];
    let mut key = 0usize;
    while key < key_limit {
        let at = offset.saturating_add(key.saturating_mul(8usize));
        let index = be16(chunk, at) as usize;
        indices[key] = if index < 64usize { index } else { 63usize };
        colors[key] = jpa_color_at(chunk, at + 2usize);
        key += 1usize;
    }
    let mut frame_count = max_frame as usize + 1usize;
    if frame_count == 0usize || frame_count > 64usize { frame_count = 64usize; }
    table.count = frame_count;
    let mut frame = 0usize;
    let mut key_cursor = 0usize;
    while frame < frame_count {
        while key_cursor < key_limit && indices[key_cursor] < frame { key_cursor += 1usize; }
        if key_cursor >= key_limit {
            table.colors[frame] = colors[key_limit - 1usize];
        } else if frame == indices[key_cursor] || key_cursor == 0usize {
            table.colors[frame] = colors[key_cursor];
        } else {
            let previous = key_cursor - 1usize;
            let first = indices[previous];
            let last = indices[key_cursor];
            let span = if last > first { (last - first) as f32 } else { 1.0f32 };
            let t = (frame - first) as f32 / span;
            table.colors[frame] = Color {
                r: clamp_u8(colors[previous].r as f32 + (colors[key_cursor].r as f32 - colors[previous].r as f32) * t),
                g: clamp_u8(colors[previous].g as f32 + (colors[key_cursor].g as f32 - colors[previous].g as f32) * t),
                b: clamp_u8(colors[previous].b as f32 + (colors[key_cursor].b as f32 - colors[previous].b as f32) * t),
                a: clamp_u8(colors[previous].a as f32 + (colors[key_cursor].a as f32 - colors[previous].a as f32) * t),
            };
        }
        frame += 1usize;
    }
    table
}

impl ColorTable {
    pub fn sample(&self, progress: f32) -> Color {
        if self.count == 0usize { return self.colors[0usize]; }
        let mut frame = (progress * self.count as f32) as usize;
        if frame >= self.count { frame = self.count - 1usize; }
        self.colors[frame]
    }
}

fn empty_bem() -> Bem {
    Bem {
        valid: false,
        scale_x: 1.0f32, scale_y: 1.0f32, scale_z: 1.0f32,
        trans_x: 0.0f32, trans_y: 0.0f32, trans_z: 0.0f32,
        rot_x: 0i16, rot_y: 0i16, rot_z: 0i16,
        volume_type: 4u8, interval: 0u8, subdivision: 1u16,
        rate: 1.0f32, rate_rnd: 0.0f32, max_frame: 0i16, start_frame: 0i16,
        volume_size: 0u16, sweep: 0.0f32, min_radius: 0.0f32,
        life: 1.0f32, life_rnd: 0.0f32, weight: 1.0f32, weight_rnd: 0.0f32,
        moment: 0.0f32, moment_rnd: 0.0f32, air: 1.0f32, air_rnd: 0.0f32,
        vel_omni: 0.0f32, vel_axis: 0.0f32, vel_rnd: 0.0f32, vel_dir: 0.0f32,
        accel: 0.0f32, dir_x: 0.0f32, dir_y: 1.0f32, dir_z: 0.0f32,
        spread: 0.0f32, flags: 0u32, key_mask: 0u32,
    }
}

fn parse_bem(chunk: &[u8]) -> Bem {
    let mut out = empty_bem();
    if chunk.len() < 0x74usize { return out; }
    out.valid = true;
    out.scale_x = f32_at(chunk, 0x0cusize);
    out.scale_y = f32_at(chunk, 0x10usize);
    out.scale_z = f32_at(chunk, 0x14usize);
    out.trans_x = f32_at(chunk, 0x18usize);
    out.trans_y = f32_at(chunk, 0x1cusize);
    out.trans_z = f32_at(chunk, 0x20usize);
    out.rot_x = s16_at(chunk, 0x24usize);
    out.rot_y = s16_at(chunk, 0x26usize);
    out.rot_z = s16_at(chunk, 0x28usize);
    out.volume_type = *chunk.get(0x2ausize).unwrap_or(&4u8);
    out.interval = *chunk.get(0x2busize).unwrap_or(&0u8);
    out.subdivision = be16(chunk, 0x2eusize);
    out.rate = f32_at(chunk, 0x30usize);
    out.rate_rnd = fixed_at(chunk, 0x34usize);
    out.max_frame = s16_at(chunk, 0x36usize);
    out.start_frame = s16_at(chunk, 0x38usize);
    out.volume_size = be16(chunk, 0x3ausize);
    out.sweep = fixed_at(chunk, 0x3cusize);
    out.min_radius = fixed_at(chunk, 0x3eusize);
    out.life = s16_at(chunk, 0x40usize) as f32;
    out.life_rnd = fixed_at(chunk, 0x42usize);
    out.weight = fixed_at(chunk, 0x44usize);
    out.weight_rnd = fixed_at(chunk, 0x46usize);
    out.moment = fixed_at(chunk, 0x48usize);
    out.moment_rnd = fixed_at(chunk, 0x4ausize);
    out.air = fixed_at(chunk, 0x4cusize);
    out.air_rnd = fixed_at(chunk, 0x4eusize);
    out.vel_omni = f32_at(chunk, 0x50usize);
    out.vel_axis = f32_at(chunk, 0x54usize);
    out.vel_rnd = f32_at(chunk, 0x58usize);
    out.vel_dir = f32_at(chunk, 0x5cusize);
    out.accel = f32_at(chunk, 0x60usize);
    out.dir_x = fixed_at(chunk, 0x64usize);
    out.dir_y = fixed_at(chunk, 0x66usize);
    out.dir_z = fixed_at(chunk, 0x68usize);
    out.spread = fixed_at(chunk, 0x6ausize);
    out.flags = be32(chunk, 0x6cusize);
    out.key_mask = be32(chunk, 0x70usize);
    out
}

fn empty_bsp() -> Bsp {
    let white = Color { r: 255u8, g: 255u8, b: 255u8, a: 255u8 };
    Bsp {
        valid: false, shape_type: 2u8, size_y: 1.0f32, size_x: 1.0f32,
        tev: 0u8, blend_mode: 0u8, blend_src: 1u8, blend_dst: 0u8, blend_op: 0u8,
        alpha_comp0: 7u8, alpha_ref0: 0u8, alpha_op: 0u8,
        alpha_comp1: 7u8, alpha_ref1: 0u8,
        z_comp_loc: 0u8, z_test: 1u8, z_compare: 3u8, z_write: false,
        flags: 0u8, texture_anm_count: 0u8, texture_index: 0u8,
        color_max: 0u16, color_calc: 0u8, prm_flags: 0u8, env_flags: 0u8,
        prm_color: white, env_color: white,
        prm_table: empty_table(white), env_table: empty_table(white),
    }
}

fn parse_bsp(chunk: &[u8]) -> Bsp {
    let mut out = empty_bsp();
    if chunk.len() < 0x70usize { return out; }
    out.valid = true;
    out.size_y = f32_at(chunk, 0x18usize);
    out.size_x = f32_at(chunk, 0x1cusize);
    out.shape_type = *chunk.get(0x24usize).unwrap_or(&2u8);
    out.tev = *chunk.get(0x30usize).unwrap_or(&0u8);
    out.blend_mode = *chunk.get(0x35usize).unwrap_or(&0u8);
    out.blend_src = *chunk.get(0x36usize).unwrap_or(&1u8);
    out.blend_dst = *chunk.get(0x37usize).unwrap_or(&0u8);
    out.blend_op = *chunk.get(0x38usize).unwrap_or(&0u8);
    out.alpha_comp0 = *chunk.get(0x39usize).unwrap_or(&7u8);
    out.alpha_ref0 = *chunk.get(0x3ausize).unwrap_or(&0u8);
    out.alpha_op = *chunk.get(0x3busize).unwrap_or(&0u8);
    out.alpha_comp1 = *chunk.get(0x3cusize).unwrap_or(&7u8);
    out.alpha_ref1 = *chunk.get(0x3dusize).unwrap_or(&0u8);
    out.z_comp_loc = *chunk.get(0x3eusize).unwrap_or(&0u8);
    out.z_test = *chunk.get(0x3fusize).unwrap_or(&1u8);
    out.z_compare = *chunk.get(0x40usize).unwrap_or(&3u8);
    out.z_write = (chunk[0x41usize] & 1u8) != 0u8;
    out.flags = chunk[0x44usize];
    out.texture_anm_count = chunk[0x4eusize];
    out.texture_index = chunk[0x4fusize];
    out.color_max = be16(chunk, 0x5cusize);
    out.color_calc = chunk[0x5eusize];
    out.prm_flags = chunk[0x60usize];
    out.env_flags = chunk[0x61usize];
    out.prm_color = jpa_color_at(chunk, 0x64usize);
    out.env_color = jpa_color_at(chunk, 0x68usize);
    let prm_count = chunk[0x62usize];
    let env_count = chunk[0x63usize];
    out.prm_table = read_table(chunk, be16(chunk, 0x14usize) as usize, prm_count, out.color_max, out.prm_color);
    out.env_table = read_table(chunk, be16(chunk, 0x16usize) as usize, env_count, out.color_max, out.env_color);
    out
}

fn empty_esp() -> Esp {
    Esp {
        valid: false,
        alpha_in_timing: 0.0f32, alpha_out_timing: 1.0f32,
        alpha_in_value: 1.0f32, alpha_base_value: 1.0f32, alpha_end_value: 1.0f32,
        alpha_enable: 0u8, alpha_wave_enable: 0u8, wave_type: 0u8,
        wave_param0: 0.0f32, wave_param1: 0.0f32, wave_param2: 0.0f32,
        alpha_wave_random: 0.0f32, random_scale: 0.0f32,
        scale_enable: 0u8, scale_anm_flags: 0u8,
        scale_in_timing: 0.0f32, scale_out_timing: 1.0f32,
        scale_in_x: 1.0f32, scale_in_y: 1.0f32,
        scale_out_x: 1.0f32, scale_out_y: 1.0f32,
        scale_increase_x: 1.0f32, scale_increase_y: 1.0f32,
        scale_decrease_x: 1.0f32, scale_decrease_y: 1.0f32,
        alpha_increase: 1.0f32, alpha_decrease: 1.0f32,
        rotate_enable: 0u8, rotate_angle: 0.0f32, rotate_speed: 0.0f32,
        rotate_random_angle: 0.0f32, rotate_random_speed: 0.0f32,
        rotate_direction: 0.0f32,
    }
}

fn parse_esp(chunk: &[u8]) -> Esp {
    let mut out = empty_esp();
    if chunk.len() < 0x66usize { return out; }
    out.valid = true;
    out.alpha_in_timing = fixed_at(chunk, 0x14usize);
    out.alpha_out_timing = fixed_at(chunk, 0x16usize);
    out.alpha_in_value = fixed_at(chunk, 0x18usize);
    out.alpha_base_value = fixed_at(chunk, 0x1ausize);
    out.alpha_end_value = fixed_at(chunk, 0x1cusize);
    out.alpha_enable = chunk[0x1eusize] & 1u8;
    out.alpha_wave_enable = chunk[0x1eusize] & 2u8;
    out.wave_type = chunk[0x1fusize];
    out.wave_param0 = fixed_at(chunk, 0x20usize);
    out.wave_param1 = fixed_at(chunk, 0x22usize);
    out.wave_param2 = fixed_at(chunk, 0x24usize);
    out.alpha_wave_random = fixed_at(chunk, 0x26usize);
    out.alpha_increase = if out.alpha_in_timing != 0.0f32 {
        (out.alpha_base_value - out.alpha_in_value) / out.alpha_in_timing
    } else { 1.0f32 };
    out.alpha_decrease = if out.alpha_out_timing != 1.0f32 {
        (out.alpha_end_value - out.alpha_base_value) / (1.0f32 - out.alpha_out_timing)
    } else { 1.0f32 };
    out.random_scale = fixed_at(chunk, 0x34usize);
    out.scale_in_timing = fixed_at(chunk, 0x36usize);
    out.scale_out_timing = fixed_at(chunk, 0x38usize);
    out.scale_in_y = fixed_at(chunk, 0x3ausize) * 10.0f32;
    out.scale_out_y = fixed_at(chunk, 0x3eusize) * 10.0f32;
    out.scale_in_x = fixed_at(chunk, 0x44usize) * 10.0f32;
    out.scale_out_x = fixed_at(chunk, 0x48usize) * 10.0f32;
    out.scale_enable = chunk[0x4eusize] & 1u8;
    out.scale_anm_flags = chunk[0x4eusize];
    out.rotate_angle = fixed_at(chunk, 0x5ausize);
    out.rotate_speed = fixed_at(chunk, 0x5cusize);
    out.rotate_random_speed = fixed_at(chunk, 0x5eusize);
    out.rotate_random_angle = fixed_at(chunk, 0x60usize);
    out.rotate_direction = fixed_at(chunk, 0x62usize);
    out.rotate_enable = chunk[0x64usize];
    out.scale_increase_x = if out.scale_in_timing != 0.0f32 {
        (1.0f32 - out.scale_in_x) / out.scale_in_timing
    } else { 1.0f32 };
    out.scale_increase_y = if out.scale_in_timing != 0.0f32 {
        (1.0f32 - out.scale_in_y) / out.scale_in_timing
    } else { 1.0f32 };
    out.scale_decrease_x = if out.scale_out_timing != 1.0f32 {
        (out.scale_out_x - 1.0f32) / (1.0f32 - out.scale_out_timing)
    } else { 1.0f32 };
    out.scale_decrease_y = if out.scale_out_timing != 1.0f32 {
        (out.scale_out_y - 1.0f32) / (1.0f32 - out.scale_out_timing)
    } else { 1.0f32 };
    out
}

fn empty_fld() -> Fld {
    Fld {
        valid: false, kind: 0u8, vel_type: 0u8, cycle: 0u8, status: 0u8, flags: 0u16,
        mag: 0.0f32, mag_rnd: 0.0f32, max_dist: 0.0f32,
        pos_x: 0.0f32, pos_y: 0.0f32, pos_z: 0.0f32,
        dir_x: 0.0f32, dir_y: 0.0f32, dir_z: 0.0f32,
        param0: 0.0f32, param1: 0.0f32, param2: 0u32,
        fade_in_end: 0.0f32, fade_out_start: 1.0f32,
        fade_in_start: 0.0f32, fade_out_end: 1.0f32,
    }
}

fn parse_fld(chunk: &[u8]) -> Fld {
    let mut out = empty_fld();
    if chunk.len() < 0x4cusize { return out; }
    out.valid = true;
    out.kind = chunk[0x0cusize];
    out.vel_type = chunk[0x0dusize];
    out.cycle = chunk[0x0eusize];
    out.status = chunk[0x0fusize];
    out.flags = be16(chunk, 0x10usize);
    out.mag = f32_at(chunk, 0x14usize);
    out.mag_rnd = f32_at(chunk, 0x18usize);
    out.max_dist = f32_at(chunk, 0x1cusize);
    out.pos_x = f32_at(chunk, 0x20usize);
    out.pos_y = f32_at(chunk, 0x24usize);
    out.pos_z = f32_at(chunk, 0x28usize);
    out.dir_x = f32_at(chunk, 0x2cusize);
    out.dir_y = f32_at(chunk, 0x30usize);
    out.dir_z = f32_at(chunk, 0x34usize);
    out.param0 = f32_at(chunk, 0x38usize);
    out.param1 = f32_at(chunk, 0x3cusize);
    out.param2 = be32(chunk, 0x40usize);
    out.fade_in_end = fixed_at(chunk, 0x44usize);
    out.fade_out_start = fixed_at(chunk, 0x46usize);
    out.fade_in_start = fixed_at(chunk, 0x48usize);
    out.fade_out_end = fixed_at(chunk, 0x4ausize);
    out
}

fn empty_tex() -> Tex {
    Tex { name: [0u8; 20usize], data_offset: 0usize, data_length: 0usize }
}

fn parse_tex(chunk: &[u8], base_offset: usize) -> Tex {
    let mut out = empty_tex();
    let mut i = 0usize;
    while i < 20usize {
        out.name[i] = *chunk.get(0x0cusize + i).unwrap_or(&0u8);
        i += 1usize;
    }
    if chunk.len() > 0x20usize {
        out.data_offset = base_offset.saturating_add(0x20usize);
        out.data_length = chunk.len() - 0x20usize;
    }
    out
}

impl Jpa {
    pub fn empty() -> Jpa {
        Jpa {
            valid: false, chunk_count: 0usize, chunks: Vec::new(),
            bem: empty_bem(), bsp: empty_bsp(), esp: empty_esp(),
            fields: Vec::new(), textures: Vec::new(),
        }
    }

    pub fn parse(data: &[u8]) -> Jpa {
        let mut out = Jpa::empty();
        if data.len() < 0x20usize { return out; }
        if be32(data, 0usize) != 0x4a454646u32 || be32(data, 4usize) != 0x6a706131u32 { return out; }
        let declared = be32(data, 0x08usize) as usize;
        if declared == 0usize || declared > data.len() { return out; }
        let chunk_total = be32(data, 0x0cusize) as usize;
        if chunk_total == 0usize || chunk_total > 256usize { return out; }
        let mut at = 0x20usize;
        let mut index = 0usize;
        while index < chunk_total {
            if at.saturating_add(8usize) > data.len() { break; }
            let size = be32(data, at + 4usize) as usize;
            if size < 0x20usize || size > 0x100000usize || at.saturating_add(size) > data.len() { break; }
            let tag = be32(data, at);
            let chunk = &data[at..at + size];
            { let __push_value = Chunk { tag: tag, offset: at, length: size }; let __push_at = out.chunks.len(); out.chunks.resize(__push_at + 1usize, __push_value.clone()); out.chunks[__push_at] = __push_value; };
            if tag == TAG_BEM1 && !out.bem.valid { out.bem = parse_bem(chunk); }
            if tag == TAG_BSP1 && !out.bsp.valid { out.bsp = parse_bsp(chunk); }
            if tag == TAG_ESP1 && !out.esp.valid { out.esp = parse_esp(chunk); }
            if tag == TAG_FLD1 && out.fields.len() < 16usize { { let __push_value = parse_fld(chunk); let __push_at = out.fields.len(); out.fields.resize(__push_at + 1usize, __push_value.clone()); out.fields[__push_at] = __push_value; }; }
            if tag == TAG_TEX1 && out.textures.len() < 16usize { { let __push_value = parse_tex(chunk, at); let __push_at = out.textures.len(); out.textures.resize(__push_at + 1usize, __push_value.clone()); out.textures[__push_at] = __push_value; }; }
            at += size;
            index += 1usize;
        }
        out.chunk_count = index;
        out.valid = index == chunk_total && out.bem.valid && out.bsp.valid;
        out
    }

    pub fn texture_bytes<'a>(&self, data: &'a [u8], index: usize) -> Option<&'a [u8]> {
        if index >= self.textures.len() { return None; }
        let tex = &self.textures[index];
        let start = tex.data_offset;
        let end = start.saturating_add(tex.data_length);
        if tex.data_length == 0usize || start < 0x20usize || end > data.len() { return None; }
        Some(&data[start..end])
    }
}
