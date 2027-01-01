# Installs Quartile on Windows:
#   irm https://raw.githubusercontent.com/yigit-art/quartile/main/install.ps1 | iex
# $env:QUARTILE_HOME changes the folder, $env:QUARTILE_VERSION picks a version such as v0.2.0.
& {
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue'
    $releases = 'https://github.com/yigit-art/quartile/releases'
    $from = if ($env:QUARTILE_VERSION) { "$releases/download/$env:QUARTILE_VERSION" } else { "$releases/latest/download" }
    $quartileHome = if ($env:QUARTILE_HOME) { $env:QUARTILE_HOME } else { Join-Path $env:LOCALAPPDATA 'Quartile' }
    $bin = Join-Path $quartileHome 'bin'
    # Windows on Arm runs this version too.
    $file = 'quartile-x86_64-pc-windows-msvc.zip'

    $tmp = Join-Path ([IO.Path]::GetTempPath()) ([Guid]::NewGuid())
    New-Item -ItemType Directory $tmp | Out-Null
    try {
        $zip = Join-Path $tmp $file
        Write-Host "Downloading $from/$file"
        Invoke-WebRequest "$from/$file" -OutFile $zip -UseBasicParsing
        Invoke-WebRequest "$from/$file.sha256" -OutFile "$zip.sha256" -UseBasicParsing
        $want = ((Get-Content "$zip.sha256" -Raw).Trim() -split '\s+')[0]
        if ((Get-FileHash $zip -Algorithm SHA256).Hash -ne $want) { throw 'The download is damaged. Please try again.' }
        Expand-Archive $zip $tmp
        New-Item -ItemType Directory -Force $bin | Out-Null
        Copy-Item (Join-Path $tmp 'quartile.exe') $bin -Force
    } finally {
        Remove-Item $tmp -Recurse -Force
    }
    Write-Host "Installed $(& (Join-Path $bin 'quartile.exe') version) in $bin"

    $path = [Environment]::GetEnvironmentVariable('Path', 'User')
    if (($path -split ';') -notcontains $bin) {
        $new = if ($path) { "$($path.TrimEnd(';'));$bin" } else { $bin }
        [Environment]::SetEnvironmentVariable('Path', $new, 'User')
        Write-Host 'Added it to your PATH; terminals you open from now on will find it.'
    }
    if (($env:Path -split ';') -notcontains $bin) { $env:Path = "$env:Path;$bin" }
    Write-Host "`nTry it:  quartile new hello; cd hello; quartile run main.qtl"
}
