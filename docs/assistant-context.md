# Assistant Context (KZ_0x29_OS)

This file is a handoff summary and prompt for continuing work on this project.
It captures the current state, decisions, and how to proceed if a different
model takes over.

## Project Summary
- Goal: build a Rust no_std kernel booted by Limine (BIOS/UEFI), with early
  serial logging, paging, memory management, and an initrd.
- Environment: Windows + PowerShell + MSYS2 tools (xorriso, mtools). QEMU is
  used for boot testing with serial output to stdio.
- Build script: `scripts/build.ps1` builds the kernel and creates a bootable
  ISO with Limine and initrd.
- UEFI/CSM run scripts are available in `scripts/run_uefi.ps1` and
  `scripts/run_csm.ps1`.

## Current Status (Verified Working)
- Limine boots kernel and serial logs appear.
- IDT, PIC, and GDT/TSS are set; PIT is enabled at 100 Hz and IRQ0 is unmasked.
- Physical memory map via Limine works.
- Physical allocator spans multiple usable regions.
- Heap is backed by mapped pages in a virtual range using a simple paging
  mapper. No HHDM/static fallback.
- Initrd is loaded as a Limine module; key=value parsing works and prints
  entries (e.g. version=1, hello=world).
- PCI scanning, BAR reads, bus mastering enable, legacy virtio-blk queue activation, and LBA0 sector read helper are present with queue alignment/fence updates.
- MSR syscall path is configured and used by the ring3 user-shell (ls/cat).
- User-space sys_write targets the framebuffer when it is available.
- Serial shell is available over COM1 for interactive commands.
- Serial output can be mirrored to a simple framebuffer console.
- Preemptive scheduler stub is wired to IRQ0 with an idle task.
- Syscall ABI v1 returns values in rax with negative error codes.
- PS/2 keyboard input is buffered via IRQ1 and a ring buffer.

## Key Outputs Observed
- memmap entries and usable regions printed.
- vmm range initialized and alloc/free test logged.
- heap mapped at 0xffffffff90000000 (256 KiB), Box/Vec tests succeed.
- initrd module logs: size/path/string, head bytes, parsed kv lines.
- virtio-blk legacy init logs queue size/PFN/status and a hex head of LBA0 with MBR signature.
- ring3 user-shell can run ls/cat via MSR syscall.
- serial shell prompt: kz> (help/ls/cat/ticks/user).
- framebuffer console mirrors serial output when available.
- Limine request IDs are maintained in kernel/src/limine.rs (no local limine.h).
- PIT tick logging is disabled by default; drain is available if re-enabled.

## Important Files
- Kernel entry: `kernel/src/main.rs`
- Limine requests: `kernel/src/limine.rs`
- Paging: `kernel/src/arch/x86_64/paging.rs`
- PCI scan: `kernel/src/arch/x86_64/pci.rs`
- Virtio-blk scan: `kernel/src/arch/x86_64/virtio_blk.rs`
- Memory allocators: `kernel/src/memory.rs`
- Serial: `kernel/src/arch/x86_64/serial.rs`
- Build script: `scripts/build.ps1`
- Limine config: `boot/limine.conf`
- Initrd payload: `boot/initrd.bin`

## Build/Run Commands (PowerShell)
- Build ISO:
  - `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/build.ps1`
- Run QEMU (serial to terminal, needs 1GiB page support):
  - `qemu-system-x86_64 -machine q35 -m 512M -cpu qemu64,+pdpe1gb -cdrom boot\kz_os.iso -serial stdio -no-reboot`

## Design Decisions
- Limine v10+ config uses `limine.conf` locations.
- Limine requests use start/end delimiters and base revision 2.
- Heap is mapped to a fixed virtual range via our page-table mapper.
- VMM is a simple free-list for virtual ranges with merge on free.
- Initrd is a simple text payload parsed as key=value lines.
- IDT entries use a fixed kernel CS selector; CS is reloaded after GDT load.

## Model Handoff Prompt
You are continuing the KZ_0x29_OS kernel project in this repo.
Maintain existing conventions:
- Use serial logging for early output.
- Keep code minimal and avoid unnecessary dependencies.
- Keep documentation updated in `docs/progress.md` and `ru_docs/progress.md`.
- Avoid breaking the build or adding warnings.
- Prefer ASCII-only content.

### Current Next Step (Suggested)
- Observe IRQ0 stability after unmask under normal workload.

## Notes
- virtio-blk is using legacy IO BAR path right now.
- Keep Limine request IDs aligned with the official Limine protocol.
- Legacy queue alignment is explicitly set to 4096 and PFN readback is logged.
