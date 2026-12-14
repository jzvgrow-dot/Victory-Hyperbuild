//! Global illumination ultra (the title's quality 3), made usable: its row of the ray-tracing
//! quality table, as shipped, has three empty ranges.
//! Ported from SHADDER v10.0 (`apps/larp/src/gi_ultra.rs`, GPL-3.0-or-later; after sov87's larp-rt-ultra).
//!
//! The table (title+0x6B4D760, `.data`) holds four rows of 0x100 bytes by the global
//! illumination quality, low to ultra. At +0x80, +0x90 and +0xA0 of a row are three ranges
//! (f32 x 4 each: start, end, then two more) that `sr_init_reset` copies into the reflections'
//! live globals at every frame reset; the reflections' constants take 1 / (end - start) of
//! each. The ultra row has [1, 1, 1, 1] in all three, so at ultra those constants are a
//! division by zero. Low has [0.5, 1, 0.5, 0.5], medium [0.75, 1, 0.75, 0.75], high
//! [0, 0.25, 0, 0]. The ultra row gets medium's ranges, once, before the title runs, so every
//! reset copies finite ranges (ultra chosen at the start or later). The rest of the row is
//! left as it is.
//!
//! Every byte of the four rows' ranges is compared first; on any difference (another build)
//! nothing is written. `LARP_GI_ULTRA_FIX=0` (or `off`) writes nothing.

/// The table, by offset in the image.
const TABLE: usize = 0x6b4_d760;
/// A row's size, and the ultra row's number.
const ROW: usize = 0x100;
const ULTRA: usize = 3;
/// The table's four rows.
const SIZE: usize = 4 * ROW;
/// The three ranges in a row.
const RANGES: [usize; 3] = [0x80, 0x90, 0xa0];

/// Each row's range as this build ships it (all three of a row alike).
const SHIPPED: [[f32; 4]; 4] = [
    [0.5, 1.0, 0.5, 0.5],
    [0.75, 1.0, 0.75, 0.75],
    [0.0, 0.25, 0.0, 0.0],
    [1.0, 1.0, 1.0, 1.0],
];

/// What the ultra row gets: medium's ranges.
const GUARDED: [f32; 4] = [0.75, 1.0, 0.75, 0.75];

/// A range's sixteen bytes, as the image holds them.
fn bytes(range: [f32; 4]) -> [u8; 16] {
    let mut out = [0; 16];
    for (word, value) in range.iter().enumerate() {
        out[word * 4..word * 4 + 4].copy_from_slice(&value.to_le_bytes());
    }
    out
}

/// Whether the table's twelve ranges (`table`: its four rows) are as this build ships them.
fn as_shipped(table: &[u8]) -> bool {
    table.len() == SIZE
        && SHIPPED.iter().enumerate().all(|(row, &shipped)| {
            RANGES.iter().all(|&range| {
                let at = row * ROW + range;
                table[at..at + 16] == bytes(shipped)
            })
        })
}

/// Guards the ultra row of the image mapped at `base` (`size` bytes).
///
/// # Safety
/// The image is mapped at `base` for `size` bytes, and no title thread runs.
pub unsafe fn install(base: usize, size: usize) {
    if std::env::var("LARP_GI_ULTRA_FIX").is_ok_and(|v| matches!(v.trim(), "0" | "off")) {
        tracing::info!("gi ultra: LARP_GI_ULTRA_FIX=0, the ultra row is left as shipped");
        return;
    }
    if TABLE + SIZE > size {
        tracing::info!("gi ultra: the image is too small for this build's table; nothing written");
        return;
    }
    // SAFETY: inside the mapped image (checked against its size above).
    let table = unsafe { std::slice::from_raw_parts((base + TABLE) as *const u8, SIZE) };
    if !as_shipped(table) {
        tracing::warn!(
            "gi ultra: the quality table's ranges are not this build's; the ultra row is left as it is"
        );
        return;
    }
    for range in RANGES {
        let at = base + TABLE + ULTRA * ROW + range;
        // SAFETY: the ultra row's range inside the mapped image (compared above); `patch`
        // compares the sixteen bytes again, makes them writable for the write and gives the
        // page its protection back; no title thread reads them yet.
        if let Err(e) = unsafe { larp_loader::patch(at, &bytes(SHIPPED[ULTRA]), &bytes(GUARDED)) } {
            tracing::warn!(error = %e, "gi ultra: title+{:#x} not written", TABLE + ULTRA * ROW + range);
            return;
        }
    }
    tracing::info!(
        "gi ultra: the ultra row's three reflection ranges were [1, 1, 1, 1] (a division by zero); now medium's {GUARDED:?}"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shipped_table() -> Vec<u8> {
        let mut table = vec![0xa5; SIZE];
        for (row, &shipped) in SHIPPED.iter().enumerate() {
            for range in RANGES {
                let at = row * ROW + range;
                table[at..at + 16].copy_from_slice(&bytes(shipped));
            }
        }
        table
    }

    #[test]
    fn the_shipped_table_is_recognised_and_its_ultra_ranges_are_empty() {
        let table = shipped_table();
        assert!(as_shipped(&table));
        for range in RANGES {
            let at = ULTRA * ROW + range;
            let f = |i: usize| f32::from_le_bytes(table[at + i..at + i + 4].try_into().unwrap());
            assert_eq!(f(4) - f(0), 0.0);
        }
        // Medium's ranges, what the ultra row gets, are finite: 1 / (1 - 0.75).
        assert_eq!((GUARDED[1] - GUARDED[0]).recip(), 4.0);
        assert_eq!(GUARDED, SHIPPED[1]);
    }

    #[test]
    fn any_other_byte_in_a_range_or_a_short_table_is_refused() {
        assert!(!as_shipped(&shipped_table()[..SIZE - 1]));
        for row in 0..4 {
            for range in RANGES {
                for byte in [0, 15] {
                    let mut table = shipped_table();
                    table[row * ROW + range + byte] ^= 0x80;
                    assert!(!as_shipped(&table), "row {row} +{range:#x} byte {byte}");
                }
            }
        }
        // Bytes outside the three ranges are not compared.
        let mut table = shipped_table();
        table[ULTRA * ROW] ^= 0xff;
        assert!(as_shipped(&table));
    }

    #[test]
    fn ranges_are_little_endian_f32s() {
        assert_eq!(
            bytes([1.0, 0.0, 0.0, 0.0])[..4],
            0x3f80_0000u32.to_le_bytes()
        );
        assert_eq!(
            bytes([0.0, 0.75, 0.0, 0.0])[4..8],
            0x3f40_0000u32.to_le_bytes()
        );
    }
}
