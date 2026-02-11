use core::fmt;

use crate::arch::x86_64::io::{inb, outb};

const COM1: u16 = 0x3F8;

static mut WRITE_HOOK: Option<fn(u8)> = None;

pub unsafe fn init() {
    outb(COM1 + 1, 0x00);
    outb(COM1 + 3, 0x80);
    outb(COM1 + 0, 0x03);
    outb(COM1 + 1, 0x00);
    outb(COM1 + 3, 0x03);
    outb(COM1 + 2, 0xC7);
    outb(COM1 + 4, 0x0B);
}

pub fn write_str(s: &str) {
    for byte in s.bytes() {
        if byte == b'\n' {
            write_byte(b'\r');
        }
        write_byte(byte);
    }
}

pub fn write_fmt(args: fmt::Arguments) {
    let mut writer = SerialWriter;
    let _ = fmt::Write::write_fmt(&mut writer, args);
}

struct SerialWriter;

impl fmt::Write for SerialWriter {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        write_str(s);
        Ok(())
    }
}

pub fn write_byte(byte: u8) {
    while !is_transmit_empty() {}
    unsafe {
        outb(COM1, byte);
        if let Some(hook) = WRITE_HOOK {
            hook(byte);
        }
    }
}

pub fn set_write_hook(hook: Option<fn(u8)>) {
    unsafe {
        WRITE_HOOK = hook;
    }
}

pub fn read_byte() -> u8 {
    while !has_data() {}
    unsafe { inb(COM1) }
}

pub fn has_data() -> bool {
    unsafe { (inb(COM1 + 5) & 0x01) != 0 }
}

fn is_transmit_empty() -> bool {
    unsafe { (inb(COM1 + 5) & 0x20) != 0 }
}
