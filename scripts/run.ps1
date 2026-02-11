$ErrorActionPreference = "Stop"

$root = Resolve-Path "$PSScriptRoot\.."
$isoPath = Join-Path $root "boot\kz_os.iso"
$diskPath = Join-Path $root "virtio.img"

if (-not (Test-Path $isoPath)) {
    throw "ISO not found: $isoPath. Run scripts/build.ps1 first."
}

$driveArgs = @()
if (Test-Path $diskPath) {
    $driveArgs = @("-drive", "file=$diskPath,if=virtio,format=raw")
}

& qemu-system-x86_64 -machine q35 -m 512M -cpu qemu64,+pdpe1gb -cdrom $isoPath -boot d -serial stdio -no-reboot @driveArgs

if ($LASTEXITCODE -ne 0) {
    throw "qemu-system-x86_64 failed with exit code $LASTEXITCODE"
}
