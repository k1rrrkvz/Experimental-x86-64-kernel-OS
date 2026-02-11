#![allow(dead_code)]

use core::alloc::{GlobalAlloc, Layout};
use core::ptr::null_mut;
use core::sync::atomic::{AtomicUsize, Ordering};

use crate::arch::x86_64::paging;
use crate::arch::x86_64::serial;
use crate::limine;

const PAGE_SIZE: u64 = 4096;
const HEAP_SIZE: usize = 256 * 1024;
const HEAP_FRAMES: u64 = (HEAP_SIZE as u64 + PAGE_SIZE - 1) / PAGE_SIZE;
const HEAP_VIRT_BASE: u64 = 0xffff_ffff_9000_0000;
const VMM_RANGE_SIZE: u64 = 16 * 1024 * 1024;

const MAX_REGIONS: usize = 32;

#[derive(Clone, Copy)]
struct Region {
    next: u64,
    end: u64,
}

struct PhysAllocator {
    regions: [Region; MAX_REGIONS],
    region_count: usize,
    current: usize,
    initialized: bool,
}

const EMPTY_REGION: Region = Region { next: 0, end: 0 };

static mut ALLOCATOR: PhysAllocator = PhysAllocator {
    regions: [EMPTY_REGION; MAX_REGIONS],
    region_count: 0,
    current: 0,
    initialized: false,
};

static HEAP_START: AtomicUsize = AtomicUsize::new(0);
static HEAP_END: AtomicUsize = AtomicUsize::new(0);
static HEAP_NEXT: AtomicUsize = AtomicUsize::new(0);
static VMM_TOTAL: AtomicUsize = AtomicUsize::new(0);

const MAX_VIRT_RANGES: usize = 16;

#[derive(Clone, Copy)]
struct VirtRange {
    start: u64,
    end: u64,
}

struct VirtAllocator {
    ranges: [VirtRange; MAX_VIRT_RANGES],
    count: usize,
    initialized: bool,
}

const EMPTY_VIRT_RANGE: VirtRange = VirtRange { start: 0, end: 0 };

static mut VMM: VirtAllocator = VirtAllocator {
    ranges: [EMPTY_VIRT_RANGE; MAX_VIRT_RANGES],
    count: 0,
    initialized: false,
};

fn align_up(value: u64, align: u64) -> u64 {
    (value + align - 1) & !(align - 1)
}

pub fn init_from_limine() {
    let response = limine::memmap_response();
    if response.is_none() {
        serial::write_str("memmap: no response from Limine\n");
        return;
    }

    let response = response.unwrap();
    let entry_count = response.entry_count as usize;

    serial::write_fmt(format_args!("memmap: {} entries\n", entry_count));

    let mut added = 0usize;

    for i in 0..entry_count {
        let entry = unsafe { *response.entries.add(i) };
        if entry.is_null() {
            continue;
        }
        let entry = unsafe { &*entry };
        if entry.mem_type == limine::LIMINE_MEMMAP_USABLE {
            let base = align_up(entry.base, PAGE_SIZE);
            let end = entry.base + entry.length;
            if end > base + PAGE_SIZE && added < MAX_REGIONS {
                unsafe {
                    ALLOCATOR.regions[added] = Region { next: base, end };
                }
                added += 1;
            }
        }
    }

    unsafe {
        ALLOCATOR.region_count = added;
        ALLOCATOR.current = 0;
        ALLOCATOR.initialized = added > 0;
    }

    if added == 0 {
        serial::write_str("memmap: no usable region found\n");
        return;
    }

    serial::write_fmt(format_args!("memmap: usable regions {}\n", added));
    for i in 0..added {
        let region = unsafe { ALLOCATOR.regions[i] };
        serial::write_fmt(format_args!(
            "memmap: region {} {:#x}-{:#x}\n",
            i, region.next, region.end
        ));
    }
}

pub fn init_heap() {
    init_vmm(HEAP_VIRT_BASE, VMM_RANGE_SIZE);
    log_vmm_stats("vmm: init");

    if let Some(test) = alloc_virt(PAGE_SIZE * 2, PAGE_SIZE) {
        serial::write_fmt(format_args!("vmm: test alloc {:#x}\n", test));
        free_virt(test, PAGE_SIZE * 2);
        serial::write_str("vmm: test free ok\n");
    }

    log_vmm_stats("vmm: after test");

    let heap_virt = match alloc_virt(HEAP_SIZE as u64, PAGE_SIZE) {
        Some(addr) => addr,
        None => {
            serial::write_str("heap: vmm alloc failed\n");
            crate::arch::x86_64::halt_loop();
        }
    };

    if !paging::map_heap(heap_virt, HEAP_SIZE as u64) {
        serial::write_str("heap: map failed\n");
        crate::arch::x86_64::halt_loop();
    }

    let heap_start = heap_virt as usize;
    let heap_end = heap_start + HEAP_SIZE;
    HEAP_START.store(heap_start, Ordering::Relaxed);
    HEAP_END.store(heap_end, Ordering::Relaxed);
    HEAP_NEXT.store(heap_start, Ordering::Relaxed);
    serial::write_fmt(format_args!(
        "heap: mapped {:#x}-{:#x} ({} KiB)\n",
        heap_start,
        heap_end,
        HEAP_SIZE / 1024
    ));
    log_vmm_stats("vmm: after heap");
}

pub fn alloc_frame() -> Option<u64> {
    unsafe {
        if !ALLOCATOR.initialized {
            return None;
        }

        while ALLOCATOR.current < ALLOCATOR.region_count {
            let region = &mut ALLOCATOR.regions[ALLOCATOR.current];
            if region.next + PAGE_SIZE <= region.end {
                let addr = region.next;
                region.next += PAGE_SIZE;
                return Some(addr);
            }
            ALLOCATOR.current += 1;
        }

        None
    }
}

pub fn alloc_contiguous_frames(count: u64) -> Option<u64> {
    unsafe {
        if !ALLOCATOR.initialized || count == 0 {
            return None;
        }

        let bytes = count * PAGE_SIZE;
        while ALLOCATOR.current < ALLOCATOR.region_count {
            let region = &mut ALLOCATOR.regions[ALLOCATOR.current];
            let available = region.end.saturating_sub(region.next);
            if available >= bytes {
                let base = region.next;
                region.next += bytes;
                return Some(base);
            }
            ALLOCATOR.current += 1;
        }

        None
    }
}

fn init_vmm(base: u64, size: u64) {
    unsafe {
        VMM.ranges[0] = VirtRange {
            start: base,
            end: base + size,
        };
        VMM.count = 1;
        VMM.initialized = true;
    }
    VMM_TOTAL.store(size as usize, Ordering::Relaxed);
    serial::write_fmt(format_args!(
        "vmm: range {:#x}-{:#x}\n",
        base,
        base + size
    ));
}

fn vmm_free_bytes() -> u64 {
    unsafe {
        if !VMM.initialized {
            return 0;
        }

        let mut free = 0u64;
        for i in 0..VMM.count {
            let range = VMM.ranges[i];
            free = free.saturating_add(range.end.saturating_sub(range.start));
        }
        free
    }
}

fn log_vmm_stats(tag: &str) {
    let total = VMM_TOTAL.load(Ordering::Relaxed) as u64;
    let free = vmm_free_bytes();
    let used = total.saturating_sub(free);
    serial::write_fmt(format_args!(
        "{} total={} KiB free={} KiB used={} KiB\n",
        tag,
        total / 1024,
        free / 1024,
        used / 1024
    ));
}

fn alloc_virt(size: u64, align: u64) -> Option<u64> {
    unsafe {
        if !VMM.initialized || size == 0 {
            return None;
        }

        let mut i = 0usize;
        while i < VMM.count {
            let range = VMM.ranges[i];
            let aligned = align_up(range.start, align);
            let end = aligned.saturating_add(size);
            if end <= range.end {
                if aligned > range.start {
                    if !insert_range(i, VirtRange { start: range.start, end: aligned }) {
                        return None;
                    }
                    i += 1;
                }
                VMM.ranges[i].start = end;
                return Some(aligned);
            }
            i += 1;
        }

        None
    }
}

fn insert_range(index: usize, range: VirtRange) -> bool {
    unsafe {
        if VMM.count >= MAX_VIRT_RANGES {
            return false;
        }
        for i in (index..VMM.count).rev() {
            VMM.ranges[i + 1] = VMM.ranges[i];
        }
        VMM.ranges[index] = range;
        VMM.count += 1;
    }
    true
}

fn free_virt(start: u64, size: u64) {
    if size == 0 {
        return;
    }

    let end = start.saturating_add(size);
    unsafe {
        if !VMM.initialized || VMM.count >= MAX_VIRT_RANGES {
            return;
        }

        let mut idx = 0usize;
        while idx < VMM.count {
            if start < VMM.ranges[idx].start {
                break;
            }
            idx += 1;
        }

        for i in (idx..VMM.count).rev() {
            VMM.ranges[i + 1] = VMM.ranges[i];
        }
        VMM.ranges[idx] = VirtRange { start, end };
        VMM.count += 1;

        let mut i = 0usize;
        while i + 1 < VMM.count {
            let cur = VMM.ranges[i];
            let next = VMM.ranges[i + 1];
            if cur.end >= next.start {
                let merged_end = if cur.end > next.end { cur.end } else { next.end };
                VMM.ranges[i] = VirtRange { start: cur.start, end: merged_end };
                for j in i + 1..VMM.count - 1 {
                    VMM.ranges[j] = VMM.ranges[j + 1];
                }
                VMM.count -= 1;
            } else {
                i += 1;
            }
        }
    }
}

struct BumpAllocator;

#[global_allocator]
static GLOBAL_ALLOC: BumpAllocator = BumpAllocator;

unsafe impl GlobalAlloc for BumpAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let current = HEAP_NEXT.load(Ordering::Relaxed);
        if current == 0 {
            return null_mut();
        }

        let align = layout.align().max(8);
        let size = layout.size();
        let aligned = (current + align - 1) & !(align - 1);
        let next = aligned.saturating_add(size);
        let end = HEAP_END.load(Ordering::Relaxed);

        if next > end {
            return null_mut();
        }

        HEAP_NEXT.store(next, Ordering::Relaxed);
        aligned as *mut u8
    }

    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {
        // no-op for bump allocator
    }
}

#[alloc_error_handler]
fn alloc_error(layout: Layout) -> ! {
    serial::write_fmt(format_args!("alloc_error: size={} align={}\n", layout.size(), layout.align()));
    crate::arch::x86_64::halt_loop()
}
