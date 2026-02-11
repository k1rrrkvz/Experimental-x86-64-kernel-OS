use core::arch::asm;
use core::ptr;

use crate::limine;
use crate::memory;

const PAGE_SIZE: u64 = 4096;
const TABLE_ENTRIES: usize = 512;
const ENTRY_PRESENT: u64 = 1 << 0;
const ENTRY_WRITE: u64 = 1 << 1;
const ENTRY_USER: u64 = 1 << 2;
const ENTRY_ADDR_MASK: u64 = 0x000f_ffff_ffff_f000;
const PAGE_MASK: u64 = PAGE_SIZE - 1;

fn pml4_phys() -> u64 {
    let cr3: u64;
    unsafe { asm!("mov {}, cr3", out(reg) cr3, options(nomem, nostack, preserves_flags)); }
    cr3 & ENTRY_ADDR_MASK
}

fn table_mut(phys: u64, hhdm: u64) -> *mut [u64; TABLE_ENTRIES] {
    (hhdm + phys) as *mut [u64; TABLE_ENTRIES]
}

unsafe fn zero_page(phys: u64, hhdm: u64) {
    ptr::write_bytes(table_mut(phys, hhdm) as *mut u8, 0, PAGE_SIZE as usize);
}

fn ensure_table(entry: &mut u64, hhdm: u64) -> Option<u64> {
    if (*entry & ENTRY_PRESENT) != 0 {
        return Some(*entry & ENTRY_ADDR_MASK);
    }

    let phys = memory::alloc_frame()?;
    unsafe { zero_page(phys, hhdm); }
    *entry = phys | ENTRY_PRESENT | ENTRY_WRITE;
    Some(phys)
}

fn ensure_table_user(entry: &mut u64, hhdm: u64) -> Option<u64> {
    if (*entry & ENTRY_PRESENT) != 0 {
        *entry |= ENTRY_USER;
        return Some(*entry & ENTRY_ADDR_MASK);
    }

    let phys = memory::alloc_frame()?;
    unsafe { zero_page(phys, hhdm); }
    *entry = phys | ENTRY_PRESENT | ENTRY_WRITE | ENTRY_USER;
    Some(phys)
}

fn map_page(hhdm: u64, virt: u64, phys: u64) -> Option<()> {
    if (virt & PAGE_MASK) != 0 || (phys & PAGE_MASK) != 0 {
        return None;
    }

    let pml4 = unsafe { &mut *table_mut(pml4_phys(), hhdm) };
    let pml4_idx = ((virt >> 39) & 0x1ff) as usize;
    let pdpt_phys = ensure_table(&mut pml4[pml4_idx], hhdm)?;

    let pdpt = unsafe { &mut *table_mut(pdpt_phys, hhdm) };
    let pdpt_idx = ((virt >> 30) & 0x1ff) as usize;
    let pd_phys = ensure_table(&mut pdpt[pdpt_idx], hhdm)?;

    let pd = unsafe { &mut *table_mut(pd_phys, hhdm) };
    let pd_idx = ((virt >> 21) & 0x1ff) as usize;
    let pt_phys = ensure_table(&mut pd[pd_idx], hhdm)?;

    let pt = unsafe { &mut *table_mut(pt_phys, hhdm) };
    let pt_idx = ((virt >> 12) & 0x1ff) as usize;
    pt[pt_idx] = phys | ENTRY_PRESENT | ENTRY_WRITE;
    unsafe { flush_tlb(virt); }
    Some(())
}

pub fn map_user_page(virt: u64, phys: u64) -> Option<()> {
    if (virt & PAGE_MASK) != 0 || (phys & PAGE_MASK) != 0 {
        return None;
    }

    let hhdm = limine::hhdm_offset()?;
    let pml4 = unsafe { &mut *table_mut(pml4_phys(), hhdm) };
    let pml4_idx = ((virt >> 39) & 0x1ff) as usize;
    let pdpt_phys = ensure_table_user(&mut pml4[pml4_idx], hhdm)?;

    let pdpt = unsafe { &mut *table_mut(pdpt_phys, hhdm) };
    let pdpt_idx = ((virt >> 30) & 0x1ff) as usize;
    let pd_phys = ensure_table_user(&mut pdpt[pdpt_idx], hhdm)?;

    let pd = unsafe { &mut *table_mut(pd_phys, hhdm) };
    let pd_idx = ((virt >> 21) & 0x1ff) as usize;
    let pt_phys = ensure_table_user(&mut pd[pd_idx], hhdm)?;

    let pt = unsafe { &mut *table_mut(pt_phys, hhdm) };
    let pt_idx = ((virt >> 12) & 0x1ff) as usize;
    pt[pt_idx] = phys | ENTRY_PRESENT | ENTRY_WRITE | ENTRY_USER;
    unsafe { flush_tlb(virt); }
    Some(())
}

unsafe fn flush_tlb(virt: u64) {
    asm!("invlpg [{0}]", in(reg) virt, options(nostack, preserves_flags));
}

pub fn map_heap(virt_base: u64, size: u64) -> bool {
    let hhdm = match limine::hhdm_offset() {
        Some(value) => value,
        None => return false,
    };

    let pages = (size + PAGE_SIZE - 1) / PAGE_SIZE;
    for page in 0..pages {
        let phys = match memory::alloc_frame() {
            Some(addr) => addr,
            None => return false,
        };
        let virt = virt_base + page * PAGE_SIZE;
        if map_page(hhdm, virt, phys).is_none() {
            return false;
        }
    }

    true
}
