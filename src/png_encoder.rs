//! Pure-Rust zero-dependency PNG encoder (RGB/RGBA from top-down BGRA pixel buffers).

use std::fs;
use std::path::Path;

/// Encodes a top-down BGRA pixel buffer (4 bytes per pixel) into a valid PNG byte vector.
pub fn encode_bgra_to_png(width: u32, height: u32, bgra: &[u8]) -> Result<Vec<u8>, String> {
    let expected = (width as usize)
        .checked_mul(height as usize)
        .and_then(|n| n.checked_mul(4))
        .ok_or_else(|| "Image dimensions overflow".to_string())?;
    if width == 0 || height == 0 || bgra.len() < expected {
        return Err("Invalid BGRA image buffer dimensions".to_string());
    }

    // Build raw scanlines with filter byte 0 (None) and RGB24 payload (color type 2)
    let row_bytes = (width as usize) * 3 + 1;
    let mut raw = Vec::with_capacity(row_bytes * (height as usize));
    for y in 0..(height as usize) {
        raw.push(0u8); // Filter type 0: None
        let row_start = y * (width as usize) * 4;
        for x in 0..(width as usize) {
            let p = row_start + x * 4;
            raw.push(bgra[p + 2]); // R
            raw.push(bgra[p + 1]); // G
            raw.push(bgra[p]);     // B
        }
    }

    let zlib_data = wrap_zlib_stored(&raw);

    let mut png = Vec::with_capacity(zlib_data.len() + 64);
    // PNG Signature
    png.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]);

    // IHDR chunk
    let mut ihdr = [0u8; 13];
    ihdr[0..4].copy_from_slice(&width.to_be_bytes());
    ihdr[4..8].copy_from_slice(&height.to_be_bytes());
    ihdr[8] = 8; // Bit depth: 8
    ihdr[9] = 2; // Color type: Truecolor RGB
    ihdr[10] = 0; // Compression: Deflate
    ihdr[11] = 0; // Filter: Standard
    ihdr[12] = 0; // Interlace: None
    write_chunk(&mut png, b"IHDR", &ihdr);

    // IDAT chunk
    write_chunk(&mut png, b"IDAT", &zlib_data);

    // IEND chunk
    write_chunk(&mut png, b"IEND", &[]);

    Ok(png)
}

pub fn save_bgra_as_png(path: &Path, width: u32, height: u32, bgra: &[u8]) -> Result<(), String> {
    let bytes = encode_bgra_to_png(width, height, bgra)?;
    fs::write(path, bytes).map_err(|e| format!("Failed to save PNG file: {}", e))
}

fn write_chunk(out: &mut Vec<u8>, chunk_type: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(chunk_type);
    out.extend_from_slice(data);
    let crc = crc32(chunk_type, data);
    out.extend_from_slice(&crc.to_be_bytes());
}

/// Wraps raw data in a valid RFC 1950 zlib stream using RFC 1951 stored deflate blocks.
fn wrap_zlib_stored(raw: &[u8]) -> Vec<u8> {
    let block_max = 65535usize;
    let num_blocks = if raw.is_empty() {
        1
    } else {
        (raw.len() + block_max - 1) / block_max
    };
    let mut out = Vec::with_capacity(2 + raw.len() + num_blocks * 5 + 4);
    // Zlib header: CMF=0x78 (deflate, 32K window), FLG=0x01 (check bits valid)
    out.push(0x78);
    out.push(0x01);

    let mut offset = 0usize;
    if raw.is_empty() {
        out.push(0x01); // BFINAL=1, BTYPE=00
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0xFFFFu16.to_le_bytes());
    } else {
        while offset < raw.len() {
            let chunk_len = (raw.len() - offset).min(block_max);
            let is_final = offset + chunk_len >= raw.len();
            out.push(if is_final { 0x01 } else { 0x00 });
            let len16 = chunk_len as u16;
            let nlen16 = !len16;
            out.extend_from_slice(&len16.to_le_bytes());
            out.extend_from_slice(&nlen16.to_le_bytes());
            out.extend_from_slice(&raw[offset..offset + chunk_len]);
            offset += chunk_len;
        }
    }

    let adler = adler32(raw);
    out.extend_from_slice(&adler.to_be_bytes());
    out
}

fn adler32(data: &[u8]) -> u32 {
    const MOD_ADLER: u32 = 65521;
    let mut a: u32 = 1;
    let mut b: u32 = 0;
    for &byte in data {
        a = (a + byte as u32) % MOD_ADLER;
        b = (b + a) % MOD_ADLER;
    }
    (b << 16) | a
}

fn crc32(chunk_type: &[u8; 4], data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &byte in chunk_type.iter().chain(data.iter()) {
        crc ^= byte as u32;
        for _ in 0..8 {
            if (crc & 1) != 0 {
                crc = (crc >> 1) ^ 0xEDB8_8320;
            } else {
                crc >>= 1;
            }
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_valid_png_signature_and_chunks() {
        // 2x2 BGRA pixels
        let bgra = vec![
            0, 0, 255, 255, // Red
            0, 255, 0, 255, // Green
            255, 0, 0, 255, // Blue
            255, 255, 255, 255, // White
        ];
        let png = encode_bgra_to_png(2, 2, &bgra).expect("png encode");
        assert_eq!(&png[0..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
        assert_eq!(&png[12..16], b"IHDR");
        assert_eq!(&png[png.len() - 8..png.len() - 4], b"IEND");
    }
}
