const LIMINE_BASE_REVISION_MAGIC_0: u64 = 0xf9562b2d5c95a6c8;
const LIMINE_BASE_REVISION_MAGIC_1: u64 = 0x6a7b384944536bdc;

const LIMINE_REQUESTS_START_MAGIC: [u64; 4] = [
    0xf6b8f4b39de7d1ae,
    0xfab91a6940fcb9cf,
    0x785c6ed015d3e316,
    0x181e920a7852b9d9,
];

const LIMINE_REQUESTS_END_MAGIC: [u64; 2] = [0xadc0e0531bb10d03, 0x9572709f31764c62];

const LIMINE_COMMON_MAGIC_0: u64 = 0xc7b1dd30df4c8b88;
const LIMINE_COMMON_MAGIC_1: u64 = 0x0a82e883a194f07b;

const LIMINE_MEMMAP_REQUEST_ID_2: u64 = 0x67cf3d9d378a806f;
const LIMINE_MEMMAP_REQUEST_ID_3: u64 = 0xe304acdfc50c3c62;

const LIMINE_HHDM_REQUEST_ID_2: u64 = 0x48dcf1cb8ad2b852;
const LIMINE_HHDM_REQUEST_ID_3: u64 = 0x63984e959a98244b;

const LIMINE_MODULE_REQUEST_ID_2: u64 = 0x3e7e279702be32af;
const LIMINE_MODULE_REQUEST_ID_3: u64 = 0xca1c4f3bd1280cee;

const LIMINE_FRAMEBUFFER_REQUEST_ID_2: u64 = 0x9d5827dcd881dd75;
const LIMINE_FRAMEBUFFER_REQUEST_ID_3: u64 = 0xa3148604f6fab11b;

#[repr(C)]
pub struct LimineMemmapEntry {
    pub base: u64,
    pub length: u64,
    pub mem_type: u64,
}

#[repr(C)]
pub struct LimineUuid {
    pub a: u32,
    pub b: u16,
    pub c: u16,
    pub d: [u8; 8],
}

#[repr(C)]
pub struct LimineFile {
    pub revision: u64,
    pub address: *mut u8,
    pub size: u64,
    pub path: *const u8,
    pub string: *const u8,
    pub media_type: u32,
    pub unused: u32,
    pub tftp_ip: u32,
    pub tftp_port: u32,
    pub partition_index: u32,
    pub mbr_disk_id: u32,
    pub gpt_disk_uuid: LimineUuid,
    pub gpt_part_uuid: LimineUuid,
    pub part_uuid: LimineUuid,
}

#[repr(C)]
pub struct LimineMemmapResponse {
    pub revision: u64,
    pub entry_count: u64,
    pub entries: *const *const LimineMemmapEntry,
}

#[repr(C)]
pub struct LimineMemmapRequest {
    pub id: [u64; 4],
    pub revision: u64,
    pub response: *mut LimineMemmapResponse,
}

#[repr(C)]
pub struct LimineModuleResponse {
    pub revision: u64,
    pub module_count: u64,
    pub modules: *const *const LimineFile,
}

#[repr(C)]
pub struct LimineModuleRequest {
    pub id: [u64; 4],
    pub revision: u64,
    pub response: *mut LimineModuleResponse,
}

#[repr(C)]
pub struct LimineHhdmResponse {
    pub revision: u64,
    pub offset: u64,
}

#[repr(C)]
pub struct LimineHhdmRequest {
    pub id: [u64; 4],
    pub revision: u64,
    pub response: *mut LimineHhdmResponse,
}

#[repr(C)]
pub struct LimineVideoMode {
    pub pitch: u64,
    pub width: u64,
    pub height: u64,
    pub bpp: u16,
    pub memory_model: u8,
    pub red_mask_size: u8,
    pub red_mask_shift: u8,
    pub green_mask_size: u8,
    pub green_mask_shift: u8,
    pub blue_mask_size: u8,
    pub blue_mask_shift: u8,
}

#[repr(C)]
pub struct LimineFramebuffer {
    pub address: *mut u8,
    pub width: u64,
    pub height: u64,
    pub pitch: u64,
    pub bpp: u16,
    pub memory_model: u8,
    pub red_mask_size: u8,
    pub red_mask_shift: u8,
    pub green_mask_size: u8,
    pub green_mask_shift: u8,
    pub blue_mask_size: u8,
    pub blue_mask_shift: u8,
    pub unused: [u8; 7],
    pub edid_size: u64,
    pub edid: *mut u8,
    pub mode_count: u64,
    pub modes: *const *const LimineVideoMode,
}

#[repr(C)]
pub struct LimineFramebufferResponse {
    pub revision: u64,
    pub framebuffer_count: u64,
    pub framebuffers: *const *const LimineFramebuffer,
}

#[repr(C)]
pub struct LimineFramebufferRequest {
    pub id: [u64; 4],
    pub revision: u64,
    pub response: *mut LimineFramebufferResponse,
}

// Safe because the bootloader writes this once before we read it.
unsafe impl Sync for LimineMemmapRequest {}

#[repr(C, align(8))]
struct LimineRequests {
    start: [u64; 4],
    base_revision: [u64; 3],
    hhdm: LimineHhdmRequest,
    modules: LimineModuleRequest,
    memmap: LimineMemmapRequest,
    framebuffer: LimineFramebufferRequest,
    end: [u64; 2],
}

#[used]
#[link_section = ".limine_reqs"]
static mut LIMINE_REQUESTS: LimineRequests = LimineRequests {
    start: LIMINE_REQUESTS_START_MAGIC,
    base_revision: [LIMINE_BASE_REVISION_MAGIC_0, LIMINE_BASE_REVISION_MAGIC_1, 2],
    hhdm: LimineHhdmRequest {
        id: [
            LIMINE_COMMON_MAGIC_0,
            LIMINE_COMMON_MAGIC_1,
            LIMINE_HHDM_REQUEST_ID_2,
            LIMINE_HHDM_REQUEST_ID_3,
        ],
        revision: 0,
        response: core::ptr::null_mut(),
    },
    modules: LimineModuleRequest {
        id: [
            LIMINE_COMMON_MAGIC_0,
            LIMINE_COMMON_MAGIC_1,
            LIMINE_MODULE_REQUEST_ID_2,
            LIMINE_MODULE_REQUEST_ID_3,
        ],
        revision: 0,
        response: core::ptr::null_mut(),
    },
    memmap: LimineMemmapRequest {
        id: [
            LIMINE_COMMON_MAGIC_0,
            LIMINE_COMMON_MAGIC_1,
            LIMINE_MEMMAP_REQUEST_ID_2,
            LIMINE_MEMMAP_REQUEST_ID_3,
        ],
        revision: 0,
        response: core::ptr::null_mut(),
    },
    framebuffer: LimineFramebufferRequest {
        id: [
            LIMINE_COMMON_MAGIC_0,
            LIMINE_COMMON_MAGIC_1,
            LIMINE_FRAMEBUFFER_REQUEST_ID_2,
            LIMINE_FRAMEBUFFER_REQUEST_ID_3,
        ],
        revision: 0,
        response: core::ptr::null_mut(),
    },
    end: LIMINE_REQUESTS_END_MAGIC,
};

pub const LIMINE_MEMMAP_USABLE: u64 = 0;

pub fn memmap_response() -> Option<&'static LimineMemmapResponse> {
    let response = unsafe { LIMINE_REQUESTS.memmap.response };
    if response.is_null() {
        None
    } else {
        Some(unsafe { &*response })
    }
}

pub fn hhdm_offset() -> Option<u64> {
    let response = unsafe { LIMINE_REQUESTS.hhdm.response };
    if response.is_null() {
        None
    } else {
        Some(unsafe { (*response).offset })
    }
}

pub fn module_response() -> Option<&'static LimineModuleResponse> {
    let response = unsafe { LIMINE_REQUESTS.modules.response };
    if response.is_null() {
        None
    } else {
        Some(unsafe { &*response })
    }
}

pub fn framebuffer_response() -> Option<&'static LimineFramebufferResponse> {
    let response = unsafe { LIMINE_REQUESTS.framebuffer.response };
    if response.is_null() {
        None
    } else {
        Some(unsafe { &*response })
    }
}
