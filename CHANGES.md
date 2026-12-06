# Nightjar: changes

## 2.0.1 (2026-12-05)

- Texture streaming budget 2,000 MB (was 2,500), and on 8 GB cards frame generation off and texture detail one
  level down recommended (larp's own advice for drops while driving): with 2.0's choices an RTX 5060 ran at 2 to 20 fps
  with freezes of up to 4 s while driving fast.

## 2.0 (2026-12-05)

- **Built on larp** ([gamingwithhomie/larp](https://github.com/gamingwithhomie/larp), GPL-3.0-or-later): the
  layer is larp's, built from its source unchanged, except that the game-derived replacement shaders
  (`shaders\replace`, decompiled from the game's own shaders) are left out of this repository and its releases.
  Why: on the test PC (RTX 5060 8 GB, Series S) larp ran at 25 to 30 fps in play with ray tracing on, against
  Nightjar 1.1's 19 to 21 fps without it, and showed no one-frame black flashes in play.
- **One-click start** (`Play Nightjar 2.cmd`, `Play-Nightjar.ps1`): asks for the game folder once; Series S profile,
  texture streaming budget 2,500 MB for 8 GB cards, keyboard and mouse with PC key prompts and keyboard driving,
  borderless; saves and settings in `%LOCALAPPDATA%\victory\data` (as Nightjar 1, so progress carries on); keeps the
  last 8 logs.
- **Report key F11** (`Report-Key.ps1`): while the game runs, saves `reports\<date-time>\` with a screenshot of the
  game window, the log (whole and its last 300 lines), the in-game settings and the memory in use. Nothing is sent.
- Tested on one PC. Not tested: other cards, AMD/Intel, the Series X profile with these scripts.

## 1.x

Nightjar 1.0 and 1.1 (its own layer, from the VIctory family by way of other forks): see the `v1.1` tag, its
CHANGES.md.
