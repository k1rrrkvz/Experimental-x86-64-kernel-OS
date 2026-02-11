# Testing Plan

- Unit tests for core algorithms in no_std crates (alloc in test harness).
- Integration tests in QEMU for boot, logging, and panic paths (CPU with 1GiB pages, e.g. `-cpu qemu64,+pdpe1gb`).
- Manual ring3 user-shell check (ls/cat <path>).
- Serial shell smoke test: run help/ls/cat/ticks and verify echo.
- PS/2 input smoke test: type in QEMU window and see echo in user-space shell.
- Framebuffer console smoke test: verify text appears in the QEMU window.
- Framebuffer cursor/clear test: ensure underline cursor appears and Ctrl+L clears.
- IRQ0/PIT smoke test: verify timer ticks; logging is disabled by default.
- Regression tests for scheduler and memory allocator.

## Boot Mode Checks

- BIOS (SeaBIOS): `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/run.ps1`
- UEFI (OVMF): `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/run_uefi.ps1`
	- Set `OVMF_CODE`/`OVMF_VARS` env vars if QEMU does not ship firmware.
- CSM (OVMF CSM): `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/run_csm.ps1`
	- Set `OVMF_CSM_CODE`/`OVMF_CSM_VARS` env vars if needed.
