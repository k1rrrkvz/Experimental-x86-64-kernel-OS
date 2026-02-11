use core::arch::asm;

pub mod serial;
pub mod boot;
pub mod gdt;
pub mod idt;
pub mod irq;
pub mod io;
pub mod interrupts;
pub mod msr;
pub mod pic;
pub mod pit;
pub mod paging;
pub mod pci;
pub mod ps2;
pub mod syscall;
pub mod user;
pub mod virtio_blk;

pub fn halt_loop() -> ! {
    loop {
        unsafe {
            asm!("hlt");
        }
    }
}

pub fn init() {
    gdt::init();
    idt::init();
    pic::init();
}
