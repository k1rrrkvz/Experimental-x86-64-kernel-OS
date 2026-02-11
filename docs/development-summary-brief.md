# Development Summary (Brief)

One-page outline of implemented milestones with key file links.

## Phase 0: Repo + Tooling
- Repo structure, kernel crate, scripts, and docs.
  - [kernel/Cargo.toml](kernel/Cargo.toml)
  - [scripts/build.ps1](scripts/build.ps1)
  - [scripts/run.ps1](scripts/run.ps1)

## Phase 1: Boot + Early Init
- Limine config and ISO boot flow; serial output verified.
  - [boot/limine.conf](boot/limine.conf)
  - [kernel/src/main.rs](kernel/src/main.rs)
  - [kernel/src/arch/x86_64/serial.rs](kernel/src/arch/x86_64/serial.rs)

## Phase 2: CPU Setup + Interrupts
- GDT/TSS, IDT, PIC, PIT; IRQ0 stable at 100 Hz.
  - [kernel/src/arch/x86_64/gdt.rs](kernel/src/arch/x86_64/gdt.rs)
  - [kernel/src/arch/x86_64/idt.rs](kernel/src/arch/x86_64/idt.rs)
  - [kernel/src/arch/x86_64/pic.rs](kernel/src/arch/x86_64/pic.rs)
  - [kernel/src/arch/x86_64/pit.rs](kernel/src/arch/x86_64/pit.rs)

## Phase 3: Memory + Paging
- Limine memmap, frame allocator, VMM, heap mapping.
  - [kernel/src/limine.rs](kernel/src/limine.rs)
  - [kernel/src/memory.rs](kernel/src/memory.rs)
  - [kernel/src/arch/x86_64/paging.rs](kernel/src/arch/x86_64/paging.rs)

## Phase 4: Initrd
- Initrd module loading and key=value parsing.
  - [kernel/src/main.rs](kernel/src/main.rs)
  - [boot/initrd.bin](boot/initrd.bin)

## Phase 5: PCI + Storage
- PCI scan and virtio-blk legacy IO setup and reads.
  - [kernel/src/arch/x86_64/pci.rs](kernel/src/arch/x86_64/pci.rs)
  - [kernel/src/arch/x86_64/virtio_blk.rs](kernel/src/arch/x86_64/virtio_blk.rs)

## Phase 6: Filesystem (ext2, RO)
- ext2 mount, lookup, dir listing, and file reads.
  - [kernel/src/fs/mod.rs](kernel/src/fs/mod.rs)
  - [kernel/src/fs/ext2.rs](kernel/src/fs/ext2.rs)
  - [scripts/make_fs.ps1](scripts/make_fs.ps1)
  - [fs_root/hello.txt](fs_root/hello.txt)

## Phase 7: Syscalls + Ring3
- MSR syscall path; ring3 demo uses ls/cat.
  - [kernel/src/arch/x86_64/syscall.rs](kernel/src/arch/x86_64/syscall.rs)
  - [kernel/src/arch/x86_64/user.rs](kernel/src/arch/x86_64/user.rs)

## Phase 8: Serial Shell
- Minimal interactive shell over COM1 (help/ls/cat/ticks/user/idle).
  - [kernel/src/main.rs](kernel/src/main.rs)
  - [kernel/src/arch/x86_64/serial.rs](kernel/src/arch/x86_64/serial.rs)

## Current State
- Boot stable in QEMU; serial shell interactive; ext2 RO works; IRQ0/PIT stable.
