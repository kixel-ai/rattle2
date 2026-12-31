# Install or upgrade snek on x86-64 Windows from its GitHub release:
#
#   irm https://snek.kixel.me/install.ps1 | iex
#   & ([scriptblock]::Create((irm https://snek.kixel.me/install.ps1))) -Version 0.4.0 -InstallDir C:\tools
#
# -Version defaults to $env:SNEK_VERSION, or the latest. -InstallDir defaults to $env:SNEK_INSTALL_DIR, or
# %LOCALAPPDATA%\snek\bin. $env:SNEK_DOWNLOAD_URL replaces the folder with the archive and SHA256SUMS, as an https:// or
# file:// URL. It runs in Windows PowerShell 5.1 and in PowerShell 7.
param([string]$Version, [string]$InstallDir)

# In a block of its own, `iex` leaves nothing in the caller's session, and a download that is cut off doesn't parse.
& {
    param([string]$Version, [string]$InstallDir)
    Set-StrictMode -Version 2
    $ErrorActionPreference = 'Stop'
    # Windows PowerShell downloads many times slower while it draws its progress bar.
    $ProgressPreference = 'SilentlyContinue'

    # The tests replace this with a key of their own.
    function Open-SnekEnvironment {
        [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment', $true)
    }

    function Get-SnekFile([string]$Name) {
        $url = "$base/$Name"
        $out = Join-Path $work $Name
        try {
            if ($base -like 'file://*') {
                Copy-Item -LiteralPath ([Uri]$url).LocalPath -Destination $out
                return
            }
            # Stop at every hop. Windows PowerShell reports MaximumRedirectExceeded as
            # a nonterminating error alongside the response. PS 7 needs SkipHttpErrorCheck too.
            $options = @{ MaximumRedirection = 0; PassThru = $true; ErrorAction = 'SilentlyContinue' }
            if ($PSVersionTable.PSVersion.Major -ge 7) {
                $options.SslProtocol = 'Tls12', 'Tls13'
                $options.SkipHttpErrorCheck = $true
            } else {
                $options.UseBasicParsing = $true
            }
            for ($redirect = 0; $redirect -le 5; $redirect++) {
                $response = Invoke-WebRequest -Uri $url -OutFile $out @options
                if (-not $response) { throw 'no response' }
                if ($response.StatusCode -eq 200) { return }
                if ($response.StatusCode -notin 301,302,303,307,308) { throw "HTTP $($response.StatusCode)" }
                $locations = @($response.Headers['Location'])
                if ($locations.Count -ne 1 -or -not $locations[0] -or $locations[0] -notmatch '\Ahttps://') {
                    throw 'refused non-HTTPS redirect'
                }
                $url = $locations[0]
            }
            throw 'too many redirects'
        } catch {
            throw "snek: cannot download ${url}: $_ (releases before 0.4.0 have no .zip for Windows)"
        }
    }

    # Adds the folder to the user's Path, unless it is there. Other entries keep their %VARIABLES%, which
    # [Environment]::SetEnvironmentVariable would expand.
    function Add-SnekPath([string]$Dir) {
        $same = {
            [Environment]::ExpandEnvironmentVariables($_).Trim().Trim('"').TrimEnd('\') -ieq $Dir.TrimEnd('\')
        }
        $key = Open-SnekEnvironment
        try {
            $old = [string]$key.GetValue('Path', '', [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
            if (-not @($old -split ';' | Where-Object $same)) {
                $new = (@($old.TrimEnd(';'), $Dir) | Where-Object { $_ }) -join ';'
                $key.SetValue('Path', $new, [Microsoft.Win32.RegistryValueKind]::ExpandString)
                # Any change through this API tells Explorer to read the registry again. This variable never exists.
                [Environment]::SetEnvironmentVariable('SNEK_INSTALL_NOTIFY', [NullString]::Value, 'User')
                Write-Host "snek: added $Dir to your Path; open a new terminal to use it elsewhere"
            }
        } finally {
            $key.Dispose()
        }
        if (-not @("$env:Path" -split ';' | Where-Object $same)) {
            $env:Path = (@("$env:Path".TrimEnd(';'), $Dir) | Where-Object { $_ }) -join ';'
        }
    }

    if (-not $Version) { $Version = $env:SNEK_VERSION }
    if (-not $Version) { $Version = 'latest' }
    if (-not $InstallDir) { $InstallDir = $env:SNEK_INSTALL_DIR }
    if (-not $InstallDir) {
        if (-not $env:LOCALAPPDATA) { throw 'snek: LOCALAPPDATA is not set; pass -InstallDir' }
        $InstallDir = Join-Path $env:LOCALAPPDATA 'snek\bin'
    }
    # .NET has another current folder than PowerShell.
    $InstallDir = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($InstallDir)
    if ($InstallDir.Contains(';')) { throw "snek: Path cannot hold '$InstallDir', which has a semicolon" }

    if ($Version -eq 'latest') {
        $base = 'https://github.com/kixel-ai/snek/releases/latest/download'
    } elseif ($Version -match '\A[0-9]+\.[0-9]+\.[0-9]+\z') {
        $base = "https://github.com/kixel-ai/snek/releases/download/snek-v$Version"
    } else {
        throw "snek: invalid version '$Version'; expected X.Y.Z, such as 0.4.0"
    }
    if ($env:SNEK_DOWNLOAD_URL) { $base = $env:SNEK_DOWNLOAD_URL }
    $base = $base.TrimEnd('/')
    if ($base -notmatch '\A(https|file)://') {
        throw "snek: SNEK_DOWNLOAD_URL must start with https:// or file://, not '$base'"
    }

    # A 32-bit PowerShell has the architecture of Windows in the first.
    $arch = $env:PROCESSOR_ARCHITEW6432
    if (-not $arch) { $arch = $env:PROCESSOR_ARCHITECTURE }
    if ($arch -ne 'AMD64') {
        throw "snek: no release for Windows on '$arch', only on AMD64. Build from source: https://github.com/kixel-ai/snek"
    }

    $archive = 'snek-x86_64-windows.zip'
    $work = Join-Path ([IO.Path]::GetTempPath()) "snek-$([guid]::NewGuid())"
    $staged = $null
    $legacy = $PSVersionTable.PSVersion.Major -lt 7
    if ($legacy) { $protocol = [Net.ServicePointManager]::SecurityProtocol }
    try {
        # Only Windows PowerShell reads it. PowerShell 7 gets both current TLS versions per request.
        if ($legacy) {
            [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
        }
        New-Item -ItemType Directory -Path $work | Out-Null
        Write-Host "snek: downloading $base/$archive"
        Get-SnekFile 'SHA256SUMS'
        Get-SnekFile $archive

        $sums = @(Get-Content -LiteralPath (Join-Path $work 'SHA256SUMS') | ForEach-Object {
                $hash, $name = $_ -split '\s+', 2
                if ($name -ceq $archive) { $hash }
            })
        if ($sums.Count -ne 1) { throw "snek: SHA256SUMS has $($sums.Count) checksums for $archive; not installing it" }
        $actual = (Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $work $archive)).Hash
        if ($actual -ine $sums[0]) { throw "snek: checksum mismatch for $archive; not installing it" }

        # Beside its destination, so that one rename replaces the old one, and only once the new one runs.
        New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
        $dest = Join-Path $InstallDir 'snek.exe'
        $staged = Join-Path $InstallDir ".snek-$([guid]::NewGuid()).exe"
        Add-Type -AssemblyName System.IO.Compression.FileSystem
        $zip = [IO.Compression.ZipFile]::OpenRead((Join-Path $work $archive))
        try {
            $entry = $zip.GetEntry('snek.exe')
            if (-not $entry) { throw "snek: $archive has no snek.exe" }
            [IO.Compression.ZipFileExtensions]::ExtractToFile($entry, $staged)
        } finally {
            $zip.Dispose()
        }

        $installed = & $staged --version
        if ($LASTEXITCODE -ne 0) { throw "snek: $archive does not run on this host; not installing it" }
        if ($Version -ne 'latest' -and $installed -cne "snek $Version") {
            throw "snek: asked for snek $Version, but $base has $installed; not installing it"
        }
        # Read attributes on the directory entry itself, including dangling links.
        try { $attributes = [IO.File]::GetAttributes($dest) } catch [IO.FileNotFoundException] { $attributes = $null }
        if ($null -ne $attributes) {
            if ($attributes -band [IO.FileAttributes]::ReparsePoint) { throw "snek: $dest is a reparse point" }
            if ($attributes -band [IO.FileAttributes]::Directory) { throw "snek: $dest is a directory" }
            # Windows can rename a program that runs, but not delete it. The next install deletes what this one can't.
            [IO.File]::Replace($staged, $dest, (Join-Path $InstallDir ".snek-old-$([guid]::NewGuid()).exe"))
            Get-ChildItem -Force -LiteralPath $InstallDir -Filter '.snek-old-*.exe' | Remove-Item -Force -ErrorAction SilentlyContinue
        } else {
            [IO.File]::Move($staged, $dest)
        }
        $staged = $null
    } finally {
        if ($legacy) { [Net.ServicePointManager]::SecurityProtocol = $protocol }
        foreach ($it in @($work, $staged)) {
            if ($it -and (Test-Path -LiteralPath $it)) { Remove-Item -Recurse -Force -LiteralPath $it }
        }
    }

    Add-SnekPath $InstallDir
    Write-Host "snek: installed $(& $dest --version) to $dest"
} -Version $Version -InstallDir $InstallDir
