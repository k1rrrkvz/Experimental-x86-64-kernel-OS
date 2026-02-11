# KZ_0x29_OS

A modern 64-bit UNIX-like kernel for x86_64 with a clean modular design and a long-term path to riscv64.

## Goals
- Hybrid modular monolith with strong isolation boundaries between subsystems.
- Rust-first implementation, minimizing `unsafe` and documenting all `unsafe` blocks.
- UEFI boot on x86_64 with higher-half kernel mapping.
- A minimal POSIX-like userspace by year one (hello-world, fork/exec, tmpfs).
- Test-first development with QEMU integration and CI.

## Project structure (initial)
- `kernel/` Rust kernel crate (no_std, no_main).
- `docs/` Design docs, milestones, and progress logs.

## Build/Run (PowerShell)
- Build ISO:
	- `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/build.ps1`
- Create filesystem image:
	- `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/make_fs.ps1`
- Run QEMU:
	- `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/run.ps1`

## Download and use (Windows)
- Clone:
	- `git clone https://github.com/<user>/<repo>.git`
	- `cd <repo>`
- Build ISO:
	- `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/build.ps1`
- Run (BIOS/SeaBIOS):
	- `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/run.ps1`
- Run (UEFI/OVMF):
	- `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/run_uefi.ps1`
	- If OVMF is not found, set `OVMF_CODE` and `OVMF_VARS` env vars.
- Run (CSM):
	- Requires `OVMF_CODE_CSM.fd`.
	- `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/run_csm.ps1`

## Как скачать и использовать (Windows)
- Склонировать репозиторий:
	- `git clone https://github.com/<user>/<repo>.git`
	- `cd <repo>`
- Собрать ISO:
	- `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/build.ps1`
- Запуск (BIOS/SeaBIOS):
	- `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/run.ps1`
- Запуск (UEFI/OVMF):
	- `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/run_uefi.ps1`
	- Если OVMF не найден, задайте `OVMF_CODE` и `OVMF_VARS`.
- Запуск (CSM):
	- Требуется `OVMF_CODE_CSM.fd`.
	- `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/run_csm.ps1`

## Roadmap
See [docs/milestones.md](docs/milestones.md) for detailed milestones and readiness criteria.

## Ru documentation
See [ru_docs](ru_docs)

## License
MIT. See [LICENSE](LICENSE).
