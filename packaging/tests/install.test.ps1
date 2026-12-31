# install.test.ps1
#
# Tests site/public/install.ps1 with releases that it makes itself, in Windows PowerShell 5.1 or PowerShell 7. No test uses the
# network or changes the user's Path: aliases, which PowerShell finds before functions, stand in for both. Elsewhere than on
# Windows, a shell script stands in for snek.exe, and an object for the registry.
#
#   powershell -ExecutionPolicy Bypass -File packaging\tests\install.test.ps1
#   nix shell nixpkgs#powershell -c pwsh packaging/tests/install.test.ps1
Set-StrictMode -Version 2
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.IO.Compression
Add-Type -AssemblyName System.IO.Compression.FileSystem

$script = Join-Path $PSScriptRoot '../../site/public/install.ps1'
$source = [IO.File]::ReadAllText($script)
$windows = [IO.Path]::DirectorySeparatorChar -eq '\'
$archive = 'snek-x86_64-windows.zip'
$github = 'https://github.com/kixel-ai/snek/releases'
$tmp = Join-Path ([IO.Path]::GetTempPath()) "snek-test-$([guid]::NewGuid())"
$releases = Join-Path $tmp 'releases'
$registry = "Software\snek-test-$([guid]::NewGuid())"
New-Item -ItemType Directory -Path $releases | Out-Null

function Get-TestUrl([string]$Release) { 'file:///' + (Join-Path $releases $Release).Replace('\', '/').TrimStart('/') }

# A program that prints this version and exits with this code.
function New-TestProgram([string]$Path, [string]$Version, [int]$Code) {
    if ($windows) {
        $text = "class P { static int Main(string[] a) { if (a.Length > 0 && a[0] == `"wait`") System.Threading.Thread.Sleep(60000);" +
        " System.Console.WriteLine(`"snek $Version`"); return $Code; } }"
        [IO.File]::WriteAllText("$Path.cs", $text)
        & "$env:WINDIR\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo "/out:$Path" "$Path.cs"
        if ($LASTEXITCODE -ne 0) { throw 'csc failed' }
    } else {
        [IO.File]::WriteAllText($Path, "#!/bin/sh`necho 'snek $Version'`nexit $Code`n")
    }
}

function New-TestRelease([string]$Name, [string]$Version, [int]$Code = 0, [string]$Entry = 'snek.exe') {
    $folder = Join-Path $releases $Name
    New-Item -ItemType Directory -Path $folder | Out-Null
    $program = Join-Path $tmp "$([guid]::NewGuid()).exe"
    New-TestProgram $program $Version $Code
    $zip = [IO.Compression.ZipFile]::Open((Join-Path $folder $archive), 'Create')
    $it = [IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip, $program, $Entry)
    # A Unix mode of 0755, for the stand-in.
    if (-not $windows) { $it.ExternalAttributes = 0x81ED -shl 16 }
    $zip.Dispose()
    $hash = (Get-FileHash -Algorithm SHA256 (Join-Path $folder $archive)).Hash.ToLower()
    $other = '0' * 64
    [IO.File]::WriteAllText((Join-Path $folder 'SHA256SUMS'), "$other  snek-x86_64-linux.tar.gz`n$hash  $archive`n")
}

# Both cmdlets return a web response and report the redirect limit on the error stream.
$fetched = New-Object Collections.ArrayList
function Invoke-TestRequest {
    [CmdletBinding()]
    param([string]$Uri, [string]$OutFile, [string[]]$SslProtocol, [switch]$UseBasicParsing,
        [int]$MaximumRedirection = 5, [switch]$PassThru, [switch]$SkipHttpErrorCheck)
    [void]$fetched.Add($Uri)
    if ($MaximumRedirection -ne 0 -or -not $PassThru) { throw 'does not inspect each response' }
    if ($PSVersionTable.PSVersion.Major -ge 7) {
        if (-not $SkipHttpErrorCheck -or ($SslProtocol -join ',') -ne 'Tls12,Tls13') { throw 'wrong PS 7 options' }
    } elseif (-not $UseBasicParsing -or [Net.ServicePointManager]::SecurityProtocol -ne 'Tls12') {
        throw 'wrong Windows PowerShell options'
    }
    if (-not $Uri.StartsWith("$github/")) { throw "not a release: $Uri" }
    $target = switch -Wildcard ($Uri) {
        '*/redirect-http/*' { 'http://example.invalid/file' }
        '*/redirect-https/*' { "$github/latest/download/$($Uri.Split('/')[-1])" }
        '*/loop/*' { $Uri }
    }
    if ($target) {
        Write-Error 'MaximumRedirectExceeded'
        if ($PSVersionTable.PSVersion.Major -ge 7) { $target = [string[]]@($target) }
        return [pscustomobject]@{ StatusCode = 302; Headers = @{ Location = $target } }
    }
    $file = Join-Path $releases $Uri.Substring($github.Length + 1)
    if (-not (Test-Path -LiteralPath $file)) { return [pscustomobject]@{ StatusCode = 404 } }
    Copy-Item -LiteralPath $file -Destination $OutFile
    return [pscustomobject]@{ StatusCode = 200 }
}
Set-Alias Invoke-WebRequest Invoke-TestRequest

class TestKey {
    [string]$Path = ''
    [object] GetValue($Name, $Default, $Options) {
        if ("$Options" -ne 'DoNotExpandEnvironmentNames') { throw 'expands the variables of Path' }
        return $this.Path
    }
    [void] SetValue($Name, $Value, $Kind) {
        if ("$Name $Kind" -ne 'Path ExpandString') { throw "sets $Name as $Kind" }
        $this.Path = $Value
    }
    [void] Dispose() {}
}
$fake = New-Object TestKey
function Open-TestEnvironment {
    if ($windows) { [Microsoft.Win32.Registry]::CurrentUser.CreateSubKey($registry) } else { $fake }
}
Set-Alias Open-SnekEnvironment Open-TestEnvironment

function Get-TestPath {
    $key = Open-TestEnvironment
    try { $key.GetValue('Path', '', 'DoNotExpandEnvironmentNames') } finally { $key.Dispose() }
}
function Set-TestPath([string]$Value) {
    $key = Open-TestEnvironment
    try { $key.SetValue('Path', $Value, 'ExpandString') } finally { $key.Dispose() }
}

$failures = 0
function Assert([bool]$Condition, [string]$Message) {
    if (-not $Condition) {
        Write-Host "FAIL $name`: $Message"
        $script:failures++
    }
}

# A test with an empty folder to install in, on x86-64.
function Start-Test([string]$Name) {
    $script:name = $Name
    $script:bin = Join-Path $tmp "$([guid]::NewGuid())"
    $script:dest = Join-Path $bin 'snek.exe'
    $env:SNEK_INSTALL_DIR = $bin
    $env:SNEK_VERSION = $null
    $env:SNEK_DOWNLOAD_URL = $null
    $env:PROCESSOR_ARCHITEW6432 = $null
    $env:PROCESSOR_ARCHITECTURE = 'AMD64'
    $env:Path = $path
    $fetched.Clear()
    Set-TestPath '%SystemRoot%\x;C:\y'
}

function Assert-Clean {
    $left = @(Get-ChildItem -Force -Path $temp) + @(Get-ChildItem -Force -Path $bin -ErrorAction SilentlyContinue |
            Where-Object { $_.Name -ne 'snek.exe' })
    Assert ($left.Count -eq 0) "left $left"
}

# As `irm | iex` runs it, but with arguments.
function Install([hashtable]$Arguments = @{}) {
    try {
        & ([scriptblock]::Create($source)) @Arguments 6>$null
    } catch {
        Assert $false "failed: $_"
    }
    Assert-Clean
}

# It fails and says so, and changes neither what is installed nor Path.
function Assert-Refuses([string]$Pattern, [hashtable]$Arguments = @{}) {
    New-Item -ItemType Directory -Force -Path $bin | Out-Null
    [IO.File]::WriteAllText($dest, 'old')
    $message = 'nothing'
    try { & ([scriptblock]::Create($source)) @Arguments 6>$null } catch { $message = "$_" }
    Assert ($message -like "*$Pattern*") "says '$message', not '$Pattern'"
    Assert ([IO.File]::ReadAllText($dest) -eq 'old') 'replaced the old program'
    Assert ((Get-TestPath) -eq '%SystemRoot%\x;C:\y') 'changed Path'
    Assert-Clean
}

function Assert-DestRefuses([string]$Pattern) {
    $message = 'nothing'
    try { & ([scriptblock]::Create($source)) 6>$null } catch { $message = "$_" }
    Assert ($message -like "*$Pattern*") "says '$message', not '$Pattern'"
    Assert-Clean
}

function Assert-Installed([string]$Version) {
    $actual = if (Test-Path $dest) { & $dest --version } else { 'nothing' }
    Assert ($actual -eq "snek $Version") "installed $actual, not $Version"
}

$names = 'Path', 'TEMP', 'TMP', 'TMPDIR', 'LOCALAPPDATA', 'SNEK_INSTALL_DIR', 'SNEK_VERSION', 'SNEK_DOWNLOAD_URL', 'PROCESSOR_ARCHITEW6432',
'PROCESSOR_ARCHITECTURE'
$saved = @{}
foreach ($it in $names) { $saved[$it] = [Environment]::GetEnvironmentVariable($it) }
$path = $env:Path
$protocol = [Net.ServicePointManager]::SecurityProtocol
try {
    New-TestRelease 'latest/download' '1.2.0'
    New-TestRelease 'download/snek-v1.1.0' '1.1.0'
    New-TestRelease 'corrupt' '1.2.0'
    [IO.File]::AppendAllText((Join-Path $releases "corrupt/$archive"), 'more')
    New-TestRelease 'unlisted' '1.2.0'
    [IO.File]::WriteAllText((Join-Path $releases 'unlisted/SHA256SUMS'), "$('0' * 64)  snek-x86_64-linux.tar.gz`n")
    New-TestRelease 'sumless' '1.2.0'
    Remove-Item (Join-Path $releases 'sumless/SHA256SUMS')
    New-TestRelease 'hollow' '1.2.0' 0 'other.exe'
    New-TestRelease 'broken' '1.2.0' 1

    # The installer has to clean this.
    $temp = Join-Path $tmp 'temp'
    New-Item -ItemType Directory -Path $temp | Out-Null
    $env:TEMP = $env:TMP = $env:TMPDIR = $temp

    Start-Test 'the latest'
    Install
    Assert-Installed '1.2.0'
    Assert ("$fetched" -eq "$github/latest/download/SHA256SUMS $github/latest/download/$archive") "fetched $fetched"
    Assert ((Get-TestPath) -eq "%SystemRoot%\x;C:\y;$bin") "Path is $(Get-TestPath)"
    Assert ("$env:Path".EndsWith($bin)) 'this session does not find it'
    Assert ([Net.ServicePointManager]::SecurityProtocol -eq $protocol) 'left another TLS version'
    $once = $env:Path
    Install
    Assert-Installed '1.2.0'
    Assert ((Get-TestPath) -eq "%SystemRoot%\x;C:\y;$bin") "Path has it twice: $(Get-TestPath)"
    Assert ($env:Path -eq $once) 'this session has it twice'

    Start-Test 'irm | iex'
    Invoke-Expression $source 6>$null
    Assert-Installed '1.2.0'

    Start-Test 'Path has it in another form'
    $env:SNEK_TEST_ROOT = $tmp
    Set-TestPath "C:\y;%SNEK_TEST_ROOT%$([IO.Path]::DirectorySeparatorChar)$((Split-Path -Leaf $bin).ToUpper())\;"
    $before = Get-TestPath
    Install
    Assert ((Get-TestPath) -eq $before) "Path is $(Get-TestPath)"
    Start-Test 'an empty Path'
    Set-TestPath ''
    Install
    Assert ((Get-TestPath) -eq $bin) "Path is $(Get-TestPath)"

    Start-Test 'the default folder'
    $env:SNEK_INSTALL_DIR = $null
    $env:LOCALAPPDATA = Join-Path $tmp 'local'
    $bin = Join-Path $env:LOCALAPPDATA 'snek\bin'
    $dest = Join-Path $bin 'snek.exe'
    Install
    Assert-Installed '1.2.0'
    Start-Test '-InstallDir'
    $env:SNEK_INSTALL_DIR = Join-Path $tmp 'unused'
    $bin = Join-Path $tmp 'a folder'
    $dest = Join-Path $bin 'snek.exe'
    Push-Location $tmp
    Install @{ InstallDir = 'a folder' }
    Pop-Location
    Assert-Installed '1.2.0'
    Assert (-not (Test-Path $env:SNEK_INSTALL_DIR)) 'used SNEK_INSTALL_DIR'

    Start-Test '-Version'
    $env:SNEK_VERSION = '9.9.9'
    Install @{ Version = '1.1.0' }
    Assert-Installed '1.1.0'
    Assert ($fetched -contains "$github/download/snek-v1.1.0/$archive") "fetched $fetched"
    Start-Test 'SNEK_VERSION'
    $env:SNEK_VERSION = '1.1.0'
    Install
    Assert-Installed '1.1.0'
    Start-Test 'a version that is not released'
    Assert-Refuses "cannot download $github/download/snek-v9.9.9/SHA256SUMS" @{ Version = '9.9.9' }
    foreach ($it in 'v1.1.0', '1.1', '1.1.0-rc1', '../1.1.0', "1.1.0`n") {
        Start-Test "version $it"
        Assert-Refuses 'invalid version' @{ Version = $it }
    }

    Start-Test 'a 32-bit PowerShell'
    $env:PROCESSOR_ARCHITECTURE = 'x86'
    $env:PROCESSOR_ARCHITEW6432 = 'AMD64'
    Install
    Assert-Installed '1.2.0'
    foreach ($it in 'ARM64', 'x86', $null) {
        Start-Test "architecture $it"
        $env:PROCESSOR_ARCHITECTURE = $it
        Assert-Refuses "no release for Windows on '$it'"
        Assert ($fetched.Count -eq 0) "fetched $fetched"
    }

    $refused = [ordered]@{
        corrupt  = 'checksum mismatch'
        unlisted = "has 0 checksums for $archive"
        sumless  = 'cannot download'
        hollow   = 'has no snek.exe'
        broken   = 'does not run on this host'
    }
    foreach ($it in $refused.Keys) {
        Start-Test "a release that is $it"
        $env:SNEK_DOWNLOAD_URL = Get-TestUrl $it
        Assert-Refuses $refused[$it]
    }

    Start-Test 'SNEK_DOWNLOAD_URL'
    $env:SNEK_DOWNLOAD_URL = Get-TestUrl 'download/snek-v1.1.0'
    Install
    Assert-Installed '1.1.0'
    Assert ($fetched.Count -eq 0) "fetched $fetched"
    Start-Test 'SNEK_DOWNLOAD_URL with another version'
    $env:SNEK_DOWNLOAD_URL = Get-TestUrl 'download/snek-v1.1.0'
    Assert-Refuses 'asked for snek 1.2.0' @{ Version = '1.2.0' }
    Start-Test 'SNEK_DOWNLOAD_URL over http'
    $env:SNEK_DOWNLOAD_URL = 'http://example.com'
    Assert-Refuses 'must start with https://'
    Start-Test 'HTTPS redirects and trailing slash'
    $env:SNEK_DOWNLOAD_URL = "$github/redirect-https///"
    Install
    Assert ($fetched[0] -eq "$github/redirect-https/SHA256SUMS") "fetched $fetched"
    Assert-Installed '1.2.0'
    Start-Test 'HTTP redirect downgrade'
    $env:SNEK_DOWNLOAD_URL = "$github/redirect-http/"
    Assert-Refuses 'refused non-HTTPS redirect'
    Assert ($fetched.Count -eq 1) "followed the downgrade: $fetched"
    Start-Test 'redirect loop'
    $env:SNEK_DOWNLOAD_URL = "$github/loop"
    Assert-Refuses 'too many redirects'
    Start-Test 'a destination directory'
    New-Item -ItemType Directory -Path $dest -Force | Out-Null
    Assert-DestRefuses 'is a directory'
    Assert ([IO.Directory]::Exists($dest)) 'removed the directory'
    Start-Test 'a destination reparse point'
    New-Item -ItemType Directory -Path $bin | Out-Null
    if ($windows) {
        # Junctions require no symlink privileges.
        New-Item -ItemType Junction -Path $dest -Target $releases | Out-Null
        try { Assert-DestRefuses 'is a reparse point' } finally { [IO.Directory]::Delete($dest) }
    } else {
        New-Item -ItemType SymbolicLink -Path $dest -Target (Join-Path $tmp 'missing') | Out-Null
        Assert-DestRefuses 'is a reparse point'
    }

    if ($windows) {
        Start-Test 'a program that is running'
        Install @{ Version = '1.1.0' }
        $running = Start-Process -FilePath $dest -ArgumentList wait -PassThru -WindowStyle Hidden
        try {
            & ([scriptblock]::Create($source)) 6>$null
            Assert-Installed '1.2.0'
            Assert (-not $running.HasExited) 'stopped the running program'
        } finally {
            $running.Kill()
            $running.WaitForExit()
        }
        # The old program could not be deleted before. This also checks that nothing else is left.
        Install
        Assert-Installed '1.2.0'
        $name = 'the variable that tells Explorer'
        $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment')
        Assert ($key.GetValueNames() -notcontains 'SNEK_INSTALL_NOTIFY') 'is left'
        $key.Dispose()
    }

    Start-Test 'a download that is cut off'
    $cut = $source.Substring(0, $source.LastIndexOf('}'))
    $message = 'nothing'
    try { & ([scriptblock]::Create($cut)) 6>$null } catch { $message = "$_" }
    Assert ($message -like "*'}'*") "says '$message'"
    Assert (-not (Test-Path $dest)) 'installed something'

    # Windows PowerShell reads a file without a byte order mark in the code page of the host.
    $name = 'encoding'
    Assert ($source -notmatch '[^\x00-\x7F]') 'install.ps1 is not all ASCII'
} finally {
    foreach ($it in $names) { [Environment]::SetEnvironmentVariable($it, $saved[$it]) }
    if ($windows) { [Microsoft.Win32.Registry]::CurrentUser.DeleteSubKeyTree($registry, $false) }
    Remove-Item -Recurse -Force $tmp
}
if ($failures) { throw "$failures failures" }
Write-Host "install.ps1 passes in PowerShell $($PSVersionTable.PSVersion)"
