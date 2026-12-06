# Nightjar

A compatibility layer that runs an Xbox Series title natively on Windows from files **you** supply, set up to run
on ordinary gaming PCs: the light Series S profile, memory settings that fit 8 GB graphics cards, and fixes found in
long play sessions. NVIDIA RTX cards get DLSS Super Resolution and Frame Generation in place of the title's own
upscaling; other DirectX 12 cards run it without them.

Nightjar is a modified version of an open-source project (see *Credits*), under the same licence, GPL-3.0. What
Nightjar changes is listed in [CHANGES.md](CHANGES.md).
> **Which version?** **Nightjar 1.1.1 is the recommended version** (Releases: *Nightjar 1.1.1*). Nightjar 2.0 (built on
> [larp](https://github.com/gamingwithhomie/larp)) is an **experimental pre-release**: on the test PC (RTX 5060 8 GB)
> it ran faster while walking and has ray tracing, but froze for 0.2 to 4 seconds at a time while driving fast.
>
> **Long sessions:** after some hours of play the game slows down and can freeze and close (see CHANGES.md, *Known
> problems*). Save often, and restart the game every couple of hours.

> **This contains no game files, code or assets.** You need your own legally obtained copy of the title. Nightjar
> is not affiliated with or endorsed by the title's developer or publisher, Microsoft/Xbox, NVIDIA or AMD. See
> [What is and is not here](#what-is-and-is-not-here) and [docs/asset-policy.md](docs/asset-policy.md).

## Quick start: the ready-made program

No tools and no build. You need your own copy of the title and about 10 minutes.

1. Download `nightjar-windows-x64.zip` and unpack it anywhere. It holds `Nightjar.exe` (the launcher),
   `victory.exe` (the layer), a README, the licence and the list of changes. Nothing of the title and nothing of
   NVIDIA's is in it. `SHA256SUMS.txt`, published beside it, lets you check the download.
2. Start `Nightjar.exe`. Windows may warn about an unknown publisher (the programs are not signed): "More info",
   then "Run anyway". You can build both programs yourself from `nightjar-source.zip` instead (below).
3. The first start asks once for **the folder that holds your copy of the title** (the folder with its `.exe`;
   the folder above it is found too) and puts a shortcut "Nightjar" on the desktop.
4. Choose your settings and press **Play**. The defaults are the light ones:

   | Setting | Default | Choices |
   |---|---|---|
   | Resolution | **1080p class** (Series S profile) | 1440p and 4K (Series X profile: 12 GB cards or more) |
   | DLSS | **Balanced** | Off, DLAA, Quality, Balanced, Performance (NVIDIA RTX; needs the Streamline folder, below) |
   | Frame Generation | **Off** | On (RTX 40 or later, with DLSS): about twice the frames shown |
   | Display | **Fullscreen** (borderless) | borderless window, window with a title bar |
   | VRAM limit | **Auto** (what Windows reports) | 6 to 24 GB |
   | Glare | **Off** | On: the title's eight-ray starbursts around lamps (huge without ray tracing) |
   | Dark corners | **Off** | On: the title's vignette |
   | Dark areas | 0.8 | how much of the indirect-light estimate is used (ray tracing is off) |
   | Frame rate | the title's own 30 fps | 40, 60 (experimental) |

   "Recommended settings" (top right) looks at your PC and suggests settings; it sets nothing without a yes.

   **DLSS and Frame Generation are greyed out** until the launcher knows where NVIDIA's Streamline SDK is.
   NVIDIA's licence does not let it be shipped here, so you download it once: `streamline-sdk-v2.14.16.zip` from
   <https://github.com/NVIDIA-RTX/Streamline/releases>, unpack it anywhere, then in the launcher press the button
   in the **Streamline folder** row and choose the unpacked folder. A folder named `streamline` beside
   `Nightjar.exe` is found without asking.

5. Behind a loading screen the launcher translates the title's shaders (2 to 5 minutes, once per version of
   Nightjar) and compiles the pipelines earlier runs asked for. With "Dark corners" off, the first start also
   saves one of the title's own shaders from your copy (about 15 seconds, once). Then the game starts.
6. While playing, **F1** opens the settings.

**The very first run is slow, once.** A scene shown for the first time on your PC compiles its pipelines while
you play: for about a minute the picture runs at a few frames a second and objects (faces too) are missing.
Every pipeline is written down; from the second start on the launcher compiles them all on the loading screen.

**Before you press Play**, the launcher checks three things that otherwise end the game without a word: a sound
output that is on (the title stops about 17 seconds in without one; a TV's or monitor's HDMI sound disappears
when the display sleeps), enough RAM and page file, and on Windows 10 the newer Direct3D 12 runtime.

## What to expect

Tested on one PC: Windows 11, Core Ultra 5 225F, 32 GB RAM, **RTX 5060 8 GB**; Series S profile, DLSS and Frame
Generation, many hours of play (one session ran 9.5 hours). The title runs at about 15 to 25 frames a second
there; Frame Generation doubles what is shown. A faster processor matters more than a faster graphics card: one
thread of the layer prepares every frame. The upstream project's own measurements on an RTX 4070 SUPER are in
[docs/history.md](docs/history.md).

Known problems:

- **No ray tracing.** The title traces its indirect light, reflections and lamp shadows in its own compute
  shaders; they are off. An estimate stands in: rooms are lit, but dark interiors and night can be too dark,
  reflections are blurry, water reflects the sky only, and now and then light falls in squares or a room turns
  purple.
- **Long sessions on 8 GB cards:** the card's memory still creeps up over hours. If the world turns white or grey,
  restart the game.
- **A start right after the game was force-closed** can stop after about 40 seconds: start it again.
- **Glare off and dark corners off are workarounds**, not fixes: they hide passes that look wrong without ray
  tracing. They can be switched back on.
- Cards other than the RTX 5060 8 GB, and AMD and Intel cards, have not been tested with Nightjar's settings.

## Build it yourself

You need about 30 minutes and 10 GB of free disk space.

1. **Install the tools** (once). In a PowerShell window:

   ```powershell
   winget install Rustlang.Rustup
   winget install Microsoft.VisualStudio.2022.BuildTools --override "--add Microsoft.VisualStudio.Workload.VCTools --includeRecommended --passive"
   ```

   Close the window and open a new one, so that `cargo` is found.

2. **Unpack `nightjar-source.zip`**, open PowerShell in the unpacked folder and build the release folder (10 to 15
   minutes the first time):

   ```powershell
   .\scripts\build-launcher.ps1 -Package
   ```

   If PowerShell answers that running scripts is disabled, allow your own scripts once with
   `Set-ExecutionPolicy -Scope CurrentUser RemoteSigned` and start again. `target\nightjar-windows-x64` is then
   what the release's .zip holds: start `Nightjar.exe` in it.

Without the launcher: `cargo build --release --locked -p victory`, then `scripts\play-nightjar.ps1 -Exe <your
copy's folder or .exe>` (see *Run*).

## Questions people asked

**Is ray tracing on or off?** Off. The title does its ray tracing (indirect light, reflections, lamp shadows) in
its own compute shaders, which this layer cannot run fast enough yet. An estimate stands in for indirect light and
for reflections on opaque surfaces and glass. Water reflects the sky only; it does not mirror objects yet.

**Is DLSS on?** With Streamline set up, DLSS Super Resolution (Balanced by default) replaces the title's own upscaler by
default; the launcher has the other modes (Balanced and Performance take load off the card: fewer slow seconds
in cutscenes, see the table above). Frame Generation is off unless you turn it on. DLSS gets the title's own
motion vectors and depth: the layer answers the title's FidelityFX upscaler call with DLSS.

**I built the shaders and it still stutters at every new scene.** Two causes, both fixed in the launcher now.
(1) A translation is only found again by a run with the same switches; the older instructions translated with
other switches than the launcher sets, so the run translated everything again while playing. (2) The GPU driver
compiles a pipeline the first time it is drawn; the launcher now compiles every pipeline earlier sessions used
before the game starts. A scene you enter for the first time ever can still stutter once.

**It gets smoother after a few launches. Why?** That is (2) above: each session writes down the pipelines it
needed, and the next start compiles them ahead.

**Can it do 60 fps?** Not yet as rendered frames: the layer needs 26 ms a frame in the lightest gameplay. What
works today is DLSS Frame Generation (launcher: on), which shows 60 from 30 rendered, with NVIDIA Reflex on. The
launcher's 40 and 60 fps settings change what the title asks for; they help only where the layer is faster than
33 ms.

**The game looks like slow motion.** The title advances its world by a fixed step per frame and expects 30 frames
a second. Below 30 fps everything, sound aside, runs slower than real time.

**What frame rate will I get?** One CPU thread of the layer limits the frame rate in most scenes, so a CPU with
fast cores and a large cache matters more than the GPU. Reports from the first public build (not measured by us):

| GPU | CPU | RAM | Reported |
|---|---|---|---|
| RTX 4070 Ti | Ryzen 7 9800X3D | 48 GB | "nice frames", playable |
| RTX 4070 SUPER | Ryzen 7 7800X3D | 32 GB | 30 fps (this is the PC it is tuned on) |
| RTX 4070 SUPER | Ryzen 7 5800X3D | 32 GB DDR4 | about 30 fps, frequent stutter |
| RTX 4070 SUPER | Core i5-12600KF | 32 GB DDR4 | 10-15 fps in the first scene, 30 later |
| RTX 4090 | not given | 64 GB | below 30 half of the time, some stutter |
| RTX 3080 12 GB | Ryzen 7 5700X | 32 GB DDR4 | about 15 fps |
| RTX 2080 SUPER | Ryzen 5 2600 | not given | about 12 fps |
| RX 9060 XT 16 GB | Ryzen 5 7500F | 32 GB DDR5 | 10-25 fps |

**I have an AMD card.** It runs, but this fork's choices are made for NVIDIA cards. Try
[Belobug/VIctory-Belobug-AMD](https://github.com/Belobug/VIctory-Belobug-AMD), which is tuned on AMD cards.

**Does the game save?** Yes. Saves are in `%LOCALAPPDATA%\victory\data` and are kept between builds.

**Is this safe to run?** The release's two programs are built from `nightjar-source.zip` by `scripts\build-launcher.ps1
-Package`; `SHA256SUMS.txt` gives the zips' SHA-256, and you can build them yourself and compare what they do. They
are not signed, so Windows SmartScreen warns once. Neither goes online. They read your copy of the title and
write caches, logs and saves under `%LOCALAPPDATA%\victory` and settings and logs under
`%LOCALAPPDATA%\nightjar`; the launcher also makes one desktop shortcut. Nothing else.

**"My antivirus flags Nightjar.exe."** Unsigned programs that start other programs are sometimes flagged by
machine-learning verdicts. The launcher does not read keys while another program is in front, does not change
other programs' windows and does not end processes; the game's own window handles F1, F2 and its display mode.
Neither program is signed (a code-signing certificate costs money every year). `SHA256SUMS.txt` lists the zips'
SHA-256, and the source builds both programs with one script, so you can compare.

**"Error: reading ...: Access is denied. (os error 5)".** `victory run` was given a folder where it wanted the
title's `.exe` (Windows answers a read of a folder that way). Since 2026-11-27 a folder is accepted and the
executable in it is used; the launcher asks for the folder only.

**I get 10 to 15 fps on a card like yours.** Three things to check. (1) The first run compiles pipelines while
you play (see *Quick start*): judge the second run. (2) The switch set matters: started with plain `victory run`
or another fork's script, most of what makes this fork fast is off. The launcher sets all of it. (3) Under 32 GB
of RAM or under 12 GB of VRAM the Series X profile swaps: keep "1080p class" (the default). If it is still slow, open an
issue with the newest file of `%LOCALAPPDATA%\nightjar\logs` (launcher: "Logs").

**Where do I get the title?** From your own console and your own purchase. No game files are here, none are
linked, and requests for them are closed without an answer.

## What you need

- **Windows 11 or Windows 10** (x64), a CPU with AVX2, 32 GB of RAM or more, an SSD. Windows 10's own Direct3D 12
  lacks the Shader Model 6.6 descriptor heaps that every translated shader uses. There `victory.exe` loads
  Microsoft's newer runtime (the D3D12 Agility SDK) from a `D3D12` folder beside it: `scripts\get-d3d12.ps1 -Dir
  <the folder of victory.exe>` fetches it from nuget.org and keeps it only when Microsoft signed it
  (`build-launcher.ps1 -Package` puts `agility\D3D12` into the release folder). On Windows 10 without it the
  launcher offers to fetch it before the first start; without the folder the program says so and stops. Tested on
  Windows 10 22H2.
- **RAM and page file together at least 52 GB**, or a page file whose size Windows manages (the default). While
  the game runs the test PC commits about 48 GB in all; past Windows' limit the title stops ("Failed to
  allocate ..."). The launcher warns before Play when the page file is off or too small, and says how to fix it.
- An NVIDIA GeForce RTX GPU with a recent driver for DLSS (RTX 40 or later for Frame Generation, with
  hardware-accelerated GPU scheduling on). Any Direct3D 12 GPU with shader model 6.6 and mesh shaders runs the
  layer without DLSS.
- **Your own copy** of the title's supported Xbox Series build (its folder).
  Other builds may start, but the image patches (1440p output, FidelityFX path, frame rate) check every byte
  they change and leave a differing build alone.
- [Rust](https://rustup.rs) (the toolchain is pinned in `rust-toolchain.toml`; rustup fetches it), and the
  **Visual Studio Build Tools** with "Desktop development with C++" (MSVC and a Windows SDK).
- For DLSS: NVIDIA's **Streamline SDK** (below). You download it yourself; nothing of NVIDIA's is in this
  repository.

## Build

In the unpacked `nightjar-source.zip`:

```powershell
cargo build --release --locked -p victory
```

The diagnostics build (frame timelines, captures, GPU timing) is optional:
`cargo build --locked --profile diag -p victory --features diagnostics`.

## Set up

1. **Point it at your copy.** Copy `victory.example.toml` to `victory.toml` (git-ignored) and set `game_dir` to
   your copy's folder. Keep your files **outside** this repository; the tools refuse otherwise.

   ```toml
   [paths]
   game_dir = 'D:\Games\MyCopy'
   ```

2. **DLSS (optional, recommended on RTX).** Download the Streamline SDK release from
   <https://github.com/NVIDIA-RTX/Streamline/releases> (tested: `streamline-sdk-v2.14.16.zip`; it comes under
   NVIDIA's RTX SDK license, which you accept yourself), unpack it **outside** the source folder, and point Nightjar
   at its `bin\x64` folder:

   ```powershell
   [Environment]::SetEnvironmentVariable('VICTORY_STREAMLINE_DIR', 'D:\sdk\streamline-sdk-v2.14.16\bin\x64', 'User')
   ```

   Check it without the title: `target\release\victory.exe upscaler-check --device` (and `--present` for Frame
   Generation). Details: [docs/dlss.md](docs/dlss.md). Without Streamline the launcher runs without DLSS.

3. **Nothing else.** The launcher translates the shaders and compiles the pipelines before each start
   (`-PrepareOnly` does only that; `-NoPrepare` skips it).

## Run

`Nightjar.exe` (see *Quick start*) is the way meant for playing. `Nightjar.exe --play` starts at once with the
saved settings; `--game <folder>` sets the game folder. The script below does the same from PowerShell, for
development:

```powershell
.\scripts\play-nightjar.ps1 -Exe 'D:\Games\MyCopy'
```

| Option | What |
|---|---|
| *(none)* | Series S profile, DLSS Balanced (if Streamline is set up), glare and dark corners off, all fixes on |
| `-Dlss off` / `dlaa` / `balanced` / `performance` | the title's own upscaling, or another DLSS mode |
| `-FrameGen` | DLSS Frame Generation (about +1.4 GB of VRAM) |
| `-SeriesX` | the Series X profile: 2560x1440, sharper, needs 12 GB of VRAM or more |
| `-Glare` / `-Vignette` | the title's glare starbursts / dark corners back |
| `-Res 1080to1440` / `4k` | scene at 1080p upscaled by the title / the stock 3840x2160 output |
| `-Build diag` | the diagnostics build |
| `-More @{VICTORY_X='1'}` | add or override any switch |
| `-PrepareOnly` / `-NoPrepare` | only translate shaders and compile pipelines / start without doing so |

Full screen: start the game, then run `.\scripts\fullscreen.ps1` in another window (borderless, the size of the
monitor the game is on).

Logs go to `%LOCALAPPDATA%\victory\logs`, saves to `%LOCALAPPDATA%\victory\data`. Close the game window to quit.

### Shaders and pipelines

Before the game window opens the launcher runs `victory.exe shaders` (the title's shaders translated, once per
build of Nightjar and per set of switches: 2-4 minutes) and `victory.exe warm` (every pipeline that earlier sessions
asked for, compiled by the GPU driver: seconds, or minutes after a new build or driver). It runs both with the
switches of the run itself; translations made with other switches are not found by the run. Runs write down every
pipeline the title makes (`VICTORY_PIPELINE_BOOK=1`), so a scene stutters at most the first time it is ever seen.

The NVIDIA driver keeps its compiled pipelines **per program path**: a build run from another folder starts cold.

## Switches worth knowing

Every `VICTORY_...` switch is described in a comment where the code reads it. The launcher's full set is in
`scripts/play-nightjar.ps1`; these are the ones added or changed in the forks Nightjar is built on (Nightjar's own
are in [CHANGES.md](CHANGES.md)):

| Switch | Launcher | What |
|---|---|---|
| `VICTORY_DLSS`, `VICTORY_DLSS_MODE` | `balanced` | DLSS Super Resolution through the title's FidelityFX dispatch |
| `VICTORY_FRAMEGEN` | off (`-FrameGen`) | DLSS Frame Generation, with the picture before the HUD tagged |
| `VICTORY_NATIVE_1440P` | on | Series X renders and outputs 2560x1440 (image patched) |
| `VICTORY_SOFT_VIEWS` | `copies` | the title's tiled-heap page mappings kept without Windows views: no freezes at scene cuts |
| `VICTORY_WC_NO_BACK`, `_MIN_KB` | `1`, `1024` | shader writes into big write-combined copies are not copied back |
| `VICTORY_AMBIENT`, `VICTORY_AMBIENT_SPECULAR` | `0.8`, `1` | estimates of indirect light and of reflections (no ray tracing) |
| `VICTORY_EARLY_DEPTH` | on | pixel programs keep the console's early depth test |
| `VICTORY_LOOPS_WAVE` | `1` (in the code) | compute programs that depend on the GPU's waves keep each wave together through their loops (`2`: every compute program, `0`: off); fixes water tiles dropped on NVIDIA |
| `VICTORY_LDS_FIRST_INIT` | on (in the code) | a thread group's first thread always sets up its shared memory (`0`: only if its lane runs, as the console); fixes dark water tiles at edges |
| `VICTORY_DSTORAGE_PRIORITY`, `VICTORY_DSTORAGE_WORKERS` | `-1`, all processors (in the code) | the threads that unpack streamed assets run below normal priority, so the frame's threads get the processors first (`0`: normal, as before) |
| `VICTORY_PLACED_READS` | off | experimental: a fill of constants that reads what a buffer copy earlier in the same submission wrote is done on the card out of that copy's source, instead of waiting about 30 ms for the card. It takes 9 to 14 ms off every frame of an early cutscene (slow seconds 61 to 28 of 256), but in two of four runs one character's skin was drawn as coloured noise and dark blocks showed on water around objects. A guard for the cause found is in; it is not tested enough to be on |
| `VICTORY_BUFFERS_AHEAD` | 4096 (in the code) | buffers of 64 KiB made by a background thread before the title asks for thousands of them in one frame (`0`: each made when asked for) |
| `VICTORY_VRAM_BUDGET_MB` | launcher: "VRAM limit" | the most video memory the layer plans with (not given: what Windows reports) |
| `VICTORY_LDS_BOUNDS` | on (in the code) | compute programs' reads outside their shared memory give 0 and writes are dropped, as on the console (`0`: as before) |
| `VICTORY_RAW_VIEW_CLAMP` | on (in the code) | raw buffer views stay inside their buffer (from fxceless/victory-fork) |
| `VICTORY_LDS_LOOP_ATOMICS` | on (in the code) | shared-memory atomics in loops do not wait for the whole thread group (`0`: they do, as before): the cloud tiles' sort keeps all its tiles |
| `VICTORY_ACTIVATE_RAYS` | on (in the code) | the screen probes' ray activation pass runs (`0`: left out, as before: magenta and violet casts) |
| `VICTORY_SAMPLER_ORDER` | on (in the code) | static samplers are given to the driver in one fixed order in every process (list in the cache folder), so its shader cache finds the title's pipelines again (`0`: in the order each run makes them, as before) |
| `VICTORY_ADAPTER` | not set | the graphics card to run on, by a part of its name (not given: the card with the most memory of its own; the launcher shows the same one) |
| `VICTORY_TEXSPK_PASS_MS` | launcher: `8` | a frame's runs of the pass over textures picked by index take at most this many ms together; the rest waits a frame (`0`: each run 16 ms on its own). By Dastano (PR #13) |
| `VICTORY_PASSES_HOT` | launcher: `1` | the helper threads are woken at each submission's start (µs they wait awake; `0`: off). By Dastano (PR #13) |
| `VICTORY_PRELUDE_POOL` | on (in the code) | the small lists that run before a list's work come from a shared pool while that work runs (`0`: each list keeps its own: about 1,100 alive instead of about 190) |
| `VICTORY_WIDE_THREADS` | three eighths of the logical processors, 2 to 8 | the threads that copy changed title buffers for a submission (it was a quarter, 2 to 6) |
| `VICTORY_HELPER_PRIORITY` | `2` | the layer's threads that a frame waits for run above normal priority (`0`: normal) |
| `VICTORY_PRELUDE_UPLOADS`, `VICTORY_SHOW_NEW_LATER`, `VICTORY_TABLED_REREAD` | on | texture upload order and slot changes (flicker, device losses) |
| `VICTORY_SYNC_IN_PLACE`, `VICTORY_SPANS_QUICK`, `VICTORY_HEAP_SYNC_AT_SUBMIT` | on | cheaper descriptor-heap bookkeeping |
| `VICTORY_PORT_CONSTANTS` | off | the title's constants heap read in place: less CPU, but on a 12 GB card the GPU then waits (slower overall; measured again 2026-11-28: constant fills 4,693 to 68 a frame, the submitting thread 31.5 to 27.5 ms, the frame 34.3 to 37.2 ms) |
| `VICTORY_BURY_ASIDE` | on (in the code) | objects the layer let go are released by a thread of their own, not by the thread that tells the title the card is done (`0`: as before) |
| `VICTORY_PLANE_SAME` | on (in the code) | single-channel one-level textures are uploaded again only when their bytes changed (`0`: by every list, every frame) |
| `VICTORY_FAULT_ASK` | off | `1`: a write fault on a block another thread is opening asks Windows whether it is writable, as before (slow in cutscenes) |
| `VICTORY_PLANE_PIN` | off | `1`: uploads of CPU-written planes always take the runtime's mapping lock, as before |
| `VICTORY_STORE_BESIDE`, `VICTORY_GUARD_HOT` | launcher: `1`, `50` | the title's single stores into guarded memory are done beside the guard; a block written again and again is left open for that many ms |
| `VICTORY_TEXTURES_BACK` | on (in the code) | textures made in the PC's memory are made in the card's again once it has room (`0`: they stay) |
| `VICTORY_ALLOCATOR` | mimalloc (in the code) | the allocator of the layer's own code (`system`: the Windows heap, as before); the title's and the driver's memory are not touched |
| `VICTORY_ROOM_REAL` | on (in the code) | no room for new textures while the card's memory in use is within 256 MB of its budget, whatever lies free inside texture blocks (`0`: as before) |
| `VICTORY_DSP_CONVOLVE`, `VICTORY_DSP_GAIN` | on, `2` | the audio DSP's mono convolutions (in-world speakers, reverb); `0` turns them off, the gain sets their level |
| `VICTORY_SPLIT_SUBMIT` | off | `N`: a submission goes to the card as one call per N runs instead of one call; against device losses near a full card on AMD RDNA2 (PR #30, by Ingenioeren, after Belobug) |
| `VICTORY_RESIDENCY_LIMITED` | RAM test | `1`: the memory budgets of a PC with 32 GB or less, whatever the RAM (`0`: never); against device losses as the world streams in on AMD RDNA2 (PR #31, by Ingenioeren, after Belobug) |
| `VICTORY_FSR_RESET` | off | `1`: the title's own FidelityFX upscaling runs with its history reset every frame, against trails behind moving people on that path (PR #32, by Ingenioeren) |
| `VICTORY_HID_PADS` | on | `0`: gamepads from XInput only; on, DualShock 4, DualSense and DualSense Edge are also read over raw HID (USB and Bluetooth) in the slots XInput leaves free (PR #59, by hatefulpineapple) |
| `VICTORY_KEEP_AWAKE` | on | `0`: Windows may sleep while the game runs (a gamepad does not reset its idle timer) |
| `VICTORY_HDR_INFO`, `VICTORY_HDR_ENABLED` | off | tests only: fill the title's HDR display information, or answer that HDR is on (the picture is still SDR) |
| `VICTORY_ASK_HOLD_ALL` | off | `1`: a write-watch asking holds all memory, as before |
| `VICTORY_SCRATCH_WB` | on (in the code) | the lists' scratch memory is write-back memory the card reads (`0`: write-combined, as before) |
| `VICTORY_EXACT_POOL_MB` | 256-320 | buffers for card compares kept for reuse (`0`: none) |
| `VICTORY_LIBRARY_SAVE_BUSY_S` | `180` | how often the pipeline library may be saved while new pipelines keep coming (20: as before) |
| `VICTORY_SETTINGS_DUMP`, `VICTORY_SETTINGS_SET` | not set | diagnostics: the title's graphics settings written to a file when they change; single fields of them set (hex `offset:value`) |
| `VICTORY_WC_BAR`, `VICTORY_COPY_BESIDE` | off | measured 2026-11-28 and left off: the first flickers and breaks faces, the second makes textures load late |
| `VICTORY_FRAME_INTERVAL_MS` | off | experimental: the title's own 30 fps setting patched to a higher rate |
| `VICTORY_BVH_BUILDER` | off | the title's ray tracing (slow, broken) |

## How it works, and the findings

- [docs/architecture.md](docs/architecture.md): the layer's parts.
- [docs/findings.md](docs/findings.md): measurements behind the choices.
- [docs/dlss.md](docs/dlss.md): DLSS and Frame Generation.
- [docs/fork-ray-tracing.md](docs/fork-ray-tracing.md): the title's ray tracing and the light estimate.
- [docs/replay.md](docs/replay.md): recording a frame and replaying it.
- [docs/asset-policy.md](docs/asset-policy.md): what may and may not be in this repository.
- [docs/history.md](docs/history.md): the upstream project's measurements and fixes.

## Contributing

Issues and pull requests are welcome. Never attach or commit anything from the game: files, shader dumps or
extracted data. Describe faults technically. `cargo xtask policy` (also the pre-commit hook in `.githooks/`)
checks the asset policy.

## Credits

A tree of other people's work with more on top. This repository starts from one commit; the history of the work
before it is in the projects named here, whose authors wrote most of this code.

- **[readmet3xt-lab/foxhound](https://github.com/readmet3xt-lab/foxhound)**: the fork Nightjar was taken from: the
  launcher, the scripts and most of the speed and memory work in [docs/history.md](docs/history.md).
- **[VIctory](https://github.com/Marvisak/VIctory)** by Marvisak and its contributors: the loader, the runtime
  services, the Direct3D 12 back end and the shader recompiler.
- **[fxceless/victory-fork](https://github.com/fxceless/victory-fork)** and the people whose pull requests it carries.
- **[avatarmanz/VIctory-7900XTX](https://github.com/avatarmanz/VIctory-7900XTX)**: the submission line, write
  guards, relay and much of the speed work this fork starts from.
- **[codec-d/cool_fox](https://github.com/codec-d/cool_fox)**: the base the fork above was taken from.
- **[DexNom/VIctory](https://github.com/DexNom/VIctory)**: native 1440p output, the FidelityFX path on Series X,
  ray tracing fixes.
- **[Belobug/VIctory-Belobug-AMD](https://github.com/Belobug/VIctory-Belobug-AMD)**: the light estimate, renderer
  ports (constants heap in place, heap records), texture upload order, the frame rate switch; ported commits name
  their source.
- Fixes taken as source patches, each read line by line: the BC7 rotation fix (fxceless), violet probe leftovers
  dropped from the light estimate (Ahyildiz, after Belobug), raw buffer views kept inside their buffer
  (lichenlang89, by way of CuteBooty/victory-8gb), dynamic descriptor slots given back only to their own heap
  (fxceless/victory-fork#1324), statistics kept out of release builds (LucaruluDev).
- **[trustno1-coder/VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA)** and the authors of the
  commits ported from it in v0.8, named in each commit: Yve (audio DSP convolution), qlfu, Ethan Anderson,
  Wiktorxd-1, 0xkn0wh3r3, harrisotiropoulos-jpg, mint17, BE29ZZ (with ToolxMaster, Miquella135, adrianmjim and
  Robotniq), Capt-Speed, henriazz10 and shawn.
- **[FQY55kai/ZJOU-VICTORY](https://github.com/FQY55kai/ZJOU-VICTORY)**, **[myokex/victory-amd](https://github.com/myokex/victory-amd)**
  (with Spexivus, joroyt and tightfall), Joshua Odom, **Geckomacabre** and **cxy0072019-sketch**.
- **[XCL](https://github.com/ivall/xcl)** (GPL-2.0-only) was read for how the same title behaves under another
  layer; no code of it is here.
- **[Microsoft silicon-rans](https://github.com/microsoft/silicon-rans)** (MIT): the rANS probability models of the
  BCPack decoder (see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)).
- NVIDIA Streamline, DLSS and Reflex are NVIDIA's; they are loaded at run time from a folder you supply.
- Much of this fork's code was written with [Claude Code](https://claude.com/claude-code).

**Tips.** If Nightjar's changes (CHANGES.md) helped you, tips are welcome in Bitcoin:
`bc1q2zzk38z9addn55kzu5x7v93s3qdk7arpryx4jl` (the launcher's loading screen shows it as a QR code). Most of the
code is the work of the projects above; please consider supporting them too.

## Mods

Every `.dll` in `%LOCALAPPDATA%\victory\mods` is loaded, in name order, just before the title starts (PR #37, by
openragee). Each is named in the log, loaded or not. A mod runs inside the game's process with full access: only
put DLLs there that you trust, and say so when you report a crash.

## What is and is not here

- **No part of the title is in this repository or its releases**: no files, code, shaders, textures, audio,
  screenshots or footage, and no links to any of them. The places the image patches change are checked against
  the length and BLAKE3 hash of the stock bytes, not against copies of them; shader identifiers in the code are
  hashes and short names the layer looks for in your copy at run time.
- Nightjar is a compatibility layer: it reads the files of **your own, legally obtained copy**, translates its
  graphics commands and shaders on your PC while it runs, and keeps the translations in a cache folder on your PC.
  Nothing it makes from your copy is uploaded or shared; neither program goes online.
- It is meant only for a copy of the title that you own and may run. It contains no game files, keys or
  decryption, and no tools or instructions to obtain, decrypt or extract a copy. Requests for game files, or posts
  that link to them, are deleted.
- **Official downloads are the two zips with their `SHA256SUMS.txt`, as Nightjar's author posts them.** Repacks or
  bundles distributed elsewhere, especially ones that include game files, are not made, checked or endorsed by this
  project.
- Nightjar is not affiliated with or endorsed by the title's developer or publisher, Microsoft/Xbox, NVIDIA or AMD.
  Names and trademarks belong to their owners.
- It is provided as is, without warranty of any kind (see [LICENSE](LICENSE)). Nothing here is legal advice.

## License

GPL-3.0-or-later, as VIctory. See [LICENSE](LICENSE); the one file that is not covered is named in
[docs/asset-policy.md](docs/asset-policy.md).
