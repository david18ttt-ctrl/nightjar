# Nightjar: what it changes

Nightjar is a **modified version** of an open-source compatibility layer (the fork it was taken from and that
fork's own sources are named in README, *Credits*), released under the same licence, GPL-3.0 (see LICENSE). It is
not made or endorsed by those projects' authors. Changes made 2026-11-29 to 2026-12-05, tested on one PC: Windows
11, Core Ultra 5 225F, 32 GB RAM, **RTX 5060 8 GB**, Series S profile, many hours of play.

> Nightjar contains **no game files, code or assets**. You need your own legally obtained copy of the title. The
> one shader Nightjar swaps in is saved from *your* copy on *your* PC the first time it is needed.

## 1.1.1 (2026-12-06)

- The flash fix below (`VICTORY_WINDOWS_OWN=1`, about 3.7 GB more memory) now only turns on with **48 GB of RAM or
  more** (was 24). On 32 GB, with it on, the PC ran out of memory after 20 minutes of fast driving. Turn it on yourself
  with `-More @{ VICTORY_WINDOWS_OWN='1' }` if you play with the light settings and have memory to spare.
- **Freeze recorder:** when no frame begins for 10 seconds, the log gets where every thread is (again at 22 s), so a
  freeze that ends in a crash can be traced. `VICTORY_STALL_STACKS=<seconds>` changes the wait, `0` turns it off.
- Known problem added: after hours of play the game can freeze and close itself (below).

## About Nightjar 2.0 (experimental)

Nightjar 2.0 (tag `v2.0`, a pre-release) is a different program: the [larp](https://github.com/gamingwithhomie/larp)
layer built from its source, with a one-click start and an F11 report key. On the test PC it ran at 25 to 30 fps
while walking with ray tracing, but froze for 0.2 to 4 seconds at a time while driving fast, so 1.1.x stays the
recommended version. Its source is under the `v2.0` tag.

## Lighter by default

The launcher (`Nightjar.exe`) and `scripts\play-nightjar.ps1` start with the lightest setup, so the game fits on
cards with 8 GB:

| Setting | the fork it was taken from | Nightjar |
|---|---|---|
| Profile / resolution | Series X, 1440p (Series S only under 10 GB) | **Series S (1080p class) on every card**; 1440p and 4K by hand |
| Textures kept on the card | 90 % of the budget (or the layer's own line) | **80 %** |
| Card memory held for render targets | profile default | **2048 MB** |
| Texture blocks | large, never given back | **16 MB blocks, packed again as they empty** |
| Layer's helper threads | priority 1 | **priority 2** |
| Brightest point counted in the light estimate | 20 | **6** (headlights no longer turn the picture white) |
| Glare (eight-ray starbursts) | on | **off** (new setting "Glare") |
| Vignette (dark corners) | on | **off** (new setting "Dark corners") |

All of them can be changed back: in the launcher's settings, or with `-SeriesX`, `-Glare`, `-Vignette` and `-More` in
the script.

## Fixes in the layer's code

- **Upscaling and frame generation over the memory budget** (`streamline.rs`, `streamline/abi.rs`): NVIDIA
  Streamline answers "warning: out of VRAM" for calls it *did* carry out. The layer took that as a failure, so
  after long play (when an 8 GB card runs over its budget) DLSS state was not restored and frame generation could
  not be switched back on after a menu (80,000 to 200,000 such answers in a long session). Now a warning counts as
  done; a real failure still restores the title's state.
- **Placed-texture records piling up** (`resource.rs` `expire_placed`, `descriptor.rs` `names`): one record per texture
  ever placed was kept for the whole run (3.2 million after 5 hours, over 1 GB of memory, and slow sweeps of them each
  frame). Records not asked for in 120 s and not in use are now freed (`VICTORY_PLACED_EXPIRE_S`, 0 turns it off).
  (Tested against the vanishing-face problem below: it happens with this off too, so this is not its cause.)
- **Black close-ups** (`ambient.rs`): the crease shading of the light estimate could remove all fill light (a keypad
  in its recess, a hand in front of the lens went pitch black); it now keeps at least 35 %.
- **Night flicker** (`ambient.rs`): the filter that throws away the probes' blue garbage also removed real, dim night
  light pixel by pixel; it now only acts above a brightness of 0.15.
- **Bright-point cap** (`ambient.rs`, `VICTORY_AMBIENT_LAMP`): how much one point counts when the light around is
  measured is now a setting (layer default unchanged, 20; Nightjar's launchers set 6).
- **Night light floor** (`ambient.rs`, `VICTORY_AMBIENT_FLOOR`, `VICTORY_AMBIENT_FLOOR_FILE`): an optional least light,
  re-readable from a file while playing. Off unless set; not yet calibrated.
- **Shader swap** (`pipeline.rs`, `VICTORY_SWAP_SHADERS=<hash>:<file>`): runs one of the title's shaders in place of
  another with the same inputs and outputs; used for "Dark corners: off".
- **Shader extract** (`apps\victory\src\shader.rs`, `VICTORY_SHADER_EXTRACT=<dir>` with `victory shader-info --verbose`):
  saves shaders from the player's own files, for the swap above.
- **Shorter logs** (`streamline.rs`): a Streamline warning that repeats is written once a minute with a count
  (`VICTORY_STREAMLINE_LOG_ALL=1`: every one). On an 8 GB card "Exceeded VRAM budget" came with every upscaling
  call: 280,000 lines in a 9.5-hour session.
- **The player's face no longer breaks** (default `VICTORY_CARD_STEPS=0` in the launcher and the scripts; the fork it
  was taken from sets 2): with 2, constants that are read out of the memory where the game skins its characters are
  filled on the card from a copy instead of after waiting for the skinning, and now and then the head got wrong data
  for a moment: skin scrambled or see-through, chunks of hair floating. With 2 that happened 12 times in 88 minutes of
  walking; with 0, not once in two hours (one of them on the release build with exactly these defaults), at about 3 %
  lower frame rate. (Set `VICTORY_CARD_STEPS=2` to get the old behaviour.)
- **Fewer one-frame black flashes** (default `VICTORY_WINDOWS_OWN=1` on PCs with 48 GB of RAM or more since 1.1.1, in the
  launcher and `play-nightjar.ps1`): objects (people, their clothes and eyes, parts of trees and cars) went black for
  a single frame, every few seconds. Draws pick their textures by number from records in the title's memory, and on
  cards under 8 GB the card read those records live, while the title was already writing the next frame's there.
  Now each submission reads its own copy. Counted in 15-minute recordings of the game window at full speed, while
  the camera stood still: 12.1 flashing frames in 1,000 before, 2.8 after; same frame rate; about 3.7 GB more
  committed memory (hence the RAM threshold; 1.1 had it at 24 GB, but on the 32 GB test PC, with DLSS Quality and
  frame generation, the PC ran out of memory after 20 minutes of fast driving: world black, 9 fps).
- **Fewer textures blanked by mistake** (`descriptor/host.rs` `Rule::Start`): when the title wrote a texture view, the
  layer blanked every older view starting within 4 KiB of it, taking it for a texture replaced in that memory. The title
  packs its small textures (tint palettes, 4x4 and 32x16 tints) as little as 256 bytes apart, and writes views of
  textures without memory yet at address 0: in an hour of play 547,000 slots were blanked, not one of them a real
  replacement. Now only a view at the very same address (not 0) replaces an older one. No change in card memory or
  speed was measured. (`VICTORY_STALE_TEXTURES=head` gives the old rule.) Whether it cures the props drawn black (below)
  is not shown yet.
- **Release builds compile again** with the placed-texture expiry (`resource.rs`: `placed_textures` was diagnostics-only).
- **No build path in the program** (`policy.rs`, `VICTORY_NO_BUILD_PATH`; `build-launcher.ps1` remaps source paths and
  the debug-symbol path), so a released `victory.exe` holds nothing of the PC it was built on.
- Diagnostics builds only: `VICTORY_TEST_LIVE` (`testlive.rs`), `VICTORY_TEST_CARD_BALLAST_MB` (fills the card to test
  over-budget behaviour in minutes), `VICTORY_TEST_OLD_VRAM_WARNING`.
- **Frame recorder works on this title again** (diagnostics builds, `replay\snap.rs`; the slow captures of the fork's
  issue #18): the copy of the card's memory went at under 100 MB/s because every piece was written on its own, by
  several threads, at places past the file's end, so the system filled the gaps with zeros first; the capture was
  given up at 20 s and the recorder switched off. Writes now go to the file's end one batch at a time, 32 MB at a
  go: 3.7 GB of the card's memory in 2.9 s, a whole frame in 12 to 19 s. The comparison of what the CPU changed
  now has the same give-up guard before the title's 30-second watchdog.
- Replay tool (diagnostics): `--images` reports the bytes of block-compressed textures (how many are not zero)
  instead of skipping them; `VICTORY_REPLAY_PATCH=<list>:<command>:<param>:<dword>:<value>` changes a root
  constant before a command, to find which input makes a draw wrong.

## Launcher and script

- The script's keep-awake call failed in Windows PowerShell (a hex number read as negative), and stopped the start when the script was called from inside a `try` block.
- Warns before starting when Windows has **no active sound output**: the title stops about 17 s after it starts
  without one (and a monitor's or TV's HDMI sound disappears a few seconds after the display sleeps).
- Keeps the **display awake** while the game runs, for the same reason.
- "Recommended settings" picks the Series S profile, glare off and dark corners off.
- Says so plainly on a processor without AVX2 (the release's `victory.exe` is built for AVX2 processors and would stop
  without a word).
- The pass without dark corners is looked for once per copy of the title's `shaders.rpf`: a version without it no
  longer costs 15 seconds on every start.
- `play-nightjar.ps1` keeps the last 8 of its logs, as the launcher does (one PC had 178 logs, 4.4 GB).
- **Live settings** (`crates\victory-gpu\src\live.rs`, `VICTORY_LIVE_FILE`; the launcher writes
  `%LOCALAPPDATA%\nightjar\live.txt`): in the F1 menu while playing, **Dark areas** and **Glare** change at once, and
  DLSS **Frame Generation** switches off and on again at once when the game started with it (the rest still after a
  restart). Glare's passes are now skipped at draw time (`VICTORY_LIVE_GLARE`) instead of left out for the whole run.
  Tested through the launcher: the game took each change within half a second.
- The launcher no longer stops at its start when its settings file holds a path it cannot use.
- The launcher window and the F1 menu show the tip address and QR code too.
- The loading screen shows the Nightjar author's Bitcoin tip address with its QR code and a button that copies it
  (`launcher\Launcher.cs`, class `Tip`); it is in README.md too.
- Settings, logs and controls are kept in `%LOCALAPPDATA%\nightjar` (saves and caches stay in `%LOCALAPPDATA%\victory`).

## What has and has not been tested

- The hours of play were on the **diagnostics** build with the Series S profile, DLSS Quality and frame generation
  on, glare left out through `VICTORY_SKIP_PIPELINES` (a diagnostics-only switch that drops it at draw time).
- Nightjar's defaults exactly as shipped (release build, Series S, DLSS Balanced, no frame generation, glare left out
  through `VICTORY_LEAVE_OUT`, dark corners off with the pass saved from the player's copy) were run for 20 minutes
  of walking through the streets on 2026-12-04 (Windows 11 26H2): no crash, about 26 fps, and the card stayed
  **under** its memory budget (5.6 of 6.9 GB, room for new textures throughout). The heavier settings of the long
  sessions (DLSS Quality and frame generation) went over the budget within the first hour.
- The same defaults (with `VICTORY_CARD_STEPS=0`) for an hour of walking on 2026-12-05: no crash, about 21 fps, the
  player's face intact throughout. The card stayed under its budget, but over the line kept for textures about half
  the time, mostly in the second half hour; new textures then go to the PC's memory instead.
- Not tested at all: cards other than the RTX 5060 8 GB (the fork it was taken from was tested on an RTX 4070
  SUPER), AMD and Intel cards, and the 1440p/4K profiles together with Nightjar's memory settings.

## Known problems (not fixed)

**Workarounds** (they hide a problem rather than fix it): glare off (the starbursts were huge because lamps stand far
above the rest of the picture without ray-traced light); the optional light floor (off unless set); the texture-memory limits.

**Props drawn flat pure black** for seconds to minutes (street cabinets, bins, bags, a dumpster lid, once her shirt,
once a passer-by in a shaded doorway).

**Freeze, then the game closes, after hours of play**: on the test PC, after 6.5 hours of driving with the light
settings, frames slowed to 10 to 14 fps, then stopped; 30 seconds later the game's own freeze guard ended it (the same
happened twice right after start, on the launch after a forced close). The PC had 4 GB of RAM free. What it waited on is
not known yet: the freeze recorder (1.1.1) will show it next time. Save often in long sessions; restarting the game every
couple of hours keeps it fast.

**One-frame black flashes**: for a single frame a part of something goes black and comes back the next (a
character's leg or eye, a patch of a tree or a truck). Mostly fixed on PCs with 48 GB of RAM or more (see
"Fewer one-frame black flashes" above); about a quarter of them remain, and all of them on PCs with less RAM.
The fork Nightjar was taken from has it too. A captured frame with a black pallet shows its draw writes the surface's
shape but zero colour, while its textures are fine and the same shader colours other objects normally: one texture
slot the material picks by number (a tint palette, a colour map) holds a blank view the layer made. The blanking fixed
above is one way that happened; whether it was the way in these frames is not shown yet. (The player's face breaking,
listed here before, is fixed: see above.)

No ray tracing (the light is estimated): dark interiors and night, square light on faces, purple rooms now and then.
Over hours the card's memory still creeps up on 8 GB cards (restart the game if the world turns white or grey).
A start right after force-closing the game can stop after about 40 s: start again. Real frame rate on the test PC is
about 15 to 25 fps (frame generation doubles what is shown).
