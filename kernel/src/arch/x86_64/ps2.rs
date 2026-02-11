use core::sync::atomic::{AtomicUsize, Ordering};

use crate::arch::x86_64::io::{inb, outb};

const DATA_PORT: u16 = 0x60;
const STATUS_PORT: u16 = 0x64;

const BUF_SIZE: usize = 128;

static mut BUF: [u8; BUF_SIZE] = [0; BUF_SIZE];
static HEAD: AtomicUsize = AtomicUsize::new(0);
static TAIL: AtomicUsize = AtomicUsize::new(0);

const SCANCODE_MAP: [u8; 128] = {
    let mut map = [0u8; 128];
    map[0x02] = b'1';
    map[0x03] = b'2';
    map[0x04] = b'3';
    map[0x05] = b'4';
    map[0x06] = b'5';
    map[0x07] = b'6';
    map[0x08] = b'7';
    map[0x09] = b'8';
    map[0x0A] = b'9';
    map[0x0B] = b'0';
    map[0x0C] = b'-';
    map[0x0D] = b'=';
    map[0x0E] = 0x08; // backspace
    map[0x0F] = b'\t';
    map[0x10] = b'q';
    map[0x11] = b'w';
    map[0x12] = b'e';
    map[0x13] = b'r';
    map[0x14] = b't';
    map[0x15] = b'y';
    map[0x16] = b'u';
    map[0x17] = b'i';
    map[0x18] = b'o';
    map[0x19] = b'p';
    map[0x1A] = b'[';
    map[0x1B] = b']';
    map[0x1C] = b'\n';
    map[0x1E] = b'a';
    map[0x1F] = b's';
    map[0x20] = b'd';
    map[0x21] = b'f';
    map[0x22] = b'g';
    map[0x23] = b'h';
    map[0x24] = b'j';
    map[0x25] = b'k';
    map[0x26] = b'l';
    map[0x27] = b';';
    map[0x28] = b'\'';
    map[0x29] = b'`';
    map[0x2B] = b'\\';
    map[0x2C] = b'z';
    map[0x2D] = b'x';
    map[0x2E] = b'c';
    map[0x2F] = b'v';
    map[0x30] = b'b';
    map[0x31] = b'n';
    map[0x32] = b'm';
    map[0x33] = b',';
    map[0x34] = b'.';
    map[0x35] = b'/';
    map[0x39] = b' ';
    map
};

pub fn init() {
    unsafe {
        while (inb(STATUS_PORT) & 0x01) != 0 {
            let _ = inb(DATA_PORT);
        }
        outb(0x64, 0xAE);
    }
}

pub fn on_irq() {
    let scancode = unsafe { inb(DATA_PORT) };
    if scancode & 0x80 != 0 {
        return;
    }
    let ch = SCANCODE_MAP[scancode as usize];
    if ch == 0 {
        return;
    }
    push_char(ch);
}

pub fn read_char() -> Option<u8> {
    pop_char()
}

fn push_char(byte: u8) {
    let head = HEAD.load(Ordering::Relaxed);
    let next = (head + 1) % BUF_SIZE;
    if next == TAIL.load(Ordering::Relaxed) {
        return;
    }
    unsafe {
        BUF[head] = byte;
    }
    HEAD.store(next, Ordering::Relaxed);
}

fn pop_char() -> Option<u8> {
    let tail = TAIL.load(Ordering::Relaxed);
    if tail == HEAD.load(Ordering::Relaxed) {
        return None;
    }
    let byte = unsafe { BUF[tail] };
    TAIL.store((tail + 1) % BUF_SIZE, Ordering::Relaxed);
    Some(byte)
}
