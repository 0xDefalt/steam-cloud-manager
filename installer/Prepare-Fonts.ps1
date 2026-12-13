[CmdletBinding()]
param([string] $OutputDirectory = 'target/cabinet-grotesk-fontshare')

$ErrorActionPreference = 'Stop'
$output = (New-Item -ItemType Directory -Path $OutputDirectory -Force).FullName
$files = @{
    'CabinetGrotesk-Regular.otf' = '893258BC136D7EC7487333FA4511F7C5794F6AD7C77EEE2437881C6DF985C0B1'
    'CabinetGrotesk-Bold.otf' = 'F3AA0CE9AF505408D9A0420515C6C26DC215130B56ACC057D24B3BFC2CDA292E'
    'FFL.txt' = '145E7FE2429A3336BA215C070EF722000E01348A3E1BAAA127E871BB5012F554'
}
$archive = Join-Path $output 'cabinet-grotesk.zip'
if (!(Test-Path -LiteralPath $archive -PathType Leaf)) {
    Invoke-WebRequest -Uri 'https://api.fontshare.com/v2/fonts/download/cabinet-grotesk' -OutFile "$archive.download" -TimeoutSec 45
    Move-Item -LiteralPath "$archive.download" -Destination $archive
}

$zip = [IO.Compression.ZipFile]::OpenRead($archive)
try {
    foreach ($name in $files.Keys) {
        $entries = @($zip.Entries | Where-Object Name -eq $name)
        if ($entries.Count -ne 1) { throw "Expected one $name in the Fontshare archive." }
        $stream = $entries[0].Open()
        try {
            $hash = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($stream))
            if ($hash -ne $files[$name]) { throw "The Fontshare file $name has changed. Review the font and license before updating the checksum." }
        } finally {
            $stream.Dispose()
        }
        [IO.Compression.ZipFileExtensions]::ExtractToFile($entries[0], (Join-Path $output $name), $true)
    }
} finally {
    $zip.Dispose()
}
$output
