# Installs the real service and changes the DNS of this machine. For disposable CI runners:
# never run it on a computer someone uses.
$ErrorActionPreference = 'Stop'
if (-not $env:CI) { throw 'refusing to change the DNS outside CI' }

$name = 'condor-desktop'
$folder = Join-Path $env:RUNNER_TEMP $name
$program = Join-Path $folder "$name.exe"
$data = Join-Path $env:ProgramData 'Condor'
$shots = Join-Path $env:RUNNER_TEMP 'block-page'

function Get-DnsState {
    Get-ChildItem 'HKLM:\SYSTEM\CurrentControlSet\Services\Tcpip*\Parameters\Interfaces\*' |
        ForEach-Object { "$($_.Name)=$((Get-ItemProperty $_.PSPath).NameServer)" } |
        Sort-Object | Out-String
}

function Wait-Until([string]$what, [scriptblock]$condition) {
    foreach ($attempt in 1..60) {
        if (& $condition) { return }
        Start-Sleep -Milliseconds 500
    }
    throw "timed out waiting for $what"
}

function Test-Protected {
    [bool](Get-DnsClientServerAddress -AddressFamily IPv4 |
        Where-Object { $_.ServerAddresses -contains '127.0.0.1' -and $_.InterfaceAlias -notlike 'Loopback*' })
}

# Headless, so what each browser draws for the blocked site can be looked at (spec §4.1).
function Save-Screenshot([string]$browser, [string]$path, [string[]]$arguments) {
    $png = Join-Path $shots "$browser.png"
    $visit = $arguments + "--screenshot=$png", 'http://pagos-banco.test/'
    if ($browser -eq 'firefox') { $visit = $arguments + '--screenshot', $png, 'http://pagos-banco.test/' }
    $run = Start-Process $path -ArgumentList $visit -PassThru
    if (-not $run.WaitForExit(90000)) { $run.Kill($true); throw "$browser did not finish" }
    Wait-Until "the screenshot of $browser" { Test-Path $png }
}

function Show-Dns([string]$moment) {
    "DNS $($moment):"
    Get-DnsClientServerAddress |
        Where-Object { $_.ServerAddresses -and $_.InterfaceAlias -notlike 'Loopback*' } |
        ForEach-Object { "  $($_.InterfaceAlias)  $($_.ServerAddresses -join ', ')" }
}

function Test-Internet {
    Clear-DnsClientCache
    [bool](Resolve-DnsName github.com -Type A -DnsOnly -ErrorAction SilentlyContinue)
}

New-Item -ItemType Directory -Force $folder, $shots | Out-Null
Copy-Item "target\release\$name.exe" $program
Copy-Item 'tests\fixtures\threat-list' $folder
$before = Get-DnsState
Show-Dns 'before installing'

# The runner image already serves port 80; a home computer usually does not.
Stop-Service W3SVC -ErrorAction SilentlyContinue

try {
    # What the installer will do (DE-1, and restart on failure).
    sc.exe create $name binPath= $program start= auto | Out-Null
    sc.exe failure $name reset= 86400 actions= restart/1000 | Out-Null
    Start-Service $name
    Wait-Until 'the adapters to use the resolver' { Test-Protected }
    Show-Dns 'with the service running'

    $blocked = Resolve-DnsName pagos-banco.test -Type A -DnsOnly
    if ($blocked.IPAddress -ne '127.0.0.1') { throw "listed name not blocked: $($blocked.IPAddress)" }
    if (-not (Test-Internet)) { throw 'no internet through the resolver' }

    $page = Invoke-WebRequest http://pagos-banco.test/ -SkipHttpErrorCheck
    if ($page.StatusCode -ne 403 -or $page.Content -notmatch 'pagos-banco\[\.\]test') { throw 'no block page' }

    $chromium = '--headless=new', '--disable-gpu', '--no-first-run', '--window-size=900,600'
    Save-Screenshot edge "${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe" `
        ($chromium + "--user-data-dir=$folder\edge")
    Save-Screenshot chrome "$env:ProgramFiles\Google\Chrome\Application\chrome.exe" `
        ($chromium + "--user-data-dir=$folder\chrome")
    New-Item -ItemType Directory -Force "$folder\firefox" | Out-Null
    Save-Screenshot firefox "$env:ProgramFiles\Mozilla Firefox\firefox.exe" `
        '-headless', '-no-remote', '-profile', "$folder\firefox", '--window-size=900,600'

    $process = Get-Process $name
    $cpu = $process.TotalProcessorTime
    Start-Sleep -Seconds 10
    $process.Refresh()
    $idle = ($process.TotalProcessorTime - $cpu).TotalMilliseconds / 10000 * 100
    $working = $process.WorkingSet64 / 1MB
    $private = $process.PrivateMemorySize64 / 1MB
    'working set {0:N1} MB, private {1:N1} MB, idle CPU {2:N2} %' -f $working, $private, $idle
    if ($working -ge 20) { throw 'over the 20 MB of DE-9' }
    if ($idle -ge 1) { throw 'over the 1 % of CPU of DE-9' }

    Stop-Process -Id $process.Id -Force
    Wait-Until 'the service to come back' { (Get-Process $name -ErrorAction SilentlyContinue) -and (Test-Internet) }

    # With port 80 taken there is no page, and a blocked site goes nowhere.
    Stop-Service $name
    $taken = [System.Net.Sockets.TcpListener]::new([System.Net.IPAddress]::Loopback, 80)
    $taken.Start()
    Start-Service $name
    Wait-Until 'the adapters to use the resolver again' { Test-Protected }
    Clear-DnsClientCache
    $blocked = Resolve-DnsName pagos-banco.test -Type A -DnsOnly
    if ($blocked.IPAddress -ne '0.0.0.0') { throw "sent to another server: $($blocked.IPAddress)" }
    $taken.Stop()

    Stop-Service $name
    Show-Dns 'after stopping the service'
    if ((Get-DnsState) -ne $before) { throw "DNS not restored:`n$(Get-DnsState)`nwas:`n$before" }
    if (-not (Test-Internet)) { throw 'no internet after stopping' }
    'service: blocks, forwards, survives being killed and restores the DNS'
}
finally {
    Get-Content (Join-Path $data "$name.log") -ErrorAction SilentlyContinue
    Stop-Service $name -ErrorAction SilentlyContinue
    & $program restore-dns
    sc.exe delete $name | Out-Null
}
