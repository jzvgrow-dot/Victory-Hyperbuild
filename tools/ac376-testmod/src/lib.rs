//! AC-376 Phase 1 test mod (self-authored, evidence only — not a shipped mod).
//!
//! Loaded by the base's mod loader (`apps/larp/src/mods.rs`) from the `mods`
//! folder like any other `.dll`. It exports `LarpOverlayHandshake`; the
//! loader calls it right after load with the overlay registry entry point.
//! The mod registers `marker_record`, which the base then invokes inside
//! `overlay::record` — the one composite point both present paths share
//! (host present and DLSS frame generation's presents) — with the open
//! command list and the back buffer in the copy-destination state.
//!
//! The callback copies a solid magenta block (480x120 px at offset 24,24)
//! into the back buffer and appends evidence lines to a log file:
//! `AC376_TESTMOD_LOG` when set, else `ac376-testmod.log` beside the DLL's
//! host process working directory. A marker visible in a desktop capture
//! with FG off AND with FG 2x, plus callback counts in the log, is the
//! Phase 1 works-evidence. No handshake export behaviour changes for other
//! mods; this DLL does nothing else.

use std::ffi::c_void;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::OnceLock;

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT;

/// The callback signature the base registers (mirrors
/// `larp_gpu::overlay::ExternalRecord`).
type ExternalRecord =
    extern "C" fn(list: *const c_void, back: *const c_void, format: u32, width: u32, height: u32);

/// Mirrors `apps/larp/src/mods.rs`'s `#[repr(C)] OverlayHandshake`.
#[repr(C)]
struct OverlayHandshake {
    version: u32,
    register_external: ExternalRecord,
}

type RegisterExternal = unsafe extern "C" fn(ExternalRecord);

static CALLS: AtomicU64 = AtomicU64::new(0);
static HANDSHAKE_VERSION: AtomicU64 = AtomicU64::new(0);

fn log_line(line: &str) {
    let path = std::env::var_os("AC376_TESTMOD_LOG")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from("ac376-testmod.log"));
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        use std::io::Write;
        let _ = writeln!(file, "{line}");
    }
}

/// The loader's handshake export. Reads the version, registers the marker
/// callback through the entry point the base handed us.
#[no_mangle]
pub extern "C" fn LarpOverlayHandshake(handshake: *const OverlayHandshake) {
    if handshake.is_null() {
        log_line("ac376-testmod: handshake called with null pointer");
        return;
    }
    // SAFETY: per the AC-376 contract the loader passes a live
    // `OverlayHandshake` of the documented layout for the call's duration,
    // and the module stays loaded for the process.
    let (version, register) = unsafe { ((*handshake).version, (*handshake).register_external) };
    HANDSHAKE_VERSION.store(u64::from(version), Ordering::Release);
    log_line(&format!("ac376-testmod: handshake version={version}, registering marker callback"));
    // SAFETY: `register_external` is the base's registry function; the
    // callback is a plain extern fn in this module, which stays loaded.
    unsafe {
        let register: RegisterExternal = std::mem::transmute(register);
        register(marker_record);
    }
    log_line("ac376-testmod: registered");
}

const MARKER_W: u32 = 480;
const MARKER_H: u32 = 120;
const MARKER_X: u32 = 24;
const MARKER_Y: u32 = 24;

/// The marker's upload buffer, built once from the first back buffer's
/// device. Kept for the process lifetime: the contract says any resource a
/// callback copies from is its own to keep alive until the list has run,
/// and a process-lifetime buffer trivially satisfies that.
struct Marker {
    buffer: ID3D12Resource,
    footprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT,
}

// SAFETY: the buffer is only ever read by the GPU and by the creating
// thread's one-time map; the base invokes callbacks from its present
// paths, and the OnceLock serialises creation.
unsafe impl Send for Marker {}
unsafe impl Sync for Marker {}

static MARKER: OnceLock<Option<Marker>> = OnceLock::new();

fn build_marker(back: &ID3D12Resource, format: DXGI_FORMAT) -> Option<Marker> {
    // SAFETY: `back` is a live back buffer resource for this call.
    // windows 0.62's `GetDevice` is the raw COM form: it fills an
    // `Option<T>` out-pointer and returns a `Result<()>`.
    let mut device: Option<ID3D12Device> = None;
    unsafe { back.GetDevice(&mut device).ok()? }
    let device: ID3D12Device = device?;
    let pitch = (u64::from(MARKER_W) * 4)
        .next_multiple_of(u64::from(D3D12_TEXTURE_DATA_PITCH_ALIGNMENT));
    let size = pitch * u64::from(MARKER_H);
    let heap = D3D12_HEAP_PROPERTIES {
        Type: D3D12_HEAP_TYPE_UPLOAD,
        ..Default::default()
    };
    let desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
        Width: size,
        Height: 1,
        DepthOrArraySize: 1,
        MipLevels: 1,
        Format: DXGI_FORMAT(0), // DXGI_FORMAT_UNKNOWN: buffer resources carry no format
        SampleDesc: Default::default(),
        Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
        ..Default::default()
    };
    let mut buffer: Option<ID3D12Resource> = None;
    // SAFETY: standard committed-resource creation on the back buffer's
    // own device, upload heap, generic-read state.
    unsafe {
        device
            .CreateCommittedResource(
                &heap,
                D3D12_HEAP_FLAG_NONE,
                &desc,
                D3D12_RESOURCE_STATE_GENERIC_READ,
                None,
                &mut buffer,
            )
            .ok()?;
    }
    let buffer = buffer?;
    // Fill solid magenta (255, 0, 255, 255): identical bytes in RGBA and
    // BGRA texel order, so the marker reads magenta under either format.
    // SAFETY: the fresh buffer is mapped once, filled, and unmapped before
    // any GPU copy reads it.
    unsafe {
        let mut data: *mut c_void = std::ptr::null_mut();
        buffer.Map(0, None, Some(&mut data)).ok()?;
        let rows = data as *mut u8;
        for y in 0..MARKER_H as usize {
            let row = rows.add(y * pitch as usize);
            for x in 0..MARKER_W as usize {
                let px = row.add(x * 4);
                *px = 255;
                *px.add(1) = 0;
                *px.add(2) = 255;
                *px.add(3) = 255;
            }
        }
        buffer.Unmap(0, None);
    }
    let footprint = D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
        Offset: 0,
        Footprint: D3D12_SUBRESOURCE_FOOTPRINT {
            Format: format,
            Width: MARKER_W,
            Height: MARKER_H,
            Depth: 1,
            RowPitch: pitch as u32,
        },
    };
    Some(Marker { buffer, footprint })
}

/// The registered overlay callback: count the call, log sparsely, and copy
/// the magenta marker into the back buffer's top-left corner. Only 4-byte
/// texel formats are drawn; anything else is logged once and skipped (the
/// gate runs use 4-byte back buffers).
extern "C" fn marker_record(
    list: *const c_void,
    back: *const c_void,
    format: u32,
    width: u32,
    height: u32,
) {
    let call = CALLS.fetch_add(1, Ordering::Relaxed) + 1;
    if call == 1 || call % 300 == 0 {
        log_line(&format!(
            "ac376-testmod: callback #{call} format={format} back={width}x{height} handshake_version={}",
            HANDSHAKE_VERSION.load(Ordering::Acquire)
        ));
    }
    if list.is_null() || back.is_null() || width < MARKER_X + MARKER_W || height < MARKER_Y + MARKER_H {
        return;
    }
    let format = DXGI_FORMAT(format as i32);
    // Only the common 4-byte formats: R8G8B8A8_UNORM (28), R8G8B8A8_UNORM_SRGB
    // (29), B8G8R8A8_UNORM (87), B8G8R8A8_UNORM_SRGB (91), R10G10B10A2 is
    // 4-byte too but its packed layout would not read magenta — excluded.
    if !matches!(format.0, 28 | 29 | 87 | 91) {
        if call == 1 {
            log_line(&format!("ac376-testmod: format {format:?} not a plain 4-byte format; marker skipped"));
        }
        return;
    }
    // SAFETY: per the contract, `list`/`back` are a live command list and
    // back buffer (copy-destination state) for this call. ManuallyDrop
    // wrappers borrow them without touching their reference counts (the
    // same pattern the base uses for `pResource` in its copy locations).
    let list = std::mem::ManuallyDrop::new(unsafe {
        std::mem::transmute_copy::<*const c_void, ID3D12GraphicsCommandList>(&list)
    });
    let back = std::mem::ManuallyDrop::new(unsafe {
        std::mem::transmute_copy::<*const c_void, ID3D12Resource>(&back)
    });
    let marker = MARKER.get_or_init(|| build_marker(&back, format));
    let Some(marker) = marker.as_ref() else { return };
    let to = D3D12_TEXTURE_COPY_LOCATION {
        pResource: unsafe { std::mem::transmute_copy(&*back) },
        Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
        Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 },
    };
    let from = D3D12_TEXTURE_COPY_LOCATION {
        pResource: unsafe { std::mem::transmute_copy(&marker.buffer) },
        Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
        Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { PlacedFootprint: marker.footprint },
    };
    // SAFETY: both resources are live; the back buffer is in the
    // copy-destination state per the contract, the marker buffer is in
    // generic-read, and the region lies inside the back buffer (checked
    // above).
    unsafe {
        list.CopyTextureRegion(&to, MARKER_X, MARKER_Y, 0, &from, None);
    }
}
