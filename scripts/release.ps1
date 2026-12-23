# Builds the program and writes it with its checksum to releases/.
$ErrorActionPreference = 'Stop'
$project = Split-Path -Parent $PSScriptRoot
$version = [regex]::Match((Get-Content -LiteralPath "$project\Cargo.toml" -Raw), '(?m)^version = "([^"]+)"').Groups[1].Value
$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $project 'target' }

# Keeps the builder's user folder out of the published executable.
$flags = "target.x86_64-pc-windows-msvc.rustflags=['--remap-path-prefix=$env:USERPROFILE=~']"

Push-Location -LiteralPath $project
try {
    cargo build --release --locked --bin snow-fix-installer --config $flags
    if ($LASTEXITCODE -ne 0) { throw 'The build failed.' }

    $releases = Join-Path $project 'releases'
    New-Item -ItemType Directory -Force -Path $releases | Out-Null
    $output = Join-Path $releases "Realistic-Winter-Snow-Overhaul-Snow-Fix-$version.exe"
    Copy-Item -LiteralPath (Join-Path $target 'release\snow-fix-installer.exe') -Destination $output -Force
    $hash = (Get-FileHash -LiteralPath $output -Algorithm SHA256).Hash.ToLower()
    "$hash  $(Split-Path $output -Leaf)" | Set-Content -LiteralPath (Join-Path $releases 'SHA256SUMS.txt') -Encoding ascii
    Write-Output "Created: $output"
}
finally {
    Pop-Location
}
