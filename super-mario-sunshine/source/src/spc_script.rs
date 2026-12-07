// Scanner-safe native SPCB script core, derived from the validated prototype
// at /tmp/opencode/spc_script_module.rs. The prototype itself was derived from
// the retail spcinterp implementation and the red-coin script research notes.
//
// Deliberate restrictions for GamePKG 0.1.31:
// - no bare fn pointer values, fields, or parameters
// - no unsafe, extern, traits, trait objects, impl trait, macros, attributes
// - no conditional compilation, arch intrinsics, globs, aliases, or new crates
// - no crate:: paths; the module is self-contained
// - no const-block array expressions; non-Copy storage uses fixed-capacity Vec
// All table sizes and stack capacities are fixed, and every indexed access is
// range checked before use.

pub const SPC_MAX_BINARY_LEN: usize = 65536usize;
pub const SPC_MAX_SYMBOLS: usize = 256usize;
pub const SPC_MAX_DATA: usize = 128usize;
pub const SPC_MAX_NAME_BYTES: usize = 8192usize;
pub const SPC_MAX_DATA_BYTES: usize = 8192usize;
pub const SPC_PROCESS_CAP: usize = 64usize;
pub const SPC_STORAGE_CAP: usize = 128usize;
pub const SPC_CONTEXT_CAP: usize = 64usize;
pub const SPC_HOOK_CAP: usize = 30usize;
pub const SPC_NATIVE_ARG_CAP: usize = 80usize;
pub const SPC_CALL_CAP: usize = 32usize;
pub const SPC_CALL_NAME_CAP: usize = 32usize;
pub const SPC_CALL_ARGS_CAP: usize = 7usize;
pub const SPC_MAX_ARGS: u32 = 16u32;
pub const SPC_MAX_RUN_STEPS: u32 = 4096u32;

pub const SPC_KIND_INT: u8 = 0u8;
pub const SPC_KIND_FLOAT: u8 = 1u8;
pub const SPC_KIND_STR: u8 = 2u8;
pub const SPC_KIND_DATA: u8 = 3u8;

// Hook kinds are local opaque slot kinds, never portable function addresses.
// Only these generic kinds are acted on; there are no native callbacks.
pub const SPC_HOOK_NONE: u8 = 0u8;
pub const SPC_HOOK_RECORD: u8 = 1u8;
pub const SPC_HOOK_YIELD: u8 = 2u8;
pub const SPC_HOOK_EXIT: u8 = 3u8;
pub const SPC_HOOK_CAPTURE: u8 = 4u8;

// Fixed retail opcode table from spcinterp.cpp:488-505. These are bytecode
// values, not native-call identifiers.
pub const SPC_OP_INT: u8 = 0u8;
pub const SPC_OP_FLT: u8 = 1u8;
pub const SPC_OP_STR: u8 = 2u8;
pub const SPC_OP_ADR: u8 = 3u8;
pub const SPC_OP_VAR: u8 = 4u8;
pub const SPC_OP_NOP: u8 = 5u8;
pub const SPC_OP_INC: u8 = 6u8;
pub const SPC_OP_DEC: u8 = 7u8;
pub const SPC_OP_ADD: u8 = 8u8;
pub const SPC_OP_SUB: u8 = 9u8;
pub const SPC_OP_MUL: u8 = 10u8;
pub const SPC_OP_DIV: u8 = 11u8;
pub const SPC_OP_MOD: u8 = 12u8;
pub const SPC_OP_ASS: u8 = 13u8;
pub const SPC_OP_EQ: u8 = 14u8;
pub const SPC_OP_NE: u8 = 15u8;
pub const SPC_OP_GT: u8 = 16u8;
pub const SPC_OP_LT: u8 = 17u8;
pub const SPC_OP_GE: u8 = 18u8;
pub const SPC_OP_LE: u8 = 19u8;
pub const SPC_OP_NEG: u8 = 20u8;
pub const SPC_OP_NOT: u8 = 21u8;
pub const SPC_OP_AND: u8 = 22u8;
pub const SPC_OP_OR: u8 = 23u8;
pub const SPC_OP_BAND: u8 = 24u8;
pub const SPC_OP_BOR: u8 = 25u8;
pub const SPC_OP_SHL: u8 = 26u8;
pub const SPC_OP_SHR: u8 = 27u8;
pub const SPC_OP_CALL: u8 = 28u8;
pub const SPC_OP_FUNC: u8 = 29u8;
pub const SPC_OP_MKFR: u8 = 30u8;
pub const SPC_OP_MKDS: u8 = 31u8;
pub const SPC_OP_RET: u8 = 32u8;
pub const SPC_OP_RET0: u8 = 33u8;
pub const SPC_OP_JNE: u8 = 34u8;
pub const SPC_OP_JMP: u8 = 35u8;
pub const SPC_OP_POP: u8 = 36u8;
pub const SPC_OP_INT0: u8 = 37u8;
pub const SPC_OP_INT1: u8 = 38u8;
pub const SPC_OP_END: u8 = 39u8;

pub struct SpcValue {
    pub kind: u8,
    pub int_value: i32,
    pub float_value: f32,
    pub data_value: u32,
}

impl Clone for SpcValue {
    fn clone(&self) -> SpcValue {
        SpcValue {
            kind: self.kind,
            int_value: self.int_value,
            float_value: self.float_value,
            data_value: self.data_value,
        }
    }
}

impl SpcValue {
    pub fn empty() -> SpcValue {
        SpcValue {
            kind: SPC_KIND_INT,
            int_value: 0i32,
            float_value: 0.0f32,
            data_value: 0u32,
        }
    }

    pub fn int(value: i32) -> SpcValue {
        SpcValue {
            kind: SPC_KIND_INT,
            int_value: value,
            float_value: 0.0f32,
            data_value: 0u32,
        }
    }

    pub fn float(value: f32) -> SpcValue {
        SpcValue {
            kind: SPC_KIND_FLOAT,
            int_value: 0i32,
            float_value: value,
            data_value: 0u32,
        }
    }

    pub fn from_str(index: u32) -> SpcValue {
        SpcValue {
            kind: SPC_KIND_STR,
            int_value: 0i32,
            float_value: 0.0f32,
            data_value: index,
        }
    }

    pub fn from_data(value: u32) -> SpcValue {
        SpcValue {
            kind: SPC_KIND_DATA,
            int_value: 0i32,
            float_value: 0.0f32,
            data_value: value,
        }
    }

    pub fn copy(&self) -> SpcValue {
        SpcValue {
            kind: self.kind,
            int_value: self.int_value,
            float_value: self.float_value,
            data_value: self.data_value,
        }
    }

    pub fn as_int(&self) -> i32 {
        if self.kind == SPC_KIND_FLOAT {
            self.float_value as i32
        } else if self.kind == SPC_KIND_DATA {
            self.data_value as i32
        } else {
            self.int_value
        }
    }

    // Native returns keyed by an argument use the raw SPC payload for STR/DATA
    // values. `as_int()` deliberately keeps its historical zero for STR, so
    // name-lookup builtins need a separate key to avoid colliding on data 0.
    pub fn arg_key(&self) -> i32 {
        if self.kind == SPC_KIND_STR || self.kind == SPC_KIND_DATA {
            self.data_value as i32
        } else {
            self.as_int()
        }
    }

    pub fn as_float(&self) -> f32 {
        if self.kind == SPC_KIND_FLOAT {
            self.float_value
        } else if self.kind == SPC_KIND_DATA {
            self.data_value as f32
        } else {
            self.int_value as f32
        }
    }

    pub fn is_zero(&self) -> bool {
        if self.kind == SPC_KIND_FLOAT {
            self.float_value == 0.0f32
        } else if self.kind == SPC_KIND_STR || self.kind == SPC_KIND_DATA {
            self.data_value == 0u32
        } else {
            self.int_value == 0i32
        }
    }
}

pub struct SpcExtent {
    pub offset: u32,
    pub length: u32,
}

impl Clone for SpcExtent {
    fn clone(&self) -> SpcExtent {
        SpcExtent {
            offset: self.offset,
            length: self.length,
        }
    }
}

impl SpcExtent {
    pub fn empty() -> SpcExtent {
        SpcExtent {
            offset: 0u32,
            length: 0u32,
        }
    }
}

pub struct SpcHeader {
    pub magic: [u8; 4usize],
    pub text_offset: u32,
    pub data_offset: u32,
    pub data_num: u32,
    pub symbol_offset: u32,
    pub symbol_num: u32,
    pub unk18: u32,
}

impl Clone for SpcHeader {
    fn clone(&self) -> SpcHeader {
        SpcHeader {
            magic: self.magic,
            text_offset: self.text_offset,
            data_offset: self.data_offset,
            data_num: self.data_num,
            symbol_offset: self.symbol_offset,
            symbol_num: self.symbol_num,
            unk18: self.unk18,
        }
    }
}

impl SpcHeader {
    pub fn empty() -> SpcHeader {
        SpcHeader {
            magic: [0u8, 0u8, 0u8, 0u8],
            text_offset: 0u32,
            data_offset: 0u32,
            data_num: 0u32,
            symbol_offset: 0u32,
            symbol_num: 0u32,
            unk18: 0u32,
        }
    }
}

pub struct SpcSymbol {
    pub kind: u32,
    pub name_offset: u32,
    pub data: u32,
    pub name_hash: u32,
    pub native_call: u16,
    pub name_at: u32,
    pub name_len: u32,
}

impl Clone for SpcSymbol {
    fn clone(&self) -> SpcSymbol {
        SpcSymbol {
            kind: self.kind,
            name_offset: self.name_offset,
            data: self.data,
            name_hash: self.name_hash,
            native_call: self.native_call,
            name_at: self.name_at,
            name_len: self.name_len,
        }
    }
}

impl SpcSymbol {
    pub fn empty() -> SpcSymbol {
        SpcSymbol {
            kind: 0u32,
            name_offset: 0u32,
            data: 0u32,
            name_hash: 0u32,
            native_call: 0xffffu16,
            name_at: 0u32,
            name_len: 0u32,
        }
    }
}

pub struct SpcBinary {
    pub bytes: Vec<u8>,
    pub len: usize,
    pub header: SpcHeader,
    pub symbols: Vec<SpcSymbol>,
    pub symbol_count: u32,
    pub names: Vec<u8>,
    pub name_extents: Vec<SpcExtent>,
    pub data_strings: Vec<u8>,
    pub data_extents: Vec<SpcExtent>,
}

impl Clone for SpcBinary {
    fn clone(&self) -> SpcBinary {
        SpcBinary {
            bytes: self.bytes.clone(),
            len: self.len,
            header: self.header.clone(),
            symbols: self.symbols.clone(),
            symbol_count: self.symbol_count,
            names: self.names.clone(),
            name_extents: self.name_extents.clone(),
            data_strings: self.data_strings.clone(),
            data_extents: self.data_extents.clone(),
        }
    }
}

fn spc_zero_bytes(count_local: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(count_local);
    out.resize(count_local, 0u8);
    out
}

fn spc_empty_symbols(count_local: usize) -> Vec<SpcSymbol> {
    let mut out = Vec::with_capacity(count_local);
    out.resize(count_local, SpcSymbol::empty());
    out
}

fn spc_empty_extents(count_local: usize) -> Vec<SpcExtent> {
    let mut out = Vec::with_capacity(count_local);
    out.resize(count_local, SpcExtent::empty());
    out
}

fn spc_empty_values(count_local: usize) -> Vec<SpcValue> {
    let mut out = Vec::with_capacity(count_local);
    out.resize(count_local, SpcValue::empty());
    out
}

fn spc_zero_u32s(count_local: usize) -> Vec<u32> {
    let mut out = Vec::with_capacity(count_local);
    out.resize(count_local, 0u32);
    out
}

fn spc_empty_calls(count_local: usize) -> Vec<SpcCallRecord> {
    let mut out = Vec::with_capacity(count_local);
    out.resize(count_local, SpcCallRecord::empty());
    out
}

fn spc_be32(src: &[u8], at: usize) -> u32 {
    if at + 4usize > src.len() {
        return 0u32;
    }
    (src[at] as u32) << 24u32
        | (src[at + 1usize] as u32) << 16u32
        | (src[at + 2usize] as u32) << 8u32
        | (src[at + 3usize] as u32)
}

fn spc_cstr_end(src: &[u8], at: usize) -> usize {
    let mut cursor = at;
    while cursor < src.len() {
        if src[cursor] == 0u8 {
            return cursor;
        }
        cursor += 1usize;
    }
    src.len()
}

pub fn spc_calc_key(name: &[u8]) -> u32 {
    let mut result = 0u32;
    let mut index = 0usize;
    while index < name.len() {
        result = (name[index] as u32).wrapping_add(result.wrapping_mul(3u32));
        index += 1usize;
    }
    result
}

fn spc_same_bytes(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut index = 0usize;
    while index < a.len() {
        if a[index] != b[index] {
            return false;
        }
        index += 1usize;
    }
    true
}

impl SpcBinary {
    pub fn empty() -> SpcBinary {
        SpcBinary {
            bytes: spc_zero_bytes(SPC_MAX_BINARY_LEN),
            len: 0usize,
            header: SpcHeader::empty(),
            symbols: spc_empty_symbols(SPC_MAX_SYMBOLS),
            symbol_count: 0u32,
            names: spc_zero_bytes(SPC_MAX_NAME_BYTES),
            name_extents: spc_empty_extents(SPC_MAX_SYMBOLS),
            data_strings: spc_zero_bytes(SPC_MAX_DATA_BYTES),
            data_extents: spc_empty_extents(SPC_MAX_DATA),
        }
    }

    pub fn parse(input: &[u8]) -> Result<SpcBinary, i32> {
        if input.len() < 28usize || input.len() > SPC_MAX_BINARY_LEN {
            return Err(-1i32);
        }
        if input[0usize] != b'S' || input[1usize] != b'P' || input[2usize] != b'C' || input[3usize] != b'B' {
            return Err(-2i32);
        }
        let mut value = SpcBinary {
            bytes: spc_zero_bytes(SPC_MAX_BINARY_LEN),
            len: input.len(),
            header: SpcHeader::empty(),
            symbols: spc_empty_symbols(SPC_MAX_SYMBOLS),
            symbol_count: 0u32,
            names: spc_zero_bytes(SPC_MAX_NAME_BYTES),
            name_extents: spc_empty_extents(SPC_MAX_SYMBOLS),
            data_strings: spc_zero_bytes(SPC_MAX_DATA_BYTES),
            data_extents: spc_empty_extents(SPC_MAX_DATA),
        };
        let mut index = 0usize;
        while index < input.len() {
            value.bytes[index] = input[index];
            index += 1usize;
        }
        value.header.magic[0usize] = input[0usize];
        value.header.magic[1usize] = input[1usize];
        value.header.magic[2usize] = input[2usize];
        value.header.magic[3usize] = input[3usize];
        value.header.text_offset = spc_be32(input, 4usize);
        value.header.data_offset = spc_be32(input, 8usize);
        value.header.data_num = spc_be32(input, 12usize);
        value.header.symbol_offset = spc_be32(input, 16usize);
        value.header.symbol_num = spc_be32(input, 20usize);
        value.header.unk18 = spc_be32(input, 24usize);

        let text_at = value.header.text_offset as usize;
        let data_at = value.header.data_offset as usize;
        let symbol_at = value.header.symbol_offset as usize;
        let data_count = value.header.data_num as usize;
        let symbol_count = value.header.symbol_num as usize;
        if text_at > input.len() || data_at > input.len() || symbol_at > input.len() {
            return Err(-3i32);
        }
        if data_count > SPC_MAX_DATA || symbol_count > SPC_MAX_SYMBOLS {
            return Err(-4i32);
        }
        let data_table_end = match data_at.checked_add(data_count * 4usize) {
            Some(v) => v,
            None => return Err(-5i32),
        };
        let symbol_table_end = match symbol_at.checked_add(symbol_count * 20usize) {
            Some(v) => v,
            None => return Err(-5i32),
        };
        if data_table_end > input.len() || symbol_table_end > input.len() {
            return Err(-5i32);
        }

        let mut data_written = 0usize;
        let mut data_index = 0usize;
        while data_index < data_count {
            let relative = spc_be32(input, data_at + data_index * 4usize) as usize;
            let string_at = match data_table_end.checked_add(relative) {
                Some(v) => v,
                None => return Err(-6i32),
            };
            if string_at >= input.len() {
                return Err(-6i32);
            }
            let string_end = spc_cstr_end(input, string_at);
            let string_len = string_end - string_at;
            if data_written + string_len > SPC_MAX_DATA_BYTES {
                return Err(-7i32);
            }
            let mut cursor = 0usize;
            while cursor < string_len {
                value.data_strings[data_written + cursor] = input[string_at + cursor];
                cursor += 1usize;
            }
            value.data_extents[data_index].offset = data_written as u32;
            value.data_extents[data_index].length = string_len as u32;
            data_written += string_len;
            data_index += 1usize;
        }

        let name_base = symbol_table_end;
        let mut name_written = 0usize;
        let mut symbol_index = 0usize;
        while symbol_index < symbol_count {
            let at = symbol_at + symbol_index * 20usize;
            let name_relative = spc_be32(input, at + 4usize) as usize;
            let name_at = match name_base.checked_add(name_relative) {
                Some(v) => v,
                None => return Err(-8i32),
            };
            if name_at >= input.len() {
                return Err(-8i32);
            }
            let name_end = spc_cstr_end(input, name_at);
            let parsed_name_len = name_end - name_at;
            if parsed_name_len == 0usize || parsed_name_len > SPC_CALL_NAME_CAP as usize {
                return Err(-9i32);
            }
            if name_written + parsed_name_len > SPC_MAX_NAME_BYTES {
                return Err(-10i32);
            }
            let mut hash = 0u32;
            let mut cursor = 0usize;
            while cursor < parsed_name_len {
                let ch = input[name_at + cursor];
                value.names[name_written + cursor] = ch;
                hash = (ch as u32).wrapping_add(hash.wrapping_mul(3u32));
                cursor += 1usize;
            }
            value.name_extents[symbol_index].offset = name_written as u32;
            value.name_extents[symbol_index].length = parsed_name_len as u32;
            value.symbols[symbol_index].kind = spc_be32(input, at);
            value.symbols[symbol_index].name_offset = name_relative as u32;
            value.symbols[symbol_index].data = spc_be32(input, at + 8usize);
            value.symbols[symbol_index].name_hash = hash;
            value.symbols[symbol_index].native_call = 0xffffu16;
            value.symbols[symbol_index].name_at = name_written as u32;
            value.symbols[symbol_index].name_len = parsed_name_len as u32;
            name_written += parsed_name_len;
            symbol_index += 1usize;
        }
        value.symbol_count = symbol_count as u32;
        Ok(value)
    }

    pub fn symbol_name(&self, index: u32) -> &[u8] {
        let slot = index as usize;
        if slot >= self.symbol_count as usize || slot >= self.name_extents.len() || slot >= self.symbols.len() {
            return &[];
        }
        let at = self.name_extents[slot].offset as usize;
        let length = self.name_extents[slot].length as usize;
        let end = match at.checked_add(length) {
            Some(v) => v,
            None => return &[],
        };
        if end > self.names.len() {
            return &[];
        }
        &self.names[at..end]
    }

    pub fn data_string(&self, index: u32) -> &[u8] {
        let slot = index as usize;
        if slot >= self.data_extents.len() || slot >= self.header.data_num as usize {
            return &[];
        }
        let at = self.data_extents[slot].offset as usize;
        let length = self.data_extents[slot].length as usize;
        let end = match at.checked_add(length) {
            Some(v) => v,
            None => return &[],
        };
        if end > self.data_strings.len() {
            return &[];
        }
        &self.data_strings[at..end]
    }

    pub fn find_symbol(&self, name: &[u8]) -> Option<u32> {
        if name.len() == 0usize {
            return None;
        }
        let wanted_hash = spc_calc_key(name);
        let mut index = 0usize;
        while index < self.symbol_count as usize && index < self.symbols.len() {
            if self.symbols[index].name_hash == wanted_hash {
                if spc_same_bytes(self.symbol_name(index as u32), name) {
                    return Some(index as u32);
                }
            }
            index += 1usize;
        }
        None
    }

    pub fn text_len(&self) -> usize {
        if self.header.text_offset as usize > self.len {
            return 0usize;
        }
        self.len - self.header.text_offset as usize
    }
}

pub struct SpcCallRecord {
    pub name: [u8; SPC_CALL_NAME_CAP],
    pub name_len: u32,
    pub name_hash: u32,
    pub sym_index: u32,
    pub arg_count: u32,
    pub args: [SpcValue; SPC_CALL_ARGS_CAP],
}

impl Clone for SpcCallRecord {
    fn clone(&self) -> SpcCallRecord {
        SpcCallRecord {
            name: self.name,
            name_len: self.name_len,
            name_hash: self.name_hash,
            sym_index: self.sym_index,
            arg_count: self.arg_count,
            args: [
                self.args[0usize].clone(),
                self.args[1usize].clone(),
                self.args[2usize].clone(),
                self.args[3usize].clone(),
                self.args[4usize].clone(),
                self.args[5usize].clone(),
                self.args[6usize].clone(),
            ],
        }
    }
}

impl SpcCallRecord {
    pub fn empty() -> SpcCallRecord {
        SpcCallRecord {
            name: [0u8; SPC_CALL_NAME_CAP],
            name_len: 0u32,
            name_hash: 0u32,
            sym_index: 0u32,
            arg_count: 0u32,
            args: [
                SpcValue::empty(),
                SpcValue::empty(),
                SpcValue::empty(),
                SpcValue::empty(),
                SpcValue::empty(),
                SpcValue::empty(),
                SpcValue::empty(),
            ],
        }
    }

    pub fn copy(&self) -> SpcCallRecord {
        SpcCallRecord {
            name: self.name,
            name_len: self.name_len,
            name_hash: self.name_hash,
            sym_index: self.sym_index,
            arg_count: self.arg_count,
            args: [
                self.args[0usize].copy(),
                self.args[1usize].copy(),
                self.args[2usize].copy(),
                self.args[3usize].copy(),
                self.args[4usize].copy(),
                self.args[5usize].copy(),
                self.args[6usize].copy(),
            ],
        }
    }
}

pub struct SpcNativeArgReturn {
    pub slot: u16,
    pub arg_count: u8,
    pub args: [i32; SPC_CALL_ARGS_CAP],
    pub value: SpcValue,
    pub enabled: bool,
}

impl Clone for SpcNativeArgReturn {
    fn clone(&self) -> SpcNativeArgReturn {
        SpcNativeArgReturn {
            slot: self.slot,
            arg_count: self.arg_count,
            args: self.args,
            value: self.value.clone(),
            enabled: self.enabled,
        }
    }
}

impl SpcNativeArgReturn {
    pub fn empty() -> SpcNativeArgReturn {
        SpcNativeArgReturn {
            slot: 0u16,
            arg_count: 0u8,
            args: [0i32; SPC_CALL_ARGS_CAP],
            value: SpcValue::empty(),
            enabled: false,
        }
    }
}

fn spc_empty_native_args(count_local: usize) -> Vec<SpcNativeArgReturn> {
    let mut out = Vec::with_capacity(count_local);
    out.resize(count_local, SpcNativeArgReturn::empty());
    out
}

pub struct SpcInterp {
    pub binary: SpcBinary,
    pub pc: u32,
    pub steps_to_do: i32,
    pub steps_left: i32,
    pub locked: bool,
    pub running: bool,
    pub halt_reason: u8,
    pub error: u32,
    pub proc_values: Vec<SpcValue>,
    pub process_size: usize,
    pub storage: Vec<SpcValue>,
    pub storage_size: usize,
    pub context: Vec<u32>,
    pub context_size: usize,
    pub display: [u32; 4usize],
    pub hook_kind: [u8; SPC_HOOK_CAP],
    pub native_return: Vec<SpcValue>,
    pub native_return_enabled: [bool; SPC_HOOK_CAP],
    pub native_arg_return: Vec<SpcNativeArgReturn>,
    pub calls: Vec<SpcCallRecord>,
    pub call_count: usize,
    pub captured: SpcValue,
    pub captured_count: u32,
}

impl Clone for SpcInterp {
    fn clone(&self) -> SpcInterp {
        SpcInterp {
            binary: self.binary.clone(),
            pc: self.pc,
            steps_to_do: self.steps_to_do,
            steps_left: self.steps_left,
            locked: self.locked,
            running: self.running,
            halt_reason: self.halt_reason,
            error: self.error,
            proc_values: self.proc_values.clone(),
            process_size: self.process_size,
            storage: self.storage.clone(),
            storage_size: self.storage_size,
            context: self.context.clone(),
            context_size: self.context_size,
            display: self.display,
            hook_kind: self.hook_kind,
            native_return: self.native_return.clone(),
            native_return_enabled: self.native_return_enabled,
            native_arg_return: self.native_arg_return.clone(),
            calls: self.calls.clone(),
            call_count: self.call_count,
            captured: self.captured.clone(),
            captured_count: self.captured_count,
        }
    }
}

impl SpcInterp {
    pub fn new(binary: SpcBinary, steps: i32) -> SpcInterp {
        let mut value = SpcInterp {
            binary: binary,
            pc: 0u32,
            steps_to_do: steps,
            steps_left: steps,
            locked: false,
            running: true,
            halt_reason: 0u8,
            error: 0u32,
            proc_values: spc_empty_values(SPC_PROCESS_CAP),
            process_size: 0usize,
            storage: spc_empty_values(SPC_STORAGE_CAP),
            storage_size: 0usize,
            context: spc_zero_u32s(SPC_CONTEXT_CAP),
            context_size: 0usize,
            display: [0u32, 0u32, 0u32, 0u32],
            hook_kind: [SPC_HOOK_NONE; SPC_HOOK_CAP],
            native_return: spc_empty_values(SPC_HOOK_CAP),
            native_return_enabled: [false; SPC_HOOK_CAP],
            native_arg_return: spc_empty_native_args(SPC_NATIVE_ARG_CAP),
            calls: spc_empty_calls(SPC_CALL_CAP),
            call_count: 0usize,
            captured: SpcValue::empty(),
            captured_count: 0u32,
        };
        let mut initial = value.binary.header.unk18 as usize;
        if initial > SPC_STORAGE_CAP {
            initial = SPC_STORAGE_CAP;
            value.error = 8u32;
        }
        let mut index = 0usize;
        while index < initial {
            value.storage[index] = SpcValue::empty();
            index += 1usize;
        }
        value.storage_size = initial;
        value
    }

    pub fn set_hook(&mut self, slot: u16, kind: u8) -> bool {
        let at = slot as usize;
        if at >= SPC_HOOK_CAP {
            self.error = 9u32;
            return false;
        }
        if kind > SPC_HOOK_CAPTURE {
            self.error = 28u32;
            return false;
        }
        self.hook_kind[at] = kind;
        true
    }

    pub fn bind_native(&mut self, name: &[u8], slot: u16) -> bool {
        let index = match self.binary.find_symbol(name) {
            Some(v) => v,
            None => return false,
        };
        if slot as usize >= SPC_HOOK_CAP {
            self.error = 9u32;
            return false;
        }
        self.binary.symbols[index as usize].native_call = slot;
        true
    }

    pub fn native_slot(&self, index: u32) -> u16 {
        if index as usize >= self.binary.symbol_count as usize || index as usize >= self.binary.symbols.len() {
            return 0xffffu16;
        }
        self.binary.symbols[index as usize].native_call
    }

    // A native return is a bounded value slot, never a function address. The
    // caller writes the next query result before running the interpreter.
    pub fn set_native_return(&mut self, slot: u16, value: SpcValue) {
        let at = slot as usize;
        if at >= SPC_HOOK_CAP || at >= self.native_return.len() {
            self.error = 9u32;
            return;
        }
        self.native_return[at] = value;
        self.native_return_enabled[at] = true;
    }

    pub fn clear_native_return(&mut self, slot: u16) {
        let at = slot as usize;
        if at >= SPC_HOOK_CAP {
            self.error = 9u32;
            return;
        }
        self.native_return_enabled[at] = false;
        let mut index = 0usize;
        while index < self.native_arg_return.len() {
            if self.native_arg_return[index].enabled && self.native_arg_return[index].slot == slot {
                self.native_arg_return[index].enabled = false;
            }
            index += 1usize;
        }
    }

    pub fn set_native_arg_return(&mut self, slot: u16, arg: i32, value: SpcValue) -> bool {
        let args = [arg];
        self.set_native_arg_return_many(slot, &args, value)
    }

    pub fn set_native_arg_return_many(
        &mut self,
        slot: u16,
        args: &[i32],
        value: SpcValue,
    ) -> bool {
        if slot as usize >= SPC_HOOK_CAP
            || self.native_arg_return.len() != SPC_NATIVE_ARG_CAP
            || args.is_empty()
            || args.len() > SPC_CALL_ARGS_CAP
        {
            self.error = 9u32;
            return false;
        }
        let mut found = SPC_NATIVE_ARG_CAP;
        let mut index = 0usize;
        while index < self.native_arg_return.len() {
            let entry = &self.native_arg_return[index];
            let mut entry_matches =
                entry.enabled && entry.slot == slot && entry.arg_count as usize == args.len();
            let mut key = 0usize;
            while entry_matches && key < args.len() {
                if entry.args[key] != args[key] {
                    entry_matches = false;
                }
                key += 1usize;
            }
            if entry_matches {
                found = index;
                break;
            }
            index += 1usize;
        }
        if found == SPC_NATIVE_ARG_CAP {
            index = 0usize;
            while index < self.native_arg_return.len() {
                if !self.native_arg_return[index].enabled {
                    found = index;
                    break;
                }
                index += 1usize;
            }
        }
        if found == SPC_NATIVE_ARG_CAP {
            self.error = 29u32;
            return false;
        }
        let mut key = 0usize;
        while key < SPC_CALL_ARGS_CAP {
            self.native_arg_return[found].args[key] = 0i32;
            key += 1usize;
        }
        key = 0usize;
        while key < args.len() {
            self.native_arg_return[found].args[key] = args[key];
            key += 1usize;
        }
        self.native_arg_return[found].slot = slot;
        self.native_arg_return[found].arg_count = args.len() as u8;
        self.native_arg_return[found].value = value;
        self.native_arg_return[found].enabled = true;
        true
    }

    pub fn last_call(&self) -> Option<&SpcCallRecord> {
        if self.call_count == 0usize || self.call_count > self.calls.len() {
            None
        } else {
            Some(&self.calls[self.call_count - 1usize])
        }
    }

    pub fn push_value(&mut self, value: SpcValue) {
        if self.process_size_at_cap() {
            self.error = 10u32;
            return;
        }
        self.proc_values[self.process_size] = value;
        self.process_size += 1usize;
    }

    fn process_size_at_cap(&self) -> bool {
        self.process_size >= self.proc_values.len() || self.process_size >= SPC_PROCESS_CAP
    }

    pub fn pop_value(&mut self) -> SpcValue {
        if self.process_size == 0usize {
            self.error = 11u32;
            return SpcValue::empty();
        }
        self.process_size -= 1usize;
        self.proc_values[self.process_size].copy()
    }

    pub fn peek_arg(&self, from_top: u32) -> SpcValue {
        let offset = from_top as usize;
        if offset >= self.process_size || self.process_size > self.proc_values.len() {
            return SpcValue::empty();
        }
        self.proc_values[self.process_size - 1usize - offset].copy()
    }

    pub fn storage_get(&mut self, index: u32) -> SpcValue {
        let at = index as usize;
        if at >= SPC_STORAGE_CAP || at >= self.storage.len() || at >= self.storage_size {
            self.error = 12u32;
            return SpcValue::empty();
        }
        self.storage[at].copy()
    }

    pub fn storage_set(&mut self, index: u32, value: SpcValue) {
        let at = index as usize;
        if at >= SPC_STORAGE_CAP || at >= self.storage.len() || at >= self.storage_size {
            self.error = 12u32;
            return;
        }
        self.storage[at] = value;
    }

    fn storage_push(&mut self, value: SpcValue) {
        if self.storage_size >= SPC_STORAGE_CAP || self.storage_size >= self.storage.len() {
            self.error = 13u32;
            return;
        }
        self.storage[self.storage_size] = value;
        self.storage_size += 1usize;
    }

    fn context_push(&mut self, value: u32) {
        if self.context_size >= SPC_CONTEXT_CAP || self.context_size >= self.context.len() {
            self.error = 14u32;
            return;
        }
        self.context[self.context_size] = value;
        self.context_size += 1usize;
    }

    fn context_pop(&mut self) -> u32 {
        if self.context_size == 0usize {
            self.error = 15u32;
            return 0u32;
        }
        self.context_size -= 1usize;
        self.context[self.context_size]
    }

    fn consume_args(&mut self, count_local: u32) {
        let mut index = 0u32;
        while index < count_local && index < SPC_PROCESS_CAP as u32 {
            self.pop_value();
            index += 1u32;
        }
    }

    fn fetch_u8(&mut self) -> u8 {
        let at = match (self.binary.header.text_offset as usize).checked_add(self.pc as usize) {
            Some(v) => v,
            None => return 0u8,
        };
        if at >= self.binary.len || at >= self.binary.bytes.len() {
            self.error = 16u32;
            self.running = false;
            return 0u8;
        }
        let result = self.binary.bytes[at];
        self.pc += 1u32;
        result
    }

    fn fetch_u32(&mut self) -> u32 {
        let first = self.fetch_u8() as u32;
        let second = self.fetch_u8() as u32;
        let third = self.fetch_u8() as u32;
        let fourth = self.fetch_u8() as u32;
        first << 24u32 | second << 16u32 | third << 8u32 | fourth
    }

    fn fetch_s32(&mut self) -> i32 {
        self.fetch_u32() as i32
    }

    fn fetch_f32(&mut self) -> f32 {
        let first = self.fetch_u8() as u32;
        let second = self.fetch_u8() as u32;
        let third = self.fetch_u8() as u32;
        let fourth = self.fetch_u8() as u32;
        let bits = first << 24u32 | second << 16u32 | third << 8u32 | fourth;
        f32::from_bits(bits)
    }

    fn compare_values(&self, a: &SpcValue, b: &SpcValue) -> i32 {
        if a.kind == SPC_KIND_STR && b.kind == SPC_KIND_STR {
            let left = self.binary.data_string(a.data_value);
            let right = self.binary.data_string(b.data_value);
            let mut index = 0usize;
            let shared = if left.len() < right.len() {
                left.len()
            } else {
                right.len()
            };
            while index < shared {
                if left[index] < right[index] {
                    return -1i32;
                }
                if left[index] > right[index] {
                    return 1i32;
                }
                index += 1usize;
            }
            if left.len() < right.len() {
                -1i32
            } else if left.len() > right.len() {
                1i32
            } else {
                0i32
            }
        } else if a.kind == SPC_KIND_FLOAT || b.kind == SPC_KIND_FLOAT {
            let left = a.as_float();
            let right = b.as_float();
            if left < right {
                -1i32
            } else if left > right {
                1i32
            } else {
                0i32
            }
        } else {
            let left = a.as_int();
            let right = b.as_int();
            if left < right {
                -1i32
            } else if left > right {
                1i32
            } else {
                0i32
            }
        }
    }

    fn binary_op(&mut self, opcode: u8) {
        if opcode == SPC_OP_NEG {
            let value = self.pop_value();
            if value.kind == SPC_KIND_FLOAT {
                self.push_value(SpcValue::float(-value.float_value));
            } else {
                self.push_value(SpcValue::int(-value.as_int()));
            }
            return;
        }
        if opcode == SPC_OP_NOT {
            let value = self.pop_value();
            self.push_value(SpcValue::int(if value.is_zero() { 1i32 } else { 0i32 }));
            return;
        }
        let right = self.pop_value();
        let left = self.pop_value();
        if opcode >= SPC_OP_ADD && opcode <= SPC_OP_DIV {
            if left.kind == SPC_KIND_FLOAT || right.kind == SPC_KIND_FLOAT {
                let a = left.as_float();
                let b = right.as_float();
                let result = if opcode == SPC_OP_ADD {
                    a + b
                } else if opcode == SPC_OP_SUB {
                    a - b
                } else if opcode == SPC_OP_MUL {
                    a * b
                } else {
                    if b == 0.0f32 {
                        self.error = 17u32;
                        0.0f32
                    } else {
                        a / b
                    }
                };
                self.push_value(SpcValue::float(result));
            } else {
                let a = left.as_int();
                let b = right.as_int();
                let result = if opcode == SPC_OP_ADD {
                    a.wrapping_add(b)
                } else if opcode == SPC_OP_SUB {
                    a.wrapping_sub(b)
                } else if opcode == SPC_OP_MUL {
                    a.wrapping_mul(b)
                } else {
                    if b == 0i32 {
                        self.error = 17u32;
                        0i32
                    } else {
                        a.wrapping_div(b)
                    }
                };
                self.push_value(SpcValue::int(result));
            }
            return;
        }
        if opcode == SPC_OP_MOD {
            let divisor = right.as_int();
            if divisor == 0i32 {
                self.error = 17u32;
                self.push_value(SpcValue::empty());
            } else {
                self.push_value(SpcValue::int(left.as_int().wrapping_rem(divisor)));
            }
            return;
        }
        if opcode == SPC_OP_BAND {
            self.push_value(SpcValue::int(left.as_int() & right.as_int()));
            return;
        }
        if opcode == SPC_OP_BOR {
            self.push_value(SpcValue::int(left.as_int() | right.as_int()));
            return;
        }
        if opcode == SPC_OP_SHL || opcode == SPC_OP_SHR {
            let amount = right.as_int();
            if amount < 0i32 || amount > 31i32 {
                self.error = 18u32;
                self.push_value(SpcValue::empty());
                return;
            }
            let a = left.as_int();
            let shift = amount as u32;
            if opcode == SPC_OP_SHL {
                self.push_value(SpcValue::int(a.wrapping_shl(shift)));
            } else {
                self.push_value(SpcValue::int(a.wrapping_shr(shift)));
            }
            return;
        }
        let comparison = self.compare_values(&left, &right);
        let result = if opcode == SPC_OP_EQ {
            comparison == 0i32
        } else if opcode == SPC_OP_NE {
            comparison != 0i32
        } else if opcode == SPC_OP_GT {
            comparison > 0i32
        } else if opcode == SPC_OP_LT {
            comparison < 0i32
        } else if opcode == SPC_OP_GE {
            comparison >= 0i32
        } else if opcode == SPC_OP_LE {
            comparison <= 0i32
        } else if opcode == SPC_OP_AND {
            !left.is_zero() && !right.is_zero()
        } else {
            !left.is_zero() || !right.is_zero()
        };
        if result {
            self.push_value(SpcValue::int(1i32));
        } else {
            self.push_value(SpcValue::int(0i32));
        }
    }

    fn layer_slot(&mut self) -> (u32, u32) {
        let layer = self.fetch_u32();
        let slot = self.fetch_u32();
        let base = if layer < 4u32 {
            self.display[layer as usize]
        } else {
            self.error = 19u32;
            0u32
        };
        (base.wrapping_add(slot), layer)
    }

    fn record_call(&mut self, index: u32, count_local: u32) {
        if self.call_count >= SPC_CALL_CAP || self.call_count >= self.calls.len() {
            self.error = 20u32;
            return;
        }
        let mut record = SpcCallRecord::empty();
        let name = self.binary.symbol_name(index);
        let mut cursor = 0usize;
        while cursor < name.len() && cursor < SPC_CALL_NAME_CAP {
            record.name[cursor] = name[cursor];
            cursor += 1usize;
        }
        record.name_len = cursor as u32;
        record.name_hash = spc_calc_key(name);
        record.sym_index = index;
        record.arg_count = count_local;
        let mut argument = 0usize;
        while argument < SPC_CALL_ARGS_CAP {
            record.args[argument] = self.peek_arg(argument as u32);
            argument += 1usize;
        }
        self.calls[self.call_count] = record;
        self.call_count += 1usize;
    }

    // `func idx n` is a per-file symbol-table lookup. The index is never a
    // global opcode and never a stable cross-script builtin number: retail
    // red-coin scripts use different indices for the same name. Generic hook
    // kinds only record or apply generic control effects; there are no
    // native callback pointers.
    pub fn dispatch_func(&mut self, index: u32, count_local: u32) {
        if index as usize >= self.binary.symbol_count as usize || index as usize >= self.binary.symbols.len() {
            self.error = 21u32;
            self.consume_args(count_local);
            self.push_value(SpcValue::empty());
            return;
        }
        let slot = self.binary.symbols[index as usize].native_call;
        let mut kind = SPC_HOOK_NONE;
        if (slot as usize) < SPC_HOOK_CAP {
            kind = self.hook_kind[slot as usize];
        }
        self.record_call(index, count_local);
        if kind > SPC_HOOK_CAPTURE {
            self.error = 22u32;
            self.consume_args(count_local);
            self.push_value(SpcValue::empty());
            return;
        }
        if kind == SPC_HOOK_CAPTURE {
            self.captured = self.peek_arg(0u32);
            self.captured_count = count_local;
        }
        let mut result = SpcValue::empty();
        let slot_at = slot as usize;
        if slot_at < SPC_HOOK_CAP
            && slot_at < self.native_return.len()
            && self.native_return_enabled[slot_at]
        {
            result = self.native_return[slot_at].copy();
        }
        if slot_at < SPC_HOOK_CAP && count_local > 0u32 {
            let mut keys = [0i32; SPC_CALL_ARGS_CAP];
            let mut key_count = count_local as usize;
            if key_count > SPC_CALL_ARGS_CAP {
                key_count = SPC_CALL_ARGS_CAP;
            }
            let mut key_index = 0usize;
            while key_index < key_count {
                keys[key_index] = self.peek_arg(key_index as u32).arg_key();
                key_index += 1usize;
            }
            let mut index = 0usize;
            while index < self.native_arg_return.len() {
                let entry = &self.native_arg_return[index];
                let mut entry_matches =
                    entry.enabled && entry.slot == slot && entry.arg_count as usize == key_count;
                let mut compare = 0usize;
                while entry_matches && compare < key_count {
                    if entry.args[compare] != keys[compare] {
                        entry_matches = false;
                    }
                    compare += 1usize;
                }
                if entry_matches {
                    result = entry.value.copy();
                    break;
                }
                index += 1usize;
            }
        }
        self.consume_args(count_local);
        self.push_value(result);
        if kind == SPC_HOOK_YIELD {
            self.steps_left = 0i32;
        } else if kind == SPC_HOOK_EXIT {
            self.running = false;
            self.halt_reason = 2u8;
            self.steps_to_do = 0i32;
            self.steps_left = 0i32;
        }
    }

    fn exec_int(&mut self) {
        let value = self.fetch_s32();
        self.push_value(SpcValue::int(value));
    }

    fn exec_flt(&mut self) {
        let value = self.fetch_f32();
        self.push_value(SpcValue::float(value));
    }

    fn exec_str(&mut self) {
        let index = self.fetch_u32();
        if index as usize >= self.binary.header.data_num as usize {
            self.error = 23u32;
        }
        self.push_value(SpcValue::from_str(index));
    }

    fn exec_adr(&mut self) {
        let value = self.fetch_u32();
        self.push_value(SpcValue::from_data(value));
    }

    fn exec_var(&mut self) {
        let (index, layer) = self.layer_slot();
        let value = self.storage_get(index);
        if layer >= 4u32 {
            self.error = 19u32;
        }
        self.push_value(value);
    }

    fn exec_inc_dec(&mut self, decrement: bool) {
        let discarded_opcode = self.fetch_u8();
        let _ = discarded_opcode;
        let (index, layer) = self.layer_slot();
        let old = self.storage_get(index);
        let updated = if old.kind == SPC_KIND_FLOAT {
            if decrement {
                SpcValue::float(old.float_value - 1.0f32)
            } else {
                SpcValue::float(old.float_value + 1.0f32)
            }
        } else if decrement {
            SpcValue::int(old.as_int().wrapping_sub(1i32))
        } else {
            SpcValue::int(old.as_int().wrapping_add(1i32))
        };
        self.storage_set(index, updated.copy());
        if layer >= 4u32 {
            self.error = 19u32;
        }
        self.push_value(updated);
    }

    fn exec_ass(&mut self) {
        let value = self.pop_value();
        let discarded_opcode = self.fetch_u8();
        let _ = discarded_opcode;
        let (index, layer) = self.layer_slot();
        self.storage_set(index, value);
        if layer >= 4u32 {
            self.error = 19u32;
        }
    }

    fn exec_call(&mut self) {
        let address = self.fetch_u32();
        let frame_count = self.fetch_s32();
        if frame_count < 0i32 || frame_count as u32 > SPC_MAX_ARGS {
            self.error = 25u32;
            return;
        }
        if self.context_size + 4usize > SPC_CONTEXT_CAP || self.context_size + 4usize > self.context.len() {
            self.error = 14u32;
            return;
        }
        self.context_push(self.pc);
        self.context_push(self.storage_size as u32);
        let mut index = 0i32;
        while index < frame_count {
            self.storage_push(SpcValue::empty());
            index += 1i32;
        }
        let mut argument = 0i32;
        while argument < frame_count {
            let value = self.pop_value();
            let slot = (self.storage_size as i32 - 1i32 - argument) as u32;
            self.storage_set(slot, value);
            argument += 1i32;
        }
        self.pc = address;
    }

    fn exec_mkfr(&mut self) {
        let frame_count = self.fetch_s32();
        if self.context_size == 0usize {
            return;
        }
        if frame_count < 0i32 || frame_count as usize > SPC_STORAGE_CAP - self.storage_size {
            self.error = 13u32;
            return;
        }
        let mut index = 0i32;
        while index < frame_count {
            self.storage_push(SpcValue::empty());
            index += 1i32;
        }
    }

    fn exec_mkds(&mut self) {
        let display_index = self.fetch_s32();
        if display_index < 0i32 || display_index > 3i32 {
            self.error = 26u32;
            return;
        }
        if self.context_size == 0usize {
            self.error = 15u32;
            return;
        }
        let at = display_index as usize;
        let old = self.display[at];
        self.display[at] = self.context[self.context_size - 1usize];
        self.context_push(old);
        self.context_push(display_index as u32);
    }

    fn exec_ret(&mut self) {
        if self.context_size < 4usize {
            self.error = 15u32;
            self.running = false;
            return;
        }
        let display_index = self.context_pop() as usize;
        let display_value = self.context_pop();
        let storage_size = self.context_pop() as usize;
        let address = self.context_pop();
        if storage_size <= self.storage_size {
            self.storage_size = storage_size;
        } else {
            self.error = 12u32;
        }
        if display_index < 4usize {
            self.display[display_index] = display_value;
        }
        self.pc = address;
    }

    fn exec_jne(&mut self) {
        let address = self.fetch_u32();
        let condition = self.pop_value();
        if condition.is_zero() {
            self.pc = address;
        }
    }

    pub fn execute_step(&mut self) -> i32 {
        if !self.running {
            return 0i32;
        }
        let at = match (self.binary.header.text_offset as usize).checked_add(self.pc as usize) {
            Some(v) => v,
            None => return -1i32,
        };
        if at >= self.binary.len || at >= self.binary.bytes.len() {
            self.error = 16u32;
            self.running = false;
            return -1i32;
        }
        let opcode = self.binary.bytes[at];
        if opcode > SPC_OP_END {
            self.error = 27u32;
            self.running = false;
            return -1i32;
        }
        self.pc += 1u32;
        if !self.locked && self.steps_left > 0i32 {
            self.steps_left -= 1i32;
        }

        if opcode == SPC_OP_INT {
            self.exec_int();
        } else if opcode == SPC_OP_FLT {
            self.exec_flt();
        } else if opcode == SPC_OP_STR {
            self.exec_str();
        } else if opcode == SPC_OP_ADR {
            self.exec_adr();
        } else if opcode == SPC_OP_VAR {
            self.exec_var();
        } else if opcode == SPC_OP_NOP {
            // no effect
        } else if opcode == SPC_OP_INC {
            self.exec_inc_dec(false);
        } else if opcode == SPC_OP_DEC {
            self.exec_inc_dec(true);
        } else if opcode >= SPC_OP_ADD && opcode <= SPC_OP_MOD {
            self.binary_op(opcode);
        } else if opcode == SPC_OP_ASS {
            self.exec_ass();
        } else if opcode >= SPC_OP_EQ && opcode <= SPC_OP_OR {
            self.binary_op(opcode);
        } else if opcode >= SPC_OP_BAND && opcode <= SPC_OP_SHR {
            self.binary_op(opcode);
        } else if opcode == SPC_OP_CALL {
            self.exec_call();
        } else if opcode == SPC_OP_FUNC {
            let index = self.fetch_u32();
            let arg_count = self.fetch_u32();
            self.dispatch_func(index, arg_count);
        } else if opcode == SPC_OP_MKFR {
            self.exec_mkfr();
        } else if opcode == SPC_OP_MKDS {
            self.exec_mkds();
        } else if opcode == SPC_OP_RET {
            self.exec_ret();
        } else if opcode == SPC_OP_RET0 {
            self.push_value(SpcValue::int(0i32));
            self.exec_ret();
        } else if opcode == SPC_OP_JNE {
            self.exec_jne();
        } else if opcode == SPC_OP_JMP {
            let address = self.fetch_u32();
            self.pc = address;
        } else if opcode == SPC_OP_POP {
            self.pop_value();
        } else if opcode == SPC_OP_INT0 {
            self.push_value(SpcValue::int(0i32));
        } else if opcode == SPC_OP_INT1 {
            self.push_value(SpcValue::int(1i32));
        } else if opcode == SPC_OP_END {
            self.running = false;
            self.halt_reason = 1u8;
            self.steps_to_do = 0i32;
            self.steps_left = 0i32;
        }
        0i32
    }

    pub fn run(&mut self, max_steps: u32) -> u32 {
        let mut limit = max_steps;
        if limit > SPC_MAX_RUN_STEPS {
            limit = SPC_MAX_RUN_STEPS;
        }
        let mut executed = 0u32;
        while self.running && self.steps_left > 0i32 && executed < limit && self.error == 0u32 {
            self.execute_step();
            executed += 1u32;
        }
        executed
    }
}
