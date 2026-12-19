param(
    [Parameter(Mandatory = $true)][string]$BinaryPath,
    [Parameter(Mandatory = $true)][string]$Version,
    [Parameter(Mandatory = $true)][ValidateSet("x64", "arm64")][string]$Architecture,
    [Parameter(Mandatory = $true)][string]$OutputDirectory
)

$ErrorActionPreference = "Stop"
$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
$BinaryPath = (Resolve-Path $BinaryPath).Path
$OutputDirectory = [System.IO.Path]::GetFullPath($OutputDirectory)
New-Item -ItemType Directory -Force $OutputDirectory | Out-Null
if (-not (Test-Path $BinaryPath -PathType Leaf)) {
    throw "VASS binary not found: $BinaryPath"
}

$targetTriple = if ($Architecture -eq "x64") { "x86_64-pc-windows-msvc" } else { "aarch64-pc-windows-msvc" }
$rawBinaryName = "vass-$targetTriple.exe"
Copy-Item $BinaryPath (Join-Path $OutputDirectory $rawBinaryName) -Force

# Inno Setup builds the interactive Setup EXE. Verify its publisher signature before execution.
$innoInstaller = Join-Path $env:RUNNER_TEMP "innosetup-7.1.1-x64.exe"
Invoke-WebRequest -Uri "https://github.com/jrsoftware/issrc/releases/download/is-7_1_1/innosetup-7.1.1-x64.exe" -OutFile $innoInstaller
$signature = Get-AuthenticodeSignature -FilePath $innoInstaller
if ($signature.Status -ne "Valid") {
    throw "Inno Setup Authenticode verification failed: $($signature.Status)"
}
$innoInstall = Start-Process -FilePath $innoInstaller -ArgumentList @("/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/SP-") -Wait -PassThru
if ($innoInstall.ExitCode -ne 0) {
    throw "Inno Setup installation failed with exit code $($innoInstall.ExitCode)"
}

$programFilesX86 = [Environment]::GetFolderPath([Environment+SpecialFolder]::ProgramFilesX86)
$candidates = @(
    (Join-Path $env:ProgramFiles "Inno Setup 7\ISCC.exe"),
    (Join-Path $programFilesX86 "Inno Setup 7\ISCC.exe")
)
$compiler = $candidates | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $compiler) {
    throw "Inno Setup 7 ISCC.exe was not found."
}

$allowedArchitecture = if ($Architecture -eq "x64") { "x64compatible" } else { "arm64" }
$setupExe = Join-Path $OutputDirectory "VASS-$Version-windows-$Architecture-setup.exe"
& $compiler "/DAppVersion=$Version" "/DAppArchitecture=$Architecture" "/DAllowedArchitecture=$allowedArchitecture" "/DBinaryPath=$BinaryPath" "/O$OutputDirectory" (Join-Path $PSScriptRoot "vass.iss")
if ($LASTEXITCODE -ne 0 -or -not (Test-Path $setupExe)) {
    throw "Inno Setup failed to produce $setupExe"
}

# Build the MSI with nFPM's native Go packager. No WiX Toolset or OSMF fee is required.
$goVersion = (& go version)
if ($LASTEXITCODE -ne 0 -or -not $goVersion) {
    throw "Go toolchain is required to build the nFPM MSI packager."
}
$nFpmBin = Join-Path $env:RUNNER_TEMP "nfpm-bin"
New-Item -ItemType Directory -Force $nFpmBin | Out-Null
$env:GOBIN = $nFpmBin
& go install github.com/goreleaser/nfpm/v2/cmd/nfpm@v2.49.0
if ($LASTEXITCODE -ne 0) {
    throw "Installing nFPM v2.49.0 failed."
}
$nFpm = Join-Path $nFpmBin "nfpm.exe"
if (-not (Test-Path $nFpm)) {
    throw "nFPM executable was not produced: $nFpm"
}
& $nFpm --version
if ($LASTEXITCODE -ne 0) {
    throw "nFPM did not start successfully."
}

# nFPM reads content/script sources relative to the current working directory.
$stage = Join-Path $env:RUNNER_TEMP "vass-msi-stage"
if (Test-Path $stage) {
    Remove-Item $stage -Recurse -Force
}
New-Item -ItemType Directory -Force $stage | Out-Null
Copy-Item -LiteralPath $BinaryPath -Destination (Join-Path $stage "vass.exe") -Force
Copy-Item -LiteralPath @(
    (Join-Path $repoRoot "README.md"),
    (Join-Path $repoRoot "LICENSE")
) -Destination $stage -Force
Copy-Item -LiteralPath (Join-Path $PSScriptRoot "msi-postinstall.ps1") -Destination (Join-Path $stage "postinstall.ps1") -Force
Copy-Item -LiteralPath (Join-Path $PSScriptRoot "msi-preremove.ps1") -Destination (Join-Path $stage "preremove.ps1") -Force

foreach ($requiredFile in @("vass.exe", "README.md", "LICENSE", "postinstall.ps1", "preremove.ps1")) {
    $requiredPath = Join-Path $stage $requiredFile
    if (-not (Test-Path -LiteralPath $requiredPath -PathType Leaf)) {
        throw "MSI staging file is missing: $requiredPath"
    }
}

$env:ARCH = if ($Architecture -eq "x64") { "amd64" } else { "arm64" }
$env:MSI_ARCH = $Architecture
$env:VERSION = $Version
$msiConfig = (Resolve-Path (Join-Path $PSScriptRoot "nfpm.msi.yaml")).Path
Push-Location $stage
try {
    & $nFpm package --config $msiConfig --packager msi --target $OutputDirectory
    if ($LASTEXITCODE -ne 0) {
        throw "nFPM failed to build the Windows MSI."
    }
}
finally {
    Pop-Location
}

$builtMsi = @(Get-ChildItem -Path $OutputDirectory -Filter "*.msi" -File)
if ($builtMsi.Count -ne 1) {
    throw "Expected exactly one nFPM MSI, found $($builtMsi.Count)."
}
$msi = Join-Path $OutputDirectory "VASS-$Version-windows-$Architecture.msi"
if ($builtMsi[0].FullName -ne $msi) {
    Move-Item -LiteralPath $builtMsi[0].FullName -Destination $msi -Force
}

# Portable ZIP accompanies the native installers.
$portableStage = Join-Path $env:RUNNER_TEMP "vass-portable"
if (Test-Path $portableStage) {
    Remove-Item $portableStage -Recurse -Force
}
New-Item -ItemType Directory -Force $portableStage | Out-Null
Copy-Item -LiteralPath $BinaryPath -Destination (Join-Path $portableStage "vass.exe") -Force
Copy-Item -LiteralPath @(
    (Join-Path $repoRoot "README.md"),
    (Join-Path $repoRoot "LICENSE")
) -Destination $portableStage -Force
$zip = Join-Path $OutputDirectory "VASS-$Version-windows-$Architecture-portable.zip"
Compress-Archive -Path (Join-Path $portableStage "*") -DestinationPath $zip -Force

# Verify EXE install, CLI execution, PATH registration and clean uninstallation.
$systemPathKey = "HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Environment"
$exeInstallDir = Join-Path $env:RUNNER_TEMP "vass-exe-install"
$exeProcess = Start-Process -FilePath $setupExe -ArgumentList @("/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/SP-", "/DIR=$exeInstallDir") -Wait -PassThru
if ($exeProcess.ExitCode -ne 0) {
    throw "EXE installer failed: $($exeProcess.ExitCode)"
}
& (Join-Path $exeInstallDir "vass.exe") --version
if ($LASTEXITCODE -ne 0) {
    throw "Installed EXE binary did not return success for --version."
}
$pathAfterExeInstall = (Get-ItemProperty -Path $systemPathKey -Name Path).Path
if (-not $pathAfterExeInstall.Contains($exeInstallDir, [StringComparison]::OrdinalIgnoreCase)) {
    throw "EXE installer did not add its directory to the system PATH."
}
$uninstaller = Join-Path $exeInstallDir "unins000.exe"
$uninstallExe = Start-Process -FilePath $uninstaller -ArgumentList @("/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART") -Wait -PassThru
if ($uninstallExe.ExitCode -ne 0) {
    throw "EXE uninstall failed: $($uninstallExe.ExitCode)"
}
$pathAfterExeRemove = (Get-ItemProperty -Path $systemPathKey -Name Path).Path
if ($pathAfterExeRemove.Contains($exeInstallDir, [StringComparison]::OrdinalIgnoreCase)) {
    throw "EXE uninstaller left a stale system PATH entry."
}

# Verify MSI install, execute, PATH registration and clean uninstall.
$installLog = Join-Path $env:RUNNER_TEMP "vass-msi-install.log"
$msiInstallArgs = @("/i", ('"' + $msi + '"'), "/qn", "/norestart", "/l*v", ('"' + $installLog + '"'))
$msiInstall = Start-Process -FilePath "msiexec.exe" -ArgumentList $msiInstallArgs -Wait -PassThru
if ($msiInstall.ExitCode -notin @(0, 3010)) {
    throw "MSI install failed: $($msiInstall.ExitCode). See $installLog"
}

$installedMsiExe = Join-Path $env:ProgramFiles "VASS\vass.exe"
if (-not (Test-Path $installedMsiExe)) {
    throw "MSI did not install vass.exe: $installedMsiExe"
}
& $installedMsiExe --version
if ($LASTEXITCODE -ne 0) {
    throw "MSI-installed binary did not return success for --version."
}
$pathAfterMsiInstall = (Get-ItemProperty -Path $systemPathKey -Name Path).Path
if (-not $pathAfterMsiInstall.Contains((Split-Path $installedMsiExe), [StringComparison]::OrdinalIgnoreCase)) {
    throw "MSI postinstall action did not add VASS to the system PATH."
}

$removeLog = Join-Path $env:RUNNER_TEMP "vass-msi-remove.log"
$msiRemoveArgs = @("/x", ('"' + $msi + '"'), "/qn", "/norestart", "/l*v", ('"' + $removeLog + '"'))
$msiRemove = Start-Process -FilePath "msiexec.exe" -ArgumentList $msiRemoveArgs -Wait -PassThru
if ($msiRemove.ExitCode -notin @(0, 3010)) {
    throw "MSI uninstall failed: $($msiRemove.ExitCode). See $removeLog"
}
if (Test-Path $installedMsiExe) {
    throw "MSI uninstall left vass.exe behind."
}
$pathAfterMsiRemove = (Get-ItemProperty -Path $systemPathKey -Name Path).Path
if ($pathAfterMsiRemove.Contains((Split-Path $installedMsiExe), [StringComparison]::OrdinalIgnoreCase)) {
    throw "MSI preremove action left a stale system PATH entry."
}

# Checksum every platform artifact (including the raw npm-installable executable).
$manifest = Join-Path $OutputDirectory "SHA256SUMS-windows-$Architecture.txt"
Get-ChildItem -File $OutputDirectory | Where-Object { $_.Name -ne (Split-Path $manifest -Leaf) } | ForEach-Object {
    $hash = (Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLower()
    "$hash  $($_.Name)" | Out-File -FilePath $manifest -Append -Encoding ascii
}
Write-Output "PASS: Windows $Architecture EXE/MSI build, install, CLI, PATH and uninstall checks."
