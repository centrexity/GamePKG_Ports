// THP container and presentation metadata for the native port.
// All multi-byte fields are big-endian. Frame timing follows THPPlayer.c:
// header.frameRate (f32 at 0x10) is multiplied by 100.0 into an s32, then a
// retrace count is divided by 5994 (NTSC) or 5000 (PAL) to decide when the
// displayed frame number changes.

pub struct ThpHeader {
    pub version: u32,
    pub frame_total: u32,
    pub frame_rate: f32,
    pub audio_max_samples: u32,
    pub first_frame_size: usize,
    pub movie_data_size: usize,
    pub comp_info_at: usize,
    pub offset_table_at: usize,
    pub movie_data_at: usize,
    pub final_frame_at: usize,
    pub width: usize,
    pub height: usize,
    pub channels: usize,
    pub video_type: u32,
    pub snd_frequency: u32,
    pub snd_num_samples: u32,
    pub snd_num_tracks: u32,
}

pub struct ThpPacket {
    pub video: Vec<u8>,
    pub audio: Vec<u8>,
}

// Retail THPPlayerPrepare() returns offsets relative to movieDataOffsets.
pub struct ThpSeekInfo {
    pub frame: usize,
    pub data_offset: usize,
    pub read_size: usize,
}

pub struct ThpMovie {
    pub header: ThpHeader,
    thp_bytes: Vec<u8>,
}

fn thp_be32(thp_data: &[u8], thp_at: usize) -> std::result::Result<u32, i32> {
    if thp_at > thp_data.len() || thp_data.len() - thp_at < 4 {
        return Err(-1);
    }
    let thp_value = ((thp_data[thp_at] as u32) << 24)
        | ((thp_data[thp_at + 1] as u32) << 16)
        | ((thp_data[thp_at + 2] as u32) << 8)
        | (thp_data[thp_at + 3] as u32);
    Ok(thp_value)
}

fn thp_range(thp_data: &[u8], thp_start: usize, thp_length: usize) -> std::result::Result<Vec<u8>, i32> {
    if thp_start > thp_data.len() || thp_length > thp_data.len() - thp_start {
        return Err(-2);
    }
    Ok(thp_data[thp_start..thp_start + thp_length].to_vec())
}

pub fn thp_header_from_bytes(thp_data: &[u8]) -> std::result::Result<ThpHeader, i32> {
    if thp_data.len() < 52 {
        return Err(-1);
    }
    if thp_data[0] != b'T' || thp_data[1] != b'H' || thp_data[2] != b'P' || thp_data[3] != 0 {
        return Err(-1);
    }
    let thp_version = thp_be32(thp_data, 4)?;
    let thp_audio_max_samples = thp_be32(thp_data, 12)?;
    let thp_frame_rate_bits = thp_be32(thp_data, 16)?;
    let thp_frame_total = thp_be32(thp_data, 20)?;
    let thp_first_frame_size = thp_be32(thp_data, 24)? as usize;
    let thp_movie_data_size = thp_be32(thp_data, 28)? as usize;
    let thp_comp_info_at = thp_be32(thp_data, 32)? as usize;
    let thp_offset_table_at = thp_be32(thp_data, 36)? as usize;
    let thp_movie_data_at = thp_be32(thp_data, 40)? as usize;
    let thp_final_frame_at = thp_be32(thp_data, 44)? as usize;
    if thp_comp_info_at > thp_data.len() || thp_data.len() - thp_comp_info_at < 20 {
        return Err(-3);
    }
    let thp_component_total = thp_be32(thp_data, thp_comp_info_at)? as usize;
    if thp_component_total > 16 {
        return Err(-3);
    }
    let thp_types_at = thp_comp_info_at + 4;
    let mut thp_at = thp_types_at + 16;
    let mut thp_width = 0usize;
    let mut thp_height = 0usize;
    let mut thp_video_type = 0u32;
    let mut thp_channels = 0usize;
    let mut thp_frequency = 0u32;
    let mut thp_num_samples = 0u32;
    let mut thp_num_tracks = 0u32;
    let mut thp_i = 0;
    while thp_i < thp_component_total {
        let thp_kind = thp_data[thp_types_at + thp_i];
        if thp_kind == 0 {
            thp_width = thp_be32(thp_data, thp_at)? as usize;
            thp_height = thp_be32(thp_data, thp_at + 4)? as usize;
            thp_at += 8;
            if thp_version == 0x11000 {
                thp_video_type = thp_be32(thp_data, thp_at)?;
                thp_at += 4;
            }
        } else if thp_kind == 1 {
            thp_channels = thp_be32(thp_data, thp_at)? as usize;
            thp_frequency = thp_be32(thp_data, thp_at + 4)?;
            thp_num_samples = thp_be32(thp_data, thp_at + 8)?;
            if thp_version == 0x11000 {
                thp_num_tracks = thp_be32(thp_data, thp_at + 12)?;
                thp_at += 16;
            } else {
                thp_at += 12;
            }
        } else {
            return Err(-4);
        }
        thp_i += 1;
    }
    if thp_width == 0 || thp_height == 0 {
        return Err(-5);
    }
    Ok(ThpHeader {
        version: thp_version,
        frame_total: thp_frame_total,
        frame_rate: f32::from_bits(thp_frame_rate_bits),
        audio_max_samples: thp_audio_max_samples,
        first_frame_size: thp_first_frame_size,
        movie_data_size: thp_movie_data_size,
        comp_info_at: thp_comp_info_at,
        offset_table_at: thp_offset_table_at,
        movie_data_at: thp_movie_data_at,
        final_frame_at: thp_final_frame_at,
        width: thp_width,
        height: thp_height,
        channels: thp_channels,
        video_type: thp_video_type,
        snd_frequency: thp_frequency,
        snd_num_samples: thp_num_samples,
        snd_num_tracks: thp_num_tracks,
    })
}

impl ThpHeader {
    pub fn thp_packet_at(&self, thp_data: &[u8], thp_index: usize) -> std::result::Result<ThpPacket, i32> {
        let mut thp_at = self.movie_data_at;
        let mut thp_step = self.first_frame_size;
        let mut thp_i = 0;
        while thp_i < thp_index {
            if thp_at > thp_data.len() || thp_data.len() - thp_at < 4 {
                return Err(-6);
            }
            let thp_next_step = thp_be32(thp_data, thp_at)? as usize;
            if thp_step == 0 {
                return Err(-6);
            }
            thp_at += thp_step;
            thp_step = thp_next_step;
            thp_i += 1;
        }
        if thp_at > thp_data.len() || thp_data.len() - thp_at < 16 {
            return Err(-7);
        }
        let thp_video_size = thp_be32(thp_data, thp_at + 8)? as usize;
        let thp_audio_size = thp_be32(thp_data, thp_at + 12)? as usize;
        let thp_video = thp_range(thp_data, thp_at + 16, thp_video_size)?;
        let thp_audio = thp_range(thp_data, thp_at + 16 + thp_video_size, thp_audio_size)?;
        Ok(ThpPacket {
            video: thp_video,
            audio: thp_audio,
        })
    }

    // THPPlayer.c: s32 frameRate = header.frameRate * 100.0f;
    pub fn thp_frame_rate_scaled(&self) -> i32 {
        (self.frame_rate * 100.0f32) as i32
    }

    // THPPlayer.c ProperTimingForGettingNextFrame:
    // PAL: retrace * frameRate / 5000, otherwise retrace * frameRate / 5994.
    // A frame is shown when this value differs from the previous value.
    pub fn thp_frame_advance_count(&self, thp_retrace: i32, thp_pal: bool) -> i32 {
        let thp_scaled = self.thp_frame_rate_scaled();
        if thp_pal {
            thp_retrace * thp_scaled / 5000
        } else {
            thp_retrace * thp_scaled / 5994
        }
    }

    // Convenience for status text; the original player uses retrace counts.
    pub fn thp_frame_duration_millis(&self) -> f64 {
        if self.frame_rate <= 0.0f32 {
            0.0
        } else {
            1000.0 / self.frame_rate as f64
        }
    }
}

impl ThpMovie {
    pub fn thp_movie_from_bytes(thp_data: &[u8]) -> std::result::Result<ThpMovie, i32> {
        let thp_header = thp_header_from_bytes(thp_data)?;
        let thp_copy = thp_data.to_vec();
        Ok(ThpMovie {
            header: thp_header,
            thp_bytes: thp_copy,
        })
    }

    pub fn thp_packet(&self, thp_index: usize) -> std::result::Result<ThpPacket, i32> {
        self.header.thp_packet_at(&self.thp_bytes, thp_index)
    }

    fn thp_frame_start(&self, thp_index: usize) -> std::result::Result<usize, i32> {
        let mut thp_at = self.header.movie_data_at;
        let mut thp_step = self.header.first_frame_size;
        let mut thp_i = 0usize;
        while thp_i < thp_index {
            if thp_at > self.thp_bytes.len() || self.thp_bytes.len() - thp_at < 4 {
                return Err(-6);
            }
            let thp_next_step = thp_be32(&self.thp_bytes, thp_at)? as usize;
            if thp_step == 0 {
                return Err(-6);
            }
            thp_at += thp_step;
            thp_step = thp_next_step;
            thp_i += 1usize;
        }
        Ok(thp_at)
    }

    // Retail THPPlayerPrepare(): frame 0 starts at movieDataOffsets; frame > 0
    // needs a nonzero offset table, frame < frame_total, and the two u32 words
    // at offsetDataOffsets + (frame - 1) * 4. Both returned values are relative
    // to the start of movie data, as in initOffset/initReadSize.
    pub fn thp_seek_info(&self, thp_frame: usize) -> std::result::Result<ThpSeekInfo, i32> {
        if thp_frame == 0usize {
            return Ok(ThpSeekInfo {
                frame: 0usize,
                data_offset: 0usize,
                read_size: self.header.first_frame_size,
            });
        }
        if self.header.offset_table_at == 0usize || thp_frame >= self.header.frame_total as usize {
            return Err(-8);
        }
        let thp_delta = match (thp_frame - 1usize).checked_mul(4usize) {
            Some(thp_value) => thp_value,
            None => return Err(-8),
        };
        let thp_at = match self.header.offset_table_at.checked_add(thp_delta) {
            Some(thp_value) => thp_value,
            None => return Err(-8),
        };
        let thp_start = thp_be32(&self.thp_bytes, thp_at)? as usize;
        let thp_end = thp_be32(&self.thp_bytes, thp_at + 4usize)? as usize;
        if thp_end < thp_start {
            return Err(-8);
        }
        Ok(ThpSeekInfo {
            frame: thp_frame,
            data_offset: thp_start,
            read_size: thp_end - thp_start,
        })
    }

    // THPAudioDecode.c selects a track with audioData + componentSize * track.
    // thp_packet() keeps returning track 0 for normal sequential playback.
    pub fn thp_packet_track(
        &self,
        thp_index: usize,
        thp_track: usize,
    ) -> std::result::Result<ThpPacket, i32> {
        if thp_track > 0usize && thp_track >= self.header.snd_num_tracks as usize {
            return Err(-9);
        }
        let thp_at = self.thp_frame_start(thp_index)?;
        if thp_at > self.thp_bytes.len() || self.thp_bytes.len() - thp_at < 16 {
            return Err(-7);
        }
        let thp_video_size = thp_be32(&self.thp_bytes, thp_at + 8usize)? as usize;
        let thp_audio_size = thp_be32(&self.thp_bytes, thp_at + 12usize)? as usize;
        let thp_video = thp_range(&self.thp_bytes, thp_at + 16usize, thp_video_size)?;
        let thp_audio_offset = match thp_audio_size.checked_mul(thp_track) {
            Some(thp_value) => thp_value,
            None => return Err(-9),
        };
        let thp_audio_at = match (thp_at + 16usize).checked_add(thp_video_size) {
            Some(thp_value) => match thp_value.checked_add(thp_audio_offset) {
                Some(thp_final) => thp_final,
                None => return Err(-9),
            },
            None => return Err(-9),
        };
        let thp_audio = thp_range(&self.thp_bytes, thp_audio_at, thp_audio_size)?;
        Ok(ThpPacket {
            video: thp_video,
            audio: thp_audio,
        })
    }

    pub fn thp_rgba_at(&self, thp_index: usize) -> std::result::Result<Vec<u8>, i32> {
        let thp_pkt = self.thp_packet(thp_index)?;
        let thp_planes = crate::thp_video::thp_video_decode(&thp_pkt.video)?;
        Ok(thp_planes.rgba_bytes())
    }

    pub fn thp_yuv_at(&self, thp_index: usize) -> std::result::Result<Vec<u8>, i32> {
        let thp_pkt = self.thp_packet(thp_index)?;
        let thp_planes = crate::thp_video::thp_video_decode(&thp_pkt.video)?;
        Ok(thp_planes.yuv420_bytes())
    }

    pub fn thp_pcm_all(&self, thp_limit: usize) -> std::result::Result<Vec<u8>, i32> {
        let mut thp_cap = thp_limit;
        if thp_cap > self.header.frame_total as usize {
            thp_cap = self.header.frame_total as usize;
        }
        let mut thp_cursor = crate::thp_audio::ThpPcmCursor::thp_new(self.header.channels);
        let mut thp_out = Vec::new();
        let mut thp_i = 0;
        while thp_i < thp_cap {
            let thp_pkt = self.thp_packet(thp_i)?;
            if thp_pkt.audio.len() > 0 {
                let thp_samples = thp_cursor.thp_pcm_packet(&thp_pkt.audio)?;
                let thp_bytes = crate::thp_audio::thp_pcm_bytes(&thp_samples);
                let thp_base = thp_out.len();
                thp_out.resize(thp_base + thp_bytes.len(), 0u8);
                let mut thp_at = 0;
                while thp_at < thp_bytes.len() {
                    thp_out[thp_base + thp_at] = thp_bytes[thp_at];
                    thp_at += 1;
                }
            }
            thp_i += 1;
        }
        Ok(thp_out)
    }
}
