param([Parameter(Mandatory)][string]$Version)
$ErrorActionPreference = 'Stop'
$name = "OxyPaint-$Version-windows-x86_64"
New-Item -ItemType Directory -Path dist -Force | Out-Null
$zip = "dist/$name-portable.zip"
Compress-Archive -Path target/release/oxypaint.exe,README.md -DestinationPath $zip
& "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe" "/DAppVersion=$Version" packaging/windows/oxypaint.iss
if ($LASTEXITCODE -ne 0) { throw "Inno Setup failed with $LASTEXITCODE" }

function Test-OxyPaintBinary([string]$Folder) {
    $binary = Join-Path $Folder 'OxyPaint.exe'
    $out = Join-Path $env:RUNNER_TEMP 'oxypaint-version.txt'
    $proc = Start-Process -FilePath $binary -ArgumentList '--version' -RedirectStandardOutput $out -Wait -PassThru
    if ($proc.ExitCode -ne 0 -or (Get-Content $out -Raw).Trim() -ne "OxyPaint $Version") {
        throw "Version check failed for $binary"
    }
}

$portable = Join-Path $env:RUNNER_TEMP 'OxyPaint portable'
Expand-Archive $zip -DestinationPath $portable
Test-OxyPaintBinary $portable

$dest = Join-Path $env:RUNNER_TEMP 'OxyPaint installed'
$setup = Get-Item "dist/$name-setup.exe"
$flags = '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART'
$proc = Start-Process $setup.FullName -ArgumentList "$flags /DIR=`"$dest`"" -Wait -PassThru
if ($proc.ExitCode -ne 0) { throw "Setup failed with $($proc.ExitCode)" }
Test-OxyPaintBinary $dest
$proc = Start-Process (Join-Path $dest 'unins000.exe') -ArgumentList $flags -Wait -PassThru
if ($proc.ExitCode -ne 0 -or (Test-Path (Join-Path $dest 'OxyPaint.exe'))) {
    throw 'Uninstall failed'
}
