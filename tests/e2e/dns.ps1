# Shared by the scripts that change the DNS of a CI runner.
if (-not $env:CI) { throw 'refusing to change the DNS outside CI' }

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

function Test-Internet {
    Clear-DnsClientCache
    [bool](Resolve-DnsName github.com -Type A -DnsOnly -ErrorAction SilentlyContinue)
}
