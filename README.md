# Victory — Hyperbuild

An independent PC port of the Xbox build of GTA 6, rebuilt around one idea:
**get it working first, then keep making it faster while it stays working.**

This repository is the public home of the hyperbuild — a ground-up
performance pass over the whole port. The full build tree is published
here: the rebased port, the hyperbuild changes on top of it, the plan,
and the running status. Every run's measured results are recorded in
[RESULTS.md](RESULTS.md). No game files, shader caches, or pipeline
libraries will ever be committed here.

## Why this exists

The console build runs on unified memory with a GPU the game was written
for. A PC port pays for every place the translation assumes that world:
per-frame view construction, guest/host copies and copy-backs that wait on
fences, shader translation that widens half-precision math and corrects
the rounding afterwards, submissions serialised behind locks. None of that
cost is the cost of moving bytes — measured across the field, it is
synchronisation, faults, locks, and extra intermediate copies. All of it
is removable in software.

The long game: a working, public, improving PC build is pressure. Full
native 4K at maximum frame rates arrives with an official PC release —
every week a community build like this one is playable is a week that
release gets harder to delay.

## The doctrine

- **Proven on weaker hardware = proven.** A technique measured working on
  hardware equal to or weaker than the target rig gets enabled, not
  re-tested. No verification ladder, no per-item A/B gates.
- **Working base first.** Reach a playable build with everything proven
  switched on, then improve in small steps while it stays working.
- **The presentation stack counts.** Upscaling and frame generation are
  how the target frame rate is actually composed — on this hardware,
  they are headroom, not a caveat.
- **Measure the big claims.** Our own baseline and every priced item in
  the program come from measurements, stated with their conditions.

## The target

A working **50–60 fps presented** on RTX 4080 Super-class hardware, with
the full presentation stack shipped as the launcher's default profile:

- Series-S-class guest profile
- DLSS Performance-class upscaling in the max-frames profile (Quality
  available; FSR twin profile for AMD)
- Frame generation 2x with even frame pacing
- Borderless independent-flip presentation

…improving from there. A native, frame-generation-off profile remains
available as the measurement profile — it is not the shipped default.

## How the build was assembled

Three full research sweeps, completed Dec 12, 2026, synthesised into one
program:

1. **Shader sweep** — how guest shaders are translated, and where the
   translation itself costs frames.
2. **Memory sweep** — every Xbox-to-PC RAM holdup: copies, copy-backs,
   synchronisation, and page-fault costs, and how each one is removed.
3. **Verified-claims haul** — every public build/FPS claim in the scene,
   checked against its full conditions (resolution, upscaling, frame
   generation, hardware) before anything was absorbed from it. The
   haul's honest headline: no public build renders this game at native
   2160p, frame generation off, at 50–60 fps — every verified 50–60
   figure is the presentation stack above over a ~25–35 fps rendered
   base. That stack is therefore Tier A of this build, not a footnote.

Our own measured baseline going in: 6.1–7.3 fps in-world at native 2160p,
frame generation off, with ~120 ms of the ~130 ms frame spent in host CPU
work (submit prep, copies, copy-back). The program below is priced
against that split.

## The program (summary)

Full detail, build order, and live status: [HYPERBUILD.md](HYPERBUILD.md)

| Tier | Contents |
|------|----------|
| **A — Presentation stack** | Series-S-class profile + DLSS Performance-class + FG 2x with even pacing + independent-flip presentation, shipped as the default profile (FSR twin for AMD) |
| **B — The rendered base** | Epoch cache for per-frame view construction (priced at 65.83 ms/frame in our own measurement); never-wait copy-back with overwrite hole-punch; per-thread heap feed queues; bind-time ownership takeover; GPU upload-heap placement; a submission bundle (texture-serial waits, AVX2 copies, shared heaps, barrier join/narrow set, empty-BVH dispatch stub) whose source measurement halved heavy-draw prep; a submit-prep batch of proven small cuts (CBV dedup, spatial watch index, lock-free range set, once-per-submission uploads) |
| **C — GPU** | Shader optimisation stack raise (InstCombine + SimplifyCFG — measured GPU busy ~100–115 ms → ~55–63 ms on an RTX 2060 SUPER); native SM 6.2 half-precision emission (measured −4.5 ms/frame on an RX 7600); wave64 register-pressure work behind corpus censuses; opt-in hardware ray-tracing profile (guest BVH → native DXR — never default-on) |
| **D — Session survival** | Warm pipeline manifest and played-pipeline prebuild (unwarmed drivers measured at 5.3 s per new pipeline in-game); residency tiers; streaming-budget controller; commit-on-demand heaps; verified bug fixes, starting with a wrapping 32-bit vertex-range calculation found in the current tree |

## Status

**Dec 13, 2026 — the rebased build is live and playable.** The
hyperbuild was re-based onto the larp/vodka v0.7.0 architecture
(GPL-3.0) — the strongest public base in the scene — with the
hyperbuild staging on top: Series-S as the default guest profile,
frame generation 2x on by default, and a wrapping 32-bit vertex-range
fix found in the base tree. The full tree is published in this repo.

Measured on the target rig (Ryzen 9 9950X, RTX 4080 Super, 32 GB):

- Play checks 1–4 (Dec 13): settled ~19–23 fps rendered in-world with
  DLSS Performance + FG 2x, ≈38–46 fps presented; final-window
  19–21 rendered (≈38–42 presented) across a full 40-minute run, no
  crashes. Played by hand, the same build presents ~50–55 fps.
- The frame-generation stack initially never engaged (the DLSS/FSR
  runtime paths were not wired into the launch environment); root
  cause found in the run logs and fixed — FG verdict and per-frame
  generation times are now logged and verified in-world.
- Next for frame rate: stabilise a sustained ~30 rendered (≈60
  presented), then the PGO evaluation (AC-375). The epoch cache is
  deliberately not ported yet — the new base instruments descriptor
  makes and allocator resets natively, and the port is gated on that
  measurement, per the doctrine above.

### Mod compatibility (in progress)

Every mod in the catalogue gets a load test on this build; verdicts
are recorded per run in RESULTS.md. So far:

| Mod | Verdict |
|-----|---------|
| VISE (script framework, MIT) | **Works** — 6,828 natives verified, 4/4 plugins, DX12 overlay live, hot-reload verified in-run |
| menyoo-dx12 (test-only, closed binary — never packaged) | **Works with FG off**; menu invisible under FG 2x (see AC-376) |
| Kerosene (MIT) | **Loads and runs** — loader chain verified, state written in-run; F4 menu not visible (see AC-376) |
| AC-376 overlay registry (ours) | **Mechanism proven** — a sanctioned post-FG composite point for loader mods: handshake + callback registry, 156,300 callbacks over a full 40-min FG-off run, zero crashes; visual marker confirmation in progress on the FG 2x run |

AC-376 exists because external overlay proxies draw successfully
under DLSS frame generation but never reach the presented frame —
Streamline owns presentation and offers them no composite point. The
registry gives loader mods the same composite point the base's own
panels use (the base F10 settings panel is visible under FG 2x; that
was the control case).

The old fork (Victory-4080Super) is closed: its final RESULTS entry
landed Dec 12 and all work continues here.

## Rules of the repo

- Windows, D3D12, Rust.
- No game files, no shader caches, no pipeline libraries — ever.
- Hardware RT is an opt-in profile, never default-on.
- Claims are stated with their conditions or not stated at all.
