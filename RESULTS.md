# RESULTS — Victory-Hyperbuild (rebased line)

Every run gets an entry. Verifiable claims only.

### 2026-12-13 — Rebased build (vodka v0.7.0 base, ad61e45) — gate + play checks 1–4

- Base: fresh vodka clone HEAD ad61e45734ef790fe2de3f16e425eb566e48fc2d (v0.7.0),
  plus the hyperbuild staging commit (4 files, +6/−4): AC-352 rect-range fix
  (crates/larp-gpu/src/draw.rs), Series-S CLI default (apps/larp/src/main.rs),
  frame-generation 2x defaults (crates/larp-game/src/settings.rs,
  crates/larp-hle/src/settings.rs).
- Gate tree: D:\victory-rebase-gate. Consolidated gate: runtime scope GREEN —
  all 11 runtime crates + the larp CLI tested clean ("Runtime checks passed").
  Launcher scope not gated: the desktop Node install lacks pnpm/Corepack
  (environment only; the 4-file diff touches no launcher files).
- Diag build (play-check binary): vodka.exe 36,892,160 bytes, sha256
  E8801E0E076C8FB6A3DF1CBEB0FBC98C8117F0AADECCBB93B0D5DC20D1310B79.
  Runtimes beside it: D3D12 (Agility), DLSS, Streamline, FSR, SDL3. No MFG
  component installed; LARP_MFG_UNLOCKER unset in every run.
- Pre-launch (all runs): sleep=Never verified; C: free 81–85 GB.

- Run 1 (11:57–12:14 MST): launched from the gate tree, Series-S, title's own
  upscaler. In-world confirmed (intro cutscenes; player-confirmed). Presents
  ~24–31/s in polls. Frame generation inactive. Ended early at the player's
  order for a save transplant; full log preserved on the desktop
  (107,586,370 bytes).
- Save transplant (12:14 MST): the player's existing save from the earlier
  fork's data folder (15 files, 1,800,088 bytes; main checkpoint container at
  version 270) copied into this build's saves folder; copied byte counts match
  the source exactly. The fresh save was backed up beside it, not deleted.
  The transplanted save loaded and played in runs 2–4.
- Run 2 (12:18–12:27 MST): layer settings set in settings.ini — frame_rate=60,
  upscaler=dlss, upscaler_mode=performance, frame_generation=2x,
  frame_generator=dlss, reflex=boost. Settled rendered fps ~19–22 in the
  save's area. Frame generation still inactive. Log preserved
  (84,296,528 bytes).
- Run 3 (12:31 MST): stdout captured for the first time. The layer's own
  verdict lines give the root cause of the inactive frame generation in
  runs 1–2: "DLSS is not available (…; model folder none: LARP_DLSS_PATH
  unset)", "FSR not there: LARP_FSR_PATH unset", "none of DLSS, FSR and XeSS
  is there" — with no layer upscaler running, the title ran on its own
  upscaler and frame generation had nothing to attach to. Run ended for the
  fix; stdout preserved on the desktop.
- Run 4 (12:31 MST, live at the time of this entry): launch environment fixed —
  LARP_DLSS_PATH, LARP_FSR_PATH and LARP_STREAMLINE_DIR point at the runtime
  folders beside the binary. Stdout verdicts: DLSS initialized (NGX core from
  the driver store, model folder target\diag\dlss, preset K); "frame
  generation by DLSS available: at most 1 generated to each frame of the
  title (2x)"; "frame generation by DLSS at the start, 1 generated to each
  frame (2x)". In-world: the generation cost line (dlssfg_ms) reads 0.1–0.3 —
  nonzero, generating. Scripted walk test (14 s run + 16 s walk): meter
  16.6, 60.0, 20.1, 52.7, 51.2 fps rendered. Player's own session: on-foot
  play in the transplanted save, presented ~50–55 by the player's read; the
  log's rendered series for that window settles ~22–23.5 (≈44–47 presented at
  2x) with earlier spikes of 51–60 rendered; vehicle entry worked, keyboard
  driving did not (vehicle controls read the gamepad path). Player verdict:
  "the best we have got so far."

- Verdict (two claims, kept separate):
  1. Working, playable base: YES — in-world, save transplant playing, on-foot
     and vehicle-entry gameplay working, frame generation generating.
  2. Stable presented 60 held: NOT YET — presented ~44–55 in the tested area
     with dips while areas stream in. Raising and stabilising fps is the
     standing next work, ahead of the mod-compatibility pass (queue 1(f))
     and AC-375 PGO evaluation.
