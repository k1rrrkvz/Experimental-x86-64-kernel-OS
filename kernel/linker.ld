ENTRY(_start)

KERNEL_BASE = 0xffffffff80000000;

SECTIONS
{
    . = KERNEL_BASE;

    .limine_reqs : ALIGN(8) {
        KEEP(*(.limine_reqs))
    }

    .text : ALIGN(4K) {
        *(.text.boot)
        *(.text .text.*)
    }

    .rodata : ALIGN(4K) {
        *(.rodata .rodata.*)
    }

    .data : ALIGN(4K) {
        *(.data .data.*)
    }

    .bss : ALIGN(4K) {
        *(COMMON)
        *(.bss .bss.*)
    }
}
