#![allow(dead_code)]

use core::sync::atomic::{AtomicU64, Ordering};

use crate::arch::x86_64::io::outb;
use crate::arch::x86_64::serial;

const PIT_FREQUENCY_HZ: u32 = 1_193_182;

static TICKS: AtomicU64 = AtomicU64::new(0);
static LOG_EVERY: AtomicU64 = AtomicU64::new(0);
static LOG_PENDING: AtomicU64 = AtomicU64::new(0);

pub fn init(hz: u32) {
    let divisor = if hz == 0 { 0 } else { PIT_FREQUENCY_HZ / hz };
    unsafe {
        outb(0x43, 0x36);
        outb(0x40, (divisor & 0xFF) as u8);
        outb(0x40, ((divisor >> 8) & 0xFF) as u8);
    }
}

pub fn on_tick() {
    let tick = TICKS.fetch_add(1, Ordering::Relaxed) + 1;
    let period = LOG_EVERY.load(Ordering::Relaxed);
    if period != 0 && tick % period == 0 {
        LOG_PENDING.store(tick, Ordering::Relaxed);
    }
}

pub fn ticks() -> u64 {
    TICKS.load(Ordering::Relaxed)
}

pub fn set_log_period(ticks: u64) {
    LOG_EVERY.store(ticks, Ordering::Relaxed);
}

pub fn drain_log() {
    let tick = LOG_PENDING.swap(0, Ordering::Relaxed);
    if tick != 0 {
        serial::write_fmt(format_args!("tick {}\n", tick));
    }
}
