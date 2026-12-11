//! A ZIP archive with every file stored as is (no compression), which is
//! all an EPUB needs: its `mimetype` must come first and uncompressed, and
//! the rest is small text. No timestamps, so the same files make the same
//! archive.

/// CRC-32 (IEEE), bit by bit: books are small enough not to need a table.
pub fn crc32(data: &[u8]) -> u32 {
    let mut crc = !0u32;
    for byte in data {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
        }
    }
    !crc
}

fn u16le(out: &mut Vec<u8>, n: usize) {
    out.extend_from_slice(&(n as u16).to_le_bytes());
}

fn u32le(out: &mut Vec<u8>, n: u32) {
    out.extend_from_slice(&n.to_le_bytes());
}

/// The archive of `files` (path, bytes), in order.
pub fn zip(files: &[(String, Vec<u8>)]) -> Vec<u8> {
    let (mut out, mut central) = (Vec::new(), Vec::new());
    for (name, data) in files {
        let (crc, size, at) = (crc32(data), data.len() as u32, out.len() as u32);
        // Version 2.0, no flags, stored, a zero DOS time and date.
        let common = |buf: &mut Vec<u8>| {
            u16le(buf, 20);
            u16le(buf, 0);
            u16le(buf, 0);
            u32le(buf, 0);
            u32le(buf, crc);
            u32le(buf, size);
            u32le(buf, size);
            u16le(buf, name.len());
            u16le(buf, 0);
        };
        u32le(&mut out, 0x0403_4b50);
        common(&mut out);
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(data);
        u32le(&mut central, 0x0201_4b50);
        u16le(&mut central, 20);
        common(&mut central);
        // No comment, disk 0, no attributes, then where the file starts.
        central.extend_from_slice(&[0; 10]);
        u32le(&mut central, at);
        central.extend_from_slice(name.as_bytes());
    }
    let (start, len) = (out.len() as u32, central.len() as u32);
    out.extend_from_slice(&central);
    u32le(&mut out, 0x0605_4b50);
    out.extend_from_slice(&[0; 4]);
    u16le(&mut out, files.len());
    u16le(&mut out, files.len());
    u32le(&mut out, len);
    u32le(&mut out, start);
    u16le(&mut out, 0);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stores_files_with_their_checksums() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        let made = zip(&[("mimetype".into(), b"application/epub+zip".to_vec()), ("a.txt".into(), b"hi".to_vec())]);
        assert_eq!(&made[..4], b"PK\x03\x04");
        assert_eq!(&made[30..38], b"mimetype");
        assert_eq!(&made[38..58], b"application/epub+zip");
        let end = made.len() - 22;
        assert_eq!(&made[end..end + 4], b"PK\x05\x06");
        assert_eq!(made[end + 10], 2);
    }
}
