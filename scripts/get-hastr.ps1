# HATTR: installs the latest Hastr release on Windows, no build needed
# (PowerShell, as yourself, not as administrator):
#
#   irm https://raw.githubusercontent.com/mervancanturk/hastr/main/scripts/get-hastr.ps1 | iex
#
# Hastr goes to %LOCALAPPDATA%\Programs\hastr (next to Herdr's herdr-app folder,
# never over it), with a Start menu entry. Checked against the release's
# SHA256SUMS, then opened. From then on it updates itself (Settings > Updates).
# Setting up servers needs Git for Windows and Node (or WSL2): Hastr's welcome
# walks you through it.
# An existing install stays unless $env:HATTR_FORCE = "1".
$ErrorActionPreference = "Stop"
if ($env:OS -ne "Windows_NT") { throw "This installer is for Windows; on macOS and Linux use scripts/get-hastr." }
if ($env:PROCESSOR_ARCHITECTURE -ne "AMD64") { throw "Hastr for Windows is x86_64 only for now." }

$releases = $env:HATTR_RELEASES_URL
if (-not $releases) {
    # GitHub's releases/latest skips pre-releases (every Hastr is a beta for now): the newest hastr-v* tag.
    $tag = "hastr-v0.1.0-beta.1"
    try {
        $all = Invoke-RestMethod "https://api.github.com/repos/mervancanturk/hastr/releases?per_page=30"
        $first = $all | Where-Object { $_.tag_name -like "hastr-v*" -and -not $_.draft } | Select-Object -First 1
        if ($first) { $tag = $first.tag_name }
    } catch {}
    $releases = "https://github.com/mervancanturk/hastr/releases/download/$tag"
}
$app = Join-Path $env:LOCALAPPDATA "Programs\hastr"
if ((Test-Path -LiteralPath $app) -and -not $env:HATTR_FORCE) {
    Write-Host "Hastr is already in ${app}: it updates itself (Settings > Updates)."
    Write-Host 'To install over it anyway: $env:HATTR_FORCE = "1" (keeps your settings and machines).'
    exit 1
}

$tmp = Join-Path ([IO.Path]::GetTempPath()) "hastr-$([guid]::NewGuid().ToString('N'))"
New-Item -ItemType Directory -Path $tmp | Out-Null
try {
    $file = "Hastr-windows-x86_64.tar.gz"
    Write-Host "Downloading Hastr..."
    $ProgressPreference = "SilentlyContinue"
    Invoke-WebRequest -UseBasicParsing -Uri "$releases/$file" -OutFile (Join-Path $tmp $file)
    Invoke-WebRequest -UseBasicParsing -Uri "$releases/SHA256SUMS" -OutFile (Join-Path $tmp "SHA256SUMS")
    $want = (Get-Content (Join-Path $tmp "SHA256SUMS") | Where-Object { ($_ -split '\s+')[1] -eq $file } | ForEach-Object { ($_ -split '\s+')[0] }) | Select-Object -First 1
    $got = (Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $tmp $file)).Hash.ToLower()
    if (-not $want -or $want -ne $got) { throw "The download doesn't match SHA256SUMS: not installing it." }

    # Windows' own tar: Git's, often first on PATH, takes C:\ for a remote host.
    & (Join-Path $env:SystemRoot "System32\tar.exe") -xzf (Join-Path $tmp $file) -C $tmp
    if ($LASTEXITCODE) { throw "Couldn't unpack $file (tar exit $LASTEXITCODE)." }

    # Renaming the folder leaves an already running Hastr alive.
    New-Item -ItemType Directory -Path (Split-Path $app) -Force | Out-Null
    $old = "$app.old-$([guid]::NewGuid().ToString('N'))"
    if (Test-Path -LiteralPath $app) { Rename-Item -LiteralPath $app -NewName (Split-Path $old -Leaf) }
    Move-Item -LiteralPath (Join-Path $tmp "hastr") -Destination $app
    if (Test-Path -LiteralPath $old) {
        try { Remove-Item -LiteralPath $old -Recurse -Force } catch { Write-Warning "The previous Hastr remains at $old. Remove it after quitting Hastr." }
    }
} finally {
    Remove-Item -LiteralPath $tmp -Recurse -Force -ErrorAction SilentlyContinue
}

$exe = Join-Path $app "herdr-app.exe"
$menu = Join-Path ([Environment]::GetFolderPath("Programs")) "Hastr.lnk"
$link = (New-Object -ComObject WScript.Shell).CreateShortcut($menu)
$link.TargetPath = $exe
$link.WorkingDirectory = $env:USERPROFILE
$link.Description = "Terminals and coding agents, on this computer and your servers"
$link.Save()

$version = (& $exe --version) -replace '^herdr-app ', 'Hastr '
Write-Host "Installed $app ($version). Start menu: Hastr."
if ($env:HATTR_NO_OPEN) { exit 0 }
Start-Process -FilePath $exe -WorkingDirectory $env:USERPROFILE
