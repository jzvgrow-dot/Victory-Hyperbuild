# HYPERBUILD — build status

**Status: LIVE — rebased build published and playable (Dec 13, 2026).**
The hyperbuild was re-based onto the larp/vodka v0.7.0 architecture
with the hyperbuild staging on top (Series-S default profile, FG 2x
default, AC-352 vertex-range fix). Play checks 1–4 are measured in
RESULTS.md: settled ~19–23 fps rendered / ≈38–46 presented, ~50–55
presented played by hand. Current work: stabilising ~30 rendered
(≈60 presented), the AC-375 PGO evaluation, and the mod-compatibility
pass — VISE verified working; the AC-376 overlay registry gives loader
mods a sanctioned post-FG composite point (156,300 callbacks over a
full FG-off run, zero crashes).

## What the hyperbuild is

A ground-up performance pass over the whole port, assembled from three full
research sweeps completed Dec 12, 2026:

1. **Shader sweep** — how guest shaders are translated, and where the
   translation itself costs frames.
2. **Memory sweep** — every Xbox-to-PC RAM holdup: copies, copy-backs,
   synchronisation, and page-fault costs, and how each one is removed.
3. **Verified-claims haul** — every public build/FPS claim in the scene,
   checked against its full conditions (resolution, upscaling, frame
   generation, hardware) before anything was absorbed from it.

Working rule for the build: a technique proven on hardware equal to or
weaker than ours is proven — it gets enabled, not re-tested. Get to a
working, playable base first, then keep improving in small steps while it
stays working.

## The target

A working **50–60 fps** on RTX 4080 Super-class hardware with the full
presentation stack on — Series-S-class guest profile, DLSS Quality
upscaling, frame generation 2x with even frame pacing — shipped as the
launcher's default profile, and improved from there. A native,
frame-generation-off profile remains available as the measurement profile.

The long game is pressure: full native performance arrives with an
official PC release, and a working public build pushes that release
closer.

## Program (in build order)

| # | Item | Status |
|---|------|--------|
| 1 | Epoch cache for per-frame view construction (priced at 65.83 ms/frame in our own measurement) | Patch written and pre-reviewed; lands first when the PC returns |
| 2 | Shader optimisation stack raise (InstCombine + SimplifyCFG passes) — measured GPU busy ~100–115 ms → ~55–63 ms on an RTX 2060 SUPER | In build |
| 3 | Submission bundle: texture-serial waits, AVX2 copies, shared heaps, barrier join/narrow profile set, empty-BVH dispatch stub (No-RT profile) — source measurement halved heavy-draw prep, 19.5 → 10.7 ms | In build |
| 4 | Never-wait copy-back + overwrite hole-punch (copy-back returns the newest landed copy; a CPU overwrite cancels the pending copy for that range) | In build |
| 5 | Per-thread heap feed queues; bind-time ownership takeover for GPU-written buffers; GPU upload heap placement | In build |
| 6 | Submit-prep batch: per-list CBV dedup, spatial watch index, lock-free range set, once-per-submission uploads, COM-call removal, CCD placement pin | In build |
| 7 | Native SM 6.2 half-precision shader emission (replaces widen-compute-narrow + rounding-correction sequence) — measured −4.5 ms/frame on an RX 7600 | In build |
| 8 | Volatile hot-range watch class; flush-in-place texture copy-back; copy-engine audit | Staged |
| 9 | Wave64 register-pressure caps + wave-op elimination (triggered by corpus censuses) | Staged behind census |
| 10 | Session survival: warm pipeline manifest, played-pipeline prebuild, residency tiers, denormal flush, streaming-budget controller, commit-on-demand heaps | Staged |
| 11 | Verified bug fix: 64-bit rect vertex range (wrapping 32-bit `first + count`) | Ready — first code change |
| 12 | Presentation stack wiring (Streamline / DLSS / FG) against the default profile | PC-side — lands with the desktop |
| 13 | Hardware ray-tracing profile (guest BVH → native DXR) | Opt-in profile only — never default-on |

## Progress log

- **Dec 12, 2026** — Three research sweeps completed and synthesised into
  the hyperbuild plan. Build started VM-side. This repository created as
  the project's public home; this page and the README are the public
  record until the first play session. Entries land here as work lands
  in the build.
