# Boot Plan (Phase 1)

## Goals
- UEFI boot via Limine.
- Long mode entry with higher-half kernel mapping.
- Minimal console output and panic handler.

## Path Choice
Accelerated path (initrd before disk driver).

Why this path:
- Faster feedback loop for file access and tooling.
- Decouples early bring-up from storage drivers and interrupts.
- Lets us validate memory management and parsing logic before disk I/O.
- Disk driver and on-disk FS can be added later without blocking progress.

## Steps
1. Add Limine bootloader and config.
2. Define a custom target JSON for x86_64-unknown-none.
3. Add linker script for higher-half mapping.
4. Implement early serial logging (COM1).
5. Wire GDT/TSS and a minimal IDT.
6. Add basic exception handlers and logging.
7. Initialize memory map and a simple physical allocator.
8. Add paging helpers and a small heap allocator.
9. Load initrd via Limine and parse a tiny FS (tar or cpio).
10. Add disk driver (virtio-blk or AHCI).
11. Add on-disk FS (FAT32 or ext2).

## Readiness
- QEMU boots and prints a version banner.
