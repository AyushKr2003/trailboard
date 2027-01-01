# Install the Chromium engine (CEF) Trailboard builds against on Windows, laid
# out the way the `cef` crate's build script expects: CEF's standard build,
# pinned and checked against its SHA-256. (The crate's own download reads
# CEF's whole build index, which has outgrown the crate's size limit.)
#
#   scripts\install-cef.ps1            # into $env:CEF_PATH, or %LOCALAPPDATA%\cef
#
# Set CEF_PATH to that folder before `cargo build`. Keep the pins in step
# with scripts/install-cef.sh and the `cef` version in crates/web/Cargo.toml.
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

$CEF_VERSION="156.0.26+g8ea0c73+chromium-156.0.8078.88"
$STD_SHA1="15d29eea209d857c22dc163706080295aea69b5c"
$STD_SHA256="2b0aa070793a6bb858b737f5edf9cb01a3ef7b9adcad5efe1e08affaf250f809"

$dir = "cef_binary_${CEF_VERSION}_windows64_minimal"
$name = "$dir.tar.bz2"
$url = "https://cef-builds.spotifycdn.com/" + $name.Replace('+', '%2B')
$target = if ($env:CEF_PATH) { $env:CEF_PATH } else { Join-Path $env:LOCALAPPDATA 'cef' }

$json = Join-Path $target 'archive.json'
if ((Test-Path $json) -and (Get-Content $json -Raw).Contains($STD_SHA256)) {
    Write-Output "CEF $CEF_VERSION is already in $target"
    exit 0
}
if ((Test-Path $target) -and (Get-ChildItem $target -Force | Select-Object -First 1)) {
    throw "$target isn't empty and holds another build; move it away first."
}

$work = "$target.partial"
if (Test-Path $work) { Remove-Item $work -Recurse -Force }
New-Item -ItemType Directory $work | Out-Null
$file = Join-Path $work 'cef.tar.bz2'
Write-Output "Downloading $name"
& "$env:SystemRoot\System32\curl.exe" -fsSL --retry 3 -o $file $url
if ($LASTEXITCODE) { throw "download failed: $url" }
if ((Get-FileHash $file -Algorithm SHA256).Hash -ne $STD_SHA256) { throw "the download doesn't match its SHA-256" }

Write-Output "Unpacking"
& "$env:SystemRoot\System32\tar.exe" -xf $file -C $work
if ($LASTEXITCODE) { throw "unpacking failed" }
$src = Join-Path $work $dir
New-Item -ItemType Directory -Force $target | Out-Null
foreach ($from in "$src\Release\*", "$src\Resources\*", "$src\CMakeLists.txt", "$src\cmake", "$src\include", "$src\libcef_dll", "$src\CREDITS.html") {
    Move-Item $from $target
}
# Written last: it marks a complete install.
@{ type = 'minimal'; name = $name; sha1 = $STD_SHA1; sha256 = $STD_SHA256 } | ConvertTo-Json -Compress | Set-Content $json -Encoding ascii
Remove-Item $work -Recurse -Force
Write-Output "CEF $CEF_VERSION is in $target"
