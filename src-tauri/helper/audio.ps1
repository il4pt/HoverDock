param([string]$Source, [string]$Dll, [int]$ParentPid = 0)
$ErrorActionPreference = 'Stop'
try {
    if (-not (Test-Path $Dll) -or (Get-Item $Dll).LastWriteTime -lt (Get-Item $Source).LastWriteTime) {
        Add-Type -TypeDefinition ([IO.File]::ReadAllText($Source)) -Language CSharp -OutputAssembly $Dll -OutputType Library
    }
    Add-Type -Path $Dll
} catch {
    [Console]::Error.WriteLine("ERROR " + $_.Exception.Message)
    exit 1
}
exit [HoverDockAudio.Loopback]::Run($ParentPid)
