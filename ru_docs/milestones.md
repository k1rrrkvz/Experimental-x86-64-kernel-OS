# Milestones

## Фаза 1: Загрузка и ранняя среда
- UEFI-загрузка (Limine или собственный EFI stub).
- Вход в 64-битный long mode, higher-half маппинг ядра.
- Инициализация GDT, IDT, TSS.
- Ранний вывод через VGA или serial.
- Panic handler и минимальный stack unwinder.

Критерии готовности:
- Ядро загружается в QEMU и печатает баннер версии без падений.

## Фаза 2: Управление памятью
- Физический аллокатор (buddy или простой стек на старте).
- 4-уровневая пагинация.
- Разделение kernel/user, canonical addressing.
- Lazy mapping, COW, demand paging.
- `kmalloc`/`kfree` с базовым hardening.

Критерии готовности:
- Стресс-тест `kmalloc` и минимальный userspace процесс на 0x400000.

## Фаза 3: Прерывания, таймер, многозадачность
- APIC/x2APIC, IOAPIC.
- HPET с fallback на PIT.
- Преемптивный планировщик и context switch.
- Вход в syscalls через `syscall/sysret`.

Критерии готовности:
- 10+ задач, preemption каждые 1-10 мс, fork bomb не валит систему.

## Фаза 4: Syscalls и совместимость с libc
- Таблица syscalls с macro-dispatch.
- VDSO для времени и pid.
- `clone`, `fork`, `execve`, `wait`, `exit`.
- Базовые файловые syscalls.
- ELF loader.

Критерии готовности:
- Запускается статически слинкованный hello-world на C или Rust.

## Фаза 5: Драйверы и устройства
- Перечисление PCI(e).
- Базовый `virtio-blk`.
- Опционально `virtio-net`.
- Framebuffer или VGA вывод.

Критерии готовности:
- Можно смонтировать ramdisk/tmpfs и читать/писать файлы.

## Фаза 6: VFS и файловые системы
- Слой VFS с inode/dentry/superblock.
- tmpfs.
- Простая дисковая FS (ext2 или rust-fatfs).

Критерии готовности:
- Работают mount/ls/cat/echo/mkdir.

## Фаза 7: Безопасность и производительность
- Sandboxing (Landlock-like).
- Seccomp-like фильтры.
- io_uring-like асинхронный I/O.
- Минимальный eBPF subset.
- Rust userspace (no_std + alloc).

Критерии готовности:
- Демонстрация enforced sandbox и бенчмарк async I/O.
