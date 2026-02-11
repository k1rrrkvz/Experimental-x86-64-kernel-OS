use core::arch::asm;
use core::mem::size_of;

use crate::arch::x86_64::{irq, serial};

#[repr(C, packed)]
struct DescriptorTablePointer {
    limit: u16,
    base: u64,
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
struct IdtEntry {
    offset_low: u16,
    selector: u16,
    ist: u8,
    type_attr: u8,
    offset_mid: u16,
    offset_high: u32,
    zero: u32,
}

impl IdtEntry {
    const fn missing() -> Self {
        Self {
            offset_low: 0,
            selector: 0,
            ist: 0,
            type_attr: 0,
            offset_mid: 0,
            offset_high: 0,
            zero: 0,
        }
    }
}

static mut IDT: [IdtEntry; 256] = [IdtEntry::missing(); 256];

const KERNEL_CS: u16 = 1 * 8;

#[repr(C)]
struct InterruptStackFrame {
    instruction_pointer: u64,
    code_segment: u64,
    cpu_flags: u64,
    stack_pointer: u64,
    stack_segment: u64,
}

fn set_handler(index: usize, handler: u64) {
    set_handler_with_dpl_ist(index, handler, 0, 0);
}

fn set_handler_with_dpl(index: usize, handler: u64, dpl: u8) {
    set_handler_with_dpl_ist(index, handler, dpl, 0);
}

fn set_handler_with_dpl_ist(index: usize, handler: u64, dpl: u8, ist: u8) {
    let entry = IdtEntry {
        offset_low: handler as u16,
        selector: KERNEL_CS,
        ist: ist & 0x7,
        type_attr: 0x8E | ((dpl & 0x3) << 5),
        offset_mid: (handler >> 16) as u16,
        offset_high: (handler >> 32) as u32,
        zero: 0,
    };
    unsafe {
        IDT[index] = entry;
    }
}

fn log_exception(vector: u8, error_code: Option<u64>, frame: &InterruptStackFrame) {
    match error_code {
        Some(code) => serial::write_fmt(format_args!(
            "exception {} rip={:#x} cs={:#x} rsp={:#x} ss={:#x} error={:#x}\n",
            vector,
            frame.instruction_pointer,
            frame.code_segment,
            frame.stack_pointer,
            frame.stack_segment,
            code
        )),
        None => serial::write_fmt(format_args!(
            "exception {} rip={:#x} cs={:#x} rsp={:#x} ss={:#x}\n",
            vector,
            frame.instruction_pointer,
            frame.code_segment,
            frame.stack_pointer,
            frame.stack_segment
        )),
    }
}

extern "x86-interrupt" fn isr_divide_by_zero(frame: InterruptStackFrame) {
    log_exception(0, None, &frame);
}

extern "x86-interrupt" fn isr_invalid_opcode(frame: InterruptStackFrame) {
    log_exception(6, None, &frame);
}

extern "x86-interrupt" fn isr_breakpoint(frame: InterruptStackFrame) {
    log_exception(3, None, &frame);
}

extern "x86-interrupt" fn isr_double_fault(frame: InterruptStackFrame, error_code: u64) -> ! {
    log_exception(8, Some(error_code), &frame);
    loop {
        unsafe { asm!("hlt", options(nomem, nostack, preserves_flags)); }
    }
}

extern "x86-interrupt" fn isr_general_protection(frame: InterruptStackFrame, error_code: u64) {
    log_exception(13, Some(error_code), &frame);
}

extern "x86-interrupt" fn isr_page_fault(frame: InterruptStackFrame, error_code: u64) {
    let cr2: u64;
    unsafe { asm!("mov {}, cr2", out(reg) cr2, options(nomem, nostack, preserves_flags)); }
    serial::write_fmt(format_args!(
        "page fault addr={:#x} rip={:#x} cs={:#x} rsp={:#x} ss={:#x} error={:#x}\n",
        cr2,
        frame.instruction_pointer,
        frame.code_segment,
        frame.stack_pointer,
        frame.stack_segment,
        error_code
    ));
}

pub fn init() {
    set_handler(0, isr_divide_by_zero as *const () as u64);
    set_handler_with_dpl(3, isr_breakpoint as *const () as u64, 3);
    set_handler(6, isr_invalid_opcode as *const () as u64);
    set_handler(8, isr_double_fault as *const () as u64);
    set_handler(13, isr_general_protection as *const () as u64);
    set_handler(14, isr_page_fault as *const () as u64);
    set_handler(32, irq::irq0_entry as *const () as u64);
    set_handler(33, irq::irq1_entry as *const () as u64);

    unsafe {
        let idt_ptr = DescriptorTablePointer {
            limit: (size_of::<[IdtEntry; 256]>() - 1) as u16,
            base: &raw const IDT as *const _ as u64,
        };

        asm!("lidt [{0}]", in(reg) &idt_ptr, options(readonly, nostack, preserves_flags));
    }
}
