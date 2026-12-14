//! The order in which the recording threads take a row's recording tasks:
//! the longest first, learnt from the rows before.
//! Mechanism as in SHADDER v10.0 (`apps/larp/src/subrender_order.rs`, GPL-3.0-or-later).
//!
//! The title's code (build 1.0.2.1):
//! - The render thread walks a frame's draw lists in `sub_1443C38A0`. A list
//!   of a kind that may run on a worker (87 of the 91 kinds,
//!   `sub_14355B800`) becomes a 48-byte task (`sub_1455CC030`, tasks laid
//!   out from `unk_149C3BE60` in the order they are made) and goes into a
//!   ring of 128 task pointers (`qword_149C3BA30`; put index
//!   `dword_149C3BE48`, take index `dword_149C3BE4C`, count
//!   `dword_149C3BE50`, all under `qword_149C3BE30` with `sub_144E9B640` and
//!   `sub_144E9B630`; both indices step before use and wrap at 128). The
//!   other four kinds the render thread records itself, in the order they
//!   were made, after waiting for every task queued before them
//!   (`sub_1455ACF10`): submission order does not depend on which task a
//!   worker took first.
//! - A recording thread (`sub_1443C4140`) takes tasks in the order they were
//!   put and runs each with `sub_1443C4370`, the task in rcx: the list's
//!   function `*(list + 8)` with `*(list + 16)` and the `u32` at
//!   `list + 24`, the list being the task's first word.
//! - Command chunks: a task takes at most its share (`sub_1400049B0`, the
//!   word at `task + 40`). At a row's begin `sub_1407D1550` deals shares to
//!   the lowest-numbered tasks, one per rank below the rank bound (which
//!   `subrender.rs` raises with the threads). Any other task draws on the
//!   reserve `dword_149C3D7EC`, and with the reserve empty waits until the
//!   render thread waits for it.
//! - Hand-off places: before closing its list a thread hands its second
//!   context's list on by the task's number in the row (`sub_144FB3AB0`,
//!   called at `0x1443C45F7`, into `sub_14010E170`): one of 64 places
//!   (`qword_1475E7088`, reset each row by `sub_1455ACD00`), the number
//!   modulo 64. A place takes a number only once the number 64 below it has
//!   been handed on and consumed, in order (`sub_145378C70` waits on the
//!   thread).
//!
//! A row lasts until its last task ends, so a long task queued behind short
//! ones stretches the row. Whenever a task is made and whenever the render
//! thread begins to wait for one, the tasks still in the ring are rewritten
//! longest first, by what their list (its function and `u32`) took in the
//! rows before. Two limits keep that safe:
//! - Reach: a task is taken only while it is fewer than 60 numbers above the
//!   lowest task left in the ring, so every task 64 or more below one taken
//!   was taken before it, and no thread can wait on a hand-off place for a
//!   task that still sits in the ring.
//! - Reserve: reordered tasks hold no share while the lowest tasks wait in
//!   the ring with theirs, and an empty reserve would stop every thread. So
//!   at each row's begin the reserve is set beyond what a row can take; a
//!   row is then bounded by the chunk pool alone, as it is whenever the
//!   reserve lasts in the unmodified title (a task that finds no free chunk
//!   waits for an earlier frame's to return).
//!
//! A list never timed is costed at the longest known in the ring, or 2 ms
//! when none is known, so it runs early until measured
//! (`LARP_RECORD_ORDER_PRIOR=0` costs it 0, taken last).
//!
//! Every 5 s a line (`larp::subrender_order`) gives the rows' spans, first
//! task made to last task returned. `LARP_RECORD_ORDER=report` hooks the
//! same calls and keeps the line but leaves the ring and the reserve as the
//! title has them; `LARP_RECORD_ORDER=0` hooks nothing.
//!
//! [`check`] reads the code as the build has it, before `subrender.rs`
//! changes the rank bounds inside the task maker; [`install`] hooks after
//! that. The calls hooked are ones `subrender.rs` leaves alone, and the
//! words read and written here are not among the arrays it moves. Title
//! memory written: the ring's entries, under the ring's lock, and the
//! reserve word. Nothing else.

use std::cell::Cell;
use std::sync::OnceLock;
use std::sync::atomic::{
    AtomicBool, AtomicU8, AtomicU32, AtomicU64, AtomicUsize, Ordering::Relaxed,
};
use std::time::Instant;

use larp_loader::callhook::{self, Regs};

const PREFERRED: usize = 0x1_4000_0000;

/// The first call of a row: the dealing of shares (`sub_1407D1550`).
const ROW_CALL: usize = 0x043c_3a45;
const ROW: usize = 0x007d_1550;
/// The call with which a recording thread runs a task (`sub_1443C4370`).
const RUN_CALL: usize = 0x043c_430f;
const RUN: usize = 0x043c_4370;
/// The call that makes a task (`sub_1455CC030`), in the render thread's row.
const MADE_CALL: usize = 0x043c_3c67;
const MADE: usize = 0x055c_c030;
/// The call at which the render thread begins to wait for a task
/// (`sub_1455ACF10`).
const AWAITED_CALL: usize = 0x043c_3d4f;
const AWAITED: usize = 0x055a_cf10;

/// The ring of task pointers and its words.
const RING: usize = 0x09c3_ba30;
const RING_LEN: usize = 128;
const RING_LOCK: usize = 0x09c3_be30;
const TAKEN: usize = 0x09c3_be4c;
const COUNT: usize = 0x09c3_be50;
const LOCK: usize = 0x04e9_b640;
const UNLOCK: usize = 0x04e9_b630;
/// A row's tasks, 48 bytes each in the order they are made: 128 of them fit
/// before the recording threads' array at `0x149C3D670`.
const TASKS: usize = 0x09c3_be60;
const TASK: usize = 48;
const TASK_COUNT: usize = 128;
/// How far above the lowest task left in the ring a task taken may be
/// numbered: less than the 64 hand-off places.
const REACH: usize = 60;
/// The reserve of command chunks (`u32`), and what it is set to at a row's
/// begin: more than a row can take.
const RESERVE: usize = 0x09c3_d7ec;
const MOST_RESERVE: u32 = 1 << 20;

/// The code the order relies on, as the build has it: where, how long, and
/// the FNV-1a 64 of its bytes. The task maker, the lock, the unlock, the
/// render thread's put into the ring and a thread's take from it.
const CODE: [(usize, usize, u64); 5] = [
    (MADE, 0x87, 0x1762_5ee7_9484_4518),
    (LOCK, 0x13, 0x3b56_e310_f333_2e03),
    (UNLOCK, 0x0b, 0x25c7_4894_0aad_666f),
    (0x043c_3c77, 0x56, 0x2bb4_349d_788b_c6f9),
    (0x043c_42a9, 0x38, 0x4ed9_06d0_ed4b_735f),
];

/// The calls hooked: site, the function it calls, what runs before. The
/// row's call first, the calls that reorder last.
const CALLS: [(usize, usize, callhook::Before); 4] = [
    (ROW_CALL, ROW, row as callhook::Before),
    (RUN_CALL, RUN, running as callhook::Before),
    (MADE_CALL, MADE, made as callhook::Before),
    (AWAITED_CALL, AWAITED, awaited as callhook::Before),
];

/// What the hooks do: nothing until every call is hooked.
const IDLE: u8 = 0;
const REPORT: u8 = 1;
const LIVE: u8 = 2;
static MODE: AtomicU8 = AtomicU8::new(IDLE);
/// Whether [`check`] found the code as the build has it.
static CHECKED: AtomicBool = AtomicBool::new(false);
/// Whether a list never timed is costed at the prior (`LARP_RECORD_ORDER_PRIOR`).
static PRIOR: AtomicBool = AtomicBool::new(true);
/// The title's image.
static BASE: AtomicUsize = AtomicUsize::new(0);
/// The stubs a task's run and a row's dealing return to.
static AFTER_RUN: AtomicUsize = AtomicUsize::new(0);
static AFTER_ROW: AtomicUsize = AtomicUsize::new(0);

/// The cost of a list never timed, when no list in the ring is known.
const UNKNOWN_MICROS: u32 = 2_000;

/// How long each list took, by its key: microseconds, smoothed over the
/// rows. Open addressing, linear probe; a key is never taken out.
const SLOTS: usize = 1024;
static KEYS: [AtomicU64; SLOTS] = [const { AtomicU64::new(0) }; SLOTS];
static MICROS: [AtomicU32; SLOTS] = [const { AtomicU32::new(0) }; SLOTS];

/// Where `key` is kept, taking a free slot for it if it has none (`take`).
fn slot(key: u64, take: bool) -> Option<usize> {
    let mut i = (key.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> (64 - SLOTS.ilog2())) as usize;
    for _ in 0..SLOTS {
        match KEYS[i].load(Relaxed) {
            k if k == key => return Some(i),
            0 if take => match KEYS[i].compare_exchange(0, key, Relaxed, Relaxed) {
                Ok(_) => return Some(i),
                Err(k) if k == key => return Some(i),
                Err(_) => {}
            },
            0 => return None,
            _ => {}
        }
        i = (i + 1) % SLOTS;
    }
    None
}

/// How long the list of `key` took in the rows before; 0 if never timed.
fn cost(key: u64) -> u32 {
    slot(key, false).map_or(0, |i| MICROS[i].load(Relaxed))
}

/// The list of `key` took `micros` this time: the first sample as it is,
/// then three parts the old to one part the new; never below 1.
fn learn(key: u64, micros: u32) {
    if let Some(i) = slot(key, true) {
        let old = MICROS[i].load(Relaxed);
        let new = if old == 0 {
            micros
        } else {
            ((u64::from(old) * 3 + u64::from(micros)) / 4) as u32
        };
        MICROS[i].store(new.max(1), Relaxed);
    }
}

/// The lists timed so far.
fn known() -> usize {
    KEYS.iter().filter(|k| k.load(Relaxed) != 0).count()
}

/// The cost of each list never timed (0 in `costs`): the longest known
/// among them, or [`UNKNOWN_MICROS`] if none is; left at 0 with `prior` off.
fn with_prior(costs: &mut [u32], prior: bool) {
    if !prior {
        return;
    }
    let longest = costs.iter().copied().max().unwrap_or(0);
    let unknown = if longest > 0 { longest } else { UNKNOWN_MICROS };
    for c in costs.iter_mut().filter(|c| **c == 0) {
        *c = unknown;
    }
}

/// The order to take `ring` in (cost, number; in the ring's order), as
/// indices into it in `order`: repeatedly the costliest of those numbered
/// fewer than `reach` above the lowest left, the first in the ring among
/// equals. At most [`RING_LEN`] tasks.
fn reach_order(ring: &[(u32, usize)], reach: usize, order: &mut [u8]) {
    let n = ring.len().min(RING_LEN).min(order.len());
    let mut left = [true; RING_LEN];
    for out in order.iter_mut().take(n) {
        let lowest = (0..n)
            .filter(|&i| left[i])
            .map(|i| ring[i].1)
            .min()
            .unwrap_or(0);
        let mut best: Option<usize> = None;
        for i in (0..n).filter(|&i| left[i] && ring[i].1 < lowest.saturating_add(reach)) {
            if best.is_none_or(|b| ring[i].0 > ring[b].0) {
                best = Some(i);
            }
        }
        // The lowest is always in reach, so there is a best.
        let pick = best.unwrap_or_else(|| (0..n).find(|&i| left[i]).unwrap_or(0));
        left[pick] = false;
        *out = pick as u8;
    }
}

/// # Safety
/// `at` is readable memory holding a `T`.
unsafe fn read<T: Copy>(at: usize) -> T {
    // SAFETY: the caller's promise.
    unsafe { (at as *const T).read_unaligned() }
}

/// Whether `task` is one of the row's tasks, and its number if it is.
fn number(base: usize, task: u64) -> Option<usize> {
    let off = (task as usize).checked_sub(base + TASKS)?;
    (off % TASK == 0 && off / TASK < TASK_COUNT).then_some(off / TASK)
}

/// The key of a task's list: its function (from the image's start) and its
/// `u32`.
///
/// # Safety
/// `task` is a task of the title's whose list lives (one in the ring, or one
/// a thread is about to run).
unsafe fn key_of(base: usize, task: u64) -> u64 {
    // SAFETY: the task's first word is its list; the list's function and
    // number as the thread reads them.
    let (function, n) = unsafe {
        let list: u64 = read(task as usize);
        (
            read::<u64>(list as usize + 8),
            read::<u32>(list as usize + 24),
        )
    };
    1 << 63 | (function.wrapping_sub(base as u64) & 0x7fff_ffff) << 32 | u64::from(n)
}

/// Rewrites the tasks still in the ring longest first, under the ring's
/// lock. A ring holding anything but the row's tasks is left as it is.
///
/// # Safety
/// On the render thread, in its row, holding no lock of the ring.
unsafe fn order(base: usize) {
    type Locking = unsafe extern "system" fn(usize) -> u64;
    // SAFETY: the title's own lock and unlock, called as its code calls
    // them, with the ring's lock.
    let (lock, unlock) = unsafe {
        (
            std::mem::transmute::<usize, Locking>(base + LOCK),
            std::mem::transmute::<usize, Locking>(base + UNLOCK),
        )
    };
    // SAFETY: as above.
    unsafe { lock(base + RING_LOCK) };
    // SAFETY: the ring's words and entries, under its lock; a task in the
    // ring lives until the render thread has waited for it.
    unsafe {
        let ring = (base + RING) as *mut u64;
        let taken = read::<u32>(base + TAKEN) as usize;
        let count = (read::<u32>(base + COUNT) as usize).min(RING_LEN);
        let mut places = [0u8; RING_LEN];
        let mut tasks = [0u64; RING_LEN];
        let mut costs = [0u32; RING_LEN];
        let mut numbers = [0usize; RING_LEN];
        let mut n = 0;
        let mut foreign = false;
        for k in 1..=count {
            let at = (taken + k) % RING_LEN;
            let task = ring.add(at).read();
            if task == 0 {
                continue;
            }
            let Some(number) = number(base, task) else {
                foreign = true;
                break;
            };
            places[n] = at as u8;
            tasks[n] = task;
            costs[n] = cost(key_of(base, task));
            numbers[n] = number;
            n += 1;
        }
        if !foreign && n > 1 {
            with_prior(&mut costs[..n], PRIOR.load(Relaxed));
            let mut ring_order = [(0u32, 0usize); RING_LEN];
            for i in 0..n {
                ring_order[i] = (costs[i], numbers[i]);
            }
            let mut picked = [0u8; RING_LEN];
            reach_order(&ring_order[..n], REACH, &mut picked[..n]);
            if picked[..n]
                .iter()
                .enumerate()
                .any(|(i, &p)| p as usize != i)
            {
                for i in 0..n {
                    ring.add(places[i] as usize)
                        .write(tasks[picked[i] as usize]);
                }
            }
        }
    }
    // SAFETY: as above.
    unsafe { unlock(base + RING_LOCK) };
}

// The rows' spans (B2): first task made to last task returned, by row; the
// row closes at the next row's begin.
static EPOCH: OnceLock<Instant> = OnceLock::new();
/// The row under way (counted from the first), and its first make, its
/// last return (microseconds from [`EPOCH`], +1; 0 none) and its tasks run.
static ROW_NO: AtomicU64 = AtomicU64::new(0);
static ROW_MADE: AtomicU64 = AtomicU64::new(0);
static ROW_RETURNED: AtomicU64 = AtomicU64::new(0);
static ROW_TASKS: AtomicU64 = AtomicU64::new(0);
/// The interval's rows, their spans' sum and longest (microseconds), the
/// tasks timed, and when the last line was given.
static ROWS: AtomicU64 = AtomicU64::new(0);
static SPAN_SUM: AtomicU64 = AtomicU64::new(0);
static SPAN_MAX: AtomicU64 = AtomicU64::new(0);
static TIMED: AtomicU64 = AtomicU64::new(0);
static LINE_AT: AtomicU64 = AtomicU64::new(0);

fn now_us() -> u64 {
    EPOCH.get_or_init(Instant::now).elapsed().as_micros() as u64 + 1
}

/// Closes the row under way, and gives the interval's line every 5 s.
fn row_begins() {
    ROW_NO.fetch_add(1, Relaxed);
    let made = ROW_MADE.swap(0, Relaxed);
    let returned = ROW_RETURNED.swap(0, Relaxed);
    let tasks = ROW_TASKS.swap(0, Relaxed);
    if made != 0 && returned >= made && tasks > 0 {
        let span = returned - made;
        ROWS.fetch_add(1, Relaxed);
        SPAN_SUM.fetch_add(span, Relaxed);
        SPAN_MAX.fetch_max(span, Relaxed);
        TIMED.fetch_add(tasks, Relaxed);
    }
    let now = now_us();
    let last = LINE_AT.load(Relaxed);
    if now < last + 5_000_000
        || LINE_AT
            .compare_exchange(last, now, Relaxed, Relaxed)
            .is_err()
    {
        return;
    }
    let rows = ROWS.swap(0, Relaxed);
    let sum = SPAN_SUM.swap(0, Relaxed);
    let max = SPAN_MAX.swap(0, Relaxed);
    let timed = TIMED.swap(0, Relaxed);
    let mean = if rows == 0 {
        0.0
    } else {
        sum as f64 / rows as f64 / 1e3
    };
    tracing::info!(
        target: "larp::subrender_order",
        "recording order (LARP_RECORD_ORDER={}) last {:.0} s: rows={rows} row_span_mean_ms={mean:.3} \
         row_span_max_ms={:.3} tasks_timed={timed} lists_known={}",
        if MODE.load(Relaxed) == LIVE { "1" } else { "report" },
        (now - last) as f64 / 1e6,
        max as f64 / 1e3,
        known(),
    );
}

thread_local! {
    /// The tasks this thread is running (nested runs stack): key, start
    /// (from [`EPOCH`]), row.
    static RUNS: [Cell<(u64, u64, u64)>; 8] = const { [const { Cell::new((0, 0, 0)) }; 8] };
    static DEPTH: Cell<usize> = const { Cell::new(0) };
}

/// (A row begins.) The dealing of its shares returns to [`dealt`].
unsafe extern "C" fn row(regs: *mut Regs) {
    if MODE.load(Relaxed) == IDLE {
        return;
    }
    // SAFETY: the thunk's saved registers; the stub puts back the return.
    unsafe { (*regs).ret = AFTER_ROW.load(Relaxed) as u64 };
}

/// (A row's shares are dealt; no task of it is made yet.) The reserve goes
/// beyond what the row can take, and the row before is counted.
unsafe extern "C" fn dealt(_rax: u64, slot: *mut u64) {
    let base = BASE.load(Relaxed);
    // SAFETY: the stub's slot; the call at `ROW_CALL` returns behind itself.
    unsafe { *slot = (base + ROW_CALL + 5) as u64 };
    if MODE.load(Relaxed) == LIVE {
        // SAFETY: the title's reserve word, which its own code changes with
        // interlocked steps.
        unsafe { &*((base + RESERVE) as *const AtomicU32) }.store(MOST_RESERVE, Relaxed);
    }
    row_begins();
}

/// (A thread is about to run a task.) The run returns to [`ran`].
unsafe extern "C" fn running(regs: *mut Regs) {
    if MODE.load(Relaxed) == IDLE {
        return;
    }
    let base = BASE.load(Relaxed);
    // SAFETY: the thunk's saved registers.
    let regs = unsafe { &mut *regs };
    if number(base, regs.rcx).is_none() {
        return;
    }
    let depth = DEPTH.get();
    if depth >= 8 {
        return;
    }
    // SAFETY: a task the thread took from the ring; its list lives.
    let key = unsafe { key_of(base, regs.rcx) };
    RUNS.with(|runs| runs[depth].set((key, now_us(), ROW_NO.load(Relaxed))));
    DEPTH.set(depth + 1);
    regs.ret = AFTER_RUN.load(Relaxed) as u64;
}

/// (A task's run returned.) What its list took is learnt.
unsafe extern "C" fn ran(_rax: u64, slot: *mut u64) {
    // SAFETY: the stub's slot; the call at `RUN_CALL` returns behind itself.
    unsafe { *slot = (BASE.load(Relaxed) + RUN_CALL + 5) as u64 };
    let Some(depth) = DEPTH.get().checked_sub(1) else {
        return;
    };
    DEPTH.set(depth);
    let (key, began, row) = RUNS.with(|runs| runs[depth].get());
    let now = now_us();
    learn(
        key,
        now.saturating_sub(began).min(u64::from(u32::MAX)) as u32,
    );
    if row == ROW_NO.load(Relaxed) {
        ROW_TASKS.fetch_add(1, Relaxed);
        ROW_RETURNED.fetch_max(now, Relaxed);
    }
}

/// (Before a task is made.) The row's first make is noted; the tasks made
/// before it are put in order.
unsafe extern "C" fn made(_regs: *mut Regs) {
    let mode = MODE.load(Relaxed);
    if mode == IDLE {
        return;
    }
    let _ = ROW_MADE.compare_exchange(0, now_us(), Relaxed, Relaxed);
    if mode == LIVE {
        // SAFETY: the render thread's row, before it takes the ring's lock
        // for the new task.
        unsafe { order(BASE.load(Relaxed)) };
    }
}

/// (Before the render thread waits for a task.) The tasks left in the ring
/// are put in order.
unsafe extern "C" fn awaited(_regs: *mut Regs) {
    if MODE.load(Relaxed) == LIVE {
        // SAFETY: the render thread's row, between its waits.
        unsafe { order(BASE.load(Relaxed)) };
    }
}

/// FNV-1a, 64 bits.
fn fnv1a64(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// The image's size from its PE headers, if they are there.
///
/// # Safety
/// `base` is the start of a mapped image.
unsafe fn image_size(base: usize) -> Option<usize> {
    // SAFETY: the DOS and PE headers lie at the image's start.
    unsafe {
        if read::<u16>(base) != 0x5a4d {
            return None;
        }
        let pe = base + read::<u32>(base + 0x3c) as usize;
        (read::<u32>(pe) == 0x4550).then(|| read::<u32>(pe + 0x50) as usize)
    }
}

/// Checks the code the order relies on and the calls it hooks, on the image
/// at `base` as the build has it: before `subrender.rs` changes it.
pub fn check(base: usize) {
    // SAFETY: the mapped image the loader gives.
    let Some(size) = (base != 0).then(|| unsafe { image_size(base) }).flatten() else {
        tracing::warn!(
            "recording order: the title's image headers not found; its threads take the tasks as queued"
        );
        return;
    };
    let within = |rva: usize, len: usize| rva + len <= size;
    // SAFETY: inside the mapped image (checked against its size).
    let bytes = |rva: usize, len: usize| unsafe {
        std::slice::from_raw_parts((base + rva) as *const u8, len)
    };
    let code_ok = CODE
        .iter()
        .all(|&(rva, len, fnv)| within(rva, len) && fnv1a64(bytes(rva, len)) == fnv);
    let calls_ok = CALLS.iter().all(|&(site, target, _)| {
        within(site, 5) && callhook::is_call_to(bytes(site, 5), base + site, base + target)
    });
    if !code_ok || !calls_ok {
        tracing::warn!(
            code_ok,
            calls_ok,
            "recording order: the title's row of recording tasks (0x1443c38a0) differs from build 1.0.2.1; its threads take the tasks as queued"
        );
        return;
    }
    CHECKED.store(true, Relaxed);
}

/// Whether a switch is set to off.
fn off(name: &str) -> bool {
    std::env::var(name).is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off"))
}

/// Hooks the row's calls (see the module) if [`check`] found the code as the
/// build has it. With any call not hooked the hooks do nothing.
///
/// # Safety
/// `base` is the title's mapped image, and no title code runs yet.
pub unsafe fn install(base: usize) {
    if !CHECKED.load(Relaxed) {
        return;
    }
    if off("LARP_RECORD_ORDER") {
        tracing::info!("recording order: tasks as queued (LARP_RECORD_ORDER=0)");
        return;
    }
    let mode = if std::env::var("LARP_RECORD_ORDER")
        .is_ok_and(|v| v.trim().eq_ignore_ascii_case("report"))
    {
        REPORT
    } else {
        LIVE
    };
    PRIOR.store(!off("LARP_RECORD_ORDER_PRIOR"), Relaxed);
    let (after_run, after_row) = match (callhook::after_stub(ran), callhook::after_stub(dealt)) {
        (Ok(run), Ok(row)) => (run, row),
        (Err(e), _) | (_, Err(e)) => {
            tracing::warn!(error = %e, "recording order: no return stub; the title's threads take the tasks as queued");
            return;
        }
    };
    BASE.store(base, Relaxed);
    AFTER_RUN.store(after_run, Relaxed);
    AFTER_ROW.store(after_row, Relaxed);
    let _ = EPOCH.get_or_init(Instant::now);
    for (site, target, before) in CALLS {
        // SAFETY: the caller's promise; `check` found the call there, and
        // `redirect_call` compares the bytes again.
        if let Err(e) = unsafe { callhook::redirect_call(base + site, base + target, before) } {
            tracing::warn!(
                error = %e,
                at = format_args!("{:#x}", PREFERRED + site),
                "recording order: a call of the row not hooked; the hooks placed do nothing and the threads take the tasks as queued"
            );
            return;
        }
    }
    MODE.store(mode, Relaxed);
    tracing::info!(
        prior = PRIOR.load(Relaxed),
        "recording order: {}",
        if mode == LIVE {
            "a row's tasks longest first, chunk reserve raised (LARP_RECORD_ORDER=0 turns it off)"
        } else {
            "rows timed, tasks as queued (LARP_RECORD_ORDER=report)"
        }
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn order_of(ring: &[(u32, usize)], reach: usize) -> Vec<usize> {
        let mut picked = vec![0u8; ring.len()];
        reach_order(ring, reach, &mut picked);
        picked.iter().map(|&i| ring[i as usize].1).collect()
    }

    #[test]
    fn none_is_taken_far_above_the_lowest_left() {
        // Ten tasks, the later the costlier, a reach of four numbers.
        let ring: Vec<(u32, usize)> = (0..10).map(|n| (100 * (n as u32 + 1), n)).collect();
        let order = order_of(&ring, 4);
        assert_eq!(order, [3, 2, 1, 0, 7, 6, 5, 4, 9, 8]);
        for (at, &n) in order.iter().enumerate() {
            // Every task four or more below it was taken before it.
            assert!(
                (0..10)
                    .filter(|&m| m + 4 <= n)
                    .all(|m| order[..at].contains(&m))
            );
        }
        // All in reach: strictly the costliest first.
        assert_eq!(order_of(&ring, 10), [9, 8, 7, 6, 5, 4, 3, 2, 1, 0]);
        assert_eq!(order_of(&ring, REACH), [9, 8, 7, 6, 5, 4, 3, 2, 1, 0]);
    }

    #[test]
    fn equal_costs_keep_the_ring_order() {
        let ring = [(5, 2), (5, 0), (9, 1), (5, 3)];
        assert_eq!(order_of(&ring, REACH), [1, 2, 0, 3]);
    }

    #[test]
    fn a_list_is_known_once_it_ran() {
        let key = 1 << 63 | 0x0123_4567 << 32 | 7;
        assert_eq!(cost(key), 0);
        learn(key, 800);
        assert_eq!(cost(key), 800);
        learn(key, 400);
        assert_eq!(cost(key), (3 * 800 + 400) / 4);
        assert_eq!(cost(key ^ 1), 0);
        let tiny = 1 << 63 | 0x0765_4321 << 32 | 9;
        learn(tiny, 0);
        assert_eq!(cost(tiny), 1);
    }

    #[test]
    fn lists_never_timed_run_early() {
        let mut costs = [0, 500, 0, 300];
        with_prior(&mut costs, true);
        assert_eq!(costs, [500, 500, 500, 300]);
        let mut costs = [0, 0];
        with_prior(&mut costs, true);
        assert_eq!(costs, [UNKNOWN_MICROS; 2]);
        let mut costs = [0, 500];
        with_prior(&mut costs, false);
        assert_eq!(costs, [0, 500]);
    }

    #[test]
    fn only_the_rows_tasks_are_numbered() {
        let base = PREFERRED;
        let first = (base + TASKS) as u64;
        assert_eq!(number(base, first), Some(0));
        assert_eq!(number(base, first + 5 * TASK as u64), Some(5));
        assert_eq!(number(base, first + 8), None);
        assert_eq!(number(base, first - TASK as u64), None);
        assert_eq!(number(base, first + (TASK * TASK_COUNT) as u64), None);
    }

    #[test]
    fn fnv1a64_matches_the_published_vectors() {
        assert_eq!(fnv1a64(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a64(b"foobar"), 0x8594_4171_f739_67e8);
    }
}
