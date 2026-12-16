param([string]$CsPath, [int]$ParentPid = 0)
$ErrorActionPreference = 'SilentlyContinue'
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8

function Out-Line([string]$s) { [Console]::Out.WriteLine($s); [Console]::Out.Flush() }

try {
    Add-Type -TypeDefinition ([IO.File]::ReadAllText($CsPath)) -Language CSharp -ReferencedAssemblies UIAutomationClient, UIAutomationTypes, WindowsBase -ErrorAction Stop
    Out-Line '{"t":"ready","ok":true}'
} catch {
    Out-Line ('{"t":"ready","ok":false,"error":' + (ConvertTo-Json ([string]$_)) + '}')
    exit
}

$stdin = New-Object System.IO.StreamReader([Console]::OpenStandardInput(), [System.Text.Encoding]::UTF8)
$pending = $stdin.ReadLineAsync()
$last = [DateTime]::MinValue
$parent = $null
if ($ParentPid -gt 0) { try { $parent = [System.Diagnostics.Process]::GetProcessById($ParentPid) } catch { return } }
$checked = [DateTime]::Now
try {
    while ($true) {
        while ($pending.IsCompleted) {
            $line = $pending.Result
            if ($null -eq $line) { return }
            $parts = $line.Trim().Split(' ', 2)
            switch ($parts[0]) {
                'icons' {
                    try { Out-Line ('{"t":"icons","data":' + [HoverDockShell.Desktop]::Icons() + '}') }
                    catch { Out-Line ('{"t":"icons","data":null,"error":' + (ConvertTo-Json ([string]$_)) + '}') }
                }
                'taskbar' {
                    $o = $parts[1] | ConvertFrom-Json
                    if ($o.on) {
                        [HoverDockShell.Taskbar]::Style = [string]$o.style
                        [HoverDockShell.Taskbar]::Margin = [int]$o.margin
                        [HoverDockShell.Taskbar]::Radius = [int]$o.radius
                        [HoverDockShell.Taskbar]::Restore()
                        [HoverDockShell.Taskbar]::On = $true
                        $last = [DateTime]::MinValue
                    } else {
                        [HoverDockShell.Taskbar]::On = $false
                        [HoverDockShell.Taskbar]::Restore()
                    }
                    Out-Line ('{"t":"taskbar","on":' + ([string][HoverDockShell.Taskbar]::On).ToLower() + '}')
                }
                'quit' { return }
            }
            $pending = $stdin.ReadLineAsync()
        }
        if ($parent -and ([DateTime]::Now - $checked).TotalMilliseconds -ge 1000) {
            $checked = [DateTime]::Now
            $parent.Refresh()
            if ($parent.HasExited) { return }
        }
        if ([HoverDockShell.Taskbar]::On -and ([DateTime]::Now - $last).TotalMilliseconds -ge 500) {
            $last = [DateTime]::Now
            try { [void][HoverDockShell.Taskbar]::Tick() } catch {}
        }
        Start-Sleep -Milliseconds 120
    }
} finally {
    [HoverDockShell.Taskbar]::Restore()
}
