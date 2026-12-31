param(
    [Parameter(Mandatory=$true)][int]$ParentPid,
    [Parameter(Mandatory=$true)][string]$ZipPath,
    [Parameter(Mandatory=$true)][string]$InstallDirectory,
    [Parameter(Mandatory=$true)][string]$ExecutablePath
)

$ErrorActionPreference = "Stop"

try {
    Wait-Process -Id $ParentPid -ErrorAction SilentlyContinue
    $stage = Join-Path $env:TEMP ("xdgamers-websim-client-update-" + [guid]::NewGuid().ToString("N"))
    New-Item -ItemType Directory -Path $stage | Out-Null
    Expand-Archive -LiteralPath $ZipPath -DestinationPath $stage -Force

    # The release archive contains the complete CEF application bundle at its root.
    Get-ChildItem -LiteralPath $stage -Force | ForEach-Object {
        Copy-Item -LiteralPath $_.FullName -Destination $InstallDirectory -Recurse -Force
    }

    Remove-Item -LiteralPath $stage -Recurse -Force
    Remove-Item -LiteralPath $ZipPath -Force -ErrorAction SilentlyContinue
    Start-Process -FilePath $ExecutablePath -WorkingDirectory $InstallDirectory
}
catch {
    Write-Error ("Update failed: " + $_.Exception.Message)
    exit 1
}
