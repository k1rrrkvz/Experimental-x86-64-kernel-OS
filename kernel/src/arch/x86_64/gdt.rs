#![allow(dead_code)]

use core::arch::asm;
use core::mem::size_of;

#[repr(C, packed)]
struct DescriptorTablePointer {
    limit: u16,
    base: u64,
}

#[repr(C, packed)]
struct Tss {
    _reserved1: u32,
    rsp: [u64; 3],
    _reserved2: u64,
    ist: [u64; 7],
    _reserved3: u64,
    _reserved4: u16,
    iomap_base: u16,
}

impl Tss {
    const fn new() -> Self {
        Self {
            _reserved1: 0,
            rsp: [0; 3],
            _reserved2: 0,
            ist: [0; 7],
            _reserved3: 0,
            _reserved4: 0,
            iomap_base: 0,
        }
    }
}

static mut TSS: Tss = Tss::new();

static mut GDT: [u64; 7] = [
    0,
    0x00AF9A000000FFFF, // 64-bit code
    0x00AF92000000FFFF, // data
    0,
    0,
    0x00AFF2000000FFFF, // user data
    0x00AFFA000000FFFF, // user code
];

const KERNEL_STACK_SIZE: usize = 4096 * 4;
static mut KERNEL_STACK: [u8; KERNEL_STACK_SIZE] = [0; KERNEL_STACK_SIZE];

const IST_STACK_SIZE: usize = 4096 * 2;
static mut IST_STACK: [u8; IST_STACK_SIZE] = [0; IST_STACK_SIZE];

fn make_tss_descriptor(base: u64, limit: u32) -> (u64, u64) {
    let limit_low = (limit & 0xFFFF) as u64;
    let limit_high = ((limit >> 16) & 0xF) as u64;

    let base_low = (base & 0xFFFF) as u64;
    let base_mid = ((base >> 16) & 0xFF) as u64;
    let base_high = ((base >> 24) & 0xFF) as u64;
    let base_upper = (base >> 32) as u64;

    let low = limit_low
        | (base_low << 16)
        | (base_mid << 32)
        | (0x9u64 << 40)
        | (1u64 << 47)
        | (limit_high << 48)
        | (base_high << 56);

    let high = base_upper;
    (low, high)
}

pub fn init() {
    unsafe {
        TSS.rsp[0] = kernel_stack_top();
        TSS.ist[0] = ist_stack_top();
        let tss_base = &raw const TSS as *const _ as u64;
        let tss_limit = (size_of::<Tss>() - 1) as u32;
        let (tss_low, tss_high) = make_tss_descriptor(tss_base, tss_limit);
        GDT[3] = tss_low;
        GDT[4] = tss_high;

        let gdt_ptr = DescriptorTablePointer {
            limit: (size_of::<[u64; 7]>() - 1) as u16,
            base: &raw const GDT as *const _ as u64,
        };

        asm!("lgdt [{0}]", in(reg) &gdt_ptr, options(readonly, nostack, preserves_flags));

        let code_sel: u16 = 1 * 8;
        asm!(
            "push {0}",
            "lea rax, [rip + 2f]",
            "push rax",
            "retfq",
            "2:",
            in(reg) code_sel as u64,
            out("rax") _,
            options(preserves_flags)
        );

        let data_sel: u16 = 2 * 8;
        asm!(
            "mov ax, {0:x}",
            "mov ds, ax",
            "mov es, ax",
            "mov ss, ax",
            "mov fs, ax",
            "mov gs, ax",
            in(reg) data_sel,
            options(nostack, preserves_flags)
        );

        let tss_sel: u16 = 3 * 8;
        asm!("ltr {0:x}", in(reg) tss_sel, options(nostack, preserves_flags));
    }
}

pub fn kernel_stack_top() -> u64 {
    core::ptr::addr_of!(KERNEL_STACK) as u64 + KERNEL_STACK_SIZE as u64
}

fn ist_stack_top() -> u64 {
    core::ptr::addr_of!(IST_STACK) as u64 + IST_STACK_SIZE as u64
}
