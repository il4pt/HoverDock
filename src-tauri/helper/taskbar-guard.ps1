param([int]$ParentPid)
$ErrorActionPreference = 'SilentlyContinue'
try { $p = [System.Diagnostics.Process]::GetProcessById($ParentPid) } catch { $p = $null }
if ($p) { $p.WaitForExit() }
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class HdTaskbarGuard {
    [DllImport("user32.dll")] static extern IntPtr FindWindowEx(IntPtr parent, IntPtr after, string cls, string title);
    [DllImport("user32.dll")] static extern int SetWindowRgn(IntPtr h, IntPtr rgn, bool redraw);
    public static void Reset() {
        IntPtr h = FindWindowEx(IntPtr.Zero, IntPtr.Zero, "Shell_TrayWnd", null);
        if (h != IntPtr.Zero) SetWindowRgn(h, IntPtr.Zero, true);
        h = IntPtr.Zero;
        while ((h = FindWindowEx(IntPtr.Zero, h, "Shell_SecondaryTrayWnd", null)) != IntPtr.Zero) SetWindowRgn(h, IntPtr.Zero, true);
    }
}
'@
Start-Sleep -Milliseconds 400
[HdTaskbarGuard]::Reset()
