use core::arch::naked_asm;

use crate::arch::x86_64::{pic, pit, ps2};
use crate::sched;

#[no_mangle]
extern "C" fn irq0_dispatch(stack_ptr: u64) -> u64 {
    pit::on_tick();
    pic::end_of_interrupt(0);
    sched::sched_on_tick(stack_ptr)
}

#[unsafe(naked)]
pub extern "C" fn irq0_entry() -> ! {
    naked_asm!(
        "push rax",
        "push rbx",
        "push rcx",
        "push rdx",
        "push rsi",
        "push rdi",
        "push rbp",
        "push r8",
        "push r9",
        "push r10",
        "push r11",
        "push r12",
        "push r13",
        "push r14",
        "push r15",
        "mov rdi, rsp",
        "call {dispatch}",
        "mov rsp, rax",
        "pop r15",
        "pop r14",
        "pop r13",
        "pop r12",
        "pop r11",
        "pop r10",
        "pop r9",
        "pop r8",
        "pop rbp",
        "pop rdi",
        "pop rsi",
        "pop rdx",
        "pop rcx",
        "pop rbx",
        "pop rax",
        "iretq",
        dispatch = sym irq0_dispatch
    );
}

#[no_mangle]
extern "C" fn irq1_dispatch(stack_ptr: u64) -> u64 {
    ps2::on_irq();
    pic::end_of_interrupt(1);
    stack_ptr
}

#[unsafe(naked)]
pub extern "C" fn irq1_entry() -> ! {
    naked_asm!(
        "push rax",
        "push rbx",
        "push rcx",
        "push rdx",
        "push rsi",
        "push rdi",
        "push rbp",
        "push r8",
        "push r9",
        "push r10",
        "push r11",
        "push r12",
        "push r13",
        "push r14",
        "push r15",
        "mov rdi, rsp",
        "call {dispatch}",
        "mov rsp, rax",
        "pop r15",
        "pop r14",
        "pop r13",
        "pop r12",
        "pop r11",
        "pop r10",
        "pop r9",
        "pop r8",
        "pop rbp",
        "pop rdi",
        "pop rsi",
        "pop rdx",
        "pop rcx",
        "pop rbx",
        "pop rax",
        "iretq",
        dispatch = sym irq1_dispatch
    );
}
