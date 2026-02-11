#![no_std]
#![no_main]
#![feature(abi_x86_interrupt)]
#![feature(alloc_error_handler)]

extern crate alloc;

mod arch;
mod fb;
mod fs;
mod limine;
mod memory;
mod sched;

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::panic::PanicInfo;

#[no_mangle]
pub extern "C" fn kmain() -> ! {
    unsafe { arch::x86_64::serial::init(); }
    arch::x86_64::serial::write_str("init: serial ok\n");
    arch::x86_64::init();
    if fb::init() {
        arch::x86_64::serial::set_write_hook(Some(fb::write_byte));
        arch::x86_64::serial::write_str("init: fb console ok\n");
        if let Some(info) = fb::info() {
            arch::x86_64::serial::write_fmt(format_args!(
                "fb: {}x{} bpp={} model={} pitch={}\n",
                info.width,
                info.height,
                info.bpp,
                info.memory_model,
                info.pitch
            ));
        }
    } else {
        arch::x86_64::serial::write_str("init: fb console unavailable\n");
    }
    arch::x86_64::syscall::init_syscall_stack();
    arch::x86_64::syscall::init_syscall_msr();
    arch::x86_64::serial::write_str("init: gdt/idt/pic ok\n");
    sched::init();
    arch::x86_64::ps2::init();
    arch::x86_64::pit::init(100);
    arch::x86_64::pit::set_log_period(0);
    arch::x86_64::serial::write_str("init: pit 100 hz\n");
    arch::x86_64::serial::write_str("init: irq masked\n");
    let (mask1, mask2) = arch::x86_64::pic::read_mask();
    let (irr1, irr2) = arch::x86_64::pic::read_irr();
    let (isr1, isr2) = arch::x86_64::pic::read_isr();
    arch::x86_64::serial::write_fmt(format_args!(
        "pic: mask={:#02x}/{:#02x} irr={:#02x}/{:#02x} isr={:#02x}/{:#02x}\n",
        mask1, mask2, irr1, irr2, isr1, isr2
    ));
    arch::x86_64::pic::unmask_irq(0);
    arch::x86_64::serial::write_str("init: irq0 unmasked\n");
    arch::x86_64::pic::unmask_irq(1);
    arch::x86_64::serial::write_str("init: irq1 unmasked\n");
    let (mask1, mask2) = arch::x86_64::pic::read_mask();
    arch::x86_64::serial::write_fmt(format_args!(
        "pic: mask={:#02x}/{:#02x} (after irq0)\n",
        mask1, mask2
    ));
    memory::init_from_limine();
    arch::x86_64::serial::write_str("init: memmap ok\n");
    memory::init_heap();
    arch::x86_64::serial::write_str("init: heap ok\n");
    arch::x86_64::virtio_blk::scan();
    fs::init();
    arch::x86_64::interrupts::enable();
    arch::x86_64::serial::write_str("init: interrupts on (masked)\n");
    arch::x86_64::serial::write_str("init: irq0 live\n");
    for i in 0..4 {
        match memory::alloc_frame() {
            Some(addr) => arch::x86_64::serial::write_fmt(format_args!(
                "alloc_frame[{}] = {:#x}\n",
                i, addr
            )),
            None => arch::x86_64::serial::write_str("alloc_frame: none\n"),
        }
    }

    let boxed = Box::new(0x2A_u64);
    arch::x86_64::serial::write_fmt(format_args!("heap: box={:#x}\n", *boxed));

    let mut numbers = Vec::new();
    numbers.extend_from_slice(&[1u64, 2, 3, 4, 5]);
    let sum: u64 = numbers.iter().sum();
    arch::x86_64::serial::write_fmt(format_args!(
        "heap: vec_len={} sum={}\n",
        numbers.len(),
        sum
    ));

    if let Some(mods) = limine::module_response() {
        if mods.module_count > 0 {
            let module = unsafe { &**mods.modules };
            arch::x86_64::serial::write_fmt(format_args!(
                "initrd: size={}\n",
                module.size
            ));
            arch::x86_64::serial::write_str("initrd: path=");
            write_cstr(module.path);
            arch::x86_64::serial::write_str("\ninitrd: string=");
            write_cstr(module.string);
            arch::x86_64::serial::write_str("\ninitrd: head=");
            dump_bytes(module.address, 32);
            arch::x86_64::serial::write_str("\n");
            parse_initrd(module.address, module.size as usize);
        } else {
            arch::x86_64::serial::write_str("initrd: no modules\n");
        }
    } else {
        arch::x86_64::serial::write_str("initrd: no response\n");
    }
    arch::x86_64::serial::write_str("KZ_0x29_OS kernel starting...\n");
    sched::enable();
    shell_loop();
}

fn idle_loop() -> ! {
    loop {
        arch::x86_64::pit::drain_log();
        unsafe {
            core::arch::asm!("hlt", options(nomem, nostack, preserves_flags));
        }
    }
}

fn shell_loop() -> ! {
    const USE_IDLE: bool = cfg!(feature = "idle");
    let mut buf = [0u8; 128];
    loop {
        arch::x86_64::serial::write_str("kz> ");
        let len = read_line(&mut buf);
        let line = match core::str::from_utf8(&buf[..len]) {
            Ok(line) => line,
            Err(_) => {
                arch::x86_64::serial::write_str("shell: invalid utf8\n");
                continue;
            }
        };

        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let (cmd, arg) = split_first(line);
        match cmd {
            "help" => {
                arch::x86_64::serial::write_str("commands: help ls cat ticks user sched");
                if USE_IDLE {
                    arch::x86_64::serial::write_str(" idle");
                }
                arch::x86_64::serial::write_str("\n");
            }
            "ls" => {
                let path = if arg.is_empty() { "/" } else { arg };
                if fs::ls(path).is_err() {
                    arch::x86_64::serial::write_str("shell: ls failed\n");
                }
            }
            "cat" => {
                if arg.is_empty() {
                    arch::x86_64::serial::write_str("shell: cat <path>\n");
                } else if fs::cat(arg).is_err() {
                    arch::x86_64::serial::write_str("shell: cat failed\n");
                }
            }
            "ticks" => {
                let tick = arch::x86_64::pit::ticks();
                arch::x86_64::serial::write_fmt(format_args!("ticks {}\n", tick));
            }
            "sched" => {
                if arg == "on" {
                    sched::set_switching(true);
                    arch::x86_64::serial::write_str("sched: on\n");
                } else if arg == "off" {
                    sched::set_switching(false);
                    arch::x86_64::serial::write_str("sched: off\n");
                } else {
                    arch::x86_64::serial::write_str("sched: on|off\n");
                }
            }
            "idle" if USE_IDLE => idle_loop(),
            "user" => arch::x86_64::user::enter_user_mode(),
            _ => arch::x86_64::serial::write_str("shell: unknown command\n"),
        }
    }
}

fn read_line(buf: &mut [u8]) -> usize {
    let mut len = 0usize;
    loop {
        let byte = arch::x86_64::serial::read_byte();
        match byte {
            b'\r' | b'\n' => {
                arch::x86_64::serial::write_str("\n");
                break;
            }
            0x08 | 0x7F => {
                if len > 0 {
                    len -= 1;
                    arch::x86_64::serial::write_str("\x08 \x08");
                }
            }
            byte => {
                if len + 1 < buf.len() {
                    buf[len] = byte;
                    len += 1;
                    arch::x86_64::serial::write_byte(byte);
                }
            }
        }
    }
    len
}

fn split_first(input: &str) -> (&str, &str) {
    let trimmed = input.trim();
    if let Some(pos) = trimmed.find(' ') {
        let (head, tail) = trimmed.split_at(pos);
        (head, tail.trim())
    } else {
        (trimmed, "")
    }
}

fn write_cstr(ptr: *const u8) {
    if ptr.is_null() {
        arch::x86_64::serial::write_str("<null>");
        return;
    }
    let mut offset = 0usize;
    loop {
        let byte = unsafe { *ptr.add(offset) };
        if byte == 0 || offset >= 128 {
            break;
        }
        arch::x86_64::serial::write_byte(byte);
        offset += 1;
    }
}

fn dump_bytes(ptr: *const u8, count: usize) {
    if ptr.is_null() {
        arch::x86_64::serial::write_str("<null>");
        return;
    }
    for i in 0..count {
        let byte = unsafe { *ptr.add(i) };
        let hi = b"0123456789abcdef"[(byte >> 4) as usize];
        let lo = b"0123456789abcdef"[(byte & 0x0f) as usize];
        arch::x86_64::serial::write_byte(hi);
        arch::x86_64::serial::write_byte(lo);
        if i + 1 != count {
            arch::x86_64::serial::write_byte(b' ');
        }
    }
}

fn parse_initrd(ptr: *const u8, size: usize) {
    if ptr.is_null() || size == 0 {
        arch::x86_64::serial::write_str("initrd: empty\n");
        return;
    }

    let data = unsafe { core::slice::from_raw_parts(ptr, size) };
    arch::x86_64::serial::write_str("initrd: kv\n");

    let mut line_start = 0usize;
    for i in 0..=data.len() {
        let is_end = i == data.len() || data[i] == b'\n';
        if !is_end {
            continue;
        }

        let mut line_end = i;
        if line_end > line_start && data[line_end - 1] == b'\r' {
            line_end -= 1;
        }

        if line_end > line_start {
            let line = &data[line_start..line_end];
            if let Some(eq) = line.iter().position(|&b| b == b'=') {
                arch::x86_64::serial::write_str("  ");
                write_slice_ascii(&line[..eq]);
                arch::x86_64::serial::write_str("=");
                write_slice_ascii(&line[eq + 1..]);
                arch::x86_64::serial::write_str("\n");
            }
        }

        line_start = i + 1;
    }
}

fn write_slice_ascii(bytes: &[u8]) {
    for &byte in bytes.iter().take(64) {
        if byte.is_ascii_graphic() || byte == b' ' {
            arch::x86_64::serial::write_byte(byte);
        } else {
            arch::x86_64::serial::write_byte(b'?');
        }
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    arch::x86_64::serial::write_str("KZ_0x29_OS panic: ");
    arch::x86_64::serial::write_fmt(format_args!("{info}"));
    arch::x86_64::serial::write_str("\n");
    arch::x86_64::halt_loop()
}
