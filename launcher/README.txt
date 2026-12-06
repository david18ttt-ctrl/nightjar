Nightjar (pre-release)
======================

A compatibility layer that runs one Xbox Series title on Windows, set up to
run light by default: Series S profile, memory settings for 8 GB cards,
glare and dark corners off, and fixes from long play sessions.
No game files are included, and none will be: bring your own copy.

Nightjar is a modified version of an open-source project (GPL-3.0; see
LICENSE). What it changes: CHANGES.md (in this folder). Its source is in
nightjar-source.zip, published beside this one; the README there names the
projects it is built on.

Tested on one PC: RTX 5060 8 GB, Core Ultra 5 225F, 32 GB RAM, Windows 11,
Series S profile, DLSS and Frame Generation. About 15 to 25 frames a second
there (Frame Generation doubles what is shown).

What you need
-------------
- Your own copy of the title (its folder with the .exe).
- Windows 11 or Windows 10 (64-bit), a processor with AVX2, a DirectX 12
  graphics card with current drivers. On Windows 10 the launcher offers to
  fetch Microsoft's newer Direct3D 12 runtime before the first start.
- 32 GB of RAM, and the page file on (Windows manages it by default). An SSD
  for the title's files.
- 8 GB of video memory for the default "1080p class". 1440p and 4K (the
  Series X profile) need 12 GB or more.
- Only for DLSS: NVIDIA's Streamline SDK, downloaded by you from NVIDIA
  (github.com/NVIDIA-RTX/Streamline, a release .zip; its licence does not let
  it be shipped here).
- A sound output that is on (speakers, headphones, or a TV/monitor with
  sound). The title stops about 17 seconds in without one; the launcher
  warns you.

Start
-----
1. Unpack the .zip anywhere. Keep Nightjar.exe and victory.exe together.
2. Start Nightjar.exe. Windows may warn about an unknown publisher (the
   programs are not signed): "More info" > "Run anyway". You can build both
   programs yourself from the source instead (see its README).
3. First start: choose the folder that holds your copy of the title. This is
   asked once. A shortcut "Nightjar" is put on the desktop.
   "Cache folder" (optional): where the translated shaders and compiled
   pipelines are kept (several GB). The default is on drive C:; choose a
   folder on another drive if C: is short of room.
4. Choose your settings and press Play. The defaults are the light ones.
   "Recommended settings" (top right) checks this PC and shows what it
   would set; it sets nothing unless you agree.
   - First time, and after an update of Nightjar: the title's shaders are
     translated behind a loading screen (2 to 5 minutes).
   - Every time: the pipelines earlier runs asked for are compiled (seconds;
     minutes after an update of Nightjar or of the graphics driver).
   - The first time you reach a scene, its pipelines are compiled while you
     play (short hitches). They are remembered; the next start compiles them
     ahead.
5. While playing, F1 opens the settings. Each one says whether it takes
   effect "at once" or "after restart". "Controls", "Restart the game" and
   "Quit the game" are there too.

DLSS and Frame Generation
-------------------------
They are greyed out until the launcher knows where the Streamline SDK is:
download streamline-sdk-v2.14.16.zip from
https://github.com/NVIDIA-RTX/Streamline/releases, unpack it anywhere, and
choose that folder with the button in the "Streamline folder" row. A folder
named "streamline" beside Nightjar.exe is found without asking.

Controls
--------
A gamepad works. For keyboard and mouse, "Controls" in the launcher or the F1
menu gives every pad function two keys or mouse buttons and sets mouse look
(on/off, sensitivity, invert). Changes apply at once. Defaults: WASD move,
mouse or IJKL look, Enter or Space = A, Backspace = B, X = X, Y = Y,
Esc = Menu, Tab = View, Q/E = bumpers, right/left mouse button or Z/C =
left/right trigger, F or Shift = left stick press, H or middle button = right
stick press, arrow keys = d-pad.

Settings
--------
Resolution       1080p class = Series S profile (default, lightest);
                 1440p or 4K = Series X profile (12 GB cards or more).
DLSS             Off / DLAA / Quality / Balanced (default) / Performance.
                 NVIDIA RTX only, needs the Streamline folder.
Frame Generation RTX 40 or later, with DLSS. Off by default.
Display          Fullscreen (borderless) / borderless window / window.
VRAM limit       The most video memory the layer plans with. Auto = what
                 Windows reports for your card.
Texture loading  All detail loaded / detail on demand (less memory, blurrier).
Glare            Off (default) / on: starbursts around lamps.
Dark corners     Off (default) / on: the title's vignette.
Frame rate       The title's own 30 fps / 40 / 60 (experimental).
Process priority Normal / above normal / high.
Further switches One NAME=value a line; see the source's README.

If something goes wrong
-----------------------
- The game closes about 17 seconds after it starts: no sound output was on.
  Turn on your speakers/TV sound and start again.
- The game stops about 40 seconds in right after it was force-closed: start
  it again.
- The world turns white or grey after hours of play: restart the game (the
  card's memory has run full).
- Black or missing textures: keep "1080p class" and close other programs
  that use the graphics card.

Where things are
----------------
Settings   %LOCALAPPDATA%\nightjar\launcher.ini
Logs       %LOCALAPPDATA%\nightjar\logs   (attach the newest to a bug report)
Controls   %LOCALAPPDATA%\nightjar\controls.txt
Caches     %LOCALAPPDATA%\victory\cache   (shaders and pipelines; safe to delete)
Saves      %LOCALAPPDATA%\victory\data

Known problems are listed in CHANGES.md and the source's README.

Tips
----
If Nightjar helped you, tips are welcome in Bitcoin:
bc1q2zzk38z9addn55kzu5x7v93s3qdk7arpryx4jl
(also shown as a QR code on the loading screen). Most of the code is the
work of the projects named in the source's README (Credits).
