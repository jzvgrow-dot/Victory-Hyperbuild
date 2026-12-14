# AC-376 test mod (Phase 1 evidence)

Self-authored minimal loader mod proving the AC-376 Phase 1 overlay
contract on our rebased build. Not a shipped mod; evidence only.

## What it does

- Exports `LarpOverlayHandshake` — the loader (`apps/larp/src/mods.rs`)
  calls it right after `LoadLibraryW` with the `OverlayHandshake`
  (version 1 + the `register_external` entry point).
- Registers `marker_record` through that entry point.
- The base invokes the callback inside `overlay::record` — the single
  composite point both present paths share (host present + DLSS FG
  presents) — with the open command list and the back buffer in the
  copy-destination state.
- The callback copies a solid magenta block (160x40 at offset 24,24)
  into the back buffer via `CopyTextureRegion` from a process-lifetime
  upload buffer, and logs to `AC376_TESTMOD_LOG` (or
  `ac376-testmod.log` in the working directory): the handshake line,
  then callback #1 and every 300th callback with format + back size.

## Gate verification (desktop, one consolidated gate with the AC-376 code)

1. Build the rebased base (with the uncommitted AC-376 staging diff) and
   this crate: `build-ac376-testmod.ps1` (cargo build --release, copies
   `ac376_testmod.dll` into the gate tree's `mods` folder).
2. Run FG off: marker must be visible in a desktop capture AND the log
   must show the handshake + rising callback counts.
3. Run FG 2x: same two checks. This pair is the Phase 1 works-evidence
   (the F10 control proved our own panel presents under FG 2x; this mod
   proves an external, loader-loaded callback reaches the same point).
4. Compile-watch items on first build: `GetDevice` inference in
   `build_marker`, the `transmute_copy` borrow pattern in
   `marker_record` (mirrors the base's own `pResource` idiom), and
   `D3D12_RESOURCE_DESC` field defaults. Fix at the gate if rustc objects;
   the contract surface (handshake + signature) does not change.

Menyoo-class closed dxgi proxies stay Phase 2 (evaluation-only /
blocked-with-reason under FG) per mod-compat-ac376-build-plan-2026-12-13.md.
