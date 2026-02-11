# Progress Log

## 2026-02-08
- Initialized repository structure, license, and documentation.
- Added initial kernel crate skeleton (no_std/no_main).
- Added Russian translations of documentation in ru_docs.
- Next milestone: Phase 1 boot and early environment (UEFI + higher-half mapping).

## 2026-02-08
- Added bare-metal target JSON and linker script for higher-half kernel.
- Added Limine base revision request and boot config stub.
- Added early serial logging and panic output (COM1).
- Next milestone: Phase 1 boot and early environment (UEFI + higher-half mapping).

## 2026-02-08
- Added build script for kernel ELF and ISO assembly (expects Limine binaries).
- Added Limine binaries placeholder and instructions.
- Next milestone: Phase 1 boot and early environment (UEFI + higher-half mapping).

## 2026-02-08
- Adjusted build flags for JSON target specs and build-std on nightly.
- Next milestone: Phase 1 boot and early environment (UEFI + higher-half mapping).

## 2026-02-08
- Fixed PowerShell quoting for build-std flags in build script.
- Next milestone: Phase 1 boot and early environment (UEFI + higher-half mapping).

## 2026-02-08
- Added json target spec flag to build script to satisfy JSON target requirements.
- Next milestone: Phase 1 boot and early environment (UEFI + higher-half mapping).

## 2026-02-08
- Switched to built-in target to avoid JSON target spec flag mismatch.
- Next milestone: Phase 1 boot and early environment (UEFI + higher-half mapping).

## 2026-02-08
- Fixed kernel output path for built-in target.
- Moved panic profile settings to workspace root.
- Next milestone: Phase 1 boot and early environment (UEFI + higher-half mapping).

## 2026-02-08
- Fixed xorriso invocation by converting Windows paths to POSIX via cygpath.
- Added failure check for ISO build step.
- Next milestone: Phase 1 boot and early environment (UEFI + higher-half mapping).

## 2026-02-08
- Handled missing MSYS2_ROOT when locating cygpath in build script.
- Next milestone: Phase 1 boot and early environment (UEFI + higher-half mapping).

## 2026-02-08
- Added asm boot stub with stack setup and Rust `kmain` entry.
- Linked .text.boot into kernel image.
- Next milestone: Phase 1 boot and early environment (UEFI + higher-half mapping).

## 2026-02-08
- Added Limine protocol directive and ensured config copied to ISO root.
- Next milestone: Phase 1 boot and early environment (UEFI + higher-half mapping).

## 2026-02-08
- Enabled Rock Ridge and Joliet extensions in ISO build for Limine config lookup.
- Next milestone: Phase 1 boot and early environment (UEFI + higher-half mapping).

## 2026-02-08
- Moved Limine PROTOCOL into entry and added uppercase LIMINE.CFG copies.
- Next milestone: Phase 1 boot and early environment (UEFI + higher-half mapping).

## 2026-02-08
- Removed indentation in Limine entry keys to ensure parser recognition.
- Next milestone: Phase 1 boot and early environment (UEFI + higher-half mapping).

## 2026-02-09
- Restored tab-indented Limine entry keys per config format.
- Next milestone: Phase 1 boot and early environment (UEFI + higher-half mapping).

## 2026-02-09
- Added minimal KERNEL_CMDLINE to Limine entry for diagnostic boot.
- Next milestone: Phase 1 boot and early environment (UEFI + higher-half mapping).

## 2026-02-09
- Normalized limine.cfg to LF-only line endings without BOM.
- Next milestone: Phase 1 boot and early environment (UEFI + higher-half mapping).

## 2026-02-09
- Simplified limine.cfg to a minimal single-entry format.
- Next milestone: Phase 1 boot and early environment (UEFI + higher-half mapping).

## 2026-02-09
- Switched to limine.conf locations for Limine 10.x config discovery.
- Booted in QEMU and reached serial banner output from the kernel.

## 2026-02-09
- Added GDT/TSS setup and a minimal IDT load during early kernel init.

## 2026-02-09
- Added heap allocation tests (Box/Vec) and serial logging of results.

## 2026-02-09
- Switched heap initialization to use HHDM-mapped physical frames with static fallback.

## 2026-02-09
- Added simple page table mapping to back heap pages at a fixed virtual range.

## 2026-02-09
- Moved heap to VMM-allocated virtual range backed by mapped pages.
- Added initrd module loading and basic metadata dump over serial.

## 2026-02-09
- Added a basic VMM free list with alloc/free test logs.
- Added initrd key/value parsing from the module payload.

## 2026-02-09
- Added PCI scanning and virtio-blk device detection logging.

## 2026-02-09
- Added PCI BAR reads, bus mastering enable, and virtio-blk queue pre-allocation.

## 2026-02-09
- Added legacy virtio-blk IO BAR init with queue activation and status setup.

## 2026-02-09
- Added legacy virtio-blk LBA0 test read using a descriptor chain.

## 2026-02-09
- Added legacy virtio-blk sector read helper with MBR signature logging.

## 2026-02-09
- Fixed virtio queue sizing to match device queue size and allocate contiguous memory.

## 2026-02-09
- Added legacy queue alignment setup, PFN readback, and memory fences for virtio-blk.

## 2026-02-09
- Fixed virtio-blk queue indices for multiple requests on one queue.
- Added MBR partition head read and first sector read for the first partition.
- Added ext2 superblock probe (magic + basic fields) at partition offset.

## 2026-02-09
- Added ext2 group descriptor table read and inode 2 (root) parsing.
- Added minimal ext2 directory listing for root.

## 2026-02-09
- Added ext2 path lookup by directory traversal.
- Added direct-block file read for ext2 inodes.

## 2026-02-09
- Documented QEMU CPU requirements for 1GiB pages.
- Added a run script using a CPU model with pdpe1gb enabled.

## 2026-02-09
- Added TLB flushes when mapping pages and alignment checks in the mapper.
- Preserved VMM alignment gaps to avoid leaking virtual space.

## 2026-02-09
- Added basic VMM stats (total/free/used) and log points during heap init.

## 2026-02-09
- Added early init serial log checkpoints (serial, GDT/IDT/PIC, PIT, IRQ, memmap, heap).

## 2026-02-09
- Added a minimal VFS layer and a read-only ext2 mount path.
- Moved ext2 probing out of virtio-blk into a standalone fs module.

## 2026-02-09
- Added ext2 directory listing output and optional /hello.txt head dump.

## 2026-02-10
- Added single-indirect block reads for ext2 and directory traversal.
- Added ring3 demo syscalls for ls/cat and delayed IRQ enable with PIC masking.

## 2026-02-10
- Disabled timer IRQ serial logging to avoid early interrupt hangs.

## 2026-02-10
- Mask IRQ0 inside the timer handler to prevent interrupt storms during debug.

## 2026-02-10
- Skipped PIT programming temporarily to isolate IRQ0 hang.

## 2026-02-10
- Added IST stack for IRQ0 and mapped the timer IRQ to IST1.

## 2026-02-10
- Kept IRQ0 masked to avoid hang while ring3 demo is validated.

## 2026-02-10
- Switched syscall handler to x86-interrupt ABI and added debug logs for ring3 bring-up.
## 2026-02-10
- Added MSR-based syscall path and ring3 demo now reaches first syscall.
## 2026-02-11
- Switched syscall return to iretq with a dedicated syscall stack.
- Added PIC mask/IRR/ISR diagnostics during ring3 syscall validation.

## 2026-02-11
- Removed temporary interrupt probes from early init.
- Reloaded CS after GDT to stabilize interrupt returns.

## 2026-02-11
- Re-enabled PIT at 100 Hz with periodic tick logging and IRQ0 EOI.
- Unmasked IRQ0 and switched the ring3 demo to the MSR syscall path.

## 2026-02-11
- Fixed MSR syscall return stack alignment to avoid #GP on return to ring3.

## 2026-02-11
- Removed legacy syscall compatibility path from the IDT.
- Deferred PIT tick logging outside the IRQ0 ISR.

## 2026-02-11
- Removed the fixed 200-tick delay and disabled PIT tick logging by default.

## 2026-02-11
- Added a minimal serial shell (help/ls/cat/ticks/user) for visible post-boot output.

## 2026-02-11
- Added a minimal preemptive scheduler stub (IRQ0-driven) with an idle task.

## 2026-02-11
- Defined syscall ABI v1 with error codes and safe user copy helpers.
- Added PS/2 keyboard input with ring buffer and IRQ1 handler.
- Switched user-space demo to a minimal echo shell using sys_read/sys_write.

## 2026-02-11
- Replaced the ring3 demo with a tiny user-shell that parses ls/cat commands.

## 2026-02-11
- Added a Limine framebuffer request and a simple framebuffer console.

## 2026-02-11
- Added framebuffer info logging, cursor underline, and clear-screen handling.
- Routed user-space sys_write output directly to the framebuffer when available.

## 2026-02-11
- Fixed the user-shell assembly labels to avoid duplicate symbol errors.
- Removed local limine.h placeholder (Limine IDs live in kernel/src/limine.rs).

## 2026-02-11
- Added QEMU run scripts for UEFI (OVMF) and CSM boot checks.

## 2026-02-11
- Verified BIOS (SeaBIOS) and UEFI (OVMF) boots.
- CSM boot pending: OVMF CSM firmware not available on this machine.

## 2026-02-09
- Added a filesystem image builder script with an ext2 partition and hello.txt.
- Updated QEMU run script to attach virtio.img when present.

## 2026-02-09
- Added WSL fallback for ext2 image creation when MSYS2 tools are missing.
