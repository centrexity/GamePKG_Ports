pub const SFX_NOZZLE: u32 = 0x00000811u32;
pub const SFX_SPRAY: u32 = 0x00000805u32;
pub const SFX_JUMP: u32 = 0x00007807u32;
pub const SFX_ROCKET: u32 = 0x0000081bu32;
pub const SFX_REFILL: u32 = 0x00004807u32;
pub const SFX_PROJECTILE: u32 = 0x0000180eu32;
pub const SFX_KUKKU_SHOT: u32 = 0x000028f3u32;
pub const SFX_TELSA_REVEAL: u32 = 0x00002937u32;
pub const SFX_CHECKPOINT: u32 = 0x0000302fu32;
pub const SFX_SWITCH: u32 = 0x0000384cu32;
pub const SFX_PROBLEM_SOLVED: u32 = 0x00004847u32;
pub const SFX_HURT: u32 = 0x00004823u32;
pub const SFX_HEAL: u32 = 0x00004801u32;
pub const SFX_STOMP: u32 = 0x00001818u32;
pub const SFX_RESPAWN: u32 = 0x0000781bu32;
pub const SFX_COMPLETE: u32 = 0x00004814u32;
pub const SFX_COIN: u32 = 0x00004811u32;
pub const SFX_ONE_UP: u32 = 0x00004841u32;
pub const SFX_W_HIT_OK: u32 = 0x00006802u32;
pub const SFX_MV_CHAO: u32 = 0x00007914u32;
pub const SFX_TITLE_M: u32 = 0x00002972u32;
pub const SFX_TO_WATER: u32 = 0x0000286du32;

const SFX_RATE: u32 = 32000u32;
const SFX_VOICES: usize = 8usize;
const SFX_TICKS: u32 = 6000u32;
const SFX_SECONDS: u32 = 16u32;
const SFX_SUBMIT_FRAMES: usize = 1600usize;
const SFX_QUEUE_TARGET: u64 = 8u64;
const SFX_MAX_VOLUME_DISTANCE: f32 = 1200.0f32;
const SFX_GAIN_MAX: u32 = 128u32;
const SFX_CATEGORY_MAX_DISTANCE: [f32; 16usize] = [
    8000.0f32, 8000.0f32, 6000.0f32, 6000.0f32, 12000.0f32, 12000.0f32,
    7000.0f32, 8000.0f32, 6000.0f32, 8000.0f32, 8000.0f32, 8000.0f32,
    8000.0f32, 8000.0f32, 8000.0f32, 8000.0f32,
];
const SFX_CATEGORY_VOLUME: [f32; 16usize] = [
    0.76f32, 1.0f32, 1.0f32, 0.81f32, 0.84f32, 0.59f32, 0.90f32, 1.0f32,
    0.76f32, 1.0f32, 1.0f32, 1.0f32, 1.0f32, 1.0f32, 1.0f32, 1.0f32,
];
const SFX_CATEGORY_NEAR_LIMIT: [f32; 16usize] = [
    150.0f32, 150.0f32, 500.0f32, 500.0f32, 500.0f32, 500.0f32,
    500.0f32, 500.0f32, 500.0f32, 500.0f32, 500.0f32, 500.0f32,
    500.0f32, 500.0f32, 500.0f32, 500.0f32,
];
const SFX_SE_SW_NO_DISTANCE_VOLUME: u32 = 0x00000002u32;
const SFX_SE_SW_DISTANCE_CURVE_MASK: u32 = 0x00000007u32;
const SFX_SE_SW_DISTANCE_CURVE_SHIFT: u32 = 16u32;
// Retail MSSeSwBit random-volume fields. MSound::setSeExtParameter only draws
// from JALCalc::getRandom when the P-slope mask is nonzero.
const SFX_SE_SW_RANDOM_VOLUME_MASK: u32 = 0x00c00000u32;
const SFX_SE_SW_RANDOM_VOLUME_P_SHIFT: u32 = 22u32;
const SFX_SE_SW_RANDOM_VOLUME_C_SHIFT: u32 = 24u32;
const SFX_SE_SW_RANDOM_VOLUME_A_SHIFT: u32 = 26u32;
const SFX_RANDOM_VOLUME_AMPLITUDES: [f32; 4usize] = [
    0.25f32, 0.50f32, 0.75f32, 1.00f32,
];
const SFX_RANDOM_VOLUME_C_SLOPES: [f32; 4usize] = [
    1.00f32, 1.50f32, 2.00f32, 4.00f32,
];
const SFX_RANDOM_VOLUME_P_SLOPES: [f32; 4usize] = [
    0.00f32, 0.25f32, 0.50f32, 0.75f32,
];
const SFX_RANDOM_VOLUME_AMPLITUDE_SCALE: f32 = 0.5f32;
const SFX_DISC_ID_LIMIT: usize = 48usize;
const SFX_LOAD_ID_LIMIT: usize = 64usize;
const MUSIC_TRACKS: usize = 3usize;
const MUSIC_GAIN_MAX: u32 = 128u32;
pub const MUSIC_MASTER_VOLUME: f64 = 0.75f64;
const MUSIC_BGM_CHUBOSS_ID: u32 = 0x8001000Au32;
const MUSIC_BGM_BOSS_ID: u32 = 0x8001000Cu32;
const MUSIC_BGM_BOSSHANA_ID: u32 = 0x80010028u32;
const MUSIC_MIX_FRAMES: usize = 1024usize;

// Retail MSBgm keeps three independent handles. The port has no per-voice DSP
// automation, so fades, tempo and crossfades are applied while mixing PCM.
pub struct MusicTrack {
    pub active: u8,
    pub id: u32,
    pub samples: Vec<i16>,
    pub sample_rate: u32,
    pub pos: f64,
    pub gain: u32,
    pub pan: f32,
    pub tempo: u32,
    pub tempo_step: f64,
    pub fade_from: u32,
    pub fade_to: u32,
    pub fade_frames: u32,
    pub fade_elapsed: u32,
}

pub struct Music {
    pub next: u64,
    pub pcm: Option<Vec<i16>>,
    pub sample_rate: u32,
    pub pos: usize,
    pub stream: u64,
    pub tracks: [MusicTrack; MUSIC_TRACKS],
}

fn empty_music_track() -> MusicTrack {
    MusicTrack {
        active: 0u8,
        id: 0u32,
        samples: Vec::new(),
        sample_rate: 32000u32,
        pos: 0f64,
        gain: MUSIC_GAIN_MAX,
        pan: 0.5f32,
        tempo: 120u32,
        tempo_step: 1f64,
        fade_from: MUSIC_GAIN_MAX,
        fade_to: MUSIC_GAIN_MAX,
        fade_frames: 0u32,
        fade_elapsed: 0u32,
    }
}

fn music_gain(value: u32) -> u32 {
    if value > MUSIC_GAIN_MAX {
        MUSIC_GAIN_MAX
    } else {
        value
    }
}

pub fn is_boss_bgm(id: u32) -> bool {
    id == MUSIC_BGM_CHUBOSS_ID
        || id == MUSIC_BGM_BOSS_ID
        || id == MUSIC_BGM_BOSSHANA_ID
}

pub fn music_stop_tracks_mask(music: &mut Music, mask: u32, fade: u32) {
    let mut slot = 0usize;
    while slot < music.tracks.len() {
        if (mask & (1u32 << slot)) != 0u32 {
            if fade == 0u32 {
                music.tracks[slot].active = 0u8;
                music.tracks[slot].gain = 0u32;
                music.tracks[slot].fade_from = 0u32;
                music.tracks[slot].fade_to = 0u32;
                music.tracks[slot].fade_frames = 0u32;
                music.tracks[slot].fade_elapsed = 0u32;
            } else {
                music_track_fade(music, slot, 0u32, fade);
            }
        }
        slot += 1usize;
    }
}

fn music_pan(value: f32) -> f32 {
    if !value.is_finite() {
        0.5f32
    } else if value < 0f32 {
        0f32
    } else if value > 1f32 {
        1f32
    } else {
        value
    }
}

fn music_tempo_step(value: f32) -> f64 {
    if !value.is_finite() {
        1f64
    } else if value < 0.25f32 {
        0.25f64
    } else if value > 4f32 {
        4f64
    } else {
        value as f64
    }
}

fn music_active_count(music: &Music) -> usize {
    let mut active_count_local = 0usize;
    let mut i = 0usize;
    while i < music.tracks.len() {
        if music.tracks[i].active != 0u8 && music.tracks[i].samples.len() >= 2usize {
            active_count_local += 1usize;
        }
        i += 1usize;
    }
    active_count_local
}

fn music_advance_fades(music: &mut Music, frames: u32) {
    let mut i = 0usize;
    while i < music.tracks.len() {
        if music.tracks[i].fade_frames > 0u32 {
            music.tracks[i].fade_elapsed += frames;
            if music.tracks[i].fade_elapsed >= music.tracks[i].fade_frames {
                music.tracks[i].gain = music_gain(music.tracks[i].fade_to);
                music.tracks[i].fade_from = music.tracks[i].gain;
                music.tracks[i].fade_to = music.tracks[i].gain;
                music.tracks[i].fade_frames = 0u32;
                music.tracks[i].fade_elapsed = 0u32;
            } else {
                let from = music.tracks[i].fade_from as f64;
                let to = music.tracks[i].fade_to as f64;
                let progress = music.tracks[i].fade_elapsed as f64
                    / music.tracks[i].fade_frames as f64;
                music.tracks[i].gain = (from + (to - from) * progress).round() as u32;
            }
        }
        i += 1usize;
    }
}

fn music_mix_chunk(music: &mut Music, chunk: &mut [i16]) -> usize {
    let active = music_active_count(music);
    if active == 0usize || chunk.len() < 2usize {
        return 0usize;
    }
    music_advance_fades(music, (chunk.len() / 2usize) as u32);
    let output_rate = if music.sample_rate == 0u32 { 32000u32 } else { music.sample_rate };
    let track_count = music.tracks.len();
    let frames = chunk.len() / 2usize;
    let mut frame = 0usize;
    while frame < frames {
        let mut left = 0f64;
        let mut right = 0f64;
        let mut i = 0usize;
        while i < track_count {
            let track = &mut music.tracks[i];
            if track.active == 0u8 || track.samples.len() < 2usize {
                i += 1usize;
                continue;
            }
            let at = track.pos as usize;
            if at + 1usize < track.samples.len() {
                let level = track.gain as f64 / MUSIC_GAIN_MAX as f64
                    * MUSIC_MASTER_VOLUME;
                let pan = music_pan(track.pan) as f64;
                let l = track.samples[at] as f64 / 32768f64;
                let r = track.samples[at + 1usize] as f64 / 32768f64;
                left += l * level * 2f64 * (1f64 - pan);
                right += r * level * 2f64 * pan;
            }
            let rate = track.sample_rate as f64 / output_rate as f64;
            track.pos += rate * track.tempo_step;
            if track.pos + 1f64 >= track.samples.len() as f64 {
                track.pos = 0f64;
            }
            i += 1usize;
        }
        let scale = 32768f64 / active as f64;
        let mut l_value = (left * scale).round();
        let mut r_value = (right * scale).round();
        if l_value > 32767f64 { l_value = 32767f64; }
        if l_value < -32768f64 { l_value = -32768f64; }
        if r_value > 32767f64 { r_value = 32767f64; }
        if r_value < -32768f64 { r_value = -32768f64; }
        chunk[frame * 2usize] = l_value as i16;
        chunk[frame * 2usize + 1usize] = r_value as i16;
        frame += 1usize;
    }
    active
}

pub struct SoundClip {
    pub id: u32,
    pub samples: Vec<i16>,
    pub rate: u32,
    pub priority: u8,
    pub sw: u32,
}
impl Clone for SoundClip {
    fn clone(&self) -> SoundClip {
        SoundClip { id: self.id.clone(), samples: self.samples.clone(), rate: self.rate.clone(), priority: self.priority.clone(), sw: self.sw.clone() }
    }
}


pub struct SfxVoice {
    pub active: u8,
    pub finishing: u8,
    pub stream: u64,
    pub samples: Vec<i16>,
    pub pos: usize,
    pub age: u32,
    pub id: u32,
    pub gain: u32,
    pub priority: u8,
}
impl Clone for SfxVoice {
    fn clone(&self) -> SfxVoice {
        SfxVoice { active: self.active.clone(), finishing: self.finishing.clone(), stream: self.stream.clone(), samples: self.samples.clone(), pos: self.pos.clone(), age: self.age.clone(), id: self.id.clone(), gain: self.gain.clone(), priority: self.priority.clone() }
    }
}


pub struct Sfx {
    pub clips: Vec<SoundClip>,
    pub voices: Vec<SfxVoice>,
    pub aw_cache: Vec<crate::audio_bank::AwCache>,
    pub loaded: u32,
    // JALCalc::getRandom_0_1 owns one static TRandom_fast_(0); keep the same
    // bounded seed here so SFX sw-bit random volume draws are deterministic.
    pub random_seed: u32,
}

fn empty_voice() -> SfxVoice {
    SfxVoice {
        active: 0u8,
        finishing: 0u8,
        stream: 0u64,
        samples: Vec::new(),
        pos: 0usize,
        age: 0u32,
        id: 0u32,
        gain: SFX_GAIN_MAX,
        priority: 0xffu8,
    }
}

// Sound-table pitch is a playback-rate multiplier (JAISound::setPitch). The
// port has no DSP pitch register, so the stream rate carries it instead.
pub fn sfx_clip_rate(pitch: f32) -> u32 {
    if !pitch.is_finite() || pitch <= 0f32 {
        return SFX_RATE;
    }
    let scaled = SFX_RATE as f32 * pitch;
    if scaled < 8000f32 {
        8000u32
    } else if scaled > 96000f32 {
        96000u32
    } else {
        scaled as u32
    }
}

pub fn sfx_create() -> Sfx {
    let mut voices: Vec<SfxVoice> = Vec::new();
    let mut i = 0usize;
    while i < SFX_VOICES {
        { let __push_value = empty_voice(); let __push_at = voices.len(); voices.resize(__push_at + 1usize, __push_value.clone()); voices[__push_at] = __push_value; };
        i += 1;
    }
    Sfx {
        clips: Vec::new(),
        voices,
        aw_cache: Vec::new(),
        loaded: 0u32,
        random_seed: 0u32,
    }
}

fn resolved_id(table: &crate::aaf::SoundTable, sound_id: u32) -> u32 {
    let mut current = sound_id;
    let mut pass = 0u32;
    while pass < 4u32 {
        match crate::aaf::sound_record(table, current) {
            Some(value) => {
                if value.id == current {
                    return current;
                }
                current = value.id;
            }
            None => return current,
        }
        pass += 1;
    }
    current
}

fn sound_table_u16(table: &crate::aaf::SoundTable, at: usize) -> u16 {
    if at + 2usize > table.raw.len() {
        return 0u16;
    }
    (u16::from(table.raw[at]) << 8) | u16::from(table.raw[at + 1usize])
}

fn push_sfx_id(ids: &mut [u32], used_count_local: &mut usize, id: u32) {
    if *used_count_local >= ids.len() || id == 0u32 {
        return;
    }
    let mut i = 0usize;
    while i < *used_count_local {
        if ids[i] == id {
            return;
        }
        i += 1usize;
    }
    ids[*used_count_local] = id;
    *used_count_local += 1usize;
}

// The AAF sound table is the disc authority for SE coverage. Enumerating its
// records replaces a hardcoded id list with a bounded, fixed-size lookup; the
// named constants below are still tried first so documented cues survive.
pub fn sfx_disc_ids(assets: &crate::assets::SoundAssets) -> [u32; SFX_DISC_ID_LIMIT] {
    let mut ids = [0u32; SFX_DISC_ID_LIMIT];
    let mut found_count_local = 0usize;
    let mut category = 0usize;
    while category < 16usize && found_count_local < ids.len() {
        let entries = sound_table_u16(&assets.table, 6usize + category * 4usize) as usize;
        let mut index = 0usize;
        while index < entries && index < 0x400usize && found_count_local < ids.len() {
            let id = ((category as u32) << 12) | index as u32;
            if crate::aaf::sound_record(&assets.table, id).is_some() {
                push_sfx_id(&mut ids, &mut found_count_local, id);
            }
            index += 1usize;
        }
        category += 1usize;
    }
    ids
}

pub fn sfx_disc_id_count(assets: &crate::assets::SoundAssets) -> usize {
    let ids = sfx_disc_ids(assets);
    let mut nonzero_count_local = 0usize;
    while nonzero_count_local < ids.len() && ids[nonzero_count_local] != 0u32 {
        nonzero_count_local += 1usize;
    }
    nonzero_count_local
}

// Normal SE ids dispatch through BARC slot 0; kind 0x80000000 sequence ids use
// the same AAF slot mapping as stage music instead of the old hardcoded zero.
pub fn sfx_sequence_slot(
    assets: &crate::assets::SoundAssets,
    sound_id: u32,
) -> usize {
    let current = resolved_id(&assets.table, sound_id);
    match crate::aaf::sequence_slot(&assets.sequences, current) {
        Some(value) => value,
        None => 0usize,
    }
}

// Retail MSHandle categories are selected from the normal SE ID's bits
// 12..15. The category's unk4 is the distance at which attenuation reaches
// zero; JAIGlobalParameter::maxVolumeDistance is 1200 in SMS (MSound.cpp).
// Category unk8 is the bus volume. GamePKG exposes only per-stream gain, so
// combine bus volume and distance attenuation into that bounded 0..128 value.
fn sfx_se_category(sound_id: u32) -> usize {
    let kind = sound_id >> 30;
    if kind != 0u32 { return 0usize; }
    let category = ((sound_id >> 12) & 0xfu32) as usize;
    if category >= SFX_CATEGORY_MAX_DISTANCE.len() { 0usize } else { category }
}

// Retail MSHandle applies JAISeSwBit_NoDistanceVolume before selecting one of
// eight distance curves. Curve 0 uses category unk4 - 1200; curves 1..6 scale
// that span, and curve 7 substitutes the category's near-limit field (unkC).
pub fn sfx_distance_gain_with_sw(sound_id: u32, distance: f32, sw: u32) -> u32 {
    let category = sfx_se_category(sound_id);
    let mut level = 1.0f32;
    if (sw & SFX_SE_SW_NO_DISTANCE_VOLUME) == 0u32
        && distance > SFX_MAX_VOLUME_DISTANCE
    {
        let base = SFX_CATEGORY_MAX_DISTANCE[category] - SFX_MAX_VOLUME_DISTANCE;
        let curve = (sw >> SFX_SE_SW_DISTANCE_CURVE_SHIFT) & SFX_SE_SW_DISTANCE_CURVE_MASK;
        let mut span = base;
        if curve == 1u32 {
            span = base * 4.0f32 / 3.0f32;
        } else if curve == 2u32 {
            span = base * 5.0f32 / 3.0f32;
        } else if curve == 3u32 {
            span = base * 2.0f32;
        } else if curve == 4u32 {
            span = base * 3.0f32 / 4.0f32;
        } else if curve == 5u32 {
            span = base / 2.0f32;
        } else if curve == 6u32 {
            span = base / 4.0f32;
        } else if curve == 7u32 {
            span = SFX_CATEGORY_NEAR_LIMIT[category];
        }
        if span > 0.0f32 {
            level = 1.0f32 - (distance - SFX_MAX_VOLUME_DISTANCE) / span;
        } else {
            level = 0.0f32;
        }
    }
    if level <= 0.0f32 { return 0u32; }
    if level > 1.0f32 { level = 1.0f32; }
    let value = level * SFX_CATEGORY_VOLUME[category] * SFX_GAIN_MAX as f32;
    if value >= SFX_GAIN_MAX as f32 { SFX_GAIN_MAX } else { value as u32 }
}

pub fn sfx_distance_gain(sound_id: u32, distance: f32) -> u32 {
    sfx_distance_gain_with_sw(sound_id, distance, 0u32)
}

fn clip_from_assets(
    assets: &crate::assets::SoundAssets,
    sound_id: u32,
    img: &mut crate::image::Image,
    table: &crate::fst::Fst,
    aw_cache: &mut Vec<crate::audio_bank::AwCache>,
) -> Option<SoundClip> {
    let current = resolved_id(&assets.table, sound_id);
    let record = match crate::aaf::sound_record(&assets.table, current) {
        Some(value) => value,
        None => return None,
    };
    let slot = sfx_sequence_slot(assets, current);
    let notes = match crate::aaf::sequence_bytes(&assets.sequences, &assets.sequence_data, slot) {
        Ok(value) => value,
        Err(_) => return None,
    };
    let clip_sequence = crate::audio_bms::collect(notes, current, SFX_RATE, SFX_TICKS);
    if clip_sequence.events.is_empty() {
        return None;
    }
    let mut stats = crate::audio_bms::RenderStats {
        event_count: 0u32,
        note_on_count: 0u32,
        wave_count: 0u32,
        fallback_count: 0u32,
        aw_count: 0u32,
    };
    let rendered = crate::audio_bms::render(
        &clip_sequence,
        &assets.banks,
        img,
        table,
        SFX_RATE,
        SFX_SECONDS,
        &mut stats,
        aw_cache,
    );
    if stats.wave_count == 0u32 || stats.fallback_count != 0u32 {
        return None;
    }
    let frame_count = rendered.len() / 2usize;
    if frame_count < SFX_RATE as usize {
        return None;
    }
    let mut samples: Vec<i16> = Vec::new();
    samples.resize(frame_count, 0i16);
    let mut i = 0usize;
    while i < frame_count {
        let left = rendered[i * 2usize] as f32;
        let right = rendered[i * 2usize + 1usize] as f32;
        let value = (left + right) * 0.5f32 * record.volume;
        samples[i] = value as i16;
        i += 1;
    }
    Some(SoundClip {
        id: sound_id,
        samples,
        rate: sfx_clip_rate(record.pitch),
        priority: record.priority,
        sw: record.sw,
    })
}

pub fn sfx_load(
    sfx: &mut Sfx,
    img: &mut crate::image::Image,
    table: &crate::fst::Fst,
) {
    let assets = match crate::assets::load_sound_assets(img, table) {
        Ok(value) => value,
        Err(_) => return,
    };
    let mut ids = [0u32; SFX_LOAD_ID_LIMIT];
    let mut id_count = 0usize;
    push_sfx_id(&mut ids, &mut id_count, SFX_COIN);
    push_sfx_id(&mut ids, &mut id_count, SFX_HURT);
    push_sfx_id(&mut ids, &mut id_count, SFX_COMPLETE);
    push_sfx_id(&mut ids, &mut id_count, SFX_JUMP);
    push_sfx_id(&mut ids, &mut id_count, SFX_SPRAY);
    push_sfx_id(&mut ids, &mut id_count, SFX_W_HIT_OK);
    push_sfx_id(&mut ids, &mut id_count, 0x00000806u32);
    push_sfx_id(&mut ids, &mut id_count, SFX_NOZZLE);
    push_sfx_id(&mut ids, &mut id_count, 0x00000812u32);
    push_sfx_id(&mut ids, &mut id_count, 0x00000816u32);
    push_sfx_id(&mut ids, &mut id_count, 0x00000809u32);
    push_sfx_id(&mut ids, &mut id_count, SFX_HEAL);
    push_sfx_id(&mut ids, &mut id_count, SFX_REFILL);
    push_sfx_id(&mut ids, &mut id_count, SFX_SWITCH);
    push_sfx_id(&mut ids, &mut id_count, SFX_PROBLEM_SOLVED);
    push_sfx_id(&mut ids, &mut id_count, 0x00004817u32);
    push_sfx_id(&mut ids, &mut id_count, SFX_CHECKPOINT);
    push_sfx_id(&mut ids, &mut id_count, 0x00004821u32);
    push_sfx_id(&mut ids, &mut id_count, SFX_RESPAWN);
    push_sfx_id(&mut ids, &mut id_count, SFX_ROCKET);
    push_sfx_id(&mut ids, &mut id_count, SFX_PROJECTILE);
    push_sfx_id(&mut ids, &mut id_count, SFX_STOMP);
    push_sfx_id(&mut ids, &mut id_count, SFX_ONE_UP);
    push_sfx_id(&mut ids, &mut id_count, SFX_KUKKU_SHOT);
    push_sfx_id(&mut ids, &mut id_count, SFX_TELSA_REVEAL);
    push_sfx_id(&mut ids, &mut id_count, SFX_MV_CHAO);
    push_sfx_id(&mut ids, &mut id_count, SFX_TITLE_M);
    push_sfx_id(&mut ids, &mut id_count, SFX_TO_WATER);
    let disc_ids = sfx_disc_ids(&assets);
    let mut disc_index = 0usize;
    while disc_index < disc_ids.len() && disc_ids[disc_index] != 0u32 {
        push_sfx_id(&mut ids, &mut id_count, disc_ids[disc_index]);
        disc_index += 1usize;
    }
    let mut i = 0usize;
    while i < id_count {
        let clip = clip_from_assets(&assets, ids[i], img, table, &mut sfx.aw_cache);
        match clip {
            Some(value) => {
                { let __push_value = value; let __push_at = sfx.clips.len(); sfx.clips.resize(__push_at + 1usize, __push_value.clone()); sfx.clips[__push_at] = __push_value; };
                sfx.loaded += 1u32;
            }
            None => {}
        }
        i += 1;
    }
}

fn clip_index(sfx: &Sfx, sound_id: u32) -> Option<usize> {
    let mut i = 0usize;
    while i < sfx.clips.len() {
        if sfx.clips[i].id == sound_id {
            return Some(i);
        }
        i += 1;
    }
    None
}

// TRandom_fast_::get_ufloat_1 from JSystem/JMath.hpp. The seed starts at zero
// in retail JALCalc and advances once per draw with the same wrapping LCG.
pub fn sfx_random_unit(seed: &mut u32) -> f32 {
    let next_seed = seed.wrapping_mul(0x19660du32).wrapping_add(0x3c6ef35fu32);
    *seed = next_seed;
    let bits = (next_seed >> 9) | 0x3f800000u32;
    f32::from_bits(bits) - 1.0f32
}

// MSRandVol::getRandVol with retail sw-bit field decoding. MSound applies this
// factor to JAISoundInfo::mVolume/127 before the port's bounded stream gain.
pub fn sfx_random_volume(seed: &mut u32, sw: u32) -> f32 {
    if sw & SFX_SE_SW_RANDOM_VOLUME_MASK == 0u32 {
        return 1.0f32;
    }
    let amplitude_index = ((sw >> SFX_SE_SW_RANDOM_VOLUME_A_SHIFT) & 3u32) as usize;
    let curve_index = ((sw >> SFX_SE_SW_RANDOM_VOLUME_C_SHIFT) & 3u32) as usize;
    let plus_index = ((sw >> SFX_SE_SW_RANDOM_VOLUME_P_SHIFT) & 3u32) as usize;
    let amplitude = SFX_RANDOM_VOLUME_AMPLITUDES[amplitude_index]
        * SFX_RANDOM_VOLUME_AMPLITUDE_SCALE;
    let curve = SFX_RANDOM_VOLUME_C_SLOPES[curve_index];
    let plus = SFX_RANDOM_VOLUME_P_SLOPES[plus_index];
    let choose = sfx_random_unit(seed);
    let signed = if choose < plus {
        2.0f32 * plus
    } else {
        -2.0f32 * (1.0f32 - plus)
    };
    let shape = sfx_random_unit(seed);
    let mut value = shape.powf(curve) * (amplitude * signed) + 1.0f32;
    if value < 0.0f32 {
        value = 0.0f32;
    }
    if value > 2.0f32 {
        value = 2.0f32;
    }
    value
}

fn sfx_gain_for(sfx: &mut Sfx, sound_id: u32, distance: f32) -> u32 {
    let mut sw = 0u32;
    let mut i = 0usize;
    while i < sfx.clips.len() {
        if sfx.clips[i].id == sound_id {
            sw = sfx.clips[i].sw;
            break;
        }
        i += 1usize;
    }
    let base = sfx_distance_gain_with_sw(sound_id, distance, sw);
    let random = sfx_random_volume(&mut sfx.random_seed, sw);
    let value = base as f32 * random;
    if value >= SFX_GAIN_MAX as f32 {
        SFX_GAIN_MAX
    } else {
        value as u32
    }
}

pub fn sfx_trigger(sfx: &mut Sfx, sound_id: u32) {
    let gain = sfx_gain_for(sfx, sound_id, 0.0f32);
    sfx_trigger_gain(sfx, sound_id, gain);
}

// Positioned SFX use camera-distance attenuation like retail MSHandle. The
// caller supplies the listener distance; no global audio state is introduced.
pub fn sfx_trigger_at(sfx: &mut Sfx, sound_id: u32, distance: f32) {
    let gain = sfx_gain_for(sfx, sound_id, distance);
    sfx_trigger_gain(sfx, sound_id, gain);
}

fn sfx_trigger_gain(sfx: &mut Sfx, sound_id: u32, gain: u32) {
    let index = match clip_index(sfx, sound_id) {
        Some(value) => value,
        None => return,
    };
    let mut live_index = SFX_VOICES;
    let mut i = 0usize;
    while i < sfx.voices.len() {
        if sfx.voices[i].active != 0u8 && sfx.voices[i].finishing == 0u8
            && sfx.voices[i].id == sound_id
        {
            live_index = i;
            break;
        }
        i += 1;
    }
    if live_index < sfx.voices.len() {
        if sfx.voices[live_index].gain != gain
            && crate::gamepkg::audio_stream_gain(sfx.voices[live_index].stream, gain).is_ok()
        {
            sfx.voices[live_index].gain = gain;
        }
        return;
    }
    let mut voice_index = SFX_VOICES;
    let mut i = 0usize;
    while i < sfx.voices.len() {
        if sfx.voices[i].active == 0u8 {
            voice_index = i;
            break;
        }
        i += 1;
    }
    if voice_index >= sfx.voices.len() {
        // Retail JAIEntrySe orders candidates by JAISoundInfo::mPriority and
        // refuses to displace an equally important or more important sound.
        // Use the same conservative rule when all port voices are occupied:
        // steal only the worst active voice, and only when the new cue is
        // strictly more important. Ties prefer an already-finishing voice,
        // then the oldest, so deterministic churn stays minimal.
        let mut victim = SFX_VOICES;
        let mut i = 0usize;
        while i < sfx.voices.len() {
            if sfx.voices[i].active != 0u8 {
                if victim >= sfx.voices.len() {
                    victim = i;
                } else if sfx.voices[i].priority > sfx.voices[victim].priority {
                    victim = i;
                } else if sfx.voices[i].priority == sfx.voices[victim].priority
                    && sfx.voices[i].finishing > sfx.voices[victim].finishing
                {
                    victim = i;
                } else if sfx.voices[i].priority == sfx.voices[victim].priority
                    && sfx.voices[i].finishing == sfx.voices[victim].finishing
                    && sfx.voices[i].age > sfx.voices[victim].age
                {
                    victim = i;
                }
            }
            i += 1usize;
        }
        if victim >= sfx.voices.len() || sfx.clips[index].priority >= sfx.voices[victim].priority {
            return;
        }
        let _ = crate::gamepkg::audio_stream_release(sfx.voices[victim].stream);
        sfx.voices[victim] = empty_voice();
        voice_index = victim;
    }
    let rate = sfx.clips[index].rate;
    let stream = match crate::gamepkg::audio_stream_create_with_rate(rate, 0u32, 4096u32) {
        Ok(value) => value,
        Err(_) => return,
    };
    if crate::gamepkg::audio_stream_control(stream, 1u32).is_err() {
        let _ = crate::gamepkg::audio_stream_release(stream);
        return;
    }
    if crate::gamepkg::audio_stream_gain(stream, gain).is_err() {
        let _ = crate::gamepkg::audio_stream_release(stream);
        return;
    }
    let voice = &mut sfx.voices[voice_index];
    voice.active = 1u8;
    voice.finishing = 0u8;
    voice.stream = stream;
    voice.samples = sfx.clips[index].samples.clone();
    voice.pos = 0usize;
    voice.age = 0u32;
    voice.id = sound_id;
    voice.gain = gain;
    voice.priority = sfx.clips[index].priority;
}

// SFX streams are mono (layout 0). GamePKG counts queue and submit limits in
// source frames, so one decoded sample is one submitted frame. The old code
// paired two samples per stereo frame and submitted 2048 mono frames, which the
// host rejects atomically as Invalid while the local position still advanced.
// Keep the low-water check, cap each submit at 1600 frames, and only advance
// the voice after the host accepts the chunk.
fn refill_voice(voice: &mut SfxVoice) {
    if voice.pos >= voice.samples.len() {
        voice.finishing = 1u8;
        return;
    }
    let mut submits = 0u32;
    while submits < 4u32 {
        let status = match crate::gamepkg::audio_stream_status(voice.stream) {
            Ok(value) => value,
            Err(_) => return,
        };
        if status[3usize] > SFX_QUEUE_TARGET {
            break;
        }
        let stream = voice.stream;
        let remaining = voice.samples.len() - voice.pos;
        let frames = if remaining > SFX_SUBMIT_FRAMES {
            SFX_SUBMIT_FRAMES
        } else {
            remaining
        };
        if frames == 0usize {
            voice.finishing = 1u8;
            break;
        }
        match crate::gamepkg::audio_stream_submit(
            stream,
            &voice.samples[voice.pos..voice.pos + frames],
        ) {
            Ok(()) => {
                voice.pos += frames;
            }
            Err(-2) => {
                break;
            }
            Err(_) => {
                voice.finishing = 1u8;
                break;
            }
        }
        if voice.pos >= voice.samples.len() {
            voice.finishing = 1u8;
            break;
        }
        submits += 1u32;
    }
}

pub fn sfx_tick(sfx: &mut Sfx) {
    let mut i = 0usize;
    while i < sfx.voices.len() {
        if sfx.voices[i].active == 0u8 {
            i += 1usize;
            continue;
        }
        if sfx.voices[i].finishing == 0u8 {
            refill_voice(&mut sfx.voices[i]);
        }
        let mut done = false;
        if sfx.voices[i].finishing != 0u8 {
            let status = crate::gamepkg::audio_stream_status(sfx.voices[i].stream);
            match status {
                Ok(value) => {
                    if value[3usize] == 0u64 {
                        done = true;
                    }
                }
                Err(_) => {
                    done = true;
                }
            }
            if sfx.voices[i].age > 1800u32 {
                done = true;
            }
        }
        if done {
            let _ = crate::gamepkg::audio_stream_release(sfx.voices[i].stream);
            sfx.voices[i] = empty_voice();
        } else {
            sfx.voices[i].age += 1u32;
        }
        i += 1usize;
    }
}

pub fn nozzle(sfx: &mut Sfx) { sfx_trigger(sfx, SFX_NOZZLE); }
pub fn spray(sfx: &mut Sfx) { sfx_trigger(sfx, SFX_SPRAY); }
pub fn w_hit_ok_at(sfx: &mut Sfx, distance: f32) { sfx_trigger_at(sfx, SFX_W_HIT_OK, distance); }
pub fn jump(sfx: &mut Sfx) { sfx_trigger(sfx, SFX_JUMP); }
pub fn rocket(sfx: &mut Sfx) { sfx_trigger(sfx, SFX_ROCKET); }
pub fn refill(sfx: &mut Sfx) { sfx_trigger(sfx, SFX_REFILL); }
pub fn projectile(sfx: &mut Sfx) { sfx_trigger(sfx, SFX_PROJECTILE); }
pub fn kukku_shot(sfx: &mut Sfx) { sfx_trigger(sfx, SFX_KUKKU_SHOT); }
pub fn kukku_shot_at(sfx: &mut Sfx, distance: f32) { sfx_trigger_at(sfx, SFX_KUKKU_SHOT, distance); }
pub fn telsa_reveal_at(sfx: &mut Sfx, distance: f32) { sfx_trigger_at(sfx, SFX_TELSA_REVEAL, distance); }
pub fn to_water_at(sfx: &mut Sfx, distance: f32) { sfx_trigger_at(sfx, SFX_TO_WATER, distance); }
pub fn checkpoint(sfx: &mut Sfx) { sfx_trigger(sfx, SFX_CHECKPOINT); }
pub fn checkpoint_at(sfx: &mut Sfx, distance: f32) { sfx_trigger_at(sfx, SFX_CHECKPOINT, distance); }
pub fn switch_on(sfx: &mut Sfx) { sfx_trigger(sfx, SFX_SWITCH); }
pub fn problem_solved(sfx: &mut Sfx) { sfx_trigger(sfx, SFX_PROBLEM_SOLVED); }
pub fn problem_solved_at(sfx: &mut Sfx, distance: f32) { sfx_trigger_at(sfx, SFX_PROBLEM_SOLVED, distance); }
pub fn hurt(sfx: &mut Sfx) { sfx_trigger(sfx, SFX_HURT); }
pub fn heal(sfx: &mut Sfx) { sfx_trigger(sfx, SFX_HEAL); }
pub fn stomp(sfx: &mut Sfx) { sfx_trigger(sfx, SFX_STOMP); }
pub fn stomp_at(sfx: &mut Sfx, distance: f32) { sfx_trigger_at(sfx, SFX_STOMP, distance); }
pub fn respawn(sfx: &mut Sfx) { sfx_trigger(sfx, SFX_RESPAWN); }
pub fn complete(sfx: &mut Sfx) { sfx_trigger(sfx, SFX_COMPLETE); }
pub fn complete_at(sfx: &mut Sfx, distance: f32) { sfx_trigger_at(sfx, SFX_COMPLETE, distance); }
pub fn coin(sfx: &mut Sfx) { sfx_trigger(sfx, SFX_COIN); }
pub fn coin_at(sfx: &mut Sfx, distance: f32) { sfx_trigger_at(sfx, SFX_COIN, distance); }
pub fn one_up(sfx: &mut Sfx) { sfx_trigger(sfx, SFX_ONE_UP); }
pub fn one_up_at(sfx: &mut Sfx, distance: f32) { sfx_trigger_at(sfx, SFX_ONE_UP, distance); }

pub fn music_create() -> Music {
    Music {
        next: 0,
        pcm: None,
        sample_rate: 32000u32,
        pos: 0usize,
        stream: 0u64,
        tracks: [
            empty_music_track(),
            empty_music_track(),
            empty_music_track(),
        ],
    }
}

// Retail MSBgm owns three handles. The port pre-renders PCM, so a handle is a
// bounded slot with its own cursor, gain ramp and tempo resampling. A track
// loaded here is mixed by music_tick; an unloaded slot stays inactive.
pub fn music_track_set(
    music: &mut Music,
    slot: usize,
    id: u32,
    samples: Vec<i16>,
    sample_rate: u32,
    tempo: u32,
    pan: f32,
) {
    if slot >= music.tracks.len() || samples.len() < 2usize {
        return;
    }
    let track = &mut music.tracks[slot];
    track.active = 1u8;
    track.id = id;
    track.samples = samples;
    track.sample_rate = if sample_rate == 0u32 { 32000u32 } else { sample_rate };
    track.pos = 0f64;
    track.gain = MUSIC_GAIN_MAX;
    track.pan = music_pan(pan);
    track.tempo = if tempo == 0u32 { 120u32 } else { tempo };
    track.tempo_step = 1f64;
    track.fade_from = MUSIC_GAIN_MAX;
    track.fade_to = MUSIC_GAIN_MAX;
    track.fade_frames = 0u32;
    track.fade_elapsed = 0u32;
    let rate = track.sample_rate;
    let only_track = music_active_count(music) == 1usize;
    if slot == 0usize || only_track {
        music.sample_rate = rate;
    }
    music.pos = 0usize;
    music.stream = 0u64;
}

pub fn music_track_fade(music: &mut Music, slot: usize, to_gain: u32, frames: u32) {
    if slot >= music.tracks.len() {
        return;
    }
    let track = &mut music.tracks[slot];
    if track.samples.len() < 2usize {
        return;
    }
    track.active = 1u8;
    track.fade_from = track.gain;
    track.fade_to = music_gain(to_gain);
    track.fade_frames = frames;
    track.fade_elapsed = 0u32;
}

pub fn music_track_tempo(music: &mut Music, slot: usize, step: f32) {
    if slot >= music.tracks.len() {
        return;
    }
    music.tracks[slot].tempo_step = music_tempo_step(step);
}

pub fn music_crossfade(music: &mut Music, from: usize, to: usize, frames: u32) {
    if from >= music.tracks.len() || to >= music.tracks.len() || from == to {
        return;
    }
    if music.tracks[to].samples.len() < 2usize {
        return;
    }
    music.tracks[to].active = 1u8;
    music.tracks[to].pos = 0f64;
    music_track_fade(music, from, 0u32, frames);
    music_track_fade(music, to, MUSIC_GAIN_MAX, frames);
}

pub fn music_set(music: &mut Music, samples: Vec<i16>, sample_rate: u32) {
    music.pcm = None;
    music_track_set(music, 0usize, 0u32, samples, sample_rate, 120u32, 0.5f32);
    let mut slot = 1usize;
    while slot < music.tracks.len() {
        music.tracks[slot].active = 0u8;
        slot += 1usize;
    }
}

pub fn music_stop_stream(music: &mut Music) {
    if music.stream != 0u64 {
        let _ = crate::gamepkg::audio_stream_release(music.stream);
        music.stream = 0u64;
    }
}

pub fn music_tick(music: &mut Music, now: u64) {
    if music_active_count(music) == 0usize {
        if let Some(ref pcm) = music.pcm {
            let len = pcm.len();
            if len < 2 { return; }
            if music.stream == 0 {
                let sr = music.sample_rate;
                // GamePKG layout enum: 0=Mono, 1=Stereo, 2=Surround51. Title PCM is stereo -> 1.
                let mut s = crate::gamepkg::audio_stream_create_with_rate(sr, 1, 4096);
                if s.is_err() { s = crate::gamepkg::audio_stream_create(1, 4096); }
                if let Ok(id) = s {
                    let _ = crate::gamepkg::audio_stream_control(id, 1);
                    let _ = crate::gamepkg::audio_stream_gain(id, 128);
                    music.stream = id;
                }
            }
            if music.stream != 0 {
                let mut submits = 0u32;
                while submits < 4 {
                    let status = crate::gamepkg::audio_stream_status(music.stream);
                    if let Ok(st) = status {
                        // Stream status order: submitted, consumed, cancelled, queued,
                        // running, channels. The queue length is index 3; index 1 is
                        // the lifetime consumed count and would stop refills after
                        // the first few mixer frames, draining gameplay audio to zero.
                        let queued = st[3];
                        if queued > 8 { break; }
                    } else { break; }
                    let mut chunk = [0i16; 2048]; // 1024 stereo frames
                    let mut i: usize = 0;
                    while i < 1024 {
                        let base = music.pos;
                        let l = pcm[base % len];
                        let r = pcm[(base + 1) % len];
                        chunk[i * 2] = l;
                        chunk[i * 2 + 1] = r;
                        music.pos = base + 2;
                        if music.pos + 1 >= len { music.pos = 0; }
                        i += 1;
                    }
                    let _ = crate::gamepkg::audio_stream_submit(music.stream, &chunk[..2048]);
                    submits += 1;
                }
                return;
            }
            if music.next == 0 || now >= music.next {
                let mut buf = [0i16; 1600];
                let mut i: usize = 0;
                while i < 800 {
                    let base = music.pos;
                    let l = pcm[base % len];
                    let r = pcm[(base + 1) % len];
                    buf[i * 2] = l;
                    buf[i * 2 + 1] = r;
                    music.pos = base + 2;
                    if music.pos + 1 >= len { music.pos = 0; }
                    i += 1;
                }
                let _ = crate::gamepkg::audio(&buf[..1600], 2);
                music.next = now + 33_000_000u64;
            }
        }
        return;
    }
    if music.stream == 0u64 {
        let sr = music.sample_rate;
        let mut s = crate::gamepkg::audio_stream_create_with_rate(sr, 1u32, 4096u32);
        if s.is_err() {
            s = crate::gamepkg::audio_stream_create(1u32, 4096u32);
        }
        if let Ok(id) = s {
            let _ = crate::gamepkg::audio_stream_control(id, 1u32);
            let _ = crate::gamepkg::audio_stream_gain(id, MUSIC_GAIN_MAX);
            music.stream = id;
        }
    }
    if music.stream != 0u64 {
        let mut submits = 0u32;
        while submits < 4u32 {
            let status = crate::gamepkg::audio_stream_status(music.stream);
            if let Ok(st) = status {
                let queued = st[3usize];
                if queued > SFX_QUEUE_TARGET { break; }
            } else { break; }
            let mut chunk = [0i16; MUSIC_MIX_FRAMES * 2usize];
            let _ = music_mix_chunk(music, &mut chunk);
            let _ = crate::gamepkg::audio_stream_submit(
                music.stream,
                &chunk[..MUSIC_MIX_FRAMES * 2usize],
            );
            submits += 1u32;
        }
        return;
    }
    if music.next == 0u64 || now >= music.next {
        let mut buf = [0i16; 1600usize];
        let _ = music_mix_chunk(music, &mut buf);
        let _ = crate::gamepkg::audio(&buf[..1600usize], 2u32);
        music.next = now + 33_000_000u64;
    }
}
