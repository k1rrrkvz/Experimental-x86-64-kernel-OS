use crate::arch::x86_64::io::{inb, outb};

const PIC1_COMMAND: u16 = 0x20;
const PIC1_DATA: u16 = 0x21;
const PIC2_COMMAND: u16 = 0xA0;
const PIC2_DATA: u16 = 0xA1;

const ICW1_INIT: u8 = 0x10;
const ICW1_ICW4: u8 = 0x01;
const ICW4_8086: u8 = 0x01;

pub fn init() {
    unsafe {
        let mask1 = inb(PIC1_DATA);
        let mask2 = inb(PIC2_DATA);

        outb(PIC1_COMMAND, ICW1_INIT | ICW1_ICW4);
        outb(PIC2_COMMAND, ICW1_INIT | ICW1_ICW4);

        outb(PIC1_DATA, 0x20);
        outb(PIC2_DATA, 0x28);

        outb(PIC1_DATA, 4);
        outb(PIC2_DATA, 2);

        outb(PIC1_DATA, ICW4_8086);
        outb(PIC2_DATA, ICW4_8086);

        let _ = (mask1, mask2);
        outb(PIC1_DATA, 0xFF);
        outb(PIC2_DATA, 0xFF);
    }
}

pub fn unmask_irq(irq: u8) {
    unsafe {
        if irq < 8 {
            let mask = inb(PIC1_DATA);
            outb(PIC1_DATA, mask & !(1 << irq));
        } else {
            let irq = irq - 8;
            let mask = inb(PIC2_DATA);
            outb(PIC2_DATA, mask & !(1 << irq));
        }
    }
}

#[allow(dead_code)]
pub fn mask_irq(irq: u8) {
    unsafe {
        if irq < 8 {
            let mask = inb(PIC1_DATA);
            outb(PIC1_DATA, mask | (1 << irq));
        } else {
            let irq = irq - 8;
            let mask = inb(PIC2_DATA);
            outb(PIC2_DATA, mask | (1 << irq));
        }
    }
}

pub fn end_of_interrupt(irq: u8) {
    unsafe {
        if irq >= 8 {
            outb(PIC2_COMMAND, 0x20);
        }
        outb(PIC1_COMMAND, 0x20);
    }
}

pub fn read_mask() -> (u8, u8) {
    unsafe { (inb(PIC1_DATA), inb(PIC2_DATA)) }
}

pub fn read_irr() -> (u8, u8) {
    unsafe {
        outb(PIC1_COMMAND, 0x0A);
        outb(PIC2_COMMAND, 0x0A);
        (inb(PIC1_COMMAND), inb(PIC2_COMMAND))
    }
}

pub fn read_isr() -> (u8, u8) {
    unsafe {
        outb(PIC1_COMMAND, 0x0B);
        outb(PIC2_COMMAND, 0x0B);
        (inb(PIC1_COMMAND), inb(PIC2_COMMAND))
    }
}
