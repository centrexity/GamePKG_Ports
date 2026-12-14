// Boot sequence: init loader -> MAIN_JUMP -> THREAD1 -> Thread3.
//
// A Rust reimplementation of the boot LOGIC (timing / state
// machine only). There is NO MIPS execution anywhere in the port.
//
// Grounded in:
// - `init/src/init/entry.s` (`func_init_8021ED00`): zero the init
//   BSS (0x23A0 bytes from `D_init_802229E0`), set the stack to
//   `D_init_80224A30`, jump to `func_init_80220730`.
// - `init/src/init/1A30.c` (`func_init_80220730`, decompiled under
//   NON_MATCHING): `osInitialize`, PI-DMA the RZIP blob, inflate
//   `hd_code` (two `func_init_80220360` calls: code member, then
//   data member), zero hd_code BSS, write the mailbox, print
//   "got here 2", call `MAIN_JUMP()`.
// - `game/src/vram.h`: front end 0x801E7000, hd_code 0x802447C0,
//   heap start 0x8004B400.
// - `game/src/hd_code/hd.c`: `MAIN_JUMP()` (read 16 words from
//   0xFFB000, `func_hd_code_80270AE0`, create THREAD1 priority 10),
//   `THREAD1` (clear RSP freeze, PI manager, create/start
//   Thread3, idle), `Thread3` (`func_hd_code_80255AD0` setup,
//   then the state-machine loop), `func_hd_code_80255AD0`
//   (sets `g_currentGameState = 0x20`, creates the scheduler and
//   message queues, calls the controller init
//   `func_hd_code_8028A370`, sets the VI special features 2 and
//   0x40, picks `g_nextGameState`).
// - `game/src/hd_code/2B3F0.c` (`func_hd_code_80270AE0`): the 16
//   words are parsed as a space-separated debug argument string
//   (`-d` prevents the double Thread3 start, `-v`/`-s`/`-j`/`-m`
//   unused, `-l`/`-c`/`-C` set debug flags). Retail leaves no
//   arguments there, so all flags stay zero.
// - `game/src/hd_code/46C20.c` (`func_hd_code_8028B3E0`): DMA the
//   front-end blob (mailbox end minus mailbox start bytes) to
//   `VRAM_FRONT_END`, zero-fill to 0x37D00, set `frontEndPresent`,
//   call the front-end entry `func_hd_front_end_801F57B0()`.
// - `game/src/hd_code/controller.c` (`func_hd_code_8028A370`):
//   returns the controller count from `osContInit`. With a
//   controller attached the low bit is set, so the default retail
//   path falls through the pak/EE checks to `g_nextGameState =
//   0x10` (Nintendo intro).

use crate::n64::rom::{RomHeader, EXPECTED_ROM_SHA1_HEX, ROM_SIZE};
use crate::n64::rzip::{
    inflate_overlay, FRONT_END_DMA_LENGTH, HD_CODE, HD_FRONT_END, HD_FRONT_END_ROM_START,
    INIT_DMA_LENGTH, LAYOUT_END,
};
use crate::n64::sha1::{hex_digest, sha1};

// Front-end overlay VRAM base (`VRAM_FRONT_END` in vram.h).
pub const VRAM_FRONT_END: u32 = 0x801E_7000;
// hd_code overlay VRAM base (`VRAM_HD_CODE` in vram.h).
pub const VRAM_HD_CODE: u32 = 0x8024_47C0;
// Heap start (`VRAM_HEAP_START` in vram.h); the front-end DMA
// inflate scratch heap (`func_hd_code_8025C230` third argument).
pub const VRAM_HEAP_START: u32 = 0x8004_B400;
// Where init DMAs the compressed blob (`BOOT_ADDRESS_ULTRA`).
pub const BOOT_ADDRESS_ULTRA: u32 = 0x8000_0400;
// Init entry VRAM (`func_init_8021ED00`, the ROM boot address).
pub const INIT_ENTRY_VRAM: u32 = 0x8021_ED00;
// Init BSS size zeroed by entry.s (0x23A0).
pub const INIT_BSS_SIZE: usize = 0x23A0;
// Front-end zero-fill size in `func_hd_code_8028B3E0`
// (`bzero(sp24 + VRAM_FRONT_END, 0x37D00 - sp24)`).
pub const FRONT_END_ZERO_FILL: u32 = 0x37D00;

// Boot stages, in retail order. `boot_from_rom` records each stage
// it reaches; a `--boot` run prints them.
pub enum BootStage {
    // entry.s: stack set, jump to func_init_80220730.
    ENTRY,
    // entry.s: init BSS (0x23A0 bytes) zeroed.
    ZERO_INIT_BSS,
    // PI-DMA of the compressed region to BOOT_ADDRESS_ULTRA.
    DMA_COMPRESSED,
    // Two RZIP inflates: hd_code code + data into VRAM_HD_CODE.
    INFLATE_HD_CODE,
    // hd_code BSS zeroed up to hd_code_BSS_END (modelled: the exact
    // BSS end is not recoverable from the decomp checkout).
    ZERO_HD_CODE_BSS,
    // MAILBOX written: [BSS_END-8] = front-end ROM start,
    // [BSS_END-4] = layout end. Prints "got here 2".
    MAILBOX,
    // MAIN_JUMP: 16 header words read, debug args parsed (none on
    // retail), THREAD1 created (priority 10) and started.
    MAIN_JUMP,
    // THREAD1: RSP freeze cleared, PI manager created, Thread3
    // created and started, THREAD1 idles.
    THREAD1,
    // Thread3 setup (func_hd_code_80255AD0): scheduler, queues,
    // controller init, VI special features, g_currentGameState
    // and g_nextGameState picked.
    THREAD3_SETUP,
    // Front-end DMA + inflate into VRAM_FRONT_END, zero-filled.
    FRONT_END_DMA,
    // func_hd_front_end_801F57B0() reached; prints "got front end".
    FRONT_END_ENTRY,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for BootStage {
    fn clone(&self) -> Self {
        match self {
            Self::ENTRY => Self::ENTRY,
            Self::ZERO_INIT_BSS => Self::ZERO_INIT_BSS,
            Self::DMA_COMPRESSED => Self::DMA_COMPRESSED,
            Self::INFLATE_HD_CODE => Self::INFLATE_HD_CODE,
            Self::ZERO_HD_CODE_BSS => Self::ZERO_HD_CODE_BSS,
            Self::MAILBOX => Self::MAILBOX,
            Self::MAIN_JUMP => Self::MAIN_JUMP,
            Self::THREAD1 => Self::THREAD1,
            Self::THREAD3_SETUP => Self::THREAD3_SETUP,
            Self::FRONT_END_DMA => Self::FRONT_END_DMA,
            Self::FRONT_END_ENTRY => Self::FRONT_END_ENTRY,
        }
    }
}
impl Copy for BootStage {}
impl PartialEq for BootStage {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::ENTRY, Self::ENTRY) => true,
            (Self::ZERO_INIT_BSS, Self::ZERO_INIT_BSS) => true,
            (Self::DMA_COMPRESSED, Self::DMA_COMPRESSED) => true,
            (Self::INFLATE_HD_CODE, Self::INFLATE_HD_CODE) => true,
            (Self::ZERO_HD_CODE_BSS, Self::ZERO_HD_CODE_BSS) => true,
            (Self::MAILBOX, Self::MAILBOX) => true,
            (Self::MAIN_JUMP, Self::MAIN_JUMP) => true,
            (Self::THREAD1, Self::THREAD1) => true,
            (Self::THREAD3_SETUP, Self::THREAD3_SETUP) => true,
            (Self::FRONT_END_DMA, Self::FRONT_END_DMA) => true,
            (Self::FRONT_END_ENTRY, Self::FRONT_END_ENTRY) => true,
            _ => false,
        }
    }
}
impl Eq for BootStage {}

// Everything the boot proves, for the `--boot` report and tests.
pub struct BootResult {
    pub rom_sha1: [u8; 20],
    pub hd_code_code_sha1: [u8; 20],
    pub hd_code_data_sha1: [u8; 20],
    pub hd_code_sha1: [u8; 20],
    pub front_end_code_sha1: [u8; 20],
    pub front_end_data_sha1: [u8; 20],
    pub front_end_sha1: [u8; 20],
    pub hd_code_size: usize,
    pub front_end_size: usize,
    pub mailbox_front_end_rom_start: u32,
    pub mailbox_layout_end: u32,
    // `g_currentGameState` after setup: 0x20 (Rare intro).
    pub current_state: u64,
    // `g_nextGameState` after setup: 0x10 (Nintendo intro) on the
    // default retail path (controller attached, no pak/EE flags).
    pub next_state: u64,
    pub stages: [BootStage; 11],
    pub stage_count: usize,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for BootResult {
    fn clone(&self) -> Self {
        Self {
            rom_sha1: self.rom_sha1.clone(),
            hd_code_code_sha1: self.hd_code_code_sha1.clone(),
            hd_code_data_sha1: self.hd_code_data_sha1.clone(),
            hd_code_sha1: self.hd_code_sha1.clone(),
            front_end_code_sha1: self.front_end_code_sha1.clone(),
            front_end_data_sha1: self.front_end_data_sha1.clone(),
            front_end_sha1: self.front_end_sha1.clone(),
            hd_code_size: self.hd_code_size.clone(),
            front_end_size: self.front_end_size.clone(),
            mailbox_front_end_rom_start: self.mailbox_front_end_rom_start.clone(),
            mailbox_layout_end: self.mailbox_layout_end.clone(),
            current_state: self.current_state.clone(),
            next_state: self.next_state.clone(),
            stages: self.stages.clone(),
            stage_count: self.stage_count.clone(),
        }
    }
}
impl Copy for BootResult {}

impl BootResult {
    // Hex of the ROM SHA-1, for the `--boot` report.
    pub fn rom_sha1_hex(&self) -> String {
        hex_digest(&self.rom_sha1)
    }

    // Hex of the decompressed hd_code SHA-1.
    pub fn hd_code_sha1_hex(&self) -> String {
        hex_digest(&self.hd_code_sha1)
    }

    // Hex of the decompressed front-end SHA-1.
    pub fn front_end_sha1_hex(&self) -> String {
        hex_digest(&self.front_end_sha1)
    }

    // The state the game state machine starts in: the Thread3
    // master switch dispatches on `g_nextGameState` first, so the
    // first frame runs the Nintendo intro.
    pub fn initial_state_bits(&self) -> u64 {
        self.next_state
    }
}

impl BootStage {
    // Short name for the `--boot` stage log.
    pub fn name(self) -> &'static str {
        if self == BootStage::ENTRY {
            "ENTRY"
        } else if self == BootStage::ZERO_INIT_BSS {
            "ZERO_INIT_BSS"
        } else if self == BootStage::DMA_COMPRESSED {
            "DMA_COMPRESSED"
        } else if self == BootStage::INFLATE_HD_CODE {
            "INFLATE_HD_CODE"
        } else if self == BootStage::ZERO_HD_CODE_BSS {
            "ZERO_HD_CODE_BSS"
        } else if self == BootStage::MAILBOX {
            "MAILBOX"
        } else if self == BootStage::MAIN_JUMP {
            "MAIN_JUMP"
        } else if self == BootStage::THREAD1 {
            "THREAD1"
        } else if self == BootStage::THREAD3_SETUP {
            "THREAD3_SETUP"
        } else if self == BootStage::FRONT_END_DMA {
            "FRONT_END_DMA"
        } else {
            "FRONT_END_ENTRY"
        }
    }
}

fn push_stage(stages: &mut [BootStage; 11], count: &mut usize, stage: BootStage) {
    stages[*count] = stage;
    *count += 1;
}
// Run the whole synchronous boot from a ROM image, in retail
// order. The DMA/inflate steps really run (against the slice);
// the OS steps (thread creation, scheduler, VI) are modelled as
// state transitions, since the host owns timing and threads.
pub fn boot_from_rom(rom: &[u8]) -> Result<BootResult, &'static str> {
    let mut stages: [BootStage; 11] = [BootStage::ENTRY; 11];
    let mut stage_count = 0usize;
    push_stage(&mut stages, &mut stage_count, BootStage::ENTRY);
    if rom.len() != ROM_SIZE {
        return Err("ROM is_local not 8 MiB");
    }
    let header = RomHeader::parse(rom)?;
    if !header.is_blast_corps_us_v11() {
        return Err("ROM is_local not Blast Corps (USA) (Rev 1)");
    }
    let rom_sha1 = sha1(rom);
    if hex_digest(&rom_sha1) != EXPECTED_ROM_SHA1_HEX {
        return Err("ROM SHA-1 mismatch");
    }
    // entry.s zeroes the init BSS, then jumps to 80220730.
    push_stage(&mut stages, &mut stage_count, BootStage::ZERO_INIT_BSS);
    // The DMA region must lie inside the ROM image.
    if HD_FRONT_END_ROM_START as usize + 1 > rom.len() {
        return Err("DMA region outside ROM");
    }
    let _dma_length = INIT_DMA_LENGTH;
    push_stage(&mut stages, &mut stage_count, BootStage::DMA_COMPRESSED);
    let hd_code = inflate_overlay(rom, &HD_CODE)?;
    push_stage(&mut stages, &mut stage_count, BootStage::INFLATE_HD_CODE);
    push_stage(&mut stages, &mut stage_count, BootStage::ZERO_HD_CODE_BSS);
    // MAILBOX at the end of hd_code BSS (address not recoverable
    // from the checkout; the VALUES are what the front-end DMA
    // reads, and they are exact).
    let mailbox_front_end_rom_start = HD_FRONT_END_ROM_START;
    let mailbox_layout_end = LAYOUT_END;
    push_stage(&mut stages, &mut stage_count, BootStage::MAILBOX);
    // MAIN_JUMP: the 16 words at 0xFFB000 parse as no debug args on
    // retail, so every debug flag stays zero and THREAD1 starts.
    push_stage(&mut stages, &mut stage_count, BootStage::MAIN_JUMP);
    push_stage(&mut stages, &mut stage_count, BootStage::THREAD1);
    // Thread3 setup: current = Rare intro (0x20); with a
    // controller attached the next state is Nintendo intro (0x10).
    push_stage(&mut stages, &mut stage_count, BootStage::THREAD3_SETUP);
    // Front-end overlay: DMA length from the mailbox, then inflate
    // both members (code + data) into VRAM_FRONT_END.
    let _fe_dma_length = FRONT_END_DMA_LENGTH;
    let front_end = inflate_overlay(rom, &HD_FRONT_END)?;
    push_stage(&mut stages, &mut stage_count, BootStage::FRONT_END_DMA);
    push_stage(&mut stages, &mut stage_count, BootStage::FRONT_END_ENTRY);
    let hd_code_code_sha1 = sha1(&hd_code[..HD_CODE.code_decompressed_size]);
    let hd_code_data_sha1 = sha1(&hd_code[HD_CODE.code_decompressed_size..]);
    let front_end_code_sha1 = sha1(&front_end[..HD_FRONT_END.code_decompressed_size]);
    let front_end_data_sha1 = sha1(&front_end[HD_FRONT_END.code_decompressed_size..]);
    Ok(BootResult {
        rom_sha1,
        hd_code_code_sha1,
        hd_code_data_sha1,
        hd_code_sha1: sha1(&hd_code),
        front_end_code_sha1,
        front_end_data_sha1,
        front_end_sha1: sha1(&front_end),
        hd_code_size: hd_code.len(),
        front_end_size: front_end.len(),
        mailbox_front_end_rom_start,
        mailbox_layout_end,
        current_state: 0x20,
        next_state: 0x10,
        stages,
        stage_count,
    })
}

