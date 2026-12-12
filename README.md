# Victory — Hyperbuild

An independent PC port of the Xbox build of GTA 6, rebuilt around one idea:
**get it working first, then keep making it faster while it stays working.**

This repository is the public home of the hyperbuild — a ground-up
performance pass over the whole port. It starts as a documentation repo:
the plan, the build order, and the running status live here from day one.
The code lands after the first play session on the new build. No game
files, shader caches, or pipeline libraries will ever be committed here.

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
- DLSS Quality upscaling (FSR Quality twin profile for AMD)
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
| **A — Presentation stack** | Series-S-class profile + DLSS Quality + FG 2x with even pacing + independent-flip presentation, shipped as the default profile (FSR twin for AMD) |
| **B — The rendered base** | Epoch cache for per-frame view construction (priced at 65.83 ms/frame in our own measurement); never-wait copy-back with overwrite hole-punch; per-thread heap feed queues; bind-time ownership takeover; GPU upload-heap placement; a submission bundle (texture-serial waits, AVX2 copies, shared heaps, barrier join/narrow set, empty-BVH dispatch stub) whose source measurement halved heavy-draw prep; a submit-prep batch of proven small cuts (CBV dedup, spatial watch index, lock-free range set, once-per-submission uploads) |
| **C — GPU** | Shader optimisation stack raise (InstCombine + SimplifyCFG — measured GPU busy ~100–115 ms → ~55–63 ms on an RTX 2060 SUPER); native SM 6.2 half-precision emission (measured −4.5 ms/frame on an RX 7600); wave64 register-pressure work behind corpus censuses; opt-in hardware ray-tracing profile (guest BVH → native DXR — never default-on) |
| **D — Session survival** | Warm pipeline manifest and played-pipeline prebuild (unwarmed drivers measured at 5.3 s per new pipeline in-game); residency tiers; streaming-budget controller; commit-on-demand heaps; verified bug fixes, starting with a wrapping 32-bit vertex-range calculation found in the current tree |

## Status

**Dec 12, 2026 — documentation phase.** The three sweeps are complete and
synthesised into the build plan; the build itself is in progress VM-side
while the development PC is offline. The epoch-cache patch is written and
pre-reviewed and lands first when the PC returns, followed by the Tier B
submission work and the Tier A wiring. First play session on the
hyperbuild is the milestone this repo documents toward; code is published
here after that session, and this README plus HYPERBUILD.md are updated
as work lands.

## Rules of the repo

- Windows, D3D12, Rust.
- No game files, no shader caches, no pipeline libraries — ever.
- Hardware RT is an opt-in profile, never default-on.
- Claims are stated with their conditions or not stated at all.
