//! Gray images as PNG files, without compression and without a library.

use std::path::Path;
use std::{fs, io};

// ANCHOR: png
/// Writes an image with 256 shades of gray, row by row from the top.
///
/// # Panics
///
/// Panics if the pixels do not fill the rows, or if there are more than 2³² of them.
pub fn write_gray(path: &Path, width: usize, pixels: &[u8]) -> io::Result<()> {
    assert_eq!(pixels.len() % width, 0, "every row must be complete");
    let size = |x: usize| u32::try_from(x).expect("a small image").to_be_bytes();
    let [w, h] = [width, pixels.len() / width].map(size);
    // 8 bits for each pixel, gray, and the only methods there are for the rest.
    let header = [&w[..], &h, &[8, 0, 0, 0, 0]].concat();
    // Every row begins with the number of its filter: 0, none.
    let rows: Vec<u8> = pixels
        .chunks(width)
        .flat_map(|row| std::iter::once(0).chain(row.iter().copied()))
        .collect();

    let mut file = b"\x89PNG\r\n\x1a\n".to_vec();
    for (name, data) in [
        (b"IHDR", header),
        (b"IDAT", stored(&rows)),
        (b"IEND", Vec::new()),
    ] {
        file.extend(size(data.len()));
        let chunk = [&name[..], &data].concat();
        file.extend(&chunk);
        file.extend(crc32(&chunk).to_be_bytes());
    }
    fs::write(path, file)
}

/// The data in the format of zlib, in blocks that are "stored", not compressed.
fn stored(data: &[u8]) -> Vec<u8> {
    let mut result = vec![0x78, 0x01];
    let blocks = data.chunks(65_535);
    let last = blocks.len().saturating_sub(1);
    for (i, block) in blocks.enumerate() {
        let length = block.len() as u16;
        result.push(u8::from(i == last));
        result.extend(length.to_le_bytes());
        result.extend((!length).to_le_bytes());
        result.extend(block);
    }
    // The checksum Adler-32.
    let (a, b) = data.iter().fold((1_u32, 0_u32), |(a, b), &byte| {
        let a = (a + u32::from(byte)) % 65_521;
        (a, (b + a) % 65_521)
    });
    result.extend((b << 16 | a).to_be_bytes());
    result
}

/// The checksum of a chunk.
fn crc32(data: &[u8]) -> u32 {
    let shift = |crc: u32, _| (crc >> 1) ^ (0xEDB8_8320 & (crc & 1).wrapping_neg());
    !data
        .iter()
        .fold(!0, |crc, &byte| (0..8).fold(crc ^ u32::from(byte), shift))
}
// ANCHOR_END: png
