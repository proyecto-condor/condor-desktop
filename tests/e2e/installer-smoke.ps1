# Installs and uninstalls the MSI (DE-8, spec 4.2 and 4.3). It changes the DNS of this machine:
# only on disposable CI runners.
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\dns.ps1"

$name = 'condor-desktop'
$msi = Resolve-Path 'target\condor.msi'
$data = Join-Path $env:ProgramData 'Condor'
$log = Join-Path $env:RUNNER_TEMP 'msi.log'

function Invoke-Msi([string]$action) {
    $run = Start-Process msiexec.exe -ArgumentList $action, "`"$msi`"", '/qn', '/l*v', "`"$log`"" -Wait -PassThru
    if ($run.ExitCode -ne 0) {
        Get-Content $log -Tail 80
        throw "msiexec $action ended with $($run.ExitCode)"
    }
}

# What someone could leave before Cóndor is installed.
New-Item -ItemType Directory -Force $data | Out-Null
Set-Content (Join-Path $data 'planted') 'planted'
$before = Get-DnsState
Stop-Service W3SVC -ErrorAction SilentlyContinue

Invoke-Msi '/i'
try {
    Wait-Until 'the adapters to use the resolver' { Test-Protected }
    foreach ($listed in 'pagos-banco.test', 'registrocivil-gob.com') {
        $answer = Resolve-DnsName $listed -Type A -DnsOnly
        if ($answer.IPAddress -ne '127.0.0.1') { throw "$listed not blocked: $($answer.IPAddress)" }
    }
    if (-not (Test-Internet)) { throw 'no internet through the resolver' }

    if (Test-Path (Join-Path $data 'planted')) { throw 'kept a folder it did not create' }
    $acl = Get-Acl $data
    $sid = [System.Security.Principal.SecurityIdentifier]
    $writers = $acl.GetAccessRules($true, $true, $sid) | ForEach-Object { $_.IdentityReference.Value } | Sort-Object -Unique
    if (($writers -join ' ') -ne 'S-1-5-18 S-1-5-32-544') { throw "data folder open to: $writers" }
    if ($acl.GetOwner($sid).Value -ne 'S-1-5-32-544') { throw "data folder owned by $($acl.Owner)" }

    Stop-Process -Name $name -Force
    Wait-Until 'the service to come back' { (Get-Process $name -ErrorAction SilentlyContinue) -and (Test-Internet) }
}
finally {
    Get-Content (Join-Path $data "$name.log") -ErrorAction SilentlyContinue
    Invoke-Msi '/x'
}

if (Get-Service $name -ErrorAction SilentlyContinue) { throw 'the service is still there' }
if ((Get-DnsState) -ne $before) { throw "DNS not restored:`n$(Get-DnsState)`nwas:`n$before" }
if (Test-Path $data) { throw 'the data folder is still there' }
if (-not (Test-Internet)) { throw 'no internet after uninstalling' }
'installer: protects, survives being killed and leaves the DNS as it was'
