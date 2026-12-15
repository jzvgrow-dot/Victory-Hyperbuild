# Xanax

An independent PC port of the Xbox build of GTA 6, rebuilt around one idea:
**get it working first, then keep making it faster while it stays working.**

This project is **Xanax**. This repository is the public home of Xanax: the full build
tree (the port, the launcher, the mod loader), the changes made on top
of the base, and the measured record of every run — [RESULTS.md](RESULTS.md).
No game files, shader caches, or pipeline libraries are committed here;
you need your own copy of the game.

Status as of **Dec 14, 2026 (evening)**: the build is playable
in-world on the target rig, mods load and run on it, and the
frame-rate work is mid-program. **Release v0.1.0 is published** on
this repo with the full build attached. The honest headline numbers,
all measured and recorded below: **Series S profile settles ~16–19
fps rendered (≈33–39 presented at DLSS FG 2x)** in the latest checks,
with a 50-minute crash-free player session on record; **Series X
profile at all-ultra settings settles 16.2–17.1 fps rendered (≈33–34
presented)**. Where the frame goes depends on the configuration, and
both halves are now measured: at maxed Series X 4K the frame is
GPU-bound (card 98–100% busy, ~61 ms of GPU work across ~1,500
passes); at Series S 1080p it is host-prep-bound (54.5 ms of CPU prep
against ~24 ms of GPU work — and half that prep turned out to be the
machine's own timer hardware, see round 7 below). **Stable presented
60 is not yet held** — raising and stabilising fps is the standing
work.

## Why this exists

The console build runs on unified memory with a GPU the game was written
for. A PC port pays for every place the translation assumes that world:
per-frame view construction, guest/host copies and copy-backs that wait
on fences, shader translation overhead, submissions serialised behind
locks. Measured on this project, the cost moves with the configuration:
maxed-out 4K saturates the GPU itself, while at 1080p the dominant cost
is host CPU work around the GPU — including, on this test rig, tens of
milliseconds per frame spent inside the operating system's own timer
calls. That is the cost this build attacks, in the open, with the
numbers published.

The long game: a working, public, improving PC build is pressure. A
native PC release is how this game gets the build it deserves — every
week a community build like this one is playable is a week that
release gets harder to delay.

## The doctrine

- **Proven on weaker hardware = proven.** A technique measured working
  on hardware equal to or weaker than the target rig gets enabled, not
  re-tested. No verification ladder, no per-item A/B gates.
- **Working base first.** Reach a playable build with everything proven
  switched on, then improve in small steps while it stays working.
- **The presentation stack counts.** Upscaling and frame generation are
  how the target frame rate is actually composed — on this hardware,
  they are headroom, not a caveat.
- **Measure the big claims.** Every number in this README and in
  RESULTS.md comes from a run log or a run record, stated with its
  conditions. Anything not yet measured is labelled open, not implied.

## Architecture

Xanax is an independent build on the **vodka v0.7.0**
architecture (the larp D3D12 compatibility layer: guest Xbox Series
title on Windows, Direct3D 12, Rust). Base tree: upstream v0.7.0
(ad61e457) plus this project's own commits. GPL-3.0 throughout.

**Naming (2026-12-14):** the game binary is `xanax.exe` and the
launcher is Xanax throughout. Both were renamed from their upstream
names (`vodka.exe`, VODKA) on 2026-12-14; run records below from
before that date name the binary as it was built at the time.

What this project changed on top of the base, in the tree today:

- **AC-352 rect-range fix** — a wrapping 32-bit vertex-range
  calculation in `crates/larp-gpu/src/draw.rs` corrected
  (draw.rs:7790).
- **Max-frames defaults** — the CLI guest-profile default is Series S;
  frame generation defaults to 2x (`crates/larp-game/src/settings.rs`,
  `crates/larp-hle/src/settings.rs`).
- **AC-376 overlay callback registry** — a sanctioned post-frame-gen
  composite point for loader mods: an external-callback registry in
  `crates/larp-gpu/src/overlay.rs`, invoked inside `overlay::record`
  after the base panels, plus a loader handshake
  (`LarpOverlayHandshake`, version 1) in `apps/larp/src/mods.rs` that
  hands the registry entry point to mod DLLs exporting it. Mods
  without the export load exactly as before. Built because external
  overlay proxies draw under DLSS frame generation but never reach
  the presented frame (see the mod section).
- **CPU-submit cost patch (commit cde1c03)** — attacks the measured
  host-side bottleneck:
  - *Recording order* (`apps/larp/src/subrender_order.rs`): the
    title's own recording-task ring is re-sorted longest-first using
    per-list recording costs learned at runtime (EWMA-smoothed,
    keyed by list function), under the ring's own lock, with the
    command-chunk reserve raised. Byte-verified install against the
    title build (hash-checked code spans; a mismatch installs
    nothing) and kill-switched by `LARP_RECORD_ORDER=0`, with a
    `=report` mode that times without reordering.
  - *Submit coalescing counters* (`LARP_SUBMIT_COALESCE=report`):
    report-only instrumentation in sendprep/queue counting what a
    real small-call coalescing pass could bank, before that pass is
    built.
  - Landed Dec 14, 2026, and **verified the same day**: worth
    ~5.4 ms/frame on the Series X profile (sendprep gain 7.26 ms with
    the patch on vs 1.86 ms off, zero order violations). The
    coalescer counters read zero across the board, so the coalescing
    pass itself will not be built — that question is closed on
    evidence.

- **FPS rounds 2–5 (Dec 14, 2026)** — a sequence of measured,
  kill-switched fixes: a GI ultra-mode correction
  (`LARP_GI_ULTRA_FIX=0`), hair tile shadows (`LARP_HAIR_TILE_SHADOWS=off`),
  a widened fresh-frames window in the ray-tracing path, DirectStorage
  prefetch, a HostList card-list reset and a session-long driver-cache
  trim aimed at the memory footprint (the follow-up probe showed the
  ~36 GB plateau is load-phase resident allocation, not a leak — the
  reset stays because it is correct, not because it shrank anything),
  Reflex markers moved to the true frame boundaries, and
  `LARP_REFLEX=off` honoured under frame generation.
- **Pacing A/B verdict (Dec 14, 2026)** — with frame generation and
  Reflex off, the card sits 98–100% busy at maxed Series X: the 4K
  frame is genuinely GPU-bound, and the Reflex/DLSS-G hold suspected
  earlier is cleared. The same test confirmed the swap chain runs
  without tearing at 4K because the oversized output disables it.
- **v0.7.3 absorb pack (Dec 14, 2026)** — four of five patches from
  the upstream v0.7.3 line, absorbed and gated as one landing:
  subrender worker scaling, audio XMA stability, a hooks watchdog
  lock-retry, and thin-pacing defaults. The fifth (a detile scratch
  pool) failed its gate against this tree's memory manager and was
  pulled the same hour; it returned, re-ported, in round 6.
- **FPS round 6 (Dec 14, 2026)** — the detile scratch pool re-ported
  onto this tree's card-memory manager (`LARP_DETILE_POOL=0` restores
  the fixed pool); texture-heap compaction that engages past the
  DXGI VRAM budget (`LARP_VRAM_BUDGET_ENFORCE=0`; honest scope:
  hundreds of MB — the 4K overcommit is the title's own demand at
  these settings); ray-tracing build barriers scoped to their build
  destinations instead of going global; and the swap-chain buffer
  count default raised to 3, the RTX 40-series tuning (the previous
  default of 2 was RTX 50 flip-metering tuning).
- **FPS round 7 (Dec 14, 2026)** — the timer round. A full anatomy of
  a play check (Antigravity Task 006) found this rig's performance
  counter running on HPET hardware, so every `Instant::now()` in the
  layer traps into the kernel (~1 µs single-threaded, ~10–30 µs
  across the recording threads): ~128,000 timer calls per frame,
  ~27 ms of it inside 1,287 tiny fill steps. Round 7 moves the
  hot-path timers to an invariant-TSC clock (`LARP_RDTSC_TIMERS=0`
  restores the system clock exactly) and adds
  `LARP_DIAG_HASH_CHECK=0` to skip the diagnostics build's
  ~20 ms/frame BLAKE3 verification sweeps. Landed; its gate and play
  check are the next runs on the list, judged on whole-interval
  figures (`prep_ms`), not the per-call counters.
- **Launcher (Dec 14, 2026)** — Xanax branding and icon throughout; a
  splash screen and a full intro video at startup, both unskippable,
  with loading running underneath them; the built-in updater points
  only at this repository (the upstream mirror source is removed);
  and a guard so the launcher can never mistake itself for the game
  binary — the two executables' names differ only by case, and a
  bare staging folder once made it launch copies of itself.

Deliberately not ported: the previous fork's epoch cache. The base
instruments descriptor makes and allocator resets natively; the port
is gated on that measurement, per the doctrine above.

## Test rig

Every run below was measured on the same machine:

- Ryzen 9 9950X, RTX 4080 Super, 32 GB DDR5
- Guest title: the Xbox build, version 1.0.2.1
- Diag binary for the Dec 13 runs: `vodka.exe` 36,892,160 bytes,
  sha256 `E8801E0E076C8FB6A3DF1CBEB0FBC98C8117F0AADECCBB93B0D5DC20D1310B79`
  (AC-376 runs used the registry build, 27,759,104 bytes; the PGO
  instrumented build is 58,268,160 bytes, sha256 in RESULTS.md)
- No MFG component installed; `LARP_MFG_UNLOCKER` unset in every run.
  Frame generation on this card is 2x — that is the hardware's
  DLSS FG mode, and it is what every "presented" figure here uses.

## Run data

Every run of the rebased build, Dec 13–14, 2026. Full entries with
conditions and log references: [RESULTS.md](RESULTS.md). "Rendered"
is the title's frame rate; "presented" includes DLSS frame
generation 2x. Player-reported figures are marked (player-reported).

| # | Run | Config | Result |
|---|-----|--------|--------|
| 1 | Play check 1 (Dec 13) | Series S, title upscaler, FG inactive | In-world; presents ~24–31/s in polls |
| 2 | Play check 2 | Series S, DLSS Performance set, FG still inactive | Settled rendered ~19–22 fps |
| 3 | Play check 3 | Series S, stdout captured | Root cause of inactive FG found: DLSS/FSR runtime paths unset in the launch environment |
| 4 | Play check 4 | Series S, DLSS + FG 2x live | 40 min, no crash; final window settled 19–21 rendered (≈38–42 presented); earlier window ~22–23.5 rendered (≈44–47 presented); played by hand ~50–55 presented (player-reported) |
| 5 | Kerosene load test | Series S, DLSS Perf + FG 2x | Loads and runs; loader chain verified; F4 menu not visible (AC-376) |
| 6 | VISE load test | Series S, DLSS Perf + FG 2x | **Works** — 6,828 natives verified, plugins 4/4, overlay live, hot-reload verified |
| 7 | Menyoo test, FG off | Series S, FG off | **Works** — menu visible in-world |
| 8 | Menyoo test, FG 2x | Series S, FG 2x | Loads and draws; menu not visible in presented output (AC-376) |
| 9 | AC-376 control probe | Series S, FG 2x | Base F10 panel visible under FG 2x; Menyoo still buried — external-proxy-specific, proven |
| 10 | AC-376 FG-off verification | Registry build + test mod, FG off | 156,300 overlay callbacks, 40 min, zero crashes; marker visual unproven (capture path) |
| 11 | AC-376 FG 2x verification | Registry build + test mod, FG 2x | 126,300 callbacks; presented tail 49.1–60.2 fps; marker 0 px in strict scans — visibility unproven |
| 12 | AC-376 decisive run | Marker 480×120, FG 2x | Mechanism firing in-world (~58–60 fps at check); taken over by the player, crashed on its own at 18:25 MST (Breakpad) |
| 13 | Player icon session (short) | Series S | Menyoo opened, vehicle spawn completed (player-reported); crashed from the mod menu |
| 14 | Player session (Jake) | Series S, DLSS, FG 2x, borderless, HDR10 | **50 min 40 s, no crash**; 118,200 presented frames (≈38.9 presented avg incl. menus and ~40 min at six stars); Menyoo 12/12 vehicle spawns; peak 100 presented (player-reported) |
| 15 | SubLow Sound load test (queue) | Series S, FG 2x, VISE | Load PASS — plugins 5/5 incl. the radio plugin, "ready", no errors; run sat at the account picker, no in-world data |
| 16 | Player radio session (Jake) | Series S | **SubLow Sound confirmed working in-game by the player** ("worked perfectly"); crashed ~13 min in (player-reported) |
| 17 | Player session (observed) | Player-launched | In-world at three queue polls; no readout pulled, no numbers claimed |
| 18 | Series X launch attempts ×3 | Series X + max settings (native/DLAA, LOD 4) | Crashed on launch all three times — the max-settings combination, not the profile (see run 22) |
| 19 | Mandy-love load test | Series S, VISE | Load PASS — VISE loaded=6 failed=0; character swap unverified. (The desktop blue-screened at 21:57 MST that night, minutes after this run — VIDEO_TDR_FAILURE; see the correction in RESULTS.md) |
| 20 | LarpFPV load test (Dec 14) | Series S, FG 2x | **Load PASS** — drone presets, vJoy input, motor audio, settings window, Present observed; in-world 29.7–32.6 rendered, 0 dropped. Flight controls not yet exercised |
| 21 | Mandy-love re-run (Dec 14) | Series S, VISE | Load PASS 6/6; in-world 29.6–37.0 rendered; screenshot HUD 73.2 presented; in-world scene proven, the swap itself unproven |
| 22 | Series X diag run (Dec 14) | Series X, all-ultra, DLSS ultra quality, draw_scale 150%, 3840×2160, FG 2x | **Series X in-world verified** — settled 16.2–17.1 rendered (≈33–34 presented), ~9,300 draws/frame, 0 dropped. (Its "GPU ~6 ms" figure was the wait metric, not GPU work; runs 26–27 supersede the anatomy) |
| 23 | PGO training run 1 (Dec 14) | Instrumented build | In-world 8.9–10.6 rendered (instrumentation overhead); no profile file produced |
| 24 | PGO training run 2 | Instrumented, profile path set | In-world 8.3–11.8 rendered; profile file created but stayed 0 bytes |
| 25 | PGO training run 3 | Instrumented, continuous mode | In-world 7.6–11.3 rendered; profile full-size (13,216,240 B) but merge failed — "truncated profile data". PGO still open |
| 26 | Pacing A/B (Dec 14) | Series X maxed, 4K | Run A (FG + Reflex on): settled 14.0 rendered, card 84–92% busy. Run B (FG + Reflex off): 15.4–16.3 rendered, card 98–100% busy. **Verdict: genuinely GPU-bound at maxed 4K**; the Reflex/DLSS-G hold is cleared |
| 27 | GPU pass anatomy (Task 005) | Series X maxed, 4K, log-mined | ~61 ms/frame of GPU work across ~1,400–1,600 passes (top 5 only ~19% — a long tail); compute queue 0.000 ms (everything rides the graphics queue); VRAM overcommitted ~4.1–4.5 GB over the DXGI budget |
| 28 | Absorb-pack play check (Dec 14) | Series S profile, 1920×1080 output, DLSS FG 2x | No crash; settled mean ~16.3 rendered (~33 presented). Task 006 anatomy of this run: **100% host-prep-bound** — 54.5 ms prep vs ~23.9 ms GPU, card 38% busy; ~27 ms of the prep is HPET timer traps, ~21 ms is diagnostics hash sweeps. VRAM fine at 1080p (1.0 GB headroom) |
| 29 | AC-376 probe 4 (Dec 14) | Registry build + test mod, FG 2x | **Seam A proven**: the base-owned composite word matched on 171 of 171 readbacks under DLSS FG 2x. The external test mod's marker tallied 0 — later shown to be never drawn (run 30) |
| 30 | AC-376 probe 5 | Instrumented test mod, FG 2x | The marker was **never built**: `CreateCommittedResource` failed with E_INVALIDARG (sample count 0 in the test mod's own descriptor). Seam A re-confirmed 118/118; no crash |
| 31 | AC-376 probe 6 | Fixed test mod, FG 2x | Marker built and drawn every callback; readbacks 57,600/57,600 through the picker and world load, then 0 in settled play while callbacks continued — the settled-phase readback samples a different surface. Seam A re-confirmed 136/136 |
| 32 | Round 6 play check (Dec 14) | Series S profile, 1920×1080, DLSS FG 2x | **No crash**; 124 in-world samples, mean 18.1 rendered, last-20 mean 19.4 (≈36–39 presented); 10,537 frames presented; private memory 28.8 GB at close (load-phase resident, see round 4 note) |

## Mod compatibility

Every mod gets a load test on this build; verdicts are recorded per
run in RESULTS.md. The runtime loader reads `LARP_MODS_DIR`, then
`mods\` beside the executable; the launcher ships a mod manager
(`launcher/src-tauri/src/mods.rs`).

| Mod | Verdict |
|-----|---------|
| VISE (script framework) | **Works** — 6,828 natives verified / 1 self-skipped, plugins 4/4, DX12 ImGui overlay live, Luau heartbeat live, hot-reload verified in-run |
| SubLow Sound (custom radio station, VISE plugin) | **Works in-game** — load PASS in the queue test (plugins 5/5, "ready", no errors); confirmed playing in-game by the player in his own session. The station carries 64 songs and a 256-link DJ library (the pack synced to the desktop install; the load test ran with the 64-link set) |
| LarpFPV (FPV drone mod) | **Load PASS** — host live in-world (presets, vJoy, motor audio, settings window); actually flying the drone not yet exercised |
| Mandy-love (protagonist swap, VISE plugin) | **Load PASS** (6/6 plugins incl. mandy-love.asi, both tests); in-world play verified; the character swap itself not yet unambiguously captured — verdict stays load-level |
| Menyoo (menu/spawner, test-only — closed binary, never packaged) | **Works with FG off** (menu visible, and 12/12 vehicle spawns in the player's 50-minute session); menu invisible under FG 2x — the AC-376 problem |
| Kerosene | **Loads and runs** — loader chain verified end-to-end, state written in-run; F4 menu not visible (AC-376 surface) |
| Third-party launchers (AmericasLauncher, MiniXS-Launcher) | **Superseded by ours** — the shipped launcher's mod manager covers their function |

### AC-376 — the overlay problem, stated plainly

External overlay proxies (dxgi.dll Present hooks) draw successfully
under DLSS frame generation but never reach the presented frame —
Streamline owns presentation and offers them no composite point. The
control case is proven: the base's own F10 settings panel, which
composites inside `overlay::record`, **is** visible under FG 2x
(run 9), while Menyoo's menu, logging `drew=true`, is not (runs 8–9).

The fix in the tree is the callback registry described under
Architecture. Its mechanism is proven live: a first-party test mod
registered through the loader handshake and its callback fired on
every presented frame — 156,300 times over a full FG-off run and
126,300 under FG 2x, zero crashes (runs 10–11).

Two Dec 14 evening results move this forward. **Seam A — the
base-owned composite route — is proven**: in-engine readback of the
presented surface matched the expected word on 171 of 171 samples
under FG 2x (run 29), re-confirmed 118/118 and 136/136 since. And
the external test mod's long run of zero tallies turned out to be
the test mod's own bug, not the seam: its marker resource was never
created (an invalid sample count, E_INVALIDARG — run 30). With that
fixed, the marker drew on every callback and read back perfectly
through the picker and world load (57,600/57,600 — run 31). What
remains open is narrower than it was: in settled in-world play the
readback samples a different surface than the one the marker lands
on, so the open step is a buffer-identity diagnosis of the settled
phase. AC-376 stays open until a real mod menu through the registry
is seen in settled presented output.

## Configuration

The layer's settings live in `settings.ini` in the title's data
folder (`%LOCALAPPDATA%\larp\data\7952987A\settings.ini`), are
editable in-game from the F10 panel (changes write to the file at
once), and every key can be overridden by an environment variable
(`LARP_*`). Many keys take effect at the next title start.

The configuration the current numbers were measured under:

- **Series S runs (Dec 13):** `upscaler = dlss`,
  `upscaler_mode = performance`, `frame_generation = 2x`,
  `frame_generator = dlss`, `reflex = boost`, `frame_rate = 60`.
- **All-ultra boost configuration (current live settings, used by
  the Dec 14 Series X run):** all 37 quality keys at ultra,
  `texture_detail = full`, `draw_scale = 150%`, `lod_scale = 2`,
  `grass_lod = 2`, `ssro_sample_count = 4`, ray reconstruction on,
  RT shadows on, depth of field on, `upscaler_mode = ultra quality`,
  `frame_generation = 2x dlss`, reflex boost, HDR on,
  `display_mode = borderless`, output 3840×2160 on Series X.
- **Max settings set (known-bad in combination, run 18):**
  `upscaler_mode = native` (DLAA), lod_scale 4, ssro 8,
  crowd/traffic 150% — crashed the Series X profile on launch three
  times. It ran on Series S. Recorded so nobody has to rediscover it.

## Open items, stated plainly

- **Stable presented 60: NOT yet held.** Best settled windows so far
  are ≈44–47 presented (Series S, run 4) and ≈33–34 presented
  (Series X all-ultra, run 22). The frame budget is now measured on
  both configurations: maxed 4K is GPU-bound across ~1,500 passes
  (run 27), and 1080p is host-prep-bound — which is what the
  CPU-submit patch (verified, ~5.4 ms/frame) and the round 7 timer
  work attack.
- **Round 7 measurement: owed.** The rdtsc timers and the hash-check
  switch are landed; the gate build and the play check that reads
  `prep_ms` before/after (plus same-exe A/Bs of both switches) are
  the next runs. Task 006's prediction is 25–38 ms/frame of timer
  cost plus ~20 ms of sweeps on this rig — a prediction, not a claim,
  until the runs land.
- **The rig's timer hardware:** this machine's boot configuration
  forces the performance counter onto HPET, the slowest clock source
  it has. Every diag number recorded on this rig carries that tax;
  changing the boot setting is the machine owner's call and has been
  flagged to him with the measured estimate.
- **AC-375 PGO: parked.** Three instrumented training runs are on
  record (runs 23–25); every exit route bypassed the profile flush
  and no mergeable profile was captured. Parked by decision — no
  more time goes into the flush without new evidence.
- **AC-376: Seam A proven; Seam C down to a buffer-identity
  question** (see above).
- **AC-380 fluid-medium vehicle physics: open.** Boats snap/rotate
  without water-physics feel and aircraft do not gain lift (noted by
  the player in run 14; cars unaffected). The Dec 14 Series X run
  read the water copyback counters — flat 0.0–0.1 ms / 0.00 MB in
  every sampled segment — but exercised no water segment, so no
  verdict is claimed. The code-reading lane is exhausted; the next
  step is a diagnostic run that actually puts a boat in the water.
- **Mod pass: continuing.** 126 catalogue mods is the full list; the
  first five are closed (VISE works, Kerosene runs, Menyoo works
  FG-off, both launchers superseded) and the Fun-category pass is
  under way (LarpFPV and Mandy-love above). Online/co-op mods get
  explicit verification; every runtime gap they expose becomes
  numbered work.
- **Listing status:** release **v0.1.0 is live** on this repo with
  the full build attached (zip + SHA256SUMS, digests verified after
  upload). PortWatch: the original repo was archived Dec 11, 2026;
  the listing request now stands as a comment on the successor repo's
  issue #31. XSEmu PR #732 and AmericasLauncher PR #934 are open.
  ViceLauncher closed PR #261 — they only list ports that Build
  Watch puts up — so the prepared BuildWatch submission is now the
  path into both; it is written and waiting on a one-time Discord
  sign-in. Not yet listed anywhere; the numbers above are the
  listing case, and nothing about them is rounded up.

## Rules of the repo

- Windows, D3D12, Rust. GPL-3.0.
- No game files, no shader caches, no pipeline libraries — ever.
- Hardware RT is an opt-in profile, never default-on.
- No MFG unlocker. Frame generation defaults are 2x.
- Every game run gets a RESULTS.md entry, verifiable claims only.
- Claims are stated with their conditions or not stated at all.

The predecessor fork is closed: its final RESULTS entry
landed Dec 12, 2026, and all work continues here.
