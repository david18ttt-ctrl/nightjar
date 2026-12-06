# F11 while the game runs: a folder reports\<date-time> beside this script with a screenshot of the game window
# (game.png), the end of the game's log (log-tail.txt), the whole log, and the in-game settings. One beep when it is
# saved. Nothing leaves this PC. Ends with the game.
param([int]$GamePid, [string]$Log)
$N = $PSScriptRoot
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type -ReferencedAssemblies System.Windows.Forms, System.Drawing @'
using System; using System.Drawing; using System.Runtime.InteropServices; using System.Windows.Forms;
public class ReportKey : Form {
    [DllImport("user32.dll")] static extern bool RegisterHotKey(IntPtr h, int id, uint mods, uint vk);
    [DllImport("user32.dll")] static extern bool UnregisterHotKey(IntPtr h, int id);
    [DllImport("user32.dll")] static extern bool PrintWindow(IntPtr h, IntPtr dc, uint flags);
    [DllImport("user32.dll")] static extern bool GetClientRect(IntPtr h, out RECT r);
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
    public event Action Pressed;
    public ReportKey() { ShowInTaskbar = false; WindowState = FormWindowState.Minimized; FormBorderStyle = FormBorderStyle.FixedToolWindow; Opacity = 0; }
    protected override void OnHandleCreated(EventArgs e) { base.OnHandleCreated(e); RegisterHotKey(Handle, 1, 0x4000, 0x7A); }  // F11, no repeat (Windows keeps F12 for debuggers)
    protected override void WndProc(ref Message m) { if (m.Msg == 0x0312 && Pressed != null) Pressed(); base.WndProc(ref m); }
    protected override void OnFormClosed(FormClosedEventArgs e) { UnregisterHotKey(Handle, 1); base.OnFormClosed(e); }
    public static Bitmap Grab(IntPtr h) {
        RECT r; GetClientRect(h, out r); int w = Math.Max(1, r.R - r.L), ht = Math.Max(1, r.B - r.T);
        Bitmap b = new Bitmap(w, ht); using (Graphics g = Graphics.FromImage(b)) { IntPtr dc = g.GetHdc(); PrintWindow(h, dc, 3); g.ReleaseHdc(dc); } return b;
    }
}
'@
$form = New-Object ReportKey
$form.add_Pressed({
    try {
        $dir = Join-Path $N ('reports\' + (Get-Date -f 'yyyyMMdd-HHmmss')); New-Item -ItemType Directory -Force $dir | Out-Null
        $g = Get-Process -Id $GamePid -ErrorAction SilentlyContinue
        if ($g -and $g.MainWindowHandle -ne 0) { $bmp = [ReportKey]::Grab($g.MainWindowHandle); $bmp.Save((Join-Path $dir 'game.png')); $bmp.Dispose() }
        if (Test-Path $Log) {
            # The game keeps its log open for writing: read with sharing allowed.
            foreach ($pair in @(@($Log, 'game.log'), @("$Log.err", 'game.err.log'))) {
                if (-not (Test-Path $pair[0])) { continue }
                $fs = New-Object IO.FileStream($pair[0], 'Open', 'Read', 'ReadWrite,Delete'); $sr = New-Object IO.StreamReader($fs)
                $text = $sr.ReadToEnd(); $sr.Dispose()
                [IO.File]::WriteAllText((Join-Path $dir $pair[1]), $text)
                if ($pair[1] -eq 'game.log') { ($text -split "`n" | Select-Object -Last 300) -join "`n" | Set-Content (Join-Path $dir 'log-tail.txt') }
            }
        }
        $data = if ($env:NIGHTJAR_DATA) { $env:NIGHTJAR_DATA } else { Join-Path $env:LOCALAPPDATA 'victory\data' }
        Copy-Item (Join-Path $data '7952987A\settings.ini') $dir -ErrorAction SilentlyContinue
        if ($g) { "time $(Get-Date -f s)`r`nwindow: $($g.MainWindowTitle)`r`nmemory: $([int]($g.WorkingSet64/1MB)) MB in use, $([int]($g.PrivateMemorySize64/1MB)) MB committed" | Set-Content (Join-Path $dir 'info.txt') }
        [System.Media.SystemSounds]::Asterisk.Play()
    } catch { }
})
$timer = New-Object System.Windows.Forms.Timer; $timer.Interval = 2000
$timer.add_Tick({ if (-not (Get-Process -Id $GamePid -ErrorAction SilentlyContinue)) { $form.Close() } })
$timer.Start()
[System.Windows.Forms.Application]::Run($form)
