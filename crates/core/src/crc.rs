//! CRC-32 as zip uses it, sixteen bytes at a time.

const fn tables() -> [[u32; 256]; 16] {
    let mut t = [[0u32; 256]; 16];
    let mut i = 0;
    while i < 256 {
        let mut c = i as u32;
        let mut k = 0;
        while k < 8 {
            c = if c & 1 == 1 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
            k += 1;
        }
        t[0][i] = c;
        i += 1;
    }
    let mut i = 0;
    while i < 256 {
        let mut k = 1;
        while k < 16 {
            t[k][i] = (t[k - 1][i] >> 8) ^ t[0][(t[k - 1][i] & 255) as usize];
            k += 1;
        }
        i += 1;
    }
    t
}
static T: [[u32; 256]; 16] = tables();

/// Goes on with the checksum `c` (start with 0) over `d`.
pub fn crc32(c: u32, d: &[u8]) -> u32 {
    let mut c = !c;
    let mut pieces = d.chunks_exact(16);
    for p in &mut pieces {
        let a = u64::from_le_bytes([p[0], p[1], p[2], p[3], p[4], p[5], p[6], p[7]]) ^ c as u64;
        let b = u64::from_le_bytes([p[8], p[9], p[10], p[11], p[12], p[13], p[14], p[15]]);
        c = 0;
        let mut k = 0;
        while k < 8 {
            c ^= T[15 - k][(a >> (8 * k) & 255) as usize] ^ T[7 - k][(b >> (8 * k) & 255) as usize];
            k += 1;
        }
    }
    for &x in pieces.remainder() {
        c = T[0][((c ^ x as u32) & 255) as usize] ^ (c >> 8);
    }
    !c
}

#[cfg(test)]
mod tests {
    use super::crc32;
    #[test]
    fn known_values() {
        assert_eq!(crc32(0, b"123456789"), 0xCBF4_3926);
        assert_eq!(crc32(0, b""), 0);
        let long: alloc::vec::Vec<u8> = (0..1000u32).map(|x| (x * 7) as u8).collect();
        let whole = crc32(0, &long);
        for cut in [1, 15, 16, 17, 500, 999] {
            assert_eq!(crc32(crc32(0, &long[..cut]), &long[cut..]), whole);
        }
    }
}
