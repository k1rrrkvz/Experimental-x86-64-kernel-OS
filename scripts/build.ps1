param(
    [switch]$NoIdle
)

$ErrorActionPreference = "Stop"

$root = Resolve-Path "$PSScriptRoot\.."
$kernelOut = Join-Path $root "target\x86_64-unknown-none\release\kz_kernel"
$kernelElf = Join-Path $root "boot\kernel.elf"

Write-Host "Building kernel (release)..."
$cargoArgs = @(
    "+nightly",
    "build",
    "-p",
    "kz_kernel",
    "--release",
    "-Zbuild-std=core,alloc,compiler_builtins",
    "-Zbuild-std-features=compiler-builtins-mem"
)
if ($NoIdle) {
    $cargoArgs += "--no-default-features"
}

cargo @cargoArgs

if ($LASTEXITCODE -ne 0) {
    throw "cargo build failed with exit code $LASTEXITCODE"
}

if (-not (Test-Path $kernelOut)) {
    throw "Kernel output not found: $kernelOut"
}

Copy-Item -Force $kernelOut $kernelElf

$limineDir = Join-Path $root "boot\limine"
$limineBiosSys = Join-Path $limineDir "limine-bios.sys"
$limineBiosCd = Join-Path $limineDir "limine-bios-cd.bin"
$limineUefiCd = Join-Path $limineDir "limine-uefi-cd.bin"
$limineEfi = Join-Path $limineDir "BOOTX64.EFI"
$initrdPath = Join-Path $root "boot\initrd.bin"

foreach ($path in @($limineBiosSys, $limineBiosCd, $limineUefiCd, $limineEfi)) {
    if (-not (Test-Path $path)) {
        throw "Missing Limine file: $path. See boot/limine/README.md"
    }
}
if (-not (Test-Path $initrdPath)) {
    throw "Missing initrd file: $initrdPath"
}

$isoRoot = Join-Path $root "boot\iso_root"
$isoBoot = Join-Path $isoRoot "boot"
$isoEfiBoot = Join-Path $isoRoot "EFI\BOOT"
$isoBootLimine = Join-Path $isoBoot "limine"

New-Item -ItemType Directory -Force -Path $isoBoot | Out-Null
New-Item -ItemType Directory -Force -Path $isoEfiBoot | Out-Null
New-Item -ItemType Directory -Force -Path $isoBootLimine | Out-Null

Copy-Item -Force (Join-Path $root "boot\limine.cfg") (Join-Path $isoBoot "limine.cfg")
Copy-Item -Force (Join-Path $root "boot\limine.cfg") (Join-Path $isoRoot "limine.cfg")
Copy-Item -Force (Join-Path $root "boot\limine.cfg") (Join-Path $isoBoot "LIMINE.CFG")
Copy-Item -Force (Join-Path $root "boot\limine.cfg") (Join-Path $isoRoot "LIMINE.CFG")

# Limine 10.x uses limine.conf and scans a few candidate locations.
$limineConf = Join-Path $root "boot\limine.conf"
if (-not (Test-Path $limineConf)) {
    throw "Missing Limine config: $limineConf"
}
Copy-Item -Force $limineConf (Join-Path $isoRoot "limine.conf")
Copy-Item -Force $limineConf (Join-Path $isoBoot "limine.conf")
Copy-Item -Force $limineConf (Join-Path $isoBootLimine "limine.conf")

Copy-Item -Force $kernelElf (Join-Path $isoBoot "kernel.elf")
Copy-Item -Force $initrdPath (Join-Path $isoBoot "initrd.bin")
Copy-Item -Force $limineBiosSys (Join-Path $isoBoot "limine-bios.sys")
Copy-Item -Force $limineBiosCd (Join-Path $isoBoot "limine-bios-cd.bin")
Copy-Item -Force $limineUefiCd (Join-Path $isoBoot "limine-uefi-cd.bin")
Copy-Item -Force $limineEfi (Join-Path $isoEfiBoot "BOOTX64.EFI")

$isoPath = Join-Path $root "boot\kz_os.iso"

Write-Host "Building ISO..."
$cygpath = $null
if ($env:MSYS2_ROOT) {
    $cygpath = Join-Path $env:MSYS2_ROOT "usr\bin\cygpath.exe"
}
if (-not $cygpath -or -not (Test-Path $cygpath)) {
    $cygpath = "C:\msys64\usr\bin\cygpath.exe"
}
if (-not (Test-Path $cygpath)) {
    throw "cygpath.exe not found. Ensure MSYS2 is installed and on PATH."
}

$isoRootPosix = & $cygpath -u $isoRoot
$isoPathPosix = & $cygpath -u $isoPath

& xorriso -as mkisofs `
    -R -J `
    -b boot/limine-bios-cd.bin `
    -no-emul-boot -boot-load-size 4 -boot-info-table `
    --efi-boot boot/limine-uefi-cd.bin `
    -efi-boot-part --efi-boot-image --protective-msdos-label `
    -o $isoPathPosix $isoRootPosix

if ($LASTEXITCODE -ne 0) {
    throw "xorriso failed with exit code $LASTEXITCODE"
}

Write-Host "ISO created: $isoPath"
