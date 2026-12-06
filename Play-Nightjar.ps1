# Nightjar 2: starts the game with the larp layer (built from source), Series S profile for 8 GB cards, keyboard and
# mouse. In game: F10 settings, F9 performance overlay, F7 first person, F11 = save a report (screenshot + logs) to
# the reports folder beside this script; nothing is sent anywhere.
$N = $PSScriptRoot
$game = (Get-Content (Join-Path $N 'game-dir.txt') -ErrorAction SilentlyContinue | Select-Object -First 1)
if (-not $game -or -not (Test-Path (Join-Path $game 'game_scarlett_master.exe'))) {
    Add-Type -AssemblyName System.Windows.Forms
    $pick = New-Object System.Windows.Forms.FolderBrowserDialog
    $pick.Description = 'Choose the folder with your own copy of the game (the one with game_scarlett_master.exe)'
    if ($pick.ShowDialog() -ne 'OK') { return }
    $game = $pick.SelectedPath; Set-Content (Join-Path $N 'game-dir.txt') $game
}
$env:LARP_GAME_DIR = $game
$env:LARP_CACHE_DIR = Join-Path $N 'cache'
# Saves and in-game settings: the same folder the earlier Nightjar used, so progress carries on.
$env:LARP_DATA_DIR = if ($env:NIGHTJAR_DATA) { $env:NIGHTJAR_DATA } else { Join-Path $env:LOCALAPPDATA 'victory\data' }
$env:LARP_DLSS_PATH = Join-Path $N 'bin\dlss'
$env:LARP_SHADER_REPLACE = Join-Path $N 'bin\shader-replace'
$env:LARP_CONTROLS = 'mnk'; $env:LARP_PROMPTS = 'keys'; $env:LARP_MOUSE_CAMERA = 'direct'; $env:LARP_KEYBOARD_DRIVING = '1'
$env:LARP_DISPLAY_MODE = 'borderless'; $env:LARP_PRELOAD_THREADS = 'high'
New-Item -ItemType Directory -Force (Join-Path $N 'logs'), (Join-Path $N 'reports') | Out-Null
$log = Join-Path $N ('logs\nightjar2-{0:yyyyMMdd-HHmmss}.log' -f (Get-Date))
# Keeps the last 8 logs.
Get-ChildItem (Join-Path $N 'logs\nightjar2-*.log') | Sort-Object Name -Descending | Select-Object -Skip 8 | Remove-Item -ErrorAction SilentlyContinue
$p = Start-Process (Join-Path $N 'bin\larp.exe') -ArgumentList 'run', "`"$game\game_scarlett_master.exe`"", '--console', 'series-s', '--stream-budget', '2000', '--execute' `
    -WorkingDirectory $N -RedirectStandardOutput $log -RedirectStandardError "$log.err" -PassThru -WindowStyle Hidden
# The report key, for as long as the game runs.
Start-Process powershell -WindowStyle Hidden -ArgumentList '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "`"$N\Report-Key.ps1`"", '-GamePid', $p.Id, '-Log', "`"$log`""
