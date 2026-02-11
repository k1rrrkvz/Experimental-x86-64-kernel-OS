# Development Summary (Chronological)

This file lists the implemented stages of the OS development so far.
It is intended as a source for a future concise notes/summary.

## Boot and Tooling
- Repository initialized with Rust no_std/no_main kernel crate.
- Limine bootloader configuration and ISO assembly flow established.
- Build and run scripts added (PowerShell, QEMU).
- Boot verified in QEMU with serial output.

## Early Kernel Bring-up
- Early serial logging and panic output.
- GDT/TSS and IDT initialization.
- PIC initialization and IRQ masking strategy.
- PIT setup at 100 Hz with IRQ0 unmask; IRQ0 stable.

## Memory Management
- Limine memory map parsing.
- Physical frame allocator across usable regions.
- Virtual memory manager with free list and alignment handling.
- Heap mapped via paging with allocation tests (Box/Vec).

## Paging and CPU Features
- Page mapping with TLB flush and alignment checks.
- 1GiB page support validated via QEMU CPU flags.

## Initrd
- Initrd module loaded via Limine.
- Key=value parsing and serial dump of contents.

## PCI and Storage
- PCI scan and device logging.
- Virtio-blk legacy IO BAR init with queue setup.
- Sector read helper and MBR partition parsing.

## Filesystem (ext2, read-only)
- ext2 superblock and group descriptor parsing.
- Inode lookup, directory traversal, and direct + single-indirect reads.
- VFS-style helpers: ls/cat.
- File image creation script with ext2 and hello.txt.

## Syscalls and Ring3
- MSR syscall path configured (STAR/LSTAR/EFER).
- Syscall entry/return stabilized (iretq return path).
- Ring3 demo uses MSR syscall for ls/cat.

## Shell and Interaction (Serial)
- Minimal serial shell with prompt and commands:
  - help, ls, cat, ticks, user, idle
- Input via COM1 (serial stdio in QEMU).

## Diagnostics and Cleanup
- PIC mask/IRR/ISR diagnostics for IRQ debugging.
- Deferred tick logging outside ISR; disabled by default.
- Legacy int 0x80 path removed.
- Build warnings cleaned.

## Current State
- Boot stable in QEMU.
- Filesystem access works (ls/cat /hello.txt).
- Serial shell is interactive.
- IRQ0 and PIT are stable.
- MSR syscall path is active for ring3 demo.
