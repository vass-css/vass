# nFPM MSI deferred custom action. Runs elevated for per-machine installs.
$ErrorActionPreference = "Stop"

$installDir = [System.IO.Path]::GetFullPath((Join-Path $env:ProgramFiles "VASS")).TrimEnd("\")
$existing = [Environment]::GetEnvironmentVariable("Path", "Machine")
$entries = @()
if (-not [string]::IsNullOrWhiteSpace($existing)) {
    $entries = @($existing -split ";" | ForEach-Object { $_.Trim().TrimEnd("\") } | Where-Object { $_ })
}

$alreadyPresent = $false
foreach ($entry in $entries) {
    if ([string]::Equals($entry, $installDir, [StringComparison]::OrdinalIgnoreCase)) {
        $alreadyPresent = $true
        break
    }
}

if (-not $alreadyPresent) {
    $entries += $installDir
    [Environment]::SetEnvironmentVariable("Path", ($entries -join ";"), "Machine")
}
