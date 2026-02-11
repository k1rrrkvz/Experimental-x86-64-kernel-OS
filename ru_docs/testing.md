# План тестирования

- Unit-тесты для базовых алгоритмов в no_std crate (alloc в test harness).
- Интеграционные тесты в QEMU для boot, logging и panic paths (CPU с поддержкой 1GiB страниц, например `-cpu qemu64,+pdpe1gb`).
- Ручная проверка ring3 user-shell (ls/cat <path>).
- Дымовой тест serial shell: команды help/ls/cat/ticks и проверка эха.
- Дымовой тест PS/2 ввода: печатать в окне QEMU и видеть echo в user-space shell.
- Дымовой тест framebuffer console: убедиться, что текст виден в окне QEMU.
- Проверка курсора/очистки framebuffer: курсор-черта и Ctrl+L для очистки.
- Дымовой тест IRQ0/PIT: убедиться, что тики идут; логирование по умолчанию отключено.
- Регрессионные тесты для планировщика и аллокатора памяти.

## Проверка режимов загрузки

- BIOS (SeaBIOS): `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/run.ps1`
- UEFI (OVMF): `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/run_uefi.ps1`
	- При необходимости задать `OVMF_CODE`/`OVMF_VARS`.
- CSM (OVMF CSM): `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/run_csm.ps1`
	- При необходимости задать `OVMF_CSM_CODE`/`OVMF_CSM_VARS`.
