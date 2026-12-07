// Bounded approximation of retail TPollutionManager initial coverage.
//
// The retail degree is a GPU pixel metric produced by TEV/decay passes. This
// module reads the disc ymap layer table and the initial pollution BMP, applies
// the retail layer setup, per-frame TEV change and counter correction, and keeps
// the resulting scalar plus plane-aware spray bounds for gameplay dispatch.
// Exact pixel-identical coverage is not claimed.

pub const POLLUTION_LAYER_CAP: usize = 12usize;
pub const POLLUTION_HIT_INCREASE: u32 = 64u32;
pub const POLLUTION_CLEAN_STEP: u32 = 48u32;
pub const POLLUTION_CLEAN_COOLDOWN: u32 = 6u32;
const BMP_PIXEL_BASE: usize = 0x436usize;
const EDGE_ALPHA: u32 = 50u32;
const LAYER_COUNTER_FIXED_COST: u32 = 8u32;
const FLAG_DECAY: u16 = 2u16;
const TYPE_FIRE: u16 = 1u16;
const TYPE_UNK7: u16 = 7u16;
const THRESHOLD_DEFAULT: u8 = 50u8;
const THRESHOLD_FIRE: u8 = 128u8;
const THRESHOLD_UNK7: u8 = 160u8;
const STEP_DEFAULT: u8 = 8u8;
const STEP_DECAY: u8 = 2u8;
const STAGE_MARE: u32 = 9u32;

pub struct PollutionLayer {
    pub plane_type: u16,
    pub pollution_type: u16,
    pub flags: u16,
    pub threshold: u8,
    pub step: u8,
    pub min_x: f32,
    pub min_y: f32,
    pub min_z: f32,
    pub max_x: f32,
    pub max_y: f32,
    pub max_z: f32,
    pub initial: u32,
}

impl Clone for PollutionLayer {
    fn clone(&self) -> PollutionLayer {
        PollutionLayer {
            plane_type: self.plane_type,
            pollution_type: self.pollution_type,
            flags: self.flags,
            threshold: self.threshold,
            step: self.step,
            min_x: self.min_x,
            min_y: self.min_y,
            min_z: self.min_z,
            max_x: self.max_x,
            max_y: self.max_y,
            max_z: self.max_z,
            initial: self.initial,
        }
    }
}

impl Copy for PollutionLayer {}

pub struct PollutionRuntime {
    pub loaded: u32,
    pub layer_count: u32,
    pub initial_degree: u32,
    pub layers: [PollutionLayer; POLLUTION_LAYER_CAP],
}

fn empty_layer() -> PollutionLayer {
    PollutionLayer {
        plane_type: 0u16,
        pollution_type: 0u16,
        flags: 0u16,
        threshold: THRESHOLD_DEFAULT,
        step: STEP_DEFAULT,
        min_x: 0.0f32,
        min_y: 0.0f32,
        min_z: 0.0f32,
        max_x: 0.0f32,
        max_y: 0.0f32,
        max_z: 0.0f32,
        initial: 0u32,
    }
}

pub fn empty() -> PollutionRuntime {
    let mut layers = [empty_layer(); POLLUTION_LAYER_CAP];
    let mut index = 0usize;
    while index < POLLUTION_LAYER_CAP {
        layers[index] = empty_layer();
        index += 1usize;
    }
    PollutionRuntime {
        loaded: 0u32,
        layer_count: 0u32,
        initial_degree: 0u32,
        layers: layers,
    }
}

fn edge_degree(height: &[u8], width: usize, height_count: usize, x: usize, y: usize) -> u32 {
    let mut edge_count = 0u32;
    let mut dy: i32 = -1i32;
    while dy <= 1i32 {
        let mut dx: i32 = -1i32;
        while dx <= 1i32 {
            if dx != 0i32 || dy != 0i32 {
                let nx = x as i32 + dx;
                let ny = y as i32 + dy;
                if nx >= 0i32 && ny >= 0i32 {
                    let ux = nx as usize;
                    let uy = ny as usize;
                    if ux < width && uy < height_count {
                        if height[uy * width + ux] == 0xffu8 {
                            edge_count = edge_count.saturating_add(1u32);
                        }
                    }
                }
            }
            dx = dx.saturating_add(1i32);
        }
        dy = dy.saturating_add(1i32);
    }
    edge_count
}

fn layer_threshold(pollution_type: u16) -> u8 {
    if pollution_type == TYPE_UNK7 {
        THRESHOLD_UNK7
    } else if pollution_type == TYPE_FIRE {
        THRESHOLD_FIRE
    } else {
        THRESHOLD_DEFAULT
    }
}

fn layer_step(flags: u16) -> u8 {
    if flags & FLAG_DECAY != 0u16 {
        STEP_DECAY
    } else {
        STEP_DEFAULT
    }
}

fn tev_changed_value(raw_depth: u8, edge_count: u32, pollution_type: u16,
                     flags: u16, threshold: u8, step: u8) -> u8 {
    // Retail initTexImage assigns depth - edge_degree * mEdgeAlpha into a u8,
    // so strong edges wrap instead of being clamped to zero.
    let penalty = edge_count.wrapping_mul(EDGE_ALPHA) as i32;
    let value = (raw_depth as i32 - penalty) as u8;
    if pollution_type == TYPE_UNK7 {
        if value > threshold {
            value.saturating_add(step)
        } else {
            value
        }
    } else if flags & FLAG_DECAY != 0u16 {
        if value > step {
            value - step
        } else {
            0u8
        }
    } else if value < threshold {
        if value > step {
            value - step
        } else {
            0u8
        }
    } else {
        value
    }
}

fn layer_initial(bmp: &[u8], height: &[u8], width: usize, height_count: usize,
                 pollution_type: u16, flags: u16, threshold: u8, step: u8,
                 border_excluded: bool) -> u32 {
    let mut total = 0u32;
    let mut y = 0usize;
    while y < height_count {
        let mut x = 0usize;
        while x < width {
            if !border_excluded
                || (x > 0usize && y > 0usize && x + 1usize < width && y + 1usize < height_count)
            {
                if height[y * width + x] < 0xffu8 {
                    let raw_depth = bmp[BMP_PIXEL_BASE + x + width * (height_count - 1usize - y)];
                    if raw_depth != 0u8 && tev_changed_value(
                        raw_depth,
                        edge_degree(height, width, height_count, x, y),
                        pollution_type,
                        flags,
                        threshold,
                        step,
                    ) != 0u8
                    {
                        total = total.saturating_add(1u32);
                    }
                }
            }
            x += 1usize;
        }
        y += 1usize;
    }
    total.saturating_sub(LAYER_COUNTER_FIXED_COST)
}

fn set_layer_bounds(layer: &mut PollutionLayer, left: f32, top: f32, right: f32, bottom: f32) {
    if layer.plane_type == 2u16 || layer.plane_type == 3u16 {
        layer.min_z = left;
        layer.max_z = right;
        layer.min_y = top;
        layer.max_y = bottom;
    } else if layer.plane_type == 4u16 || layer.plane_type == 5u16 {
        layer.min_x = left;
        layer.max_x = right;
        layer.min_y = top;
        layer.max_y = bottom;
    } else {
        layer.min_x = left;
        layer.max_x = right;
        layer.min_z = top;
        layer.max_z = bottom;
    }
}

pub fn parse_with_bmps(ymp: &[u8], bmps: &[&[u8]], stage: u32, _scenario: u32) -> PollutionRuntime {
    let mut result = empty();
    if ymp.len() < 8usize {
        return result;
    }
    let record_count = crate::bytes::be16(ymp, 0usize) as usize;
    let records_at = crate::bytes::be32(ymp, 4usize) as usize;
    if records_at > ymp.len() || record_count > POLLUTION_LAYER_CAP {
        return result;
    }
    result.loaded = 1u32;
    // TPollutionLayer::initTexImage excludes the outer texel ring on Mare.
    let border_excluded = stage == STAGE_MARE;
    let mut record_index = 0usize;
    while record_index < record_count {
        let at = records_at + record_index * 44usize;
        if at + 44usize > ymp.len() {
            break;
        }
        let pollution_type = crate::bytes::be16(ymp, at + 0x0usize) as u16;
        let flags = crate::bytes::be16(ymp, at + 0x2usize) as u16;
        let plane_type = crate::bytes::be16(ymp, at + 0x4usize) as u16;
        let log2_width = crate::bytes::be16(ymp, at + 0x20usize) as u32;
        let log2_height = crate::bytes::be16(ymp, at + 0x22usize) as u32;
        let map_at = crate::bytes::be32(ymp, at + 0x28usize) as usize;
        if log2_width > 9u32 || log2_height > 9u32 {
            record_index += 1usize;
            continue;
        }
        let width = 1usize << (log2_width as usize);
        let height_count = 1usize << (log2_height as usize);
        let texels = width * height_count;
        if map_at > ymp.len() || texels > ymp.len() - map_at {
            record_index += 1usize;
            continue;
        }
        let bmp = if record_index < bmps.len() && !bmps[record_index].is_empty() {
            bmps[record_index]
        } else if bmps.is_empty() {
            &[]
        } else {
            bmps[0]
        };
        if BMP_PIXEL_BASE > bmp.len() || texels > bmp.len() - BMP_PIXEL_BASE {
            record_index += 1usize;
            continue;
        }
        let threshold = layer_threshold(pollution_type);
        let step = layer_step(flags);
        let initial = layer_initial(
            bmp,
            &ymp[map_at..map_at + texels],
            width,
            height_count,
            pollution_type,
            flags,
            threshold,
            step,
            border_excluded,
        );
        let layer_index = result.layer_count as usize;
        let layer = &mut result.layers[layer_index];
        layer.plane_type = plane_type;
        layer.pollution_type = pollution_type;
        layer.flags = flags;
        layer.threshold = threshold;
        layer.step = step;
        set_layer_bounds(
            layer,
            f32::from_bits(crate::bytes::be32(ymp, at + 0x10usize) as u32),
            f32::from_bits(crate::bytes::be32(ymp, at + 0x14usize) as u32),
            f32::from_bits(crate::bytes::be32(ymp, at + 0x18usize) as u32),
            f32::from_bits(crate::bytes::be32(ymp, at + 0x1cusize) as u32),
        );
        layer.initial = initial;
        result.initial_degree = result.initial_degree.saturating_add(initial);
        result.layer_count = result.layer_count.saturating_add(1u32);
        record_index += 1usize;
    }
    result
}

pub fn parse_with_context(ymp: &[u8], bmp: &[u8], stage: u32, scenario: u32) -> PollutionRuntime {
    let bmps: [&[u8]; POLLUTION_LAYER_CAP] = [bmp; POLLUTION_LAYER_CAP];
    parse_with_bmps(ymp, &bmps, stage, scenario)
}

pub fn parse(ymp: &[u8], bmp: &[u8]) -> PollutionRuntime {
    parse_with_context(ymp, bmp, 0u32, 0u32)
}

pub fn spray_inside(runtime: &PollutionRuntime, x: f32, z: f32) -> bool {
    let mut index = 0usize;
    while index < runtime.layer_count as usize {
        let layer = &runtime.layers[index];
        if x >= layer.min_x && x <= layer.max_x && z >= layer.min_z && z <= layer.max_z {
            return true;
        }
        index += 1usize;
    }
    false
}

fn in_area_size(value: f32, min: f32, max: f32, size: f32) -> bool {
    value >= min - size && value <= max + size
}

pub fn spray_contains(runtime: &PollutionRuntime, x: f32, y: f32, z: f32, size: f32) -> bool {
    let mut index = 0usize;
    while index < runtime.layer_count as usize {
        let layer = &runtime.layers[index];
        let inside = if layer.plane_type == 2u16 || layer.plane_type == 3u16 {
            in_area_size(z, layer.min_z, layer.max_z, size)
                && in_area_size(y, layer.min_y, layer.max_y, size)
        } else if layer.plane_type == 4u16 || layer.plane_type == 5u16 {
            in_area_size(x, layer.min_x, layer.max_x, size)
                && in_area_size(y, layer.min_y, layer.max_y, size)
        } else {
            in_area_size(x, layer.min_x, layer.max_x, size)
                && in_area_size(z, layer.min_z, layer.max_z, size)
        };
        if inside {
            return true;
        }
        index += 1usize;
    }
    false
}
