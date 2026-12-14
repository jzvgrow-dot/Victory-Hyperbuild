# RESULTS — Xanax (rebased line)

Project renamed to Xanax on Dec 14, 2026 (formerly Victory-Hyperbuild);
entries before the rename were recorded under the old name.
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
- Run 4 closeout (13:15 MST): the run reached its 40-minute cap and was
  ended by the queue only after the final readout was captured; no crash.
  Final log 321,791,170 bytes, preserved on the desktop. Final-window
  Meter series (last 15 samples): rendered 21.0, 19.9, 20.9, 20.1, 10.8,
  20.9, 19.4, 20.0, 19.3, 19.4, 19.3, 11.4, 17.8, 20.3, 20.3 fps
  (47.7–51.9 ms/frame settled, dips to 87.6–92.5 ms while streaming) —
  settled ~19–21 rendered, ≈38–42 presented at DLSS FG 2x in that final
  window, below the earlier ~22–23.5 settled window. Queue 1(e) is
  therefore closed: gate green (runtime scope), playable base confirmed,
  stable presented 60 NOT held.

- Verdict (two claims, kept separate):
  1. Working, playable base: YES — in-world, save transplant playing, on-foot
     and vehicle-entry gameplay working, frame generation generating.
  2. Stable presented 60 held: NOT YET — presented ~44–55 in the tested area
     with dips while areas stream in. Raising and stabilising fps is the
     standing next work, ahead of the mod-compatibility pass (queue 1(f))
     and AC-375 PGO evaluation.

### 2026-12-13 — Queue 1(f) Kerosene load test (rebased diag build)

- Build: same diag vodka.exe as play checks 1–4 (36,892,160 bytes),
  Series-S, DLSS Performance + FG 2x, launched 13:39 MST, ended by the
  queue inside the 40-minute cap after the readout; no crash; final
  game log 42,489,216 bytes preserved on the desktop.
- Install correction: Kerosene was first staged into target\release,
  but the loader reads mods beside the executable, so the verified
  files were copied into target\diag (xinput1_4.dll 173,056 B,
  mods\Kerosene.asi 3,614,208 B, mods\ViceHook.dll 937,472 B).
- Loader chain VERIFIED: the game log records ViceHook.dll loaded and
  Kerosene.asi handed to ViceHook; ViceHookLoader.log records ViceHook
  loaded into the xinput1_4.dll proxy beside the exe.
- Kerosene RUNS: mods\Kerosene\state.ini was written in-run with the
  story-model tracking populated. In-world confirmed by screenshot.
- Menu NOT visible: F4 pressed twice (foreground window verified),
  screenshots show the world with no Kerosene menu. Verdict:
  needs-runtime-work on the menu surface — AC-376 (DX12 overlay
  contract) and/or F4 input delivery to ViceHook. Full record:
  mod-compat-kerosene-test-2026-12-13.md in the build workspace.

## 2026-12-13 — Queue 1(f) VISE load test: WORKS

- Build: rebased diag vodka.exe (36,892,160 B) with VISE Runner Bundle
  0.5.0 installed beside it per its drop-in layout (13:52 MST install
  record; all file sizes verified).
- Run: launched 13:59 MST via ViseTest1402 (Series-S, DLSS
  Performance + FG 2x), PID 8292; account picker cleared by a remote
  Enter press with the foreground hwnd verified; ended by the queue
  inside the 40-minute cap after the readout (final game log
  37,641,330 bytes, no crash).
- VISE core: booted from vise.ini (tick_hz=60, Luau watch on, overlay
  on); native map 6,829 entries, profile matched to
  game_scarlett_master.exe build 1.0.2.1; live native verification
  6,828 verified / 1 skipped (VISE's own stub-hash skip).
- Plugins: 4 of 4 loaded, 0 failed — vise-luau, vise-menu, vise-mnk,
  vise-vfs. DX12 ImGui overlay installed; vise-menu live tick
  reported a real in-world ped position.
- Script: heartbeat.luau live — heartbeat #1..#73 at ~1/s after the
  picker cleared. Hot-reload verified: an in-run edit to
  heartbeat.luau produced a second "heartbeat ready" line and a fresh
  heartbeat sequence restarting at #1, running to #151 by closeout.
- Verdict: VISE WORKS on our build (first "works" of the 1(f) pass;
  Kerosene remains needs-runtime-work on AC-376/377 surfaces).
  Full record: mod-compat-vise-test-2026-12-13.md in the build tree.

## 2026-12-13 — Queue 1(f) menyoo-dx12 load test, FG off: WORKS

- Build: rebased diag vodka.exe (36,892,160 B) with menyoo-dx12
  v4.2.7 installed beside it per its bundle docs (14:17 MST install
  record; dxgi.dll 12,084,224 B, menyooStuff 836 files verified).
  TEST ONLY per the Step-0 licence audit — never packaged.
- Run: launched 14:24 MST via MenyooTest1422 (Series-S, DLSS paths
  as in run 4, LARP_FRAME_GENERATION=off set explicitly), PID 28604;
  account picker confirmed by screenshot and cleared by a remote
  Enter press with the foreground hwnd verified; ended by the queue
  inside the 40-minute cap after the readout (final game log
  40,051,394 bytes, no crash).
- Proxy log (menyoo_proxy.log, 1,847 bytes, no errors): dxgi proxy
  loaded and chained to System32, input hooks active, attached with
  rvas_count=1610, swapchain Present active ("overlay ready"),
  target PE hook installed, first overlay composite drew=true at
  1920x1080.
- Menu: F7 pressed with the foreground hwnd verified; the log then
  records "First open-menu frame drawn ... drew=true", and the
  screenshot (menyoo-shot-f7-1429.png in the build tree) shows the
  MENYOO v4.2.7 menu open in-world over the prison scene.
- Verdict: menyoo WORKS on our build with FG off — the AC-376 probe
  proper passes for the menyoo-class DX12 overlay path; AC-376
  stays open for the Kerosene/ViceHook shape only. Full record:
  mod-compat-menyoo-test-2026-12-13.md in the build tree.

## 2026-12-13 — Queue 1(f) menyoo-dx12 load test, FG 2x: NEEDS-RUNTIME-WORK (menu not visible under FG)

- Build: rebased diag vodka.exe (36,892,160 B) with menyoo-dx12
  v4.2.7 beside it (dxgi.dll 12,084,224 B, menyooStuff 838 files);
  VISE verified stashed. TEST ONLY — never packaged.
- Run: launched 14:33 MST via Menyoo2Test1427 (Series-S, DLSS paths
  as run 4, LARP_FRAME_GENERATION=2x explicitly), PID 29692; FG
  confirmed on from the run's own logs (frame_generation=2x fixed by
  the environment; "DLSS frame generation: on"). Account picker
  confirmed by screenshot and cleared by remote Enter (foreground
  hwnd verified = swapchain hwnd); ended by the queue inside the
  40-minute cap (final game log 58,589,288 bytes, no crash).
- Proxy log (1,847 bytes, no errors): identical chain to the FG-off
  pass — proxy loaded/chained, hooks active, rvas_count=1610,
  Present active, first overlay composite drew=true, and after F7
  "First open-menu frame drawn ... drew=true".
- Divergence: the menu is NOT visible in any of 10 desktop captures
  (F7 screenshot, a second screenshot, an 8-frame burst at 250 ms)
  showing the live in-world scene, where the FG-off run showed the
  menu in a single capture.
- Verdict: menyoo loads and draws under FG 2x, but its menu is not
  usably visible on the presented output — AC-376 gains an FG-on
  overlay-visibility facet. Full record:
  mod-compat-menyoo-fg2x-test-2026-12-13.md in the build tree.

## 2026-12-13 — Queue 1(f) AC-376 FG 2x control probe: base panel VISIBLE, menyoo still buried — external-proxy-specific

- Build/run: same rebased diag vodka.exe (36,892,160 B) + menyoo-dx12
  v4.2.7, VISE stashed; launched 14:48 MST via Menyoo3Test1447
  (Series-S, LARP_FRAME_GENERATION=2x), PID 6564; FG confirmed on from
  the run's own logs ("DLSS frame generation: on"). Picker confirmed
  by screenshot, cleared by remote Enter (foreground = swapchain
  hwnd); ended by the queue inside the 40-minute cap (final game log
  78,192,502 bytes, no crash).
- CONTROL (Jake's F9/F10 amendment): the base's own F10 settings panel
  is VISIBLE under FG 2x (screenshot shows the full Settings panel,
  "Frame generation 2x / dlss", over the live world). F9 HUD shot
  showed no HUD elements — inconclusive for F9 alone; F10 settles the
  control question.
- Menyoo: proxy log (1,845 bytes, zero errors) again records "First
  open-menu frame drawn drew=true" after F7, but a 16-frame burst at
  100 ms timed to the F7 press shows no menu (frames 3 and 10
  inspected; live world only).
- Verdict: CONFIRMED external-proxy-specific — our panel composites
  post-FG and presents; the proxy's Present-hook draw executes but
  never reaches the presented output under DLSS FG 2x. AC-376 moves
  to build work: a sanctioned post-FG composite point for loader/proxy
  overlays. Full record: mod-compat-ac376-fg-control-probe-2026-12-13.md
  in the build tree.

## 2026-12-13 — AC-376 Phase 1: overlay callback registry + loader handshake (gate green)

- Diagnosis: external overlay proxies (dxgi.dll Present hooks) draw
  successfully under DLSS frame generation but never reach the
  presented output — Streamline owns presentation and there is no
  sanctioned post-FG composite point for loader mods. The base's own
  panels composite inside overlay::record and DO present (F10 control).
- Build: overlay.rs gains an external callback registry
  (register_external / external_shown); registered callbacks are
  invoked inside record() after the base panels, at the one composite
  point both the FG path (dlssfg streamline_frame) and the non-FG path
  (host present) share. Both call sites widened from shown() to
  shown() || external_shown(). mods.rs gains the LarpOverlayHandshake
  export lookup: a mod DLL exporting it receives the registry entry
  point (handshake version 1) at load. Mods without the export load
  exactly as before.
- A first-party test mod (tools/ac376-testmod) performs the handshake
  and registers a magenta-marker callback with a per-frame log.
- Gate (desktop, D:\\victory-rebase-gate): full runtime check green
  (all crate suites, 0 failures, incl. the new handshake unit test),
  diag build green (vodka.exe 27,759,104 B), test mod builds
  (ac376_testmod.dll 111,616 B).
- First live attempt crashed at startup: record() passed windows-crate
  wrapper addresses instead of raw COM interface pointers to external
  callbacks. Fixed by extracting the raw pointers before invocation;
  gate re-run fully green.

## 2026-12-13 — AC-376 FG-off verification run: 156,300 callbacks, crash-free

- Run: rebased diag build + ac376_testmod.dll as the only mod,
  frame_generation forced off, 40-minute cap, ended by the queue at
  cap. Handshake succeeded at load (version 1, format 28,
  back buffer 1920x1080).
- Callbacks fired every presented frame for the entire run: final
  count 156,300, zero crashes, crash scan empty. The registry +
  handshake mechanism is proven live on the non-FG path.
- The magenta marker was NOT visually confirmed: the game sat paused
  behind the desktop in every capture and the multi-monitor
  virtual-screen grab did not read the game's output surface. Marker
  visibility is being settled on the FG 2x run with a game-window-
  bounds capture. Verdict so far: mechanism works; visual proof
  pending.

### 2026-12-13 — AC-376 FG 2x verification run: closeout at cap

- Run: rebased diag build + ac376_testmod.dll as the only mod,
  frame_generation=2x, 40-minute cap, ended by the queue at cap after
  the full readout was captured (desktop 16:38 PST).
- Callbacks fired under FG 2x for the entire run: final count 126,300
  (handshake version 1, format 28, back buffer 1920x1080), up from
  111,600 at poll #7. Crash scan empty; zero crashes.
- Presented fps (larp_gpu::host tail, 00:37:35–00:38:31Z): 49.1–60.2 fps,
  mostly 57–60. Game window in-world and presenting throughout
  (hwnd title carried live fps + draws/frame; captures show a real
  in-world scene).
- The magenta marker was NOT present in any correct game-rect capture
  (polls #5, #6, #7: magenta-ish pixels 0 of 921,600 sampled each,
  strict top-left 600x300 full-res scan 0). Verdict: the overlay
  callback mechanism fires under FG 2x and the build presents in-world
  at ~55–60 presented fps crash-free, but marker visibility in the
  presented frame remains UNPROVEN — CopyFromScreen does not show it,
  so either the composite lands after the captured present path or the
  FG-composited surface is not visible to that capture route. Open
  AC-376 item: a capture route that sees the FG composite, or an
  in-engine readback.

### 2026-12-13 — AC-376 decisive FG 2x run (480x120 marker): taken over, crashed on its own

- Run: rebased diag build + ac376_testmod.dll (marker enlarged to
  480x120, commit 4a5d570), frame_generation=2x. In-world verified
  (~6,386 draws/frame, ~58-60 fps at check), callbacks climbing.
- Marker: still 0 magenta pixels in the game-rect scans at 480x120 —
  smearing ruled out. The F10 settings-panel control was inconclusive
  twice (synthetic key input did not reliably reach the game), so
  "panel visible + marker absent" is NOT claimed.
- End: the run was taken over by Jake for live play at 18:23 MST and
  crashed on its own at 18:25:05 MST (Breakpad minidump uploaded,
  19.6 MB payload; final callback #48,300). The queue's 40-minute cap
  was never executed — the queue did not end this run. Jake's own
  settings edits (shadow keys raised to ultra) landed seconds before
  the crash and are saved in settings.ini.
- Verdict: AC-376 mechanism proven (callbacks fire under FG 2x);
  marker visibility in the presented frame remains UNPROVEN. Next
  step is in-engine readback instrumentation.

### 2026-12-13 — Player session (Jake, desktop icon launch): 50m40s, six stars, mods live

- Session: launched from the "Victory Hyperbuild" desktop icon
  (Series S profile, DLSS upscaler, frame_generation=2x, borderless),
  17:38:28-18:29:08 PST (50 min 40 s). Ended by the player's own
  handover and an authorized close — NO crash (crashes.log's last
  entry belongs to the prior short session). The game saved at
  18:28:45, seconds before the close; progress intact.
- Presented frames: 118,200 overlay callbacks over the session
  (~38.9 presented fps average including menus, loading, and ~40
  minutes at a six-star wanted level under sustained explosion load).
  Player-reported peak: 100 fps presented in lighter scenes.
  HDR10 output (back-buffer format 24) throughout.
- Mods in real play: Menyoo vehicle spawner — 12 spawns started,
  12 completed, warp-in working (menyoo_proxy.log). The player also
  raised most quality keys to ultra mid-session and switched the
  upscaler mode to balanced.
- Known defects noted by the player this session (AC-380): boats
  snap/rotate without water physics feel, aircraft do not gain lift —
  fluid-medium vehicle physics not live; cars unaffected.
- Verdict: longest session on the rebased build, crash-free under
  worst-case wanted-level load, with a mod menu spawning vehicles —
  the build is a playable daily driver, not a benchmark demo.

## 2026-12-13 — Queue 1(f) SubLow Sound radio load test: LOAD PASS, in-world confirmation left open

- Run: rebased diag build, Series-S, FG 2x, launched 20:23 MST via
  scheduled task RadioLoadTest, vodka.exe PID 14628, after a CLEAN
  reinstall of VISE from the official release bundle only (zip
  SHA-256 verified) and installation of the SubLow Sound pack
  (gta6-custom-radio.asi 2,070,016 B; music folder 128 MP3 = 64 songs
  + 64 DJ links at install time).
- vise.log verdict: VISE booted, plugin directory load complete
  loaded=5, failed=0 (gta6-custom-radio, vise-luau, vise-menu,
  vise-mnk, vise-vfs); "custom-radio: ready. Pick Custom on the radio
  wheel in a vehicle."; custom logo ready; DX12 ImGui overlay
  installed; NO custom-radio errors in any polled window.
- The run never left the account picker: host signature flat 60.0 fps,
  16.7 ms/frame, 12 draws/frame, no world streaming for the full
  40-minute cap; one remote Enter (~20:38 MST) did not clear it. The
  queue captured the full readout and ended the run at the cap
  (~21:03 MST).
- Verdict: load-level PASS — the VISE route and the SubLow Sound
  radio plugin load and report ready on our build. In-world
  radio-wheel confirmation was still open at this closeout (it came
  the same evening in the player's own session, next entry).
  Records: night log Dec 13, 20:27–21:03 MST ticks;
  vise-clean-reinstall-2026-12-13.md in the build workspace.

## 2026-12-13 — Player session (Jake): SubLow Sound CONFIRMED WORKING in-game

- Session: launched by the player via the RadioTry task (Series S
  icon launcher), vodka.exe PID 20088, ~21:06 MST. The queue did not
  launch, poll-input, or end this session; its polls only observed
  it (memory 12,465,972 K at 21:12 MST, 8,951,916 K at 21:17,
  7,873,712 K at 21:22 — in-world class throughout).
- The player selected the SubLow Sound station in-game and heard his
  own catalogue playing, and reported it directly: "It just crashed,
  but that was amazing, it worked perfectly." The session ended in a
  crash ~13 minutes in (~21:21 MST; the PID was gone by the 21:27
  tick). Crash cause not diagnosed.
- Verdict: SubLow Sound radio is CONFIRMED WORKING end-to-end in-game
  by the player — the open item from the queue's load test above is
  closed. (Confirmation is the player's own in-seat report; no fps
  series was preserved from this session, so none is claimed.)

## 2026-12-13 — Player session (PID 33016, observed only)

- Player-launched session, live at the 21:27 MST queue poll and
  in-world at 21:32 / 21:37 / 21:42 (memory 12,971,276 K →
  14,194,692 K → 13,780,512 K); gone by the 21:47 poll. The graphics
  boost and max-settings pushes of that evening were applied around
  this session. Not queue-launched; hands-off per etiquette; no
  readout was pulled and no performance numbers are claimed.

## 2026-12-13 — Series X launch attempts (max settings): crashed on launch ×3

- Three launches of the Series X profile combined with the max
  settings set (upscaler_mode native/DLAA, lod_scale 4, ssro 8,
  crowd/traffic 150%) each crashed on launch (Breakpad minidump
  uploaded; crash log game_scarlett_master-20261213-204625-21952
  .crash.log, payload 19,602,257 B, preserved on the desktop).
- The boost configuration was restored afterwards. The Series X
  profile itself was later verified working in-world (Dec 14 diag
  run, below) — the crash combination was Series X + the max
  settings set, not the profile alone.

## 2026-12-13 — Queue 1(f) Mandy-love load test: LOAD PASS, in-world swap UNVERIFIED

- Run MandyTest2152 (launched 21:52 MST, Series-S, VISE route, diag
  tree): plugins\mandy-love.asi 418,304 B, SHA-256
  ED0164C52FC10518962826D80373EFECE5BB34EF9209C1FBCE1AA1353AAE3D1B.
- VISE log: "loaded plugin 'mandy-love.asi'"; plugin directory load
  complete loaded=6, failed=0. Layer stdout: DLSS initialized, frame
  generation 2x on at start; save blob read by the title.
- The run ended on its own ~3-4 min after launch (last game-log line
  2026-12-14T04:55:52Z: a 20 s no-frame stall warning at frame 2410;
  no host panic in the pulled tails). vodka.exe was gone at the
  22:02 MST poll; the 21:57 tick could not poll (SSH down that tick),
  so no screenshot was captured while it was alive.
- Verdict: load PASS via VISE; the in-world Mandy character swap is
  UNVERIFIED — a re-run with picker clear + in-world screenshot is
  owed before this mod can be recorded as works.
  Record: mod-compat-mandy-test-2026-12-13.md.
- CORRECTION (added Dec 14, 2026): this entry was written before the
  night's session loss was explained. A Dec 14 investigation of the
  Windows event logs established that the desktop BLUE-SCREENED at
  21:57 MST that night (bugcheck 0x00000116 VIDEO_TDR_FAILURE;
  NVIDIA LocalSystem Container crash-looping from 21:54 MST,
  nvlddmkm events at 21:55–21:57) — minutes after this run ended,
  in the same GPU-distress window; this run's own tail showed a 20 s
  no-frame stall at frame 2410. Nobody logged out; the machine sat
  at the logon screen until the next morning. The "ended on its own"
  wording above stands for the process; the machine-level cause is
  recorded here so the entry is not read as a clean night.

## 2026-12-14 — Queue 1(f) LarpFPV load test: LOAD PASS, in-world present verified

- Run launched ~07:59 MST (desktop Jzv, 192.168.1.157), vodka.exe
  PID 14564, LarpFPV staged in the rebase-gate diag tree's mods folder.
- Load evidence (fpvhost.log): drone presets enumerated, vJoy virtual
  joystick input source detected, motor audio playing, F4 settings
  window opened over the game window ("Americas", 1904x1041), native
  Present observed mode=2. zrox.log present.
- The run sat at the account picker through polls 1-4 (60.0 fps capped,
  ~0.88 GB, no streaming — picker-class, not data). PuffPressA Enter at
  ~08:14 MST cleared it; memory jumped to 11,529,780 K at poll 5 with
  streaming resumed — picker clear verified.
- In-world present series (larp_gpu::host, DLSS frame generation
  running, presented_each=2, hudless=true, 0 dropped throughout):
  32.6 fps / 30.7 ms / 6,877 draws (15:18:37Z), 29.7 fps / 33.7 ms /
  7,748 draws (15:24:24Z), 31.3 fps / 32.0 ms / 7,646 draws
  (15:28:44Z), 29.8 fps / 33.6 ms (15:33:39Z). Eight polls total,
  meeting the 6-poll minimum.
- Run ended by the queue at 08:35 MST, before the 40-minute cap
  (~08:39 MST); taskkill verified, no vodka.exe remaining.
- Verdict: LarpFPV LOADS and runs in-world on the hyperbuild. Still
  open: the in-world drone trigger / F-key control check (actually
  flying the drone) was not exercised — the mod is recorded as
  load-verified, control check owed.
  Records: larpfpv-poll-0802…0808-result.txt in victory-fork-build.

## 2026-12-14 — Queue 1(f) Mandy-love re-run: LOAD PASS + in-world present verified, swap UNPROVEN

- Run launched 07:39 PST (desktop Jzv, 192.168.1.157), vodka.exe
  PID 11508, VISE route, rebase-gate diag tree. VISE: loaded=6,
  failed=0, mandy-love.asi loaded.
- Account picker: PuffPressA did NOT clear it (poll 2 still picker-
  class, 60.0 fps / 12 draws); HitEnter2 cleared it — poll 3 memory
  jumped 1.94 GB -> 7,462,292 K, draws 12 -> ~20,000, streaming
  markers flowing. No poll before the clear counts as data.
- In-world present series (DLSS frame generation running,
  presented_each=2, hudless=true, 0 dropped): screenshot HUD 73.2
  presented fps; 37.0 fps / 27.0 ms / 10,003 draws (15:59:12Z);
  29.6 fps / 33.8 ms / 10,297 draws (16:03:41Z). Seven polls total,
  meeting the 6-poll minimum. SubLow Sound custom radio actively
  playing throughout (VISE log).
- Screenshot mandy-shot-0852.png (3,991,129 B): in-world street
  scene proven (XYZ -1183.1, 101.7, 1.3; PEDS 286/600; VEHS
  653/700), but it does NOT unambiguously identify a swapped
  protagonist (leftover libfpv FPV window overlays the centre).
- End: PID 11508 was gone at the 09:08 MST poll; last captured log
  line 16:06:56Z (normal DLSS-FG status, no host panic or Breakpad
  in the captured tail). The queue did not end this run. A NEW
  vodka.exe (PID 9652, fresh VISE load complete loaded=6 at
  08:07 PST) was present at that poll — not launched by this queue,
  left completely undisturbed.
- Verdict: Mandy-love LOADS (6/6) and presents in-world on the
  hyperbuild; the character swap itself remains UNPROVEN — no
  clean frame distinctly showing the swapped character was
  captured. Record: mandy-poll1…8-*-result.txt in victory-fork-build.

## 2026-12-14 — Series X + AC-380 diag run: Series X in-world VERIFIED, AC-380 verdict still open

- Run launched from main chat 09:06-09:10 MST (desktop Jzv,
  192.168.1.157), vodka.exe PID 9652, scheduled task SeriesXDiag,
  --console series-x, rebase-gate diag tree. Settings confirmed in
  the launch readout: all quality keys ultra, upscaler=dlss,
  upscaler_mode=ultra quality, draw_scale=150%, output 3840x2160,
  frame generation 2x.
- Account picker cleared via HitEnterOnce and VERIFIED: memory
  10.18 GB -> 15.78 GB, fps broke off the 60.0 picker cap, log
  growing with streaming markers. No pre-clear poll counts as data.
- In-world Meter series (rendered, larp_gpu::host): 09:12 poll last
  8 = 16.7, 16.4, 16.6, 16.2, 16.4, 16.2, 17.0, 16.8 fps
  (58.9-61.6 ms/frame, GPU-side ~5.9-7.3 ms); 09:18 poll last 8 =
  16.9, 16.8, 16.7, 16.5, 16.4, 16.8, 16.8, 16.7 fps
  (59.2-61.0 ms/frame, GPU-side 5.8-6.4 ms), ~9,277-9,340
  draws/frame, presented_each=2, hudless=true, 0 dropped —
  ~33-34 presented fps. Present intervals tight: median
  59.1-59.6 ms, p95 63.5-63.9, longest 68.2. Settled range across
  the run per the final readout: 16.2-17.1 fps rendered.
- AC-380 copyback: every sampled line in both polls reads
  copyback_ms 0.0-0.1, copyback_mb 0.00, copies_mb 0.24-0.26 — no
  copyback spike in the segments exercised. Sendprep healthy:
  order_violations=0, sent_with_unsent_dependency=0,
  ms_gained_per_frame=0.54.
- End: closed early from main chat at 09:20 MST under Jake's new
  run-length rule (10 minutes of in-world data max per run; the
  40-minute cap is dead) after the final readout was captured.
- Split verdict: Series X in-world VERIFIED at ~16.5 fps rendered /
  ~33 fps presented under all-ultra + DLSS ultra quality +
  draw_scale 150% at 3840x2160 — GPU-side is only ~6 ms of the
  ~60 ms frame, so the remaining frame time is host/CPU-side.
  AC-380: counters were read, but no water/boat/plane segment was
  exercised this run, so the fluid-medium verdict remains OPEN.
  Records: seriesx-poll-0918-result.txt in victory-fork-build, plus
  the 09:12/09:19 poll readouts in the night log.

## 2026-12-14 — AC-375 PGO training runs 1–3: in-world data captured, profile merge still blocked

- Instrumented build (D:\victory-pgo-gate): vodka.exe 58,268,160 B,
  sha256 CCF2997D026D6A280DCC8160FDAFE3A32A76115B91AFC631A353C40D8
  DE8378F, built with profile generation; strings verified in the
  binary (pgo-data / profraw / LLVM_PROFILE present).
- Training run 1 (PID 6328, 09:42–10:19 MST): in-world verified
  after a picker stall was diagnosed and cleared (~10:04); final
  window 8.9–10.6 fps rendered (dip 7.7; inner 36.9–67.7 ms);
  clean exit, code 0; log 222,632,508 B. NO runtime .profraw was
  produced — pgo-data held only the 15 build-time files; a recursive
  search found no fresh .profraw anywhere. Record:
  pgo-close-1022-result.txt in the build workspace.
- Training run 2 (PID 17744, ~10:30–10:48 MST): relaunched with
  LLVM_PROFILE_FILE set explicitly to the pgo-data folder. In-world
  8.3–11.8 fps rendered (221 fps lines; log 143,487,816 B);
  train-17744.profraw was created at launch but stayed 0 bytes —
  the exit flush did not happen on the CloseMainWindow path.
  Record: pgo-close2-1047-result.txt.
- Training run 3 (PID 6516, ~10:57–11:08 MST): continuous mode
  (LLVM_PROFILE_FILE=…\train-%p-%c.profraw). In-world end series
  7.6–11.3 fps rendered (108 fps lines; log 66,122,096 B). The
  profraw was created at FULL SIZE immediately (13,216,240 B,
  sha256 9131E06C765919262805AEB7F3DBF3F40B91FFF3F8D8528243084
  25CE6C551AB after release) — but the merge failed:
  llvm-profdata (LLVM 22.1.8, installed via rustup llvm-tools this
  morning) reported "truncated profile data / no profile can be
  merged"; merged.profdata was not created. Record:
  pgo-close3-1107-result.txt, pgo-merge-1107-result.txt.
- Verdict: AC-375 is IN PROGRESS, not landed. The instrumented
  build runs and trains in-world; a mergeable profile has not yet
  been captured. Next routes (queued): quit through the game's own
  exit path so the runtime flush fires, or an explicit
  profile-write call — then merge, profile-use rebuild, and a play
  check. No PGO performance claim is made anywhere in this repo
  until that play check exists.
