$ErrorActionPreference = "Stop"

$root = Resolve-Path "$PSScriptRoot\.."
$isoPath = Join-Path $root "boot\kz_os.iso"
$diskPath = Join-Path $root "virtio.img"

if (-not (Test-Path $isoPath)) {
    throw "ISO not found: $isoPath. Run scripts/build.ps1 first."
}

function Find-FirmwareFile([string[]]$candidates) {
    foreach ($path in $candidates) {
        if ($path -and (Test-Path $path)) {
            return (Resolve-Path $path).Path
        }
    }
    return $null
}

$codeCandidates = @(
    $env:OVMF_CODE,
    "C:\Program Files\qemu\share\edk2-x86_64-code.fd",
    "C:\Program Files\qemu\share\OVMF_CODE.fd",
    "C:\Program Files\qemu\share\edk2\OVMF_CODE.fd"
)

$varsCandidates = @(
    $env:OVMF_VARS,
    "C:\Program Files\qemu\share\edk2-x86_64-vars.fd",
    "C:\Program Files\qemu\share\edk2-i386-vars.fd",
    "C:\Program Files\qemu\share\OVMF_VARS.fd",
    "C:\Program Files\qemu\share\edk2\OVMF_VARS.fd"
)

$ovmfCode = Find-FirmwareFile $codeCandidates
if (-not $ovmfCode) {
    throw "OVMF code firmware not found. Set OVMF_CODE env var or install OVMF."
}

$ovmfVarsTemplate = Find-FirmwareFile $varsCandidates
if (-not $ovmfVarsTemplate) {
    throw "OVMF vars firmware not found. Set OVMF_VARS env var or install OVMF."
}

$ovmfVars = Join-Path $root "boot\ovmf_vars.fd"
if (-not (Test-Path $ovmfVars)) {
    Copy-Item $ovmfVarsTemplate $ovmfVars
}

$driveArgs = @()
if (Test-Path $diskPath) {
    $driveArgs = @("-drive", "file=$diskPath,if=virtio,format=raw")
}

& qemu-system-x86_64 -machine q35 -m 512M -cpu qemu64,+pdpe1gb -drive "if=pflash,format=raw,readonly=on,file=$ovmfCode" -drive "if=pflash,format=raw,file=$ovmfVars" -cdrom $isoPath -boot d -serial stdio -no-reboot @driveArgs

if ($LASTEXITCODE -ne 0) {
    throw "qemu-system-x86_64 failed with exit code $LASTEXITCODE"
}
