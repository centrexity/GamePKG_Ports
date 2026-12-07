mod aaf;
mod afc;
mod assets;
mod audio_bank;
mod audio_bms;
mod audio_wave;
mod bmg;
mod boot;
mod bti;
mod bytes;
mod controls;
mod disc;
mod fst;
mod hamukuri;
mod host_v2;
mod image;
mod intro;
mod jpa;
mod movie;
mod name_registry;
mod particle;
mod pollution;
mod prm;
mod progression;
mod rarc;
mod render;
mod rumble;
mod rvz;
mod save;
mod script_runtime;
mod stage;
mod stage_arc;
mod sound;
mod spc_script;
mod status;
mod thp;
mod thp_audio;
mod thp_video;
mod world;
mod yaz0;
mod zstd_dec;

pub fn game_main() {
    let _ = host_v2::boot();
    let mut image = match image::open() {
        Ok(value) => value,
        Err(code) => {
            let result = status::fail(code);
            let _ = crate::gamepkg::diagnostic(2, 12, &[code as i64 as u64, result as i64 as u64]);
            return;
        }
    };
    let header = match disc::read(&mut image) {
        Ok(value) => value,
        Err(code) => {
            let result = status::fail(code);
            let _ = crate::gamepkg::diagnostic(2, 12, &[code as i64 as u64, result as i64 as u64]);
            return;
        }
    };
    let table = match fst::open(&mut image, header.fst_offset, header.fst_size) {
        Ok(value) => value,
        Err(code) => {
            let result = status::fail(code);
            let _ = crate::gamepkg::diagnostic(2, 14, &[code as i64 as u64, result as i64 as u64]);
            return;
        }
    };
    let common = fst::info(&table, b"/data/common.szs");
    let entries = crate::fst::count(&table) as u64;
    let mut icon_ready = 0u64;
    let icon = match crate::assets::load_icon(&mut image, &table) {
        Ok(value) => {
            icon_ready = 1u64;
            Some(value)
        }
        Err(_) => None,
    };
    let staged = match crate::assets::load_text(&mut image, &table) {
        Ok(value) => Some(value),
        Err(_) => None,
    };
    let mut render_scale = 1u8;
    match crate::gamepkg::launch_settings() {
        Ok(value) => match value.render_scale {
            Some(scale) => {
                if scale >= 1u8 && scale <= 4u8 {
                    render_scale = scale;
                }
            }
            None => {}
        },
        Err(_) => {}
    }
    let result = status::run(
        &mut image,
        &header,
        &table,
        common,
        icon.as_ref(),
        staged.as_ref(),
        render_scale,
    );
    match icon {
        Some(value) => crate::assets::close(&value),
        None => {}
    }
    let text_ready = if staged.is_some() { 1u64 } else { 0u64 };
    let _ = crate::gamepkg::diagnostic(
        2,
        13,
        &[
            result as i64 as u64,
            entries,
            header.disk_size,
            icon_ready,
            text_ready,
        ],
    );
}
