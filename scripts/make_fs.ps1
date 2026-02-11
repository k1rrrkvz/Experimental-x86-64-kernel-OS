$ErrorActionPreference = "Stop"

$root = Resolve-Path "$PSScriptRoot\.."
$imagePath = Join-Path $root "virtio.img"
$fsRoot = Join-Path $root "fs_root"

$sizeMiB = 16
$sectorSize = 512
$totalSectors = [int]($sizeMiB * 1024 * 1024 / $sectorSize)
$partStart = 2048
$partSectors = $totalSectors - $partStart
if ($partSectors -le 0) {
    throw "Partition size is invalid for $sizeMiB MiB image."
}

if (-not (Test-Path $fsRoot)) {
    New-Item -ItemType Directory -Force -Path $fsRoot | Out-Null
}

$helloPath = Join-Path $fsRoot "hello.txt"
Set-Content -NoNewline -Path $helloPath -Value "Hello from ext2`n"

$imgSizeBytes = $sizeMiB * 1024 * 1024
$fs = [System.IO.File]::Open($imagePath, [System.IO.FileMode]::Create, [System.IO.FileAccess]::ReadWrite, [System.IO.FileShare]::None)
$fs.SetLength($imgSizeBytes)

function Set-U32Le([byte[]]$buf, [int]$offset, [uint32]$value) {
    $buf[$offset] = [byte]($value -band 0xFF)
    $buf[$offset + 1] = [byte](($value -shr 8) -band 0xFF)
    $buf[$offset + 2] = [byte](($value -shr 16) -band 0xFF)
    $buf[$offset + 3] = [byte](($value -shr 24) -band 0xFF)
}

$mbr = New-Object byte[] 512
$partOffset = 446
$mbr[$partOffset] = 0x00
$mbr[$partOffset + 1] = 0xFF
$mbr[$partOffset + 2] = 0xFF
$mbr[$partOffset + 3] = 0xFF
$mbr[$partOffset + 4] = 0x83
$mbr[$partOffset + 5] = 0xFF
$mbr[$partOffset + 6] = 0xFF
$mbr[$partOffset + 7] = 0xFF
Set-U32Le $mbr ($partOffset + 8) ([uint32]$partStart)
Set-U32Le $mbr ($partOffset + 12) ([uint32]$partSectors)
$mbr[510] = 0x55
$mbr[511] = 0xAA

$fs.Position = 0
$fs.Write($mbr, 0, $mbr.Length)
$fs.Flush()
$fs.Close()

$partOffsetBytes = $partStart * $sectorSize
$partBytes = $partSectors * $sectorSize
$blocks = [int]($partBytes / 1024)

$msysRoot = if ($env:MSYS2_ROOT) { $env:MSYS2_ROOT } else { "C:\msys64" }
$mke2fs = Join-Path $msysRoot "usr\bin\mke2fs.exe"

if (Test-Path $mke2fs) {
    & $mke2fs -F -t ext2 -b 1024 -I 256 -E offset=$partOffsetBytes -d $fsRoot $imagePath $blocks
    if ($LASTEXITCODE -ne 0) {
        throw "mke2fs failed with exit code $LASTEXITCODE"
    }
} else {
    & wsl -e sh -lc "command -v mke2fs" | Out-Null
    if ($LASTEXITCODE -ne 0) {
        throw "mke2fs not found. Install e2fsprogs in WSL or MSYS2."
    }

    function Convert-ToWslPath([string]$path) {
        $path = $path -replace "\\", "/"
        if ($path -match "^([A-Za-z]):/(.*)") {
            return "/mnt/$($matches[1].ToLower())/$($matches[2])"
        }
        return $path
    }

    $imgWsl = Convert-ToWslPath $imagePath
    $rootWsl = Convert-ToWslPath $fsRoot
    $cmd = "mke2fs -F -t ext2 -b 1024 -I 256 -E offset=$partOffsetBytes -d '$rootWsl' '$imgWsl' $blocks"
    & wsl -e sh -lc $cmd
    if ($LASTEXITCODE -ne 0) {
        throw "mke2fs (WSL) failed with exit code $LASTEXITCODE"
    }
}

Write-Host "Created $imagePath with ext2 partition ($sizeMiB MiB, start LBA $partStart)"
