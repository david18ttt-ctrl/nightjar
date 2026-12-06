# Nightjar 2

Nightjar 2 runs your own copy of the title on Windows. Since 2.0 it is built on
**[larp](https://github.com/gamingwithhomie/larp)** (a compatibility layer of the VIctory family, GPL-3.0-or-later),
built from that project's source, with Nightjar's one-click start, settings for 8 GB graphics cards and an in-game
report key. Nightjar 1.x (its own layer) stays available under the `v1.1` tag.

**This repository contains no game files, code or assets.** You need your own legally obtained copy of the game. It
is not affiliated with or endorsed by the game's developer or publisher, nor by larp's authors.

## Why 2.0 is built on larp

Measured on the test PC (RTX 5060 8 GB, Series S profile, 18 minutes of walking the streets each):

| | Nightjar 1.1 | Nightjar 2.0 (larp) |
|---|---|---|
| Frame rate in play | 19 to 21 fps | 25 to 30 fps |
| Ray tracing (indirect light, shadows, reflections) | off (an estimate stands in) | on, when the replacement shaders are there (below) |
| In-game settings | F1 window (a few at once) | F10 menu drawn in the game, most at once |
| Keyboard driving, PC key prompts, DualSense | no | yes |

## Quick start

1. Download `nightjar2-windows-x64.zip` from **Releases** and unpack it anywhere (keep its folders together).
2. **DLSS** (NVIDIA RTX): put `nvngx_dlss.dll` and `nvngx_dlssg.dll` into `bin\dlss\`. They come with NVIDIA's DLSS /
   Streamline SDK (developer.nvidia.com) and with larp's release package. Without them the game uses its own upscaling.
3. **Ray tracing**: put larp's compiled replacement shaders into `bin\shader-replace\` (the `bin\shader-replace`
   folder of larp's release package). They are made from the game's own shaders, so Nightjar does not host them.
   Without them the game runs without ray tracing.
4. Double-click **`Play Nightjar 2.cmd`**. The first start asks for your game folder (the one with
   `game_scarlett_master.exe`) and compiles shaders for some minutes: wait for the counter at the top to finish.

## In the game

| Key | What |
|---|---|
| **F10** | Settings (upscaler, frame generation, brightness, texture detail and more); most change at once |
| **F9** | Performance overlay |
| **F7** | First-person view |
| **F11** | **Save a report**: a folder in `reports\` with a screenshot of the game, its log and your settings. Nothing is sent anywhere: attach that folder to a bug report. |
| Alt+Enter | Full screen |

Settings Nightjar 2 starts with, for 8 GB cards: Series S profile, texture streaming budget 2,000 MB
(`--stream-budget`), keyboard and mouse with PC key prompts, borderless window. In the F10 menu on 8 GB cards: DLSS Balanced,
**frame generation off** and **texture detail one level down** (with frame generation and the full texture detail an
RTX 5060 froze for up to 4 s at a time while driving fast). NVIDIA cards: once, in PowerShell **as Administrator**,
run `bin\larp.exe nv-profile --mb 1024` (8 GB cards; `--mb 2048` with more) from this folder: larp's driver setting
for its shader heap (the driver's default is 512 MB).

Saves and settings are kept in `%LOCALAPPDATA%\victory\data` (as Nightjar 1 did), the shader cache in `cache\` beside
the script.

## Build it yourself

The program in the release is larp built from its source here (`cargo build --release -p larp`, Rust 1.98.1, the
Windows SDK's `dxc` for any shaders under `shaders\replace`). See larp's own README, kept as
[README-larp.md](README-larp.md), and its `docs\`.

## Credits

- **[larp](https://github.com/gamingwithhomie/larp)** and its authors: the layer itself (everything under `crates\`,
  `apps\`, `docs\`, `locales\`).
- **[VIctory](https://github.com/Marvisak/VIctory)** by Marvisak and contributors, which larp and Nightjar 1 grew from,
  and the forks named in Nightjar 1's credits (tag `v1.1`).
- Nightjar's own parts: `Play Nightjar 2.cmd`, `Play-Nightjar.ps1`, `Report-Key.ps1`, this README.
- Much of Nightjar's work was done with [Claude Code](https://claude.com/claude-code).

**Tips.** If Nightjar helped you, tips are welcome in Bitcoin: `bc1q2zzk38z9addn55kzu5x7v93s3qdk7arpryx4jl`. Most of
the code is the work of the projects above; please consider supporting them too.

## License

GPL-3.0-or-later, as larp (see LICENSE).
