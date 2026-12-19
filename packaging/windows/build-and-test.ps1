param(
    [Parameter(Mandatory = $true)][string]$BinaryPath,
    [Parameter(Mandatory = $true)][string]$Version,
    [Parameter(Mandatory = $true)][ValidateSet("x64", "arm64")][string]$Architecture,
    [Parameter(Mandatory = $true)][string]$OutputDirectory
)

$ErrorActionPreference = "Stop"
$BinaryPath = (Resolve-Path $BinaryPath).Path
$OutputDirectory = [System.IO.Path]::GetFullPath($OutputDirectory)
New-Item -ItemType Directory -Force $OutputDirectory | Out-Null
$targetTriple = if ($Architecture -eq "x64") { "x86_64-pc-windows-msvc" } else { "aarch64-pc-windows-msvc" }
$rawBinaryName = "vass-$targetTriple.exe"
Copy-Item $BinaryPath (Join-Path $OutputDirectory $rawBinaryName) -Force
if (-not (Test-Path $BinaryPath)) { throw "VASS binary not found: $BinaryPath" }

# Use official, version-pinned installers and verify Inno Setup Authenticode before execution.
$innoInstaller = Join-Path $env:RUNNER_TEMP "innosetup-7.1.1-x64.exe"
Invoke-WebRequest -Uri "https://github.com/jrsoftware/issrc/releases/download/is-7_1_1/innosetup-7.1.1-x64.exe" -OutFile $innoInstaller
$signature = Get-AuthenticodeSignature -FilePath $innoInstaller
if ($signature.Status -ne "Valid") {
    throw "Inno Setup Authenticode verification failed: $($signature.Status)"
}
$install = Start-Process -FilePath $innoInstaller -ArgumentList @("/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/SP-") -Wait -PassThru
if ($install.ExitCode -ne 0) {
    throw "Inno Setup installation failed with exit code $($install.ExitCode)"
}

$programFilesX86 = [Environment]::GetFolderPath([Environment+SpecialFolder]::ProgramFilesX86)
$candidates = @(
    (Join-Path $env:ProgramFiles "Inno Setup 7\ISCC.exe"),
    (Join-Path $programFilesX86 "Inno Setup 7\ISCC.exe")
)
$compiler = $candidates | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $compiler) { throw "Inno Setup 7 ISCC.exe was not found." }

# WiX CLI is pinned to the verified stable version used by this repository.
dotnet tool install --global wix --version 7.0.1
$dotnetTools = Join-Path $env:USERPROFILE ".dotnet\tools"
$env:PATH = "$dotnetTools;$env:PATH"
wix --version

$allowedArchitecture = if ($Architecture -eq "x64") { "x64compatible" } else { "arm64" }
$setupExe = Join-Path $OutputDirectory "VASS-$Version-windows-$Architecture-setup.exe"
& $compiler "/DAppVersion=$Version" "/DAppArchitecture=$Architecture" "/DAllowedArchitecture=$allowedArchitecture" "/DBinaryPath=$BinaryPath" "/O$OutputDirectory" "packaging/windows/vass.iss"
if ($LASTEXITCODE -ne 0 -or -not (Test-Path $setupExe)) {
    throw "Inno Setup failed to produce $setupExe"
}

$msi = Join-Path $OutputDirectory "VASS-$Version-windows-$Architecture.msi"
wix build "packaging/windows/vass.wxs" "-dVassVersion=$Version" "-dVassBinary=$BinaryPath" "-dVassPlatform=$Architecture" "-o$msi"
if ($LASTEXITCODE -ne 0 -or -not (Test-Path $msi)) {
    throw "WiX failed to produce $msi"
}

$portableStage = Join-Path $env:RUNNER_TEMP "vass-portable"
New-Item -ItemType Directory -Force $portableStage | Out-Null
Copy-Item $BinaryPath (Join-Path $portableStage "vass.exe")
Copy-Item README.md, LICENSE $portableStage
$zip = Join-Path $OutputDirectory "VASS-$Version-windows-$Architecture-portable.zip"
Compress-Archive -Path (Join-Path $portableStage "*") -DestinationPath $zip -Force

# Verify EXE install, CLI execution, PATH mutation and clean uninstallation.
$systemPathKey = "HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Environment"
$exeInstallDir = Join-Path $env:RUNNER_TEMP "vass-exe-install"
$exeProcess = Start-Process -FilePath $setupExe -ArgumentList @("/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/SP-", "/DIR=$exeInstallDir") -Wait -PassThru
if ($exeProcess.ExitCode -ne 0) { throw "EXE installer failed: $($exeProcess.ExitCode)" }
& (Join-Path $exeInstallDir "vass.exe") --version
$pathAfterExeInstall = (Get-ItemProperty -Path $systemPathKey -Name Path).Path
if (-not $pathAfterExeInstall.Contains($exeInstallDir, [StringComparison]::OrdinalIgnoreCase)) {
    throw "EXE installer did not add its directory to the system PATH."
}
$uninstaller = Join-Path $exeInstallDir "unins000.exe"
$uninstallExe = Start-Process -FilePath $uninstaller -ArgumentList @("/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART") -Wait -PassThru
if ($uninstallExe.ExitCode -ne 0) { throw "EXE uninstall failed: $($uninstallExe.ExitCode)" }
$pathAfterExeRemove = (Get-ItemProperty -Path $systemPathKey -Name Path).Path
if ($pathAfterExeRemove.Contains($exeInstallDir, [StringComparison]::OrdinalIgnoreCase)) {
    throw "EXE uninstaller left a stale system PATH entry."
}

# Verify MSI install, CLI execution, PATH mutation and clean uninstallation.
$installLog = Join-Path $env:RUNNER_TEMP "vass-msi-install.log"
$msiInstallArgs = @("/i", ('"' + $msi + '"'), "/qn", "/norestart", "/l*v", ('"' + $installLog + '"'))
$msiInstall = Start-Process -FilePath "msiexec.exe" -ArgumentList $msiInstallArgs -Wait -PassThru
if ($msiInstall.ExitCode -notin @(0, 3010)) { throw "MSI install failed: $($msiInstall.ExitCode)" }

$installedMsiExe = Join-Path $env:ProgramFiles "VASS\vass.exe"
if (-not (Test-Path $installedMsiExe)) { throw "MSI did not install vass.exe: $installedMsiExe" }
& $installedMsiExe --version
$pathAfterMsiInstall = (Get-ItemProperty -Path $systemPathKey -Name Path).Path
if (-not $pathAfterMsiInstall.Contains((Split-Path $installedMsiExe), [StringComparison]::OrdinalIgnoreCase)) {
    throw "MSI installer did not add VASS to the system PATH."
}

$removeLog = Join-Path $env:RUNNER_TEMP "vass-msi-remove.log"
$msiRemoveArgs = @("/x", ('"' + $msi + '"'), "/qn", "/norestart", "/l*v", ('"' + $removeLog + '"'))
$msiRemove = Start-Process -FilePath "msiexec.exe" -ArgumentList $msiRemoveArgs -Wait -PassThru
if ($msiRemove.ExitCode -notin @(0, 3010)) { throw "MSI uninstall failed: $($msiRemove.ExitCode)" }
if (Test-Path $installedMsiExe) { throw "MSI uninstaller left vass.exe behind." }
$pathAfterMsiRemove = (Get-ItemProperty -Path $systemPathKey -Name Path).Path
if ($pathAfterMsiRemove.Contains((Split-Path $installedMsiExe), [StringComparison]::OrdinalIgnoreCase)) {
    throw "MSI uninstaller left a stale system PATH entry."
}

$manifest = Join-Path $OutputDirectory "SHA256SUMS-windows-$Architecture.txt"
Get-ChildItem -File $OutputDirectory | Where-Object { $_.Name -ne (Split-Path $manifest -Leaf) } | ForEach-Object {
    $hash = (Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLower()
    "$hash  $($_.Name)" | Out-File -FilePath $manifest -Append -Encoding ascii
}
Write-Output "PASS: Windows $Architecture EXE/MSI build, install, CLI smoke test, PATH and uninstall checks."
