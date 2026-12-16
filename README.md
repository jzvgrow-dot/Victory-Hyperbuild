# Xanax

An independent PC port of the Xbox build of GTA 6.
**Get it working first, then keep making it faster while it stays working.**

Release **v0.1.0** is published on this repo. No game files, shader
caches, or pipeline libraries are committed here; you need your own
copy of the game.

## Headline numbers (measured, Dec 15, 2026)

Test rig: Ryzen 9 9950X, RTX 4080 Super, 32 GB DDR5. Guest title:
the Xbox build, version 1.0.2.1. "Rendered" is the title's frame
rate; "presented" includes DLSS frame generation 2x — the hardware's
FG mode on this card, counted in full.

- **Series S profile, release build: settled 51.0 fps rendered
  (≈102 presented)**, mean 53.1, with a sustained 60.0 rendered cap
  plateau (≈120 presented) for ~55 s in the same run. The project
  record.
- **Series X profile, maxed settings, performance upscaler:**
  settled **28.0 fps rendered (≈56 presented)**, walk segment 30.7.
  Progression across Dec 15: 26.7 → 25.6 → 27.3 → 28.0.
- **Series X, ultra-quality upscaler (2960×1664 internal render):**
  settled 19.5 rendered.
- **Frame generation is proven presenting**, not just enabled:
  Streamline's frames-actually-presented counter read 2 per
  rendered frame on 72 of 72 polls of the latest Series X run.
- **Card memory:** 13,388 MB in use against a 14,332 MB target on
  the latest run (peak 13,741 MB) — under budget.
- A settled presented 60 at maxed Series X is **not yet held**.
  Series X fps is the standing work and gates any announcement.

## Run data

Every run of the rebased build, Dec 13–15, 2026. "Rendered" is the
title's frame rate; "presented" includes DLSS frame generation 2x.
Player-reported figures are marked (player-reported).

| # | Run | Config | Result |
|---|-----|--------|--------|
| 1 | Play check 1 (Dec 13) | Series S, title upscaler, FG inactive | In-world; presents ~24–31/s in polls |
| 2 | Play check 2 | Series S, DLSS Performance set, FG still inactive | Settled rendered ~19–22 fps |
| 3 | Play check 3 | Series S, stdout captured | Root cause of inactive FG found: runtime paths unset in the launch environment |
| 4 | Play check 4 | Series S, DLSS + FG 2x live | 40 min, no crash; final window settled 19–21 rendered (≈38–42 presented); earlier window ~22–23.5 rendered (≈44–47 presented); played by hand ~50–55 presented (player-reported) |
| 5 | Kerosene load test | Series S, DLSS Perf + FG 2x | Loads and runs; loader chain verified; menu not visible under FG |
| 6 | VISE load test | Series S, DLSS Perf + FG 2x | **Works** — 6,828 natives verified, plugins 4/4, overlay live, hot-reload verified |
| 7 | Menyoo test, FG off | Series S, FG off | **Works** — menu visible in-world |
| 8 | Menyoo test, FG 2x | Series S, FG 2x | Loads and draws; menu not visible in presented output |
| 9 | Overlay control probe | Series S, FG 2x | The build's own panel visible under FG 2x; external menus still buried — proven external-specific |
| 10 | Overlay verification, FG off | Registry build + test mod, FG off | 156,300 overlay callbacks, 40 min, zero crashes |
| 11 | Overlay verification, FG 2x | Registry build + test mod, FG 2x | 126,300 callbacks; presented tail 49.1–60.2 fps |
| 12 | Overlay decisive run | Marker test, FG 2x | Mechanism firing in-world (~58–60 fps at check); session later crashed on its own (Breakpad) |
| 13 | Player icon session (short) | Series S | Vehicle spawn completed (player-reported); crashed from the mod menu |
| 14 | Player session | Series S, DLSS, FG 2x, borderless, HDR10 | **50 min 40 s, no crash**; 118,200 presented frames (≈38.9 presented avg incl. menus); 12/12 vehicle spawns; peak 100 presented (player-reported) |
| 15 | SubLow Sound load test (queue) | Series S, FG 2x, VISE | Load PASS — plugins 5/5 incl. the radio plugin, no errors; no in-world data (account picker) |
| 16 | Player radio session | Series S | **SubLow Sound confirmed working in-game by the player**; crashed ~13 min in (player-reported) |
| 17 | Player session (observed) | Player-launched | In-world at three polls; no numbers claimed |
| 18 | Series X launch attempts ×3 | Series X + max settings (native/DLAA, LOD 4) | Crashed on launch all three times — the max-settings combination, not the profile (see run 22) |
| 19 | Mandy-love load test | Series S, VISE | Load PASS — loaded 6, failed 0; character swap unverified |
| 20 | LarpFPV load test (Dec 14) | Series S, FG 2x | **Load PASS** — in-world 29.7–32.6 rendered, 0 dropped. Flight controls not yet exercised |
| 21 | Mandy-love re-run (Dec 14) | Series S, VISE | Load PASS 6/6; in-world 29.6–37.0 rendered; the swap itself unproven |
| 22 | Series X diag run (Dec 14) | Series X, all-ultra, 3840×2160, FG 2x | **Series X in-world verified** — settled 16.2–17.1 rendered (≈33–34 presented), 0 dropped |
| 23 | PGO training run 1 (Dec 14) | Instrumented build | In-world 8.9–10.6 rendered (instrumentation overhead); no profile produced |
| 24 | PGO training run 2 | Instrumented, profile path set | In-world 8.3–11.8 rendered; profile file created but stayed 0 bytes |
| 25 | PGO training run 3 | Instrumented, continuous mode | In-world 7.6–11.3 rendered; profile full-size but merge failed. PGO parked |
| 26 | Pacing A/B (Dec 14) | Series X maxed, 4K | FG+Reflex on: settled 14.0 rendered. Both off: 15.4–16.3 rendered, card 98–100% busy. **Verdict: genuinely GPU-bound at maxed 4K** |
| 27 | GPU pass anatomy (Dec 14) | Series X maxed, 4K, log-mined | ~61 ms/frame of GPU work across ~1,400–1,600 passes (top 5 only ~19% — a long tail); VRAM overcommitted ~4.1–4.5 GB over budget |
| 28 | Absorb-pack play check (Dec 14) | Series S profile, 1920×1080, FG 2x | No crash; settled mean ~16.3 rendered (~33 presented); 100% host-prep-bound (54.5 ms prep vs ~23.9 ms GPU) |
| 29 | Overlay probe 4 (Dec 14) | Registry build + test mod, FG 2x | **Base-owned composite route proven**: readback matched on 171 of 171 samples under FG 2x |
| 30 | Overlay probe 5 | Instrumented test mod, FG 2x | The test mod's own marker was never built (its own invalid descriptor); composite route re-confirmed 118/118; no crash |
| 31 | Overlay probe 6 | Fixed test mod, FG 2x | Marker drawn every callback; readbacks 57,600/57,600 through load, then 0 in settled play — settled phase samples a different surface. Open item, narrowed |
| 32 | Round 6 play check (Dec 14) | Series S profile, 1920×1080, FG 2x | **No crash**; mean 18.1 rendered, last-20 mean 19.4 (≈36–39 presented); 10,537 frames presented |
| 33 | Release-vs-diag check (Dec 14) | Series S profile, release build, FG 2x | **Settled 51.0 rendered (≈102 presented)** — the build record; mean 53.1; sustained 60.0 rendered cap plateau (≈120 presented) ~55 s. Same source as a diagnostics build: 37.5 |
| 34 | Series X release check (Dec 14) | Series X, maxed settings, release, FG 2x | Settled **30.6 rendered** at 3840×2160 output (1920×1088 internal render), no crash |
| 35 | FAST_TRACE on-arm (Dec 14) | Series S, release | Settled 49.5 rendered — **no gain**; default stays off |
| 36 | Round 8 quality run (Dec 15) | Series X maxed, ultra-quality upscaler (2960×1664), release | Settled **19.5 rendered**; card ~1.6 GB over budget in quality mode |
| 37 | Diagnostics Run A (Dec 15) | Series X maxed, diag | Polls 16.1–17.9 rendered, no crash |
| 38 | Diagnostics Run B (Dec 15) | Series X, performance upscaler, diag | Standing 27.5 rendered; walk segment 28.4; post-walk 30.6, peak 34.0 |
| 39 | Tile-fix A/B (Dec 15) | Series X, performance upscaler, fix on | **Dark-block corruption gone by the player's eye**; standing 27.4 — fps unchanged |
| 40 | Tile-fix default-on check (Dec 15) | Series S profile, FG 2x | Pre-walk and walk held the **60.0 cap** throughout (12/12 walk samples); post-walk heavier area settled 26.9; no crash |
| 41 | Cleanup play check (Dec 15) | Series X, performance upscaler, release | 116 samples, mean **26.4 rendered**, walk 23.8, no crash |
| 42 | VImenu mod test (Dec 15) | Series X, performance upscaler, FG off, release | Mod loaded and ran; 215 in-world samples, mean **27.6 rendered**, no crash — **works** (FG-off) |
| 43 | Round 14 grading run (Dec 15) | Series X maxed, diag | Mean 23.1 rendered (diag) |
| 44 | Round 16 measure run (Dec 15) | Series X maxed, diag | Standing settled **26.7 rendered**, walk 19.2 |
| 45 | Round 17 measure run (Dec 15) | Series X maxed, diag | Standing settled **25.6 rendered**, walk 23.4 |
| 46 | Round 18 measure run (Dec 15) | Series X maxed, diag | Standing settled **27.3 rendered**, walk 26.9; card 15,136 MB — over target |
| 47 | Alias-share run (Dec 15) | Series X maxed, diag | Standing settled **28.0 rendered**, walk **30.7**; card 13,388 MB — **under the 14,332 MB target** at no fps cost. FG presenting proven on this run's log (2 presented per rendered frame, 72/72 polls) |

## Mod compatibility

Verified on this build only. **35 of 126** catalogue mods closed.

| Mod | Verdict |
|-----|---------|
| VISE (script framework) | **Works** — 6,828 natives verified, plugins 4/4, overlay live, hot-reload verified |
| SubLow Sound (custom radio, VISE plugin) | **Works in-game** — load PASS (plugins 5/5); confirmed playing in-game by the player. 64 songs + a 256-link DJ library |
| LarpFPV (FPV drone mod) | **Load PASS** — host live in-world; flying not yet exercised |
| Mandy-love (protagonist swap, VISE plugin) | **Load PASS** (6/6, both tests); in-world play verified; the swap itself not yet unambiguously captured |
| Menyoo (menu/spawner, test-only — never packaged) | **Works with FG off** (menu visible; 12/12 vehicle spawns in the player's 50-minute session); menu invisible under FG 2x |
| Kerosene | **Loads and runs** — loader chain verified end-to-end; menu not visible under FG |
| VImenu | **Works with FG off** — run 42 |
| Third-party launchers | **Superseded by ours** — the shipped launcher covers their function |

## Open items, stated plainly

- **Settled presented 60 at maxed Series X: not yet held.** ≈56
  presented is the current standing number (run 47). Series X fps
  gates the announcement.
- **External mod menus under frame generation:** the build's own
  composite route is proven (runs 29–31); a real mod menu seen in
  settled presented output is still open.
- **Water physics (boats/aircraft):** open; no verdict claimed.
- **PGO:** parked by decision after three instrumented runs.
- **Listing status:** release v0.1.0 is live on this repo. Not yet
  listed on any port tracker. XSEmu PR #732 is open and mergeable;
  the BuildWatch submission is prepared and unposted.

## Rules of the repo

- Windows, D3D12, Rust. GPL-3.0.
- No game files, no shader caches, no pipeline libraries — ever.
- Hardware RT is an opt-in profile, never default-on.
- No MFG unlocker. Frame generation is 2x on this hardware.
- Claims are stated with their conditions or not stated at all.
