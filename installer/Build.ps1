[CmdletBinding()]
param(
    [Parameter(Mandatory)][string] $ReleaseDirectory,
    [string] $OutputDirectory = 'target/installers',
    [string] $Wix = 'wix',
    [string] $BalExtension = 'WixToolset.BootstrapperApplications.wixext'
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$root = Split-Path -Parent $PSScriptRoot
$release = (Resolve-Path -LiteralPath $ReleaseDirectory).Path
$output = (New-Item -ItemType Directory -Path $OutputDirectory -Force).FullName
$metadata = cargo metadata --manifest-path (Join-Path $root 'Cargo.toml') --locked --no-deps --format-version 1 | ConvertFrom-Json
$version = ($metadata.packages | Where-Object name -eq 'defalts-steam-cloud-manager').version
if ($version -notmatch '^(0|[1-9][0-9]{0,2})\.(0|[1-9][0-9]{0,2})\.(0|[1-9][0-9]{0,4})$' -or
    [int]$Matches[1] -gt 255 -or [int]$Matches[2] -gt 255 -or [int]$Matches[3] -gt 65535) {
    throw "Cargo version '$version' must be a stable Windows Installer version (max 255.255.65535)."
}

$dll = @(Get-ChildItem -LiteralPath (Join-Path $release 'build') -Recurse -File -Filter 'steam_api64.dll')
if ($dll.Count -ne 1) {
    throw "Expected one Steamworks redistributable in '$release/build', found $($dll.Count). Use a fresh Cargo target directory."
}
$fontLicense = @(Get-ChildItem -LiteralPath (Join-Path $release 'build') -Recurse -File -Filter "ui-font-$version-license.txt")
if ($fontLicense.Count -ne 1) {
    throw "Expected one license for the typeface embedded in version $version. Use a fresh Cargo target directory."
}

function Invoke-Wix {
    if ($Wix.EndsWith('.dll', [StringComparison]::OrdinalIgnoreCase)) {
        & dotnet $Wix @args
    } else {
        & $Wix @args
    }
}

$payload = (New-Item -ItemType Directory -Path (Join-Path $output 'payload') -Force).FullName
Copy-Item -LiteralPath (Join-Path $release 'defalts-steam-cloud-manager.exe'), $dll[0].FullName -Destination $payload
Copy-Item -LiteralPath (Join-Path $root 'LICENSE') -Destination (Join-Path $payload 'LICENSE.txt')
Copy-Item -LiteralPath $fontLicense[0].FullName -Destination (Join-Path $payload 'Typeface-LICENSE.txt')

$name = "defalts-steam-cloud-manager-$version-setup"
$msi = Join-Path $output "$name.msi"
$exe = Join-Path $output "$name.exe"
Invoke-Wix build (Join-Path $PSScriptRoot 'Package.wxs') -arch x64 -d "Version=$version" -d "Payload=$payload" -o $msi
Invoke-Wix build (Join-Path $PSScriptRoot 'Bundle.wxs') -arch x64 -ext $BalExtension -d "Version=$version" -d "MsiPath=$msi" -o $exe
Get-Item -LiteralPath $msi, $exe
