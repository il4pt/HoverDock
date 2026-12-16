param([string]$Action = 'info', [string]$Mode = '')
$ErrorActionPreference = 'SilentlyContinue'
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8

Add-Type -Language CSharp -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
namespace HoverDockPower {
  public static class Overlay {
    [DllImport("powrprof.dll")] static extern uint PowerGetEffectiveOverlayScheme(out Guid id);
    [DllImport("powrprof.dll")] static extern uint PowerSetActiveOverlayScheme(Guid id);
    public static string Get() { Guid g; return PowerGetEffectiveOverlayScheme(out g) == 0 ? g.ToString() : ""; }
    public static bool Set(string id) { return PowerSetActiveOverlayScheme(new Guid(id)) == 0; }
  }
  public static class Asus {
    [DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
    static extern IntPtr CreateFile(string name, uint access, uint share, IntPtr sec, uint disp, uint flags, IntPtr tmpl);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool DeviceIoControl(IntPtr h, uint code, byte[] inBuf, uint inSize, byte[] outBuf, uint outSize, ref uint ret, IntPtr ov);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);
    const uint DSTS = 0x53545344, DEVS = 0x53564544;
    public const uint ModeDevice = 0x00120075, VivoModeDevice = 0x00110019;
    static byte[] Call(uint method, uint device, int value, bool withValue) {
      IntPtr h = CreateFile(@"\\.\ATKACPI", 0xC0000000, 3, IntPtr.Zero, 3, 0x80, IntPtr.Zero);
      if (h == IntPtr.Zero || h == new IntPtr(-1)) return null;
      try {
        int n = withValue ? 8 : 4;
        byte[] buf = new byte[8 + n], outBuf = new byte[16];
        BitConverter.GetBytes(method).CopyTo(buf, 0);
        BitConverter.GetBytes((uint)n).CopyTo(buf, 4);
        BitConverter.GetBytes(device).CopyTo(buf, 8);
        if (withValue) BitConverter.GetBytes(value).CopyTo(buf, 12);
        uint ret = 0;
        return DeviceIoControl(h, 0x0022240C, buf, (uint)buf.Length, outBuf, (uint)outBuf.Length, ref ret, IntPtr.Zero) ? outBuf : null;
      } finally { CloseHandle(h); }
    }
    public static int Get(uint device) {
      byte[] r = Call(DSTS, device, 0, false);
      if (r == null) return -1;
      int v = BitConverter.ToInt32(r, 0);
      return (v & 0x00010000) != 0 ? (v & 0xFFFF) : -1;
    }
    public static bool Set(uint device, int value) { return Call(DEVS, device, value, true) != null; }
  }
}
"@

$OVERLAY = @{
  silent      = '961cc777-2547-4f9d-8174-7d86181b8a7a'
  balanced    = '00000000-0000-0000-0000-000000000000'
  performance = 'ded574b5-45a0-4f42-8737-46345c09c238'
}
$BALANCED_PLAN = '381b4222-f694-41f0-9685-ff5bb260df2e'

function Get-Index($alias) {
  $out = powercfg /qh SCHEME_CURRENT SUB_PROCESSOR $alias 2>$null
  $ac = $null; $dc = $null
  foreach ($l in $out) {
    if ($l -match 'Current AC Power Setting Index:\s*0x([0-9a-f]+)') { $ac = [Convert]::ToInt32($Matches[1], 16) }
    if ($l -match 'Current DC Power Setting Index:\s*0x([0-9a-f]+)') { $dc = [Convert]::ToInt32($Matches[1], 16) }
  }
  @{ ac = $ac; dc = $dc }
}
function Set-Index($alias, $ac, $dc) {
  powercfg /setacvalueindex SCHEME_CURRENT SUB_PROCESSOR $alias $ac | Out-Null
  powercfg /setdcvalueindex SCHEME_CURRENT SUB_PROCESSOR $alias $dc | Out-Null
}
function Get-Lenovo { Get-CimInstance -Namespace root\WMI -ClassName LENOVO_GAMEZONE_DATA -ErrorAction SilentlyContinue | Select-Object -First 1 }
function Asus-Device {
  foreach ($d in @([HoverDockPower.Asus]::ModeDevice, [HoverDockPower.Asus]::VivoModeDevice)) { if ([HoverDockPower.Asus]::Get($d) -ge 0) { return $d } }
  return $null
}

function Info {
  $cs = Get-CimInstance Win32_ComputerSystem
  $bb = Get-CimInstance Win32_BaseBoard
  $cpu = Get-CimInstance Win32_Processor | Select-Object -First 1
  $gpus = @(Get-CimInstance Win32_VideoController | ForEach-Object { $_.Name })
  $bat = @(Get-CimInstance Win32_Battery)
  $plan = ''
  $active = powercfg /getactivescheme
  if ("$active" -match '([0-9a-f\-]{36})\s*\((.+)\)') { $planId = $Matches[1]; $plan = $Matches[2] }
  $maker = [string]$cs.Manufacturer
  if ($maker -match 'O\.?E\.?M|System manufacturer|Default') { $maker = [string]$bb.Manufacturer }
  $model = [string]$cs.Model
  if ($model -match 'O\.?E\.?M|System Product Name|Default') { $model = [string]$bb.Product }
  $asus = Asus-Device
  $lenovo = Get-Lenovo
  $vendorMode = $null
  if ($asus) { $vendorMode = @{ kind = 'asus'; value = [HoverDockPower.Asus]::Get($asus) } }
  elseif ($lenovo) { $r = Invoke-CimMethod -InputObject $lenovo -MethodName GetSmartFanMode; $vendorMode = @{ kind = 'lenovo'; value = [int]$r.Data } }
  @{
    maker = $maker.Trim(); model = $model.Trim(); laptop = ($bat.Count -gt 0 -or [int]$cs.PCSystemType -eq 2)
    onBattery = ($bat.Count -gt 0 -and [int]$bat[0].BatteryStatus -eq 1); battery = $(if ($bat.Count) { [int]$bat[0].EstimatedChargeRemaining } else { $null })
    cpu = ([string]$cpu.Name).Trim(); cores = [int]$cpu.NumberOfCores; threads = [int]$cpu.NumberOfLogicalProcessors
    gpus = $gpus; plan = $plan; planId = $planId; balancedPlan = ($planId -eq $BALANCED_PLAN)
    overlay = [HoverDockPower.Overlay]::Get()
    cooling = Get-Index 'SYSCOOLPOL'; maxState = Get-Index 'PROCTHROTTLEMAX'
    vendor = $vendorMode
  } | ConvertTo-Json -Compress -Depth 4
}

function Apply($m) {
  if ($m -notin @('silent', 'balanced', 'performance', 'default')) { return '{"ok":false,"error":"unknown mode"}' }
  $steps = @()
  $active = "$(powercfg /getactivescheme)"
  if ($active -notmatch $BALANCED_PLAN) { powercfg /setactive $BALANCED_PLAN | Out-Null; $steps += 'plan' }
  switch ($m) {
    'silent'      { Set-Index 'SYSCOOLPOL' 0 0; Set-Index 'PROCTHROTTLEMAX' 85 75 }
    'balanced'    { Set-Index 'SYSCOOLPOL' 1 0; Set-Index 'PROCTHROTTLEMAX' 100 100 }
    'performance' { Set-Index 'SYSCOOLPOL' 1 1; Set-Index 'PROCTHROTTLEMAX' 100 100 }
    'default'     { Set-Index 'SYSCOOLPOL' 1 0; Set-Index 'PROCTHROTTLEMAX' 100 100 }
  }
  powercfg /setactive SCHEME_CURRENT | Out-Null
  $steps += 'cpu'
  $ov = if ($m -eq 'default') { $OVERLAY.balanced } else { $OVERLAY[$m] }
  if ([HoverDockPower.Overlay]::Set($ov)) { $steps += 'overlay' }
  $asus = Asus-Device
  if ($asus) {
    $v = @{ silent = 2; balanced = 0; performance = 1; default = 0 }[$m]
    if ([HoverDockPower.Asus]::Set($asus, $v)) { $steps += 'asus' }
  } else {
    $lenovo = Get-Lenovo
    if ($lenovo) {
      $v = @{ silent = 1; balanced = 2; performance = 3; default = 2 }[$m]
      $r = Invoke-CimMethod -InputObject $lenovo -MethodName SetSmartFanMode -Arguments @{ Data = [uint32]$v }
      if ($r) { $steps += 'lenovo' }
    }
  }
  @{ ok = $true; steps = $steps } | ConvertTo-Json -Compress
}

function Sensors {
  $out = @{ gpu = @() }
  $smi = Join-Path $env:SystemRoot 'System32\nvidia-smi.exe'
  if (Test-Path $smi) {
    $lines = & $smi --query-gpu=name,temperature.gpu,fan.speed,power.draw,utilization.gpu,clocks.gr --format=csv,noheader,nounits 2>$null
    foreach ($l in @($lines)) {
      $p = $l.Split(',') | ForEach-Object { $_.Trim() }
      $num = { param($s) $d = 0.0; if ([double]::TryParse($s, [Globalization.NumberStyles]::Float, [Globalization.CultureInfo]::InvariantCulture, [ref]$d)) { $d } else { $null } }
      $out.gpu += @{ name = $p[0]; temp = (& $num $p[1]); fan = (& $num $p[2]); power = (& $num $p[3]); load = (& $num $p[4]); clock = (& $num $p[5]) }
    }
  }
  $out | ConvertTo-Json -Compress -Depth 4
}

switch ($Action) {
  'info'    { Info }
  'apply'   { Apply $Mode }
  'sensors' { Sensors }
}
