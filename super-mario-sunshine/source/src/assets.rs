pub struct Icon {
    pub handle: u64,
    pub width: u32,
    pub height: u32,
    pub packed_bytes: u64,
    pub archive_bytes: usize,
    pub texture_bytes: usize,
}

pub struct TitleArt {
    pub logo: Icon,
    pub press_start: Icon,
}

pub struct StagedText {
    pub messages: crate::bmg::Messages,
    pub source: u64,
}

pub struct MusicData {
    pub samples: Vec<i16>,
    pub sample_rate: u32,
    pub peak: u32,
    pub rms: u32,
    pub nonzero: u32,
}

pub struct SoundAssets {
    pub aaf: crate::aaf::Aaf,
    pub table: crate::aaf::SoundTable,
    pub sequences: crate::aaf::SequenceList,
    pub sequence_data: Vec<u8>,
    pub banks: crate::audio_bank::BankSet,
}

pub(crate) fn read_all(
    img: &mut crate::image::Image,
    table: &crate::fst::Fst,
    path: &[u8],
    limit: u64,
) -> std::result::Result<Vec<u8>, i32> {
    let index = match crate::fst::find(table, path) {
        Some(value) => value,
        None => return Err(-5),
    };
    let length = crate::fst::file_length(table, index);
    if length == 0 || length > limit {
        return Err(-5);
    }
    let mut out = Vec::with_capacity(length as usize);
    out.resize(length as usize, 0u8);
    let mut offset = 0u64;
    while offset < length {
        let mut chunk = [0u8; 65536];
        let mut want = length - offset;
        if want > 65536 {
            want = 65536;
        }
        let got = crate::fst::read_file(img, table, index, offset, &mut chunk[..want as usize])?;
        if got == 0 || got > want as usize {
            return Err(-3);
        }
        let mut at = 0usize;
        while at < got {
            out[offset as usize + at] = chunk[at];
            at += 1;
        }
        offset += got as u64;
    }
    Ok(out)
}

fn try_decode_icon(texture_data: &[u8]) -> std::result::Result<crate::bti::Frame, i32> {
    crate::bti::decode(texture_data)
}

fn try_icon_from_texture(
    texture_data: Vec<u8>,
    packed_bytes: u64,
    archive_bytes: usize,
) -> std::result::Result<Icon, i32> {
    let decoded = try_decode_icon(&texture_data);
    if let Ok(frame) = decoded {
        let width = frame.width as u32;
        let height = frame.height as u32;
        let handle = crate::gamepkg::image_create(width, height, &frame.pixels)?;
        return Ok(Icon {
            handle,
            width,
            height,
            packed_bytes,
            archive_bytes,
            texture_bytes: texture_data.len(),
        });
    }
    Err(-5)
}

fn try_icon_from_archive_bytes(packed_bytes: Vec<u8>) -> std::result::Result<Icon, i32> {
    let packed_len = packed_bytes.len() as u64;
    let arc_res = crate::yaz0::decode(&packed_bytes, 134217728);
    if let Ok(arc) = arc_res {
        let pairs: [(&[u8], &[u8]); 8] = [
            (b"card", b"mario_icon.bti"),
            (b"card", b"icon.bti"),
            (b"opening", b"mario_icon.bti"),
            (b"title", b"icon.bti"),
            (b"map", b"icon.bti"),
            (b"guide", b"icon.bti"),
            (b"save", b"icon.bti"),
            (b"data", b"mario_icon.bti"),
        ];
        let mut pair_index = 0usize;
        while pair_index < pairs.len() {
            let (dir, name) = pairs[pair_index];
            let extracted = crate::rarc::extract(&arc, dir, name, 1048576);
            if let Ok(texture_data) = extracted {
                let ok = try_icon_from_texture(texture_data, packed_len, arc.len());
                if ok.is_ok() {
                    return ok;
                }
            }
            pair_index += 1;
        }
        let icon_names: [&[u8]; 8] = [
            b"mario_icon.bti",
            b"icon.bti",
            b"title_icon.bti",
            b"save_icon.bti",
            b"map_icon.bti",
            b"guide_icon.bti",
            b"card_icon.bti",
            b"logo.bti",
        ];
        let mut icon_name_index = 0usize;
        while icon_name_index < icon_names.len() {
            let named = crate::rarc::extract_named_anywhere(
                &arc,
                icon_names[icon_name_index],
                1048576,
            );
            if let Ok(texture_data) = named {
                let ok = try_icon_from_texture(texture_data, packed_len, arc.len());
                if ok.is_ok() {
                    return ok;
                }
            }
            icon_name_index += 1;
        }
        let mut nth = 0usize;
        while nth < 64 {
            let any = crate::rarc::extract_bti_nth(&arc, nth, 1048576);
            if let Ok(texture_data) = any {
                let ok = try_icon_from_texture(texture_data, packed_len, arc.len());
                if ok.is_ok() {
                    return ok;
                }
                nth += 1;
            } else {
                break;
            }
        }
    }
    Err(-5)
}

pub fn load_icon(
    img: &mut crate::image::Image,
    table: &crate::fst::Fst,
) -> std::result::Result<Icon, i32> {
    let icon_archive_paths: [&[u8]; 4] = [
        b"/data/common.szs",
        b"/data/common.arc",
        b"/data/opening.szs",
        b"/data/title.szs",
    ];
    let mut archive_index = 0usize;
    while archive_index < icon_archive_paths.len() {
        let packed = read_all(img, table, icon_archive_paths[archive_index], 33554432);
        if let Ok(packed_bytes) = packed {
            let ok = try_icon_from_archive_bytes(packed_bytes);
            if ok.is_ok() {
                return ok;
            }
        }
        archive_index += 1;
    }
    let direct_paths: [&[u8]; 2] = [b"/data/mario_icon.bti", b"/data/icon.bti"];
    let mut direct_index = 0usize;
    while direct_index < direct_paths.len() {
        let direct = read_all(img, table, direct_paths[direct_index], 1048576);
        if let Ok(texture_data) = direct {
            let ok = try_icon_from_texture(texture_data, 0, 0);
            if ok.is_ok() {
                return ok;
            }
        }
        direct_index += 1;
    }
    // FST-based discovery: scan descendants of /data for additional icon
    // candidates (direct .bti or archives .szs/.arc), helping with varying
    // real-disc file names/layouts, including nested directories.
    let data_dir = crate::fst::find_dir(table, b"/data");
    if let Some(data_slot) = data_dir {
        let mut slot = 1usize;
        while slot < crate::fst::count(table) {
            if !crate::fst::is_dir(table, slot)
                && crate::fst::is_descendant_of(table, slot, data_slot)
            {
                let name = crate::fst::entry_name(table, slot);
                if crate::fst::has_suffix_ci(name, b".bti") {
                    let direct = read_slot_all(img, table, slot, 1048576);
                    if let Ok(texture_data) = direct {
                        let ok = try_icon_from_texture(texture_data, 0, 0);
                        if ok.is_ok() {
                            return ok;
                        }
                    }
                } else if crate::fst::has_suffix_ci(name, b".szs")
                    || crate::fst::has_suffix_ci(name, b".arc")
                {
                    let packed = read_slot_all(img, table, slot, 33554432);
                    if let Ok(packed_bytes) = packed {
                        let ok = try_icon_from_archive_bytes(packed_bytes);
                        if ok.is_ok() {
                            return ok;
                        }
                    }
                }
            }
            slot += 1;
        }
    }
    Err(-5)
}

pub fn load_title_textures(
    img: &mut crate::image::Image,
    table: &crate::fst::Fst,
) -> std::result::Result<TitleArt, i32> {
    let packed = read_all(img, table, b"/data/title.szs", 33554432)?;
    let packed_len = packed.len() as u64;
    let arc = match crate::yaz0::decode(&packed, 134217728) {
        Ok(value) => value,
        Err(_) => {
            if packed.len() >= 4 && packed[0] == b'R' && packed[1] == b'A'
                && packed[2] == b'R' && packed[3] == b'C'
            {
                packed
            } else {
                return Err(-5);
            }
        }
    };
    let logo_data = match crate::rarc::extract(&arc, b"timg", b"j_title_bl.bti", 1048576) {
        Ok(value) => value,
        Err(_) => crate::rarc::extract_named_anywhere(&arc, b"j_title_bl.bti", 1048576)?,
    };
    let press_data = match crate::rarc::extract(&arc, b"timg", b"pushstart.bti", 1048576) {
        Ok(value) => value,
        Err(_) => match crate::rarc::extract(&arc, b"timg", b"j_pushstart.bti", 1048576) {
            Ok(value) => value,
            Err(_) => crate::rarc::extract_named_anywhere(&arc, b"pushstart.bti", 1048576)?,
        },
    };
    let arc_len = arc.len();
    let logo = try_icon_from_texture(logo_data, packed_len, arc_len)?;
    let press_start = try_icon_from_texture(press_data, packed_len, arc_len)?;
    Ok(TitleArt { logo, press_start })
}

fn eq_ascii_ci(a: u8, b: u8) -> bool {
    let aa = if a >= b'a' && a <= b'z' { a - 32 } else { a };
    let bb = if b >= b'a' && b <= b'z' { b - 32 } else { b };
    aa == bb
}

fn contains_bytes_ci(hay: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() {
        return true;
    }
    if needle.len() > hay.len() {
        return false;
    }
    let mut i = 0usize;
    while i + needle.len() <= hay.len() {
        let mut j = 0usize;
        let mut ok = true;
        while j < needle.len() {
            if !eq_ascii_ci(hay[i + j], needle[j]) {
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

fn text_score(candidate: &StagedText) -> i32 {
    let mut score = candidate.messages.count as i32;
    let mut index = 0usize;
    let mut has_episode = false;
    let mut has_coin = false;
    let mut has_clean = false;
    while index < candidate.messages.count {
        let item = &candidate.messages.items[index];
        let msg = &item.bytes[..item.length];
        if !has_episode && contains_bytes_ci(msg, b"EPISODE") {
            has_episode = true;
        }
        if !has_coin && contains_bytes_ci(msg, b"COIN") {
            has_coin = true;
        }
        if !has_clean
            && (contains_bytes_ci(msg, b"CLEAN")
                || contains_bytes_ci(msg, b"GOOP")
                || contains_bytes_ci(msg, b"PEST"))
        {
            has_clean = true;
        }
        index += 1;
    }
    if has_episode {
        score += 32;
    }
    if has_coin {
        score += 4;
    }
    if has_clean {
        score += 4;
    }
    score
}

fn try_take_text(
    best: &mut Option<StagedText>,
    raw: Vec<u8>,
    source: u64,
) -> std::result::Result<(), i32> {
    if raw.len() < 8
        || raw[0] != b'M'
        || raw[1] != b'E'
        || raw[2] != b'S'
        || raw[3] != b'G'
        || raw[4] != b'b'
        || raw[5] != b'm'
        || raw[6] != b'g'
        || raw[7] != b'1'
    {
        return Err(-5);
    }
    let decoded = crate::bmg::decode(&raw)?;
    let candidate = StagedText {
        messages: decoded,
        source,
    };
    let better = match best {
        Some(current) => text_score(&candidate) > text_score(current),
        None => true,
    };
    if better {
        *best = Some(candidate);
    }
    Ok(())
}

fn scan_archive_bytes(packed_bytes: Vec<u8>, best: &mut Option<StagedText>) {
    let arc_res = crate::yaz0::decode(&packed_bytes, 134217728);
    if let Ok(arc) = arc_res {
        let pairs: [(&[u8], &[u8]); 46] = [
            (b"map", b"message.bmg"),
            (b"map", b"stagename.bmg"),
            (b"message", b"message.bmg"),
            (b"message", b"stagename.bmg"),
            (b"scene", b"message.bmg"),
            (b"scene", b"stagename.bmg"),
            (b"guide", b"message.bmg"),
            (b"guide", b"stagename.bmg"),
            (b"stagename", b"stagename.bmg"),
            (b"stagename", b"message.bmg"),
            (b"mesg", b"mesg.bmg"),
            (b"mesg", b"message.bmg"),
            (b"message", b"mesg.bmg"),
            (b"txt", b"message.bmg"),
            (b"txt", b"stagename.bmg"),
            (b"scene", b"mesg.bmg"),
            (b"stage", b"message.bmg"),
            (b"stage", b"stagename.bmg"),
            (b"demo", b"message.bmg"),
            (b"demo", b"stagename.bmg"),
            (b"guide", b"guide.bmg"),
            (b"text", b"message.bmg"),
            (b"talk", b"talk.bmg"),
            (b"talk", b"message.bmg"),
            (b"npc", b"npc.bmg"),
            (b"npc", b"message.bmg"),
            (b"mission", b"mission.bmg"),
            (b"mission", b"message.bmg"),
            (b"data", b"mission.bmg"),
            (b"data", b"objective.bmg"),
            (b"objective", b"stagename.bmg"),
            (b"scene", b"mission.bmg"),
            (b"guide", b"mission.bmg"),
            (b"text", b"objective.bmg"),
            (b"mission", b"stagename.bmg"),
            (b"objective", b"message.bmg"),
            (b"talk", b"stagename.bmg"),
            (b"npc", b"stagename.bmg"),
            (b"event", b"message.bmg"),
            (b"event", b"stagename.bmg"),
            (b"tutorial", b"message.bmg"),
            (b"hint", b"message.bmg"),
            (b"save", b"message.bmg"),
            (b"option", b"message.bmg"),
            (b"result", b"message.bmg"),
            (b"system", b"message.bmg"),
        ];
        let mut pair_index = 0usize;
        while pair_index < pairs.len() {
            let (dir, name) = pairs[pair_index];
            let extracted = crate::rarc::extract(&arc, dir, name, 4194304);
            if let Ok(raw) = extracted {
                let _ = try_take_text(best, raw, 2);
            }
            pair_index += 1;
        }
        let names: [&[u8]; 21] = [
            b"mesg.bmg",
            b"message.bmg",
            b"stagename.bmg",
            b"scene.bmg",
            b"stage.bmg",
            b"guide.bmg",
            b"text.bmg",
            b"demo.bmg",
            b"talk.bmg",
            b"npc.bmg",
            b"mission.bmg",
            b"objective.bmg",
            b"title.bmg",
            b"map.bmg",
            b"opening.bmg",
            b"event.bmg",
            b"tutorial.bmg",
            b"hint.bmg",
            b"save.bmg",
            b"option.bmg",
            b"result.bmg",
        ];
        let mut name_index = 0usize;
        while name_index < names.len() {
            let named = crate::rarc::extract_named_anywhere(&arc, names[name_index], 4194304);
            if let Ok(raw) = named {
                let _ = try_take_text(best, raw, 2);
            }
            name_index += 1;
        }
        let mut nth = 0usize;
        while nth < 128 {
            let any = crate::rarc::extract_bmg_nth(&arc, nth, 4194304);
            if let Ok(raw) = any {
                let _ = try_take_text(best, raw, 2);
                nth += 1;
            } else {
                break;
            }
        }
    }
}

fn read_slot_all(
    img: &mut crate::image::Image,
    table: &crate::fst::Fst,
    index: usize,
    limit: u64,
) -> std::result::Result<Vec<u8>, i32> {
    let length = crate::fst::file_length(table, index);
    if length == 0 || length > limit {
        return Err(-5);
    }
    let mut out = Vec::with_capacity(length as usize);
    out.resize(length as usize, 0u8);
    let mut offset = 0u64;
    while offset < length {
        let mut chunk = [0u8; 65536];
        let mut want = length - offset;
        if want > 65536 {
            want = 65536;
        }
        let got = crate::fst::read_file(img, table, index, offset, &mut chunk[..want as usize])?;
        if got == 0 || got > want as usize {
            return Err(-3);
        }
        let mut at = 0usize;
        while at < got {
            out[offset as usize + at] = chunk[at];
            at += 1;
        }
        offset += got as u64;
    }
    Ok(out)
}

pub fn load_text(
    img: &mut crate::image::Image,
    table: &crate::fst::Fst,
) -> std::result::Result<StagedText, i32> {
    let mut best: Option<StagedText> = None;

    let direct_paths: [&[u8]; 19] = [
        b"/data/stage.bmg",
        b"/data/stagename.bmg",
        b"/data/message.bmg",
        b"/data/stage/stagename.bmg",
        b"/data/scene/message.bmg",
        b"/data/guide/message.bmg",
        b"/data/map/stagename.bmg",
        b"/data/demo/message.bmg",
        b"/data/mesg.bmg",
        b"/data/txt/message.bmg",
        b"/data/opening/message.bmg",
        b"/data/title/message.bmg",
        b"/data/talk/message.bmg",
        b"/data/npc/message.bmg",
        b"/data/mission/message.bmg",
        b"/data/objective/message.bmg",
        b"/data/event/message.bmg",
        b"/data/tutorial/message.bmg",
        b"/data/hint/message.bmg",
    ];
    let mut path_index = 0usize;
    while path_index < direct_paths.len() {
        let direct = read_all(img, table, direct_paths[path_index], 4194304);
        if let Ok(bytes) = direct {
            let _ = try_take_text(&mut best, bytes, 1);
        }
        path_index += 1;
    }

    let text_archive_paths: [&[u8]; 21] = [
        b"/data/stage.szs",
        b"/data/stage.arc",
        b"/data/message.szs",
        b"/data/scene.szs",
        b"/data/guide.szs",
        b"/data/demo.szs",
        b"/data/text.szs",
        b"/data/map.szs",
        b"/data/message.arc",
        b"/data/mesg.szs",
        b"/data/opening.szs",
        b"/data/title.szs",
        b"/data/talk.szs",
        b"/data/npc.szs",
        b"/data/mission.szs",
        b"/data/objective.szs",
        b"/data/event.szs",
        b"/data/tutorial.szs",
        b"/data/hint.szs",
        b"/data/save.szs",
        b"/data/option.szs",
    ];
    let mut archive_index = 0usize;
    while archive_index < text_archive_paths.len() {
        let packed = read_all(img, table, text_archive_paths[archive_index], 33554432);
        if let Ok(packed_bytes) = packed {
            scan_archive_bytes(packed_bytes, &mut best);
        }
        archive_index += 1;
    }

    // FST-based discovery: scan descendants of /data for additional staged
    // BMG/archive candidates (helps with varying real-disc names/layouts,
    // including nested directories).
    let data_dir = crate::fst::find_dir(table, b"/data");
    if let Some(data_slot) = data_dir {
        let mut slot = 1usize;
        while slot < crate::fst::count(table) {
            if !crate::fst::is_dir(table, slot)
                && crate::fst::is_descendant_of(table, slot, data_slot)
            {
                let name = crate::fst::entry_name(table, slot);
                if crate::fst::has_suffix_ci(name, b".bmg") {
                    let direct = read_slot_all(img, table, slot, 4194304);
                    if let Ok(bytes) = direct {
                        let _ = try_take_text(&mut best, bytes, 1);
                    }
                } else if crate::fst::has_suffix_ci(name, b".szs")
                    || crate::fst::has_suffix_ci(name, b".arc")
                    || crate::fst::has_suffix_ci(name, b".rarc")
                {
                    let packed = read_slot_all(img, table, slot, 33554432);
                    if let Ok(packed_bytes) = packed {
                        scan_archive_bytes(packed_bytes, &mut best);
                    }
                }
            }
            slot += 1;
        }
    }

    match best {
        Some(value) => Ok(value),
        None => Err(-5),
    }
}

pub fn load_named_text(
    img: &mut crate::image::Image,
    table: &crate::fst::Fst,
    wanted: &[u8],
) -> std::result::Result<StagedText, i32> {
    let named_archive_paths: [&[u8]; 4] = [
        b"/data/common.szs",
        b"/data/common.arc",
        b"/data/message.szs",
        b"/data/message.arc",
    ];
    let mut archive_index = 0usize;
    while archive_index < named_archive_paths.len() {
        let packed = read_all(img, table, named_archive_paths[archive_index], 33554432);
        if let Ok(packed_bytes) = packed {
            let arc = match decode_scene_arc(packed_bytes) {
                Ok(value) => value,
                Err(_) => {
                    archive_index += 1usize;
                    continue;
                }
            };
            let raw = match crate::rarc::extract_named_anywhere(&arc, wanted, 4194304) {
                Ok(value) => value,
                Err(_) => {
                    archive_index += 1usize;
                    continue;
                }
            };
            let decoded = match crate::bmg::decode(&raw) {
                Ok(value) => value,
                Err(_) => {
                    archive_index += 1usize;
                    continue;
                }
            };
            return Ok(StagedText {
                messages: decoded,
                source: 3u64,
            });
        }
        archive_index += 1usize;
    }
    Err(-5)
}

pub fn close(asset: &Icon) {
    let _ = crate::gamepkg::image_release(asset.handle);
}

pub fn close_title(art: &TitleArt) {
    let _ = crate::gamepkg::image_release(art.logo.handle);
    let _ = crate::gamepkg::image_release(art.press_start.handle);
}

fn decode_scene_arc(data: Vec<u8>) -> std::result::Result<Vec<u8>, i32> {
    if data.len() >= 4 && data[0] == b'Y' && data[1] == b'a'
        && data[2] == b'z' && data[3] == b'0'
    {
        return crate::yaz0::decode(&data, 134217728);
    }
    Ok(data)
}

pub fn load_stage_arc_table(
    img: &mut crate::image::Image,
    table: &crate::fst::Fst,
) -> std::result::Result<crate::stage_arc::StageArcTable, i32> {
    let data = read_all(img, table, b"/data/stageArc.bin", 1048576)?;
    crate::stage_arc::parse(&data)
}

pub fn load_stage_arc_at(
    img: &mut crate::image::Image,
    table: &crate::fst::Fst,
    stage_id: u32,
    scenario: u32,
) -> std::result::Result<Vec<u8>, i32> {
    let names = load_stage_arc_table(img, table)?;
    let paths = crate::stage_arc::archive_paths(&names, stage_id, scenario)?;
    match read_all(img, table, &paths.0, 33554432) {
        Ok(data) => decode_scene_arc(data),
        Err(_) => {
            let data = read_all(img, table, &paths.1, 33554432)?;
            decode_scene_arc(data)
        }
    }
}

pub fn load_stage_arc(
    img: &mut crate::image::Image,
    table: &crate::fst::Fst,
    stage_id: u32,
    scenario: u32,
) -> std::result::Result<Vec<u8>, i32> {
    load_stage_arc_at(img, table, stage_id, scenario)
}

pub fn load_params_archive(
    img: &mut crate::image::Image,
    table: &crate::fst::Fst,
) -> std::result::Result<Vec<u8>, i32> {
    let packed = read_all(img, table, b"/data/params.szs", 33554432)?;
    crate::yaz0::decode(&packed, 134217728)
}

pub fn load_player_params(
    img: &mut crate::image::Image,
    table: &crate::fst::Fst,
) -> std::result::Result<crate::prm::PlayerParams, i32> {
    let arc = load_params_archive(img, table)?;
    let mario_data = crate::rarc::extract(&arc, b"mario", b"mario.prm", 1048576usize)?;
    let jump_data = crate::rarc::extract(&arc, b"mario", b"jump.prm", 1048576usize)?;
    let run_data = crate::rarc::extract(&arc, b"mario", b"run.prm", 1048576usize)?;
    let controller_data = crate::rarc::extract(&arc, b"mario", b"controller.prm", 1048576usize)?;
    let hover_data = crate::rarc::extract(&arc, b"mario", b"hhover.prm", 1048576usize)?;
    let watergun_data = crate::rarc::extract(&arc, b"mario", b"watergun.prm", 1048576usize)?;
    let spray_data = crate::rarc::extract(&arc, b"watergun", b"nozzlenormal.prm", 1048576usize)?;
    let hover_nozzle_data = crate::rarc::extract(&arc, b"watergun", b"nozzletrghover.prm", 1048576usize)?;
    let rocket_data = crate::rarc::extract(&arc, b"watergun", b"nozzletrgrocket.prm", 1048576usize)?;
    let motor_data = crate::rarc::extract_named_anywhere(&arc, b"MarioMotor.prm", 1048576usize)?;
    Ok(crate::prm::player_params(
        &mario_data,
        &jump_data,
        &run_data,
        &controller_data,
        &hover_data,
        &watergun_data,
        &spray_data,
        &hover_nozzle_data,
        &rocket_data,
        &motor_data,
    ))
}

pub fn load_slip_params(
    img: &mut crate::image::Image,
    table: &crate::fst::Fst,
) -> std::result::Result<crate::prm::SlipParams, i32> {
    let arc = load_params_archive(img, table)?;
    let mario_data = crate::rarc::extract(&arc, b"mario", b"mario.prm", 1048576usize)?;
    let normal_data = crate::rarc::extract(&arc, b"mario", b"slipparamnormal.prm", 1048576usize)?;
    let oil_data = crate::rarc::extract(&arc, b"mario", b"slipparamoil.prm", 1048576usize)?;
    let all_data = crate::rarc::extract(&arc, b"mario", b"slipparamall.prm", 1048576usize)?;
    let slider_data = crate::rarc::extract(&arc, b"mario", b"slipparamall_slider.prm", 1048576usize)?;
    let water_ground_data = crate::rarc::extract(&arc, b"mario", b"slipparamwaterground.prm", 1048576usize)?;
    let water_slope_data = crate::rarc::extract(&arc, b"mario", b"slipparamwaterslope.prm", 1048576usize)?;
    let yoshi_data = crate::rarc::extract(&arc, b"mario", b"slipparamyoshi.prm", 1048576usize)?;
    let steep_data = crate::rarc::extract(&arc, b"mario", b"slipparam45.prm", 1048576usize)?;
    Ok(crate::prm::slip_params(
        &mario_data,
        &normal_data,
        &oil_data,
        &all_data,
        &slider_data,
        &water_ground_data,
        &water_slope_data,
        &yoshi_data,
        &steep_data,
    ))
}

pub fn load_camera_params(
    img: &mut crate::image::Image,
    table: &crate::fst::Fst,
) -> std::result::Result<crate::prm::CameraParams, i32> {
    let arc = load_params_archive(img, table)?;
    let normal_data = crate::rarc::extract(&arc, b"camera", b"camera_normal.prm", 1048576usize)?;
    let kind_data = crate::rarc::extract(&arc, b"camera", b"kindlnormal.prm", 1048576usize)?;
    Ok(crate::prm::camera_params(&normal_data, &kind_data))
}

fn prm_from_archive(arc: &[u8], directory: &[u8], name: &[u8]) -> Option<Vec<u8>> {
    if let Ok(data) = crate::rarc::extract(arc, directory, name, 1048576usize) {
        return Some(data);
    }
    if let Ok(data) = crate::rarc::extract_named_anywhere(arc, name, 1048576usize) {
        return Some(data);
    }
    None
}

fn load_merged_prm(
    img: &mut crate::image::Image,
    table: &crate::fst::Fst,
    stage_arc: Option<&[u8]>,
    directory: &[u8],
    name: &[u8],
) -> std::result::Result<Vec<u8>, i32> {
    let mut global_data: Option<Vec<u8>> = None;
    if let Ok(archive) = load_params_archive(img, table) {
        global_data = prm_from_archive(&archive, directory, name);
    }
    let mut stage_data: Option<Vec<u8>> = None;
    if let Some(arc) = stage_arc {
        stage_data = prm_from_archive(arc, directory, name);
    }
    if let Some(base) = global_data {
        if let Some(overlay) = stage_data {
            return Ok(crate::prm::merge_data(&base, &overlay));
        }
        return Ok(base);
    }
    if let Some(only) = stage_data {
        return Ok(only);
    }
    Err(-5)
}

fn load_npc_prm(
    img: &mut crate::image::Image,
    table: &crate::fst::Fst,
    stage_arc: Option<&[u8]>,
    name: &[u8],
) -> std::result::Result<Vec<u8>, i32> {
    load_merged_prm(img, table, stage_arc, b"Npc", name)
}

pub fn load_npc_params(
    img: &mut crate::image::Image,
    table: &crate::fst::Fst,
    stage_arc: Option<&[u8]>,
) -> std::result::Result<crate::prm::NpcParams, i32> {
    let normal_data = load_npc_prm(img, table, stage_arc, b"npcNormal.prm")?;
    let monte_data = load_npc_prm(img, table, stage_arc, b"npcMonteM.prm")?;
    Ok(crate::prm::npc_params(&normal_data, &monte_data))
}

pub fn load_telesa_prm(
    img: &mut crate::image::Image,
    table: &crate::fst::Fst,
    stage_arc: Option<&[u8]>,
) -> std::result::Result<Vec<u8>, i32> {
    load_merged_prm(img, table, stage_arc, b"enemy", b"telesa.prm")
}

pub fn load_kukku_prm(
    img: &mut crate::image::Image,
    table: &crate::fst::Fst,
    stage_arc: Option<&[u8]>,
) -> std::result::Result<Vec<u8>, i32> {
    load_merged_prm(img, table, stage_arc, b"enemy", b"kukku.prm")
}

pub fn load_gesso_prm(
    img: &mut crate::image::Image,
    table: &crate::fst::Fst,
    stage_arc: Option<&[u8]>,
) -> std::result::Result<Vec<u8>, i32> {
    load_merged_prm(img, table, stage_arc, b"enemy", b"gesso.prm")
}

pub fn load_pakkun_prm(
    img: &mut crate::image::Image,
    table: &crate::fst::Fst,
    stage_arc: Option<&[u8]>,
) -> std::result::Result<Vec<u8>, i32> {
    load_merged_prm(img, table, stage_arc, b"enemy", b"pakkun.prm")
}

pub fn load_stay_pakkun_prm(
    img: &mut crate::image::Image,
    table: &crate::fst::Fst,
    stage_arc: Option<&[u8]>,
) -> std::result::Result<Vec<u8>, i32> {
    load_merged_prm(img, table, stage_arc, b"enemy", b"staypakkun.prm")
}

pub fn load_hamukuri_prm(
    img: &mut crate::image::Image,
    table: &crate::fst::Fst,
    stage_arc: Option<&[u8]>,
) -> std::result::Result<Vec<u8>, i32> {
    load_merged_prm(img, table, stage_arc, b"enemy", b"hamukuri.prm")
}





pub fn load_title_music(
    image: &mut crate::image::Image,
    table: &crate::fst::Fst,
) -> std::result::Result<MusicData, i32> {
    let index = match crate::fst::find(table, b"/AudioRes/Streams/title.afc") {
        Some(v) => v,
        None => match crate::fst::find(table, b"title.afc") {
            Some(v) => v,
            None => return Err(-5),
        },
    };
    let length = crate::fst::file_length(table, index);
    if length == 0 || length > 8 * 1024 * 1024 {
        return Err(-5);
    }
    let mut data = Vec::with_capacity(length as u32 as usize);
    data.resize(length as u32 as usize, 0u8);
    let mut offset = 0u64;
    while offset < length {
        let mut chunk = [0u8; 65536];
        let mut want = length - offset;
        if want > 65536 { want = 65536; }
        let got = crate::fst::read_file(image, table, index, offset, &mut chunk[..want as u32 as usize])?;
        if got == 0 || got > want as u32 as usize { return Err(-3); }
        let mut at = 0u32;
        let got32 = got as u32;
        while at < got32 {
            data[(offset + at as u64) as u32 as usize] = chunk[at as usize];
            at += 1u32;
        }
        offset += got as u64;
    }
    let afc = crate::afc::parse(&data)?;
    let out = crate::afc::decode_stereo(&afc, afc.samples);
    let mut peak: u32 = 0;
    let mut sum_sq: u64 = 0;
    let mut nonzero: u32 = 0;
    let mut si: usize = 0;
    while si < out.len() {
        let s = out[si] as i32;
        let a = if s < 0 { (-(s as i64)) as u32 } else { s as u32 };
        if a > peak { peak = a; }
        if a != 0 { nonzero += 1; }
        sum_sq += (s as i64 * s as i64) as u64;
        si += 1;
    }
    let n = if out.len() == 0 { 1u64 } else { out.len() as u64 };
    let mean_sq = sum_sq / n;
    let mut rms: u64 = 0;
    while (rms + 1) * (rms + 1) <= mean_sq { rms += 1; }
    Ok(MusicData { samples: out, sample_rate: afc.sample_rate, peak, rms: rms as u32, nonzero })
}

fn aaf_from_archive(packed: Vec<u8>) -> std::result::Result<Vec<u8>, i32> {
    let arc = crate::yaz0::decode(&packed, 134217728)?;
    let direct = crate::rarc::extract(&arc, b"AudioRes", b"mSound.aaf", 16777216);
    match direct {
        Ok(aaf) => return Ok(aaf),
        Err(_) => {}
    }
    crate::rarc::extract_named_anywhere(&arc, b"mSound.aaf", 16777216)
}

fn load_aaf(
    img: &mut crate::image::Image,
    table: &crate::fst::Fst,
) -> std::result::Result<Vec<u8>, i32> {
    let direct = read_all(img, table, b"/AudioRes/mSound.aaf", 16777216);
    match direct {
        Ok(aaf) => return Ok(aaf),
        Err(_) => {}
    }
    let paths: [&[u8]; 3] = [
        b"/data/nintendo.szs",
        b"/data/nintendo.arc",
        b"/data/nintendo.rarc",
    ];
    let mut i = 0usize;
    while i < paths.len() {
        let packed = read_all(img, table, paths[i], 67108864);
        match packed {
            Ok(bytes) => {
                let decoded = aaf_from_archive(bytes);
                match decoded {
                    Ok(aaf) => return Ok(aaf),
                    Err(_) => {}
                }
            }
            Err(_) => {}
        }
        i += 1;
    }
    Err(-5)
}

pub fn load_sound_assets(
    img: &mut crate::image::Image,
    table: &crate::fst::Fst,
) -> std::result::Result<SoundAssets, i32> {
    let aaf_bytes = load_aaf(img, table)?;
    let aaf = crate::aaf::parse(&aaf_bytes)?;
    let sound_table = crate::aaf::parse_sound_table(&aaf)?;
    if aaf.sequence_offset > aaf.raw.len()
        || aaf.sequence_size > aaf.raw.len() - aaf.sequence_offset
    {
        return Err(-5);
    }
    let barc_bytes = &aaf.raw[aaf.sequence_offset..aaf.sequence_offset + aaf.sequence_size];
    let sequences = crate::aaf::parse_sequence_list(barc_bytes)?;
    let sequence_data = read_named_file(
        img,
        table,
        b"/AudioRes/Seqs/",
        &sequences.archive_name,
        16777216,
    )?;
    let banks = crate::audio_bank::build(&aaf);
    Ok(SoundAssets {
        aaf,
        table: sound_table,
        sequences,
        sequence_data,
        banks,
    })
}

fn read_named_file(
    img: &mut crate::image::Image,
    table: &crate::fst::Fst,
    prefix: &[u8],
    name: &[u8],
    limit: u64,
) -> std::result::Result<Vec<u8>, i32> {
    let mut path: Vec<u8> = Vec::new();
    path.resize(prefix.len() + name.len(), 0u8);
    let mut i = 0usize;
    while i < prefix.len() {
        path[i] = prefix[i];
        i += 1;
    }
    i = 0usize;
    while i < name.len() {
        path[prefix.len() + i] = name[i];
        i += 1;
    }
    read_all(img, table, &path, limit)
}

// Deterministic episode-to-BGM mapping for the retail stage layout. The
// numbers are the sound ids from the SMS decomp; the mapping picks the stage's
// main theme rather than trying to reproduce every in-game music switch.
fn stage_music_id(episode: u32) -> u32 {
    match episode {
        0 => 0x80010800u32,
        1 | 2 | 3 => 0x80010001u32,
        4 => 0x80010008u32,
        5 => 0x80010005u32,
        6 => 0x80010003u32,
        7 => 0x80010005u32,
        8 => 0x80010006u32,
        9 => 0x80010007u32,
        _ => 0x8001000fu32,
    }
}

pub fn load_music_id(
    image: &mut crate::image::Image,
    table: &crate::fst::Fst,
    sound_id: u32,
) -> std::result::Result<MusicData, i32> {
    let aaf_bytes = load_aaf(image, table)?;
    let aaf = crate::aaf::parse(&aaf_bytes)?;
    if aaf.sequence_offset > aaf.raw.len()
        || aaf.sequence_size > aaf.raw.len() - aaf.sequence_offset
    {
        return Err(-5);
    }
    let barc_bytes = &aaf.raw[aaf.sequence_offset..aaf.sequence_offset + aaf.sequence_size];
    let list = crate::aaf::parse_sequence_list(barc_bytes)?;
    let index = match crate::aaf::sequence_slot(&list, sound_id) {
        Some(value) => value,
        None => return Err(-5),
    };
    let sequence = read_named_file(
        image,
        table,
        b"/AudioRes/Seqs/",
        &list.archive_name,
        16777216,
    )?;
    let notes = match crate::aaf::sequence_bytes(&list, &sequence, index) {
        Ok(value) => value,
        Err(code) => return Err(code),
    };
    let sample_rate = 32000u32;
    let sequence_info = crate::audio_bms::collect(notes, sound_id, sample_rate, 24000u32);
    if sequence_info.events.is_empty() {
        return Err(-5);
    }
    let banks = crate::audio_bank::build(&aaf);
    let mut stats = crate::audio_bms::RenderStats {
        event_count: 0u32,
        note_on_count: 0u32,
        wave_count: 0u32,
        fallback_count: 0u32,
        aw_count: 0u32,
    };
    let mut aw_cache: Vec<crate::audio_bank::AwCache> = Vec::new();
    let out = crate::audio_bms::render(
        &sequence_info,
        &banks,
        image,
        table,
        sample_rate,
        12u32,
        &mut stats,
        &mut aw_cache,
    );
    if stats.fallback_count != 0u32 {
        return Err(-5);
    }
    if out.len() < 2048 {
        return Err(-5);
    }
    let mut peak: u32 = 0;
    let mut sum_sq: u64 = 0;
    let mut nonzero: u32 = 0;
    let mut i = 0usize;
    while i < out.len() {
        let s = out[i] as i32;
        let magnitude = if s < 0 { -(s as i64) as u32 } else { s as u32 };
        if magnitude > peak {
            peak = magnitude;
        }
        if magnitude != 0 {
            nonzero += 1;
        }
        sum_sq += (s as i64 * s as i64) as u64;
        i += 1;
    }
    let sample_count = out.len() as u64;
    let mean_sq = sum_sq / sample_count;
    let mut rms: u64 = 0;
    while (rms + 1) * (rms + 1) <= mean_sq {
        rms += 1;
    }
    Ok(MusicData {
        samples: out,
        sample_rate,
        peak,
        rms: rms as u32,
        nonzero,
    })
}

pub fn load_stage_music(
    image: &mut crate::image::Image,
    table: &crate::fst::Fst,
    episode: u32,
) -> std::result::Result<MusicData, i32> {
    load_music_id(image, table, stage_music_id(episode))
}

