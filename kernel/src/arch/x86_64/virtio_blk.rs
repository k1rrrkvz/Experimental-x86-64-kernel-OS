use core::ptr;
use core::sync::atomic::{compiler_fence, Ordering};

use crate::arch::x86_64::io::{inb, inl, inw, outb, outl, outw};
use crate::arch::x86_64::pci;
use crate::arch::x86_64::serial;
use crate::limine;
use crate::memory;

const VIRTIO_VENDOR: u16 = 0x1AF4;
const VIRTIO_BLK_DEVICES: [u16; 2] = [0x1001, 0x1042];

const STATUS_ACK: u8 = 1;
const STATUS_DRIVER: u8 = 2;
const STATUS_DRIVER_OK: u8 = 4;
const STATUS_FEATURES_OK: u8 = 8;
const QUEUE_ALIGN: u16 = 4096;

#[allow(dead_code)]
#[derive(Clone, Copy)]
struct VirtioQueue {
    io_base: u16,
    base_phys: u64,
    desc_phys: u64,
    avail_phys: u64,
    used_phys: u64,
    size: u16,
}

static mut QUEUE: Option<VirtioQueue> = None;
static mut NEXT_AVAIL: u16 = 0;
static mut LAST_USED: u16 = 0;

fn align_up(value: u64, align: u64) -> u64 {
    (value + align - 1) & !(align - 1)
}

fn prepare_queue(io_base: u16, size: u16) -> Option<VirtioQueue> {
    let desc_bytes = 16u64 * size as u64;
    let avail_bytes = 6u64 + 2u64 * size as u64;
    let used_bytes = 6u64 + 8u64 * size as u64;

    let desc_off = 0u64;
    let avail_off = align_up(desc_off + desc_bytes, 2);
    let used_off = align_up(avail_off + avail_bytes, QUEUE_ALIGN as u64);
    let total_bytes = used_off + used_bytes;
    let pages = (total_bytes + 4095) / 4096;

    let base = memory::alloc_contiguous_frames(pages)?;
    let desc_phys = base + desc_off;
    let avail_phys = base + avail_off;
    let used_phys = base + used_off;

    if let Some(hhdm) = limine::hhdm_offset() {
        unsafe {
            let ptr = (hhdm + base) as *mut u8;
            ptr::write_bytes(ptr, 0, (pages * 4096) as usize);
        }
    }

    serial::write_fmt(format_args!(
        "virtio-blk: queue desc={:#x} avail={:#x} used={:#x} size={}\n",
        desc_phys, avail_phys, used_phys, size
    ));

    Some(VirtioQueue {
        io_base,
        base_phys: base,
        desc_phys,
        avail_phys,
        used_phys,
        size,
    })
}

fn legacy_status_read(io_base: u16) -> u8 {
    unsafe { inb(io_base + 0x12) }
}

fn legacy_status_write(io_base: u16, value: u8) {
    unsafe { outb(io_base + 0x12, value); }
}

fn legacy_queue_select(io_base: u16, index: u16) {
    unsafe { outw(io_base + 0x0E, index); }
}

fn legacy_queue_size(io_base: u16) -> u16 {
    unsafe { inw(io_base + 0x0C) }
}

fn legacy_queue_align_write(io_base: u16, align: u16) {
    unsafe { outw(io_base + 0x09, align); }
}

fn legacy_queue_pfn_write(io_base: u16, pfn: u32) {
    unsafe { outl(io_base + 0x08, pfn); }
}

fn legacy_queue_pfn_read(io_base: u16) -> u32 {
    unsafe { inl(io_base + 0x08) }
}

fn legacy_queue_notify(io_base: u16, queue: u16) {
    unsafe { outw(io_base + 0x10, queue); }
}

fn legacy_isr_read(io_base: u16) -> u8 {
    unsafe { inb(io_base + 0x13) }
}

fn hhdm_ptr(phys: u64) -> *mut u8 {
    let hhdm = limine::hhdm_offset().unwrap_or(0);
    (hhdm + phys) as *mut u8
}

#[repr(C)]
struct VirtqDesc {
    addr: u64,
    len: u32,
    flags: u16,
    next: u16,
}

const VIRTQ_DESC_F_NEXT: u16 = 1;
const VIRTQ_DESC_F_WRITE: u16 = 2;

#[repr(C)]
struct VirtioBlkReq {
    req_type: u32,
    reserved: u32,
    sector: u64,
}

const VIRTIO_BLK_T_IN: u32 = 0;

fn legacy_read_sector_into(queue: &VirtioQueue, lba: u64, data_phys: u64) -> bool {
    let header_phys = memory::alloc_frame();
    let status_phys = memory::alloc_frame();

    let (header_phys, status_phys) = match (header_phys, status_phys) {
        (Some(h), Some(s)) => (h, s),
        _ => {
            serial::write_str("virtio-blk: read alloc failed\n");
            return false;
        }
    };

    unsafe {
        let header = hhdm_ptr(header_phys) as *mut VirtioBlkReq;
        ptr::write_volatile(header, VirtioBlkReq {
            req_type: VIRTIO_BLK_T_IN,
            reserved: 0,
            sector: lba,
        });

        let status = hhdm_ptr(status_phys);
        ptr::write_volatile(status, 0xFF);

        let desc = hhdm_ptr(queue.desc_phys) as *mut VirtqDesc;
        ptr::write_volatile(desc.add(0), VirtqDesc {
            addr: header_phys,
            len: core::mem::size_of::<VirtioBlkReq>() as u32,
            flags: VIRTQ_DESC_F_NEXT,
            next: 1,
        });
        ptr::write_volatile(desc.add(1), VirtqDesc {
            addr: data_phys,
            len: 512,
            flags: VIRTQ_DESC_F_NEXT | VIRTQ_DESC_F_WRITE,
            next: 2,
        });
        ptr::write_volatile(desc.add(2), VirtqDesc {
            addr: status_phys,
            len: 1,
            flags: VIRTQ_DESC_F_WRITE,
            next: 0,
        });

        let avail = hhdm_ptr(queue.avail_phys);
        let next = NEXT_AVAIL;
        let ring_off = 4 + ((next as u64 % queue.size as u64) * 2) as usize;
        ptr::write_volatile(avail.add(ring_off) as *mut u16, 0);
        ptr::write_volatile(avail.add(2) as *mut u16, next.wrapping_add(1));
        NEXT_AVAIL = next.wrapping_add(1);

        compiler_fence(Ordering::SeqCst);
        legacy_queue_notify(queue.io_base, 0);
    }

    let mut spins = 0u64;
    loop {
        let used_idx = unsafe { ptr::read_volatile(hhdm_ptr(queue.used_phys).add(2) as *const u16) };
        if used_idx != unsafe { LAST_USED } {
            unsafe { LAST_USED = used_idx; }
            break;
        }
        spins += 1;
        if spins > 5_000_000 {
            serial::write_str("virtio-blk: read timeout\n");
            return false;
        }
    }

    let status = unsafe { ptr::read_volatile(hhdm_ptr(status_phys)) };
    if status != 0 {
        serial::write_fmt(format_args!("virtio-blk: read status={:#x}\n", status));
        return false;
    }

    true
}


pub fn is_ready() -> bool {
    unsafe { core::ptr::read_volatile(core::ptr::addr_of!(QUEUE)).is_some() }
}

pub fn read_sector(lba: u64, buf: &mut [u8]) -> bool {
    if buf.len() < 512 {
        return false;
    }
    let queue = unsafe {
        match QUEUE {
            Some(queue) => queue,
            None => return false,
        }
    };

    let data_phys = match memory::alloc_frame() {
        Some(addr) => addr,
        None => {
            serial::write_str("virtio-blk: read alloc failed\n");
            return false;
        }
    };

    if !legacy_read_sector_into(&queue, lba, data_phys) {
        return false;
    }

    let src = hhdm_ptr(data_phys);
    unsafe {
        ptr::copy_nonoverlapping(src, buf.as_mut_ptr(), 512);
    }
    true
}

pub fn scan() {
    serial::write_str("virtio-blk: scan\n");
    pci::scan_bus();
    for bus in 0u8..=255 {
        for slot in 0u8..32 {
            for func in 0u8..8 {
                let id = pci::read_config_dword(bus, slot, func, 0x00);
                if id == 0xFFFF_FFFF {
                    if func == 0 {
                        break;
                    }
                    continue;
                }
                let vendor = (id & 0xFFFF) as u16;
                let device = (id >> 16) as u16;
                if vendor == VIRTIO_VENDOR && VIRTIO_BLK_DEVICES.contains(&device) {
                    serial::write_fmt(format_args!(
                        "virtio-blk: found bus={} slot={} func={} device={:#x}\n",
                        bus, slot, func, device
                    ));
                    pci::enable_bus_master(bus, slot, func);

                    let (bar0, bar0_io, bar0_64) = pci::read_bar(bus, slot, func, 0);
                    serial::write_fmt(format_args!(
                        "virtio-blk: bar0={:#x} io={} 64={}\n",
                        bar0, bar0_io, bar0_64
                    ));

                    if bar0_64 {
                        let (bar1, _, _) = pci::read_bar(bus, slot, func, 1);
                        serial::write_fmt(format_args!("virtio-blk: bar1={:#x}\n", bar1));
                    }

                    if bar0_io {
                        let io_base = bar0 as u16;
                        legacy_status_write(io_base, 0);
                        let mut status = STATUS_ACK | STATUS_DRIVER;
                        legacy_status_write(io_base, status);

                        let _device_features = unsafe { inl(io_base + 0x00) };
                        unsafe { outl(io_base + 0x04, 0); }
                        status |= STATUS_FEATURES_OK;
                        legacy_status_write(io_base, status);
                        let status_check = legacy_status_read(io_base);
                        if (status_check & STATUS_FEATURES_OK) == 0 {
                            serial::write_str("virtio-blk: features not accepted\n");
                            return;
                        }

                        legacy_queue_select(io_base, 0);
                        legacy_queue_align_write(io_base, QUEUE_ALIGN);
                        let queue_size = legacy_queue_size(io_base);
                        serial::write_fmt(format_args!(
                            "virtio-blk: legacy queue0 size={}\n",
                            queue_size
                        ));

                        if queue_size == 0 {
                            serial::write_str("virtio-blk: queue size 0\n");
                            return;
                        }

                        if let Some(queue) = prepare_queue(io_base, queue_size) {
                            let pfn = (queue.base_phys >> 12) as u32;
                            legacy_queue_pfn_write(io_base, pfn);
                            status |= STATUS_DRIVER_OK;
                            legacy_status_write(io_base, status);
                            unsafe { QUEUE = Some(queue); }
                            let isr = legacy_isr_read(io_base);
                            let features = unsafe { inl(io_base + 0x00) };
                            let status_now = legacy_status_read(io_base);
                            serial::write_fmt(format_args!(
                                "virtio-blk: legacy ready status={:#x} isr={:#x} feats={:#x} pfn={:#x}\n",
                                status, isr, features, legacy_queue_pfn_read(io_base)
                            ));
                            serial::write_fmt(format_args!(
                                "virtio-blk: status_read={:#x}\n",
                                status_now
                            ));
                            serial::write_str("virtio-blk: ready\n");
                        } else {
                            serial::write_str("virtio-blk: queue alloc failed\n");
                        }
                    } else {
                        serial::write_str("virtio-blk: non-IO BAR not yet supported\n");
                    }
                    return;
                }
            }
        }
    }
}
