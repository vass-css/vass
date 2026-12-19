# nFPM MSI deferred custom action. Remove only VASS's own PATH entry.
$ErrorActionPreference = "Stop"

$installDir = [System.IO.Path]::GetFullPath((Join-Path $env:ProgramFiles "VASS")).TrimEnd("\")
$existing = [Environment]::GetEnvironmentVariable("Path", "Machine")
if ([string]::IsNullOrWhiteSpace($existing)) {
    exit 0
}

$entries = @($existing -split ";" | ForEach-Object { $_.Trim() } | Where-Object {
    $_ -and -not [string]::Equals(
        $_.TrimEnd("\"),
        $installDir,
        [StringComparison]::OrdinalIgnoreCase
    )
})
[Environment]::SetEnvironmentVariable("Path", ($entries -join ";"), "Machine")
