# Xanax — Setup Guide

Xanax is a PC port of the Xbox build of GTA 6: a Direct3D 12 translation
layer plus a launcher. This guide takes you from the release download to
in-game. Everything here describes the shipped v0.1.0 package.

**You need your own copy of the game.** The download contains no game
files, no shader caches, and no pipeline libraries — Xanax runs the Xbox
build (title version 1.0.2.1) that you supply.

## Requirements

- Windows 10 or 11, 64-bit
- A Direct3D 12 GPU with current drivers. Development and every published
  measurement are on an RTX 4080 Super; the Series S profile (below) is
  the recommended starting point on smaller cards — the launcher's own
  guidance is Series S on 8 GB cards, with a texture step-down for 6 GB
  cards.
- ~20 GB free disk space for the package, the runtime downloads, and
  shader caches, plus space for your game files.
- An internet connection on first run (runtime downloads, below).

## Install

1. Download `xanax-win64.zip` and `SHA256SUMS.txt` from the
   [v0.1.0 release](https://github.com/jzvgrow-dot/Xanax/releases/tag/v0.1.0).
2. Verify the download: the zip's SHA-256 must match the line in
   `SHA256SUMS.txt`. In PowerShell:
   `Get-FileHash .\xanax-win64.zip -Algorithm SHA256`
3. Extract the zip to its own folder (for example `C:\Games\Xanax`).
   Keep the contents together — the two executables are a pair:
   - `Xanax.exe` — the launcher. This is what you run.
   - `xanax.exe` — the port itself. The launcher starts it; you never
     need to run it directly.

## First run

1. Start `Xanax.exe`. A splash screen and an intro video play while the
   launcher loads underneath — neither is skippable, and both finish on
   their own.
2. **Point the launcher at your game folder** — the folder that contains
   the game's executable (`game_scarlett_master.exe`). The launcher
   remembers it.
3. **Install the runtimes** from the launcher's runtimes panel. The
   package does not bundle them; the launcher downloads each one from
   its publisher (Microsoft's D3D12 Agility SDK, NVIDIA DLSS and
   Streamline, AMD FSR, SDL3) and verifies every file by SHA-256 before
   installing it beside `xanax.exe`. The same install can be done from a
   terminal instead: `scripts\get-runtimes.ps1`.
4. **Pick a profile.** Two ship:
   - **Series S** — the default, and the max-frames profile: DLSS
     upscaling with frame generation 2x. Start here.
   - **Series X** — the heavier profile (higher internal resolution and
     quality ceilings). Expect lower frame rates; it is the profile the
     all-ultra measurements in the README were taken on.
   The launcher's PC setup checks read your hardware and recommend
   settings, including VRAM-based texture adjustments.
5. Press **Play**.

## The account picker

Every launch stops once at the Xbox account picker before the game
loads. That is the guest title starting up, not a hang: **select the
account (or press Enter) and the game continues loading.** A launch
sitting at the picker is not in-game yet.

## Settings

- In-game, **F10** opens the settings panel. Changes write to
  `settings.ini` immediately and many take effect at the next start.
- The file lives at `%LOCALAPPDATA%\larp\data\7952987A\settings.ini`.
- Every key can be overridden with an environment variable (`LARP_*`);
  the README's Configuration section lists the measured configurations.
- Display mode is borderless by default.

## Mods

- The loader reads the `LARP_MODS_DIR` folder if set, otherwise a
  `mods\` folder beside `xanax.exe`. Drop loader mods (`.dll` / `.asi`)
  there.
- The launcher includes a mod manager for installing and toggling mods.
- Per-mod verdicts on this build are in the README's mod compatibility
  table and RESULTS.md — "loads" is only claimed where it was measured
  on this build.

## Updating

The launcher checks this repository's releases and can update itself in
place. Runtime folders you installed are kept across updates.

## What to expect

This is an in-development port, published with its measurements attached
(README.md, RESULTS.md). Current honest state: playable in-world,
50-minute-plus crash-free sessions on record, frame rates still being
raised round by round — stable presented 60 is the target, not yet a
held number. Maxed-out Series X settings at native 4K are the heaviest
combination measured, not the recommended one; the max settings set
recorded in the README's Configuration section is known-bad in
combination and is documented so nobody has to rediscover it.

## Troubleshooting

- **Crash on launch or in the first minutes:** update your GPU driver
  first. On an 8 GB card, switch to the Series S profile and close
  browsers and overlays.
- **Textures black or blurry on a 6 GB card:** apply the launcher's
  "Texture Detail −2 levels" PC setup fix.
- **Stuck at a screen that looks like a sign-in:** that's the account
  picker — see above.
- **Still stuck:** the launcher writes `launcher.log` and the game
  writes `crashes.log`. Include both when reporting a problem.
