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
if (-not (Test-Path -LiteralPath $BinaryPath -PathType Leaf)) {
    throw "VASS binary not found: $BinaryPath"
}

$targetTriple = if ($Architecture -eq "x64") { "x86_64-pc-windows-msvc" } else { "aarch64-pc-windows-msvc" }
$rawBinaryName = "vass-$targetTriple.exe"
Copy-Item -LiteralPath $BinaryPath -Destination (Join-Path $OutputDirectory $rawBinaryName) -Force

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
$compiler = $candidates | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
if (-not $compiler) {
    throw "Inno Setup 7 ISCC.exe was not found."
}

$allowedArchitecture = if ($Architecture -eq "x64") { "x64compatible" } else { "arm64" }
$setupExe = Join-Path $OutputDirectory "VASS-$Version-windows-$Architecture-setup.exe"
& $compiler "/DAppVersion=$Version" "/DAppArchitecture=$Architecture" "/DAllowedArchitecture=$allowedArchitecture" "/DBinaryPath=$BinaryPath" "/O$OutputDirectory" (Join-Path $PSScriptRoot "vass.iss")
if ($LASTEXITCODE -ne 0 -or -not (Test-Path -LiteralPath $setupExe -PathType Leaf)) {
    throw "Inno Setup failed to produce $setupExe"
}

# WiX v7 CLI is the only MSI authoring/build tool used here. Pin the exact .NET tool version.
$dotnet = Get-Command dotnet -ErrorAction SilentlyContinue
if (-not $dotnet) {
    throw ".NET SDK is required to install the pinned WiX CLI."
}
# WiX 7.0.1 targets .NET 8; run its framework-dependent CLI on the supported .NET 10 runtime.
# The .NET 8 runtime reached end of support on 2026-11-10.
$env:DOTNET_ROLL_FORWARD = "Major"
$wixToolDirectory = Join-Path $env:RUNNER_TEMP "wix-cli-7.0.1"
if (Test-Path -LiteralPath $wixToolDirectory) {
    Remove-Item -LiteralPath $wixToolDirectory -Recurse -Force
}
New-Item -ItemType Directory -Force $wixToolDirectory | Out-Null
& $dotnet.Source tool install --tool-path $wixToolDirectory wix --version 7.0.1
if ($LASTEXITCODE -ne 0) {
    throw "Installing the pinned WiX CLI 7.0.1 failed."
}
$wix = Join-Path $wixToolDirectory "wix.exe"
if (-not (Test-Path -LiteralPath $wix -PathType Leaf)) {
    throw "WiX CLI executable was not installed at $wix"
}
& $wix --version
if ($LASTEXITCODE -ne 0) {
    throw "WiX CLI did not start successfully."
}

# Windows Installer accepts only major.minor.build; major/minor are 0..255 and build is 0..65535.
# Strip SemVer prerelease/build metadata used for temporary PR builds after validating the numeric triplet.
$versionMatch = [regex]::Match($Version, '^(?<major>0|[1-9]\d*)\.(?<minor>0|[1-9]\d*)\.(?<patch>0|[1-9]\d*)(?:[-+].*)?$')
if (-not $versionMatch.Success) {
    throw "Version '$Version' cannot be represented as a Windows Installer version."
}
$msiMajor = [int]$versionMatch.Groups["major"].Value
$msiMinor = [int]$versionMatch.Groups["minor"].Value
$msiPatch = [int]$versionMatch.Groups["patch"].Value
if ($msiMajor -gt 255 -or $msiMinor -gt 255 -or $msiPatch -gt 65535) {
    throw "Version '$Version' exceeds Windows Installer version limits (major/minor 0..255, build 0..65535)."
}
$msiVersion = "$msiMajor.$msiMinor.$msiPatch"

# Stage only files that belong in the MSI. WiX binds these as native MSI components.
$stage = Join-Path $env:RUNNER_TEMP "vass-wix-msi-stage"
if (Test-Path -LiteralPath $stage) {
    Remove-Item -LiteralPath $stage -Recurse -Force
}
New-Item -ItemType Directory -Force $stage | Out-Null
Copy-Item -LiteralPath $BinaryPath -Destination (Join-Path $stage "vass.exe") -Force
Copy-Item -LiteralPath (Join-Path $repoRoot "README.md") -Destination $stage -Force
Copy-Item -LiteralPath (Join-Path $repoRoot "LICENSE") -Destination $stage -Force
foreach ($requiredFile in @("vass.exe", "README.md", "LICENSE")) {
    $requiredPath = Join-Path $stage $requiredFile
    if (-not (Test-Path -LiteralPath $requiredPath -PathType Leaf)) {
        throw "WiX MSI staging file is missing: $requiredPath"
    }
}

$msi = Join-Path $OutputDirectory "VASS-$Version-windows-$Architecture.msi"
$wxs = Join-Path $PSScriptRoot "vass.wxs"

# Explicitly accept the WiX v7 OSMF EULA for this CI build, as authorized for this project.
# The direct flag is scoped to this build invocation and does not write a machine/user acceptance file.
& $wix build -acceptEula wix7 -arch $Architecture -d "SourceDir=$stage" -d "VassMsiVersion=$msiVersion" $wxs -o $msi
if ($LASTEXITCODE -ne 0 -or -not (Test-Path -LiteralPath $msi -PathType Leaf)) {
    throw "WiX 7 failed to build the Windows $Architecture MSI."
}

# Portable ZIP accompanies the native installers.
$portableStage = Join-Path $env:RUNNER_TEMP "vass-portable"
if (Test-Path -LiteralPath $portableStage) {
    Remove-Item -LiteralPath $portableStage -Recurse -Force
}
New-Item -ItemType Directory -Force $portableStage | Out-Null
Copy-Item -LiteralPath $BinaryPath -Destination (Join-Path $portableStage "vass.exe") -Force
Copy-Item -LiteralPath (Join-Path $repoRoot "README.md") -Destination $portableStage -Force
Copy-Item -LiteralPath (Join-Path $repoRoot "LICENSE") -Destination $portableStage -Force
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

# Verify WiX MSI install, CLI execution, system PATH registration and complete uninstall.
$msiInstallDir = Join-Path $env:ProgramFiles "VASS"
$installedMsiExe = Join-Path $msiInstallDir "vass.exe"
$installLog = Join-Path $env:RUNNER_TEMP "vass-wix-msi-install.log"
if (Test-Path -LiteralPath $installLog) {
    Remove-Item -LiteralPath $installLog -Force
}

# Let the MSI's authored ProgramFiles6432Folder choose the native Program Files
# directory for the selected x64/Arm64 package. Do not override INSTALLFOLDER.
# Start-Process waits for Windows Installer and keeps the MSI/log paths correctly quoted.
$quotedMsi = '"' + $msi.Replace('"', '""') + '"'
$quotedInstallLog = '"' + $installLog.Replace('"', '""') + '"'
$msiArguments = "/i $quotedMsi /qn /norestart /L*V! $quotedInstallLog"
$msiInstallProcess = Start-Process -FilePath (Join-Path $env:SystemRoot "System32\msiexec.exe") -ArgumentList $msiArguments -Wait -PassThru -WindowStyle Hidden
$msiInstallExitCode = $msiInstallProcess.ExitCode

if ($msiInstallExitCode -notin @(0, 3010)) {
    if (Test-Path -LiteralPath $installLog) {
        Get-Content -LiteralPath $installLog -Tail 160
    }
    throw "WiX MSI install failed: $msiInstallExitCode. See $installLog"
}

if (-not (Test-Path -LiteralPath $installLog -PathType Leaf)) {
    throw "Windows Installer returned $msiInstallExitCode but did not create the requested verbose log: $installLog"
}

if (-not (Test-Path -LiteralPath $installedMsiExe -PathType Leaf)) {
    Write-Output "WiX MSI install returned $msiInstallExitCode but the expected file is absent."
    Write-Output "INSTALLFOLDER requested: $msiInstallDir"
    Write-Output "===== Windows Installer verbose log (tail) ====="
    Get-Content -LiteralPath $installLog -Tail 240
    $programFilesX86ForDiagnostic = [Environment]::GetFolderPath([Environment+SpecialFolder]::ProgramFilesX86)
    foreach ($candidateRoot in @($env:ProgramFiles, $programFilesX86ForDiagnostic, $env:ProgramW6432)) {
        if ($candidateRoot -and (Test-Path -LiteralPath $candidateRoot)) {
            Get-ChildItem -LiteralPath $candidateRoot -Directory -Filter "VASS" -ErrorAction SilentlyContinue |
                ForEach-Object { Get-ChildItem -LiteralPath $_.FullName -Force | Format-Table FullName, Length }
        }
    }
    throw "WiX MSI did not install vass.exe: $installedMsiExe"
}
& $installedMsiExe --version
if ($LASTEXITCODE -ne 0) {
    throw "WiX MSI-installed binary did not return success for --version."
}
$pathAfterMsiInstall = (Get-ItemProperty -Path $systemPathKey -Name Path).Path
if (-not $pathAfterMsiInstall.Contains($msiInstallDir, [StringComparison]::OrdinalIgnoreCase)) {
    throw "WiX MSI did not add VASS to the system PATH."
}

$runningVass = @(Get-Process -Name "vass" -ErrorAction SilentlyContinue)
if ($runningVass.Count -gt 0) {
    $processIds = ($runningVass | ForEach-Object { $_.Id }) -join ", "
    throw "VASS CLI process is still running before MSI uninstall. Process IDs: $processIds"
}

$removeLog = Join-Path $env:RUNNER_TEMP "vass-wix-msi-remove.log"
if (Test-Path -LiteralPath $removeLog) {
    Remove-Item -LiteralPath $removeLog -Force
}
$quotedRemoveLog = '"' + $removeLog.Replace('"', '""') + '"'
$removeArguments = "/x $quotedMsi /qn /norestart /L*V! $quotedRemoveLog"
$msiRemoveProcess = Start-Process -FilePath (Join-Path $env:SystemRoot "System32\\msiexec.exe") -ArgumentList $removeArguments -Wait -PassThru -WindowStyle Hidden
$msiRemoveExitCode = $msiRemoveProcess.ExitCode
if ($msiRemoveExitCode -notin @(0, 3010)) {
    if (Test-Path -LiteralPath $removeLog) {
        Write-Output "===== Windows Installer uninstall log (tail) ====="
        Get-Content -LiteralPath $removeLog -Tail 240
    }
    throw "WiX MSI uninstall failed: $msiRemoveExitCode. See $removeLog"
}
if (-not (Test-Path -LiteralPath $removeLog -PathType Leaf)) {
    throw "Windows Installer returned $msiRemoveExitCode but did not create the requested uninstall log: $removeLog"
}
if (Test-Path -LiteralPath $installedMsiExe -PathType Leaf) {
    Write-Output "WiX MSI uninstall returned $msiRemoveExitCode but vass.exe remains."
    Get-Item -LiteralPath $installedMsiExe | Format-List FullName, Length, LastWriteTime, Attributes
    Write-Output "===== Windows Installer uninstall log (tail) ====="
    Get-Content -LiteralPath $removeLog -Tail 300
    throw "WiX MSI uninstall left vass.exe behind: $installedMsiExe"
}
$pathAfterMsiRemove = (Get-ItemProperty -Path $systemPathKey -Name Path).Path
if ($pathAfterMsiRemove.Contains($msiInstallDir, [StringComparison]::OrdinalIgnoreCase)) {
    throw "WiX MSI uninstall left a stale system PATH entry."
}

# Checksum every platform artifact (including the raw npm-installable executable).
$manifest = Join-Path $OutputDirectory "SHA256SUMS-windows-$Architecture.txt"
Get-ChildItem -File $OutputDirectory | Where-Object { $_.Name -ne (Split-Path $manifest -Leaf) } | ForEach-Object {
    $hash = (Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLower()
    "$hash  $($_.Name)" | Out-File -FilePath $manifest -Append -Encoding ascii
}
Write-Output "PASS: Windows $Architecture EXE (Inno Setup), MSI (WiX 7), install, CLI, PATH and uninstall checks."
