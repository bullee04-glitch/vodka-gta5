# Vodka-GTA5 — fork notice

This repository is a fork of **VODKA** (by skuza), a high-performance
standalone Windows x64 fork of `larp`, an Xbox Series compatibility layer.
Base source: the Vodka **v0.7.0** source tree (`vodka-src-v070` snapshot).
All upstream code, shaders, launcher sources and third-party sources keep
their original licenses and notices — see `LICENSE` (GPL-3.0-or-later) and
the credits section in `README.md`. Publish each binary release alongside
equivalent access to the complete corresponding source, per GPLv3 §6.

This repository and its releases contain **no original game files, game
code, game assets, saves, caches, or proprietary SDK binaries**. Supply your
own copy of the title. The project is independent of the game's developer
and publisher.

## Local additions in this fork

Under `profiles/gta5/`:

- `controls.ini` — GTA V PC defaults from the BisectHosting GTA V Controls
  Guide (Windows PC Keyboard & Mouse section), mapped into CNF's Classic PC
  pad scheme. This is the human-readable source layout.
- `bindings.ini` — the same layout translated to Vodka's `bindings.ini`
  format (Vodka does not read CNF `controls.ini`). Key points:
  - `NativeAim = 1` for the 1:1 mouse look hook, and the launch script pins
    `LARP_MOUSE_RAW_THREAD=1` (dedicated `WM_INPUT` raw-input thread).
  - `AimSensitivity = 0.000675` rad/count (= CNF default 0.0015 × the
    profile's `sensitivity = 0.45`).
  - Guide bindings with no slot in either format are listed in the comments
    of both files.
- `launch-vodka.cmd` / `launch-main.cmd` — main-build launchers: point
  `LARP_MNK_BINDINGS` at the profile's `bindings.ini`, mirror it to the
  Vodka install dir for the GUI launcher, pin raw mouse input, force the
  NVIDIA shader heap to 2048 MiB via the bundled `shaderheap2048` tool
  (sets driver setting `0x001ABC0F` to `2048 << 20`, elevating once via UAC
  if the profile write needs administrator rights), then run
  `vodka.exe run <game> --execute --console series-s`.
- `shaderheap2048/` — source + build of the shader-heap forcing tool
  (`shaderheap2048.rs`, build: `rustc --edition 2021 -O`).
- `VodkaGTA5.exe` (+ `launcher.rs`) — double-click launcher: finds
  `launch-main.cmd` next to itself (or in `profiles/gta5/`) and starts it
  hidden. Still needs a Vodka install, its runtimes and your own game copy.
- `mfg/MFGUnlocker.dll` — bundled Universal MFG-Unlocker v1.7.3 binary
  (by dashdogy / Michael Roble, MIT — see `mfg/LICENSE-MFGUnlocker.txt`;
  SHA-256 `AE31D1D40AD47C017E7A61C94B40EE828475EBC544BF4A84711C70B7FA46DB7C`,
  the same pin Vodka's `scripts/get-runtimes.ps1` verifies). The launch
  script prefers this bundled copy for `LARP_MFG_UNLOCKER`, falling back to
  the install-dir copy (`%LOCALAPPDATA%\VODKA\mfg\`).

## Building

See "Build from source" in `README.md`. Keep `shader-replace` beside
`vodka.exe` when moving a build.
