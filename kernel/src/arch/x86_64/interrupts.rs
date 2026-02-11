#![allow(dead_code)]

use core::arch::asm;

pub fn enable() {
    unsafe { asm!("sti", options(nomem, nostack, preserves_flags)); }
}

pub fn disable() {
    unsafe { asm!("cli", options(nomem, nostack, preserves_flags)); }
}
