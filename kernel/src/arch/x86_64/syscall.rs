use core::arch::{asm, naked_asm};
use core::ptr;

use crate::arch::x86_64::{msr, ps2, serial};
use crate::fb;
use crate::fs;

const USER_MIN: u64 = 0x0000_0000_0000_1000;
const USER_MAX: u64 = 0x0000_7fff_ffff_ffff;
const IO_MAX: usize = 256;

const SYS_WRITE: u64 = 4;
const SYS_READ: u64 = 5;
const SYS_LS: u64 = 2;
const SYS_CAT: u64 = 3;

const ERR_INVAL: i64 = -22;
const ERR_FAULT: i64 = -14;

#[no_mangle]
extern "C" fn syscall_dispatch(sysno: u64, arg1: u64, arg2: u64) -> i64 {
    match sysno {
        SYS_WRITE => sys_write(arg1, arg2),
        SYS_READ => sys_read(arg1, arg2),
        SYS_LS => sys_ls(arg1, arg2),
        SYS_CAT => sys_cat(arg1, arg2),
        _ => ERR_INVAL,
    }
}

fn sys_ls(ptr: u64, len: u64) -> i64 {
    let mut buf = [0u8; 128];
    let path = match read_user_path(ptr, len, &mut buf) {
        Some(path) => path,
        None => return ERR_FAULT,
    };

    match fs::ls(path) {
        Ok(()) => 0,
        Err(_) => ERR_INVAL,
    }
}

fn sys_cat(ptr: u64, len: u64) -> i64 {
    let mut buf = [0u8; 128];
    let path = match read_user_path(ptr, len, &mut buf) {
        Some(path) => path,
        None => return ERR_FAULT,
    };

    match fs::cat(path) {
        Ok(()) => 0,
        Err(_) => ERR_INVAL,
    }
}

fn sys_write(ptr: u64, len: u64) -> i64 {
    let len = clamp_len(len);
    if len == 0 {
        return 0;
    }

    let mut buf = [0u8; IO_MAX];
    if copy_from_user(ptr, &mut buf[..len]).is_err() {
        return ERR_FAULT;
    }
    let fb_ready = fb::is_ready();
    for &byte in &buf[..len] {
        if fb_ready {
            fb::write_byte(byte);
        } else {
            serial::write_byte(byte);
        }
    }
    len as i64
}

fn sys_read(ptr: u64, len: u64) -> i64 {
    let len = clamp_len(len);
    if len == 0 {
        return 0;
    }

    let mut buf = [0u8; IO_MAX];
    let mut read = 0usize;
    while read == 0 {
        if let Some(byte) = ps2::read_char() {
            buf[0] = byte;
            read = 1;
            break;
        }
        unsafe { asm!("hlt", options(nomem, nostack, preserves_flags)); }
    }

    while read < len {
        if let Some(byte) = ps2::read_char() {
            buf[read] = byte;
            read += 1;
        } else {
            break;
        }
    }

    if copy_to_user(ptr, &buf[..read]).is_err() {
        return ERR_FAULT;
    }
    read as i64
}

fn read_user_path<'a>(ptr: u64, len: u64, buf: &'a mut [u8]) -> Option<&'a str> {
    let len = clamp_len(len);
    if len == 0 || copy_from_user(ptr, &mut buf[..len]).is_err() {
        return None;
    }

    let mut end = len;
    for i in 0..len {
        if buf[i] == 0 {
            end = i;
            break;
        }
    }

    core::str::from_utf8(&buf[..end]).ok()
}

fn clamp_len(len: u64) -> usize {
    core::cmp::min(len as usize, IO_MAX)
}

fn copy_from_user(ptr: u64, dst: &mut [u8]) -> Result<(), ()> {
    if !user_range_ok(ptr, dst.len()) {
        return Err(());
    }
    unsafe {
        ptr::copy_nonoverlapping(ptr as *const u8, dst.as_mut_ptr(), dst.len());
    }
    Ok(())
}

fn copy_to_user(ptr: u64, src: &[u8]) -> Result<(), ()> {
    if !user_range_ok(ptr, src.len()) {
        return Err(());
    }
    unsafe {
        ptr::copy_nonoverlapping(src.as_ptr(), ptr as *mut u8, src.len());
    }
    Ok(())
}

fn user_range_ok(ptr: u64, len: usize) -> bool {
    if len == 0 {
        return false;
    }
    let end = match ptr.checked_add(len as u64) {
        Some(value) => value,
        None => return false,
    };
    ptr >= USER_MIN && end <= USER_MAX && ptr < end
}

pub fn init_syscall_msr() {
    const IA32_EFER: u32 = 0xC000_0080;
    const IA32_STAR: u32 = 0xC000_0081;
    const IA32_LSTAR: u32 = 0xC000_0082;
    const IA32_FMASK: u32 = 0xC000_0084;
    const EFER_SCE: u64 = 1 << 0;

    let kernel_cs: u64 = 1 * 8;
    let user_cs: u64 = 6 * 8 + 3;
    let star = (kernel_cs << 32) | ((user_cs - 16) << 48);

    unsafe {
        let efer = msr::rdmsr(IA32_EFER);
        msr::wrmsr(IA32_EFER, efer | EFER_SCE);
        msr::wrmsr(IA32_STAR, star);
        msr::wrmsr(IA32_LSTAR, syscall_entry as *const () as u64);
        msr::wrmsr(IA32_FMASK, 0);
    }

    serial::write_str("syscall: msr configured\n");
}

#[unsafe(naked)]
extern "C" fn syscall_entry() -> ! {
    naked_asm!(
        "mov r14, rsp",
        "mov r15, rcx",
        "mov r10, r11",
        "mov r12, rdi",
        "mov r13, rsi",
        "mov rdi, rax",
        "mov rsi, r12",
        "mov rdx, r13",
        "lea rsp, [rip + {stack_top}]",
        "push rax",
        "push rbx",
        "push rbp",
        "push rsi",
        "push rdi",
        "push r8",
        "push r9",
        "push r10",
        "push r11",
        "push r12",
        "push r13",
        "push r14",
        "push r15",
        "mov rbx, rsp",
        "and rbx, 0xF",
        "sub rsp, rbx",
        "call {dispatch}",
        "add rsp, rbx",
        "mov [rsp + 96], rax",
        "pop r15",
        "pop r14",
        "pop r13",
        "pop r12",
        "pop r11",
        "pop r10",
        "pop r9",
        "pop r8",
        "pop rdi",
        "pop rsi",
        "pop rbp",
        "pop rbx",
        "pop rax",
        "push {user_ss}",
        "push r14",
        "push r10",
        "push {user_cs}",
        "push r15",
        "iretq",
        dispatch = sym syscall_dispatch,
        stack_top = sym SYSCALL_STACK_TOP,
        user_cs = const USER_CS,
        user_ss = const USER_SS
    );
}

const SYSCALL_STACK_SIZE: usize = 4096 * 2;

#[no_mangle]
static mut SYSCALL_STACK: [u8; SYSCALL_STACK_SIZE] = [0; SYSCALL_STACK_SIZE];
#[no_mangle]
static mut SYSCALL_STACK_TOP: u64 = 0;

const USER_CS: u64 = 6 * 8 + 3;
const USER_SS: u64 = 5 * 8 + 3;

pub fn init_syscall_stack() {
    unsafe {
        SYSCALL_STACK_TOP = core::ptr::addr_of!(SYSCALL_STACK) as u64 + SYSCALL_STACK_SIZE as u64;
    }
}
