# Times how long the dashboard window takes to appear, the way it is used: the app runs in the tray and you
# open it. Uses the build in src-tauri\target\release with a 5-second keep-warm (PORCHLIGHT_KEEP_WARM_SECS) so each
# open after a 12 s wait is a real "fresh window" open, without force-stopping anything in between.
# Also writes the app's timing trace (PORCHLIGHT_TRACE) to %TEMP%\porchlight-trace.log.
param([int]$Runs = 4)
Add-Type @'
using System; using System.Text; using System.Runtime.InteropServices;
public static class WD { public delegate bool P(IntPtr h, IntPtr l);
 [DllImport("user32.dll")] static extern bool EnumWindows(P p, IntPtr l);
 [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
 [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
 [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
 public static bool DashVisible() { bool f=false; EnumWindows((h,l)=>{ var s=new StringBuilder(64); GetWindowText(h,s,64);
   if (s.ToString()=="Porchlight" && IsWindowVisible(h)) { uint p; GetWindowThreadProcessId(h,out p);
     try { if (System.Diagnostics.Process.GetProcessById((int)p).ProcessName=="porchlight") f=true; } catch {} } return true; }, IntPtr.Zero); return f; } }
'@
function Wait-Dash($sw) { do { Start-Sleep -Milliseconds 20 } until ([WD]::DashVisible() -or $sw.ElapsedMilliseconds -gt 9000); $sw.ElapsedMilliseconds }
$exe = Join-Path (Split-Path -Parent $PSScriptRoot) 'src-tauri\target\release\porchlight.exe'
$env:PORCHLIGHT_TRACE = '1'; $env:PORCHLIGHT_KEEP_WARM_SECS = '5'
Remove-Item "$env:TEMP\porchlight-trace.log" -EA SilentlyContinue
Start-Process $exe -ArgumentList '--background'; Start-Sleep 40  # past the 20 s warm-up
$fresh = foreach ($i in 1..$Runs) {
    $sw = [Diagnostics.Stopwatch]::StartNew(); Start-Process $exe; $t = Wait-Dash $sw
    (Get-Process porchlight).CloseMainWindow() | Out-Null; Start-Sleep 12; $t
}
"fresh window from tray: $($fresh -join ', ') ms"
$sw = [Diagnostics.Stopwatch]::StartNew(); Start-Process $exe; $t = Wait-Dash $sw
(Get-Process porchlight).CloseMainWindow() | Out-Null; Start-Sleep 1
$sw = [Diagnostics.Stopwatch]::StartNew(); Start-Process $exe; "reopen within keep-warm: $(Wait-Dash $sw) ms"
