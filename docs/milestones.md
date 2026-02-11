# Milestones

## Phase 1: Boot and early environment
- UEFI boot (Limine or custom EFI stub).
- Enter 64-bit long mode, higher-half kernel mapping.
- GDT, IDT, TSS initialized.
- Early printk via VGA text or serial.
- Panic handler and minimal stack unwinder.

Readiness criteria:
- Kernel boots in QEMU and prints version banner without crashing.

## Phase 2: Memory management
- Physical allocator (buddy or simple stack at start).
- 4-level paging.
- Kernel/user split, canonical addressing.
- Lazy mapping, COW, demand paging.
- `kmalloc`/`kfree` with basic hardening.

Readiness criteria:
- `kmalloc` stress test and a minimal userspace process mapped at 0x400000.

## Phase 3: Interrupts, timer, multitasking
- APIC/x2APIC, IOAPIC.
- HPET with PIT fallback.
- Preemptive scheduler and context switch.
- Syscall entry via `syscall/sysret`.

Readiness criteria:
- 10+ tasks, preemption every 1-10 ms, fork bomb does not crash system.

## Phase 4: Syscalls and libc compatibility
- Syscall table with macro-based dispatch.
- VDSO for time and pid.
- `clone`, `fork`, `execve`, `wait`, `exit`.
- Basic file syscalls.
- ELF loader.

Readiness criteria:
- Statically linked hello-world in C or Rust.

## Phase 5: Drivers and devices
- PCI(e) enumeration.
- `virtio-blk` basic disk.
- Optional `virtio-net`.
- Framebuffer or VGA output.

Readiness criteria:
- Mount ramdisk/tmpfs and read/write files.

## Phase 6: VFS and filesystems
- VFS layer with inode/dentry/superblock.
- tmpfs.
- Simple on-disk FS (ext2 or rust-fatfs).

Readiness criteria:
- mount/ls/cat/echo/mkdir work.

## Phase 7: Security and performance features
- Sandboxing (Landlock-like).
- Seccomp-like filters.
- io_uring-like async I/O.
- Minimal eBPF subset.
- Rust userspace (no_std + alloc).

Readiness criteria:
- Enforced sandbox demo and async I/O benchmark.
