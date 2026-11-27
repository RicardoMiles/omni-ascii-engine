//! `--dump-png`: writes the exact pixels handed to softbuffer as an RGB PNG.

use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

/// Converts `0x00RRGGBB` pixels to RGB8 bytes.
pub fn to_rgb8(buf: &[u32]) -> Vec<u8> {
    let mut out = Vec::with_capacity(buf.len() * 3);
    for &p in buf {
        out.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, p as u8]);
    }
    out
}

/// Writes `buf` (`width * height` pixels) to `path` as an 8-bit RGB PNG.
///
/// # Errors
/// I/O or encoder failure, or a buffer of the wrong length.
pub fn write_png(path: &Path, buf: &[u32], width: u32, height: u32) -> Result<(), String> {
    if buf.len() != width as usize * height as usize {
        return Err(format!(
            "buffer has {} pixels, expected {width}x{height}",
            buf.len()
        ));
    }
    let file = File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut enc = png::Encoder::new(BufWriter::new(file), width, height);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    let mut w = enc.write_header().map_err(|e| format!("png header: {e}"))?;
    w.write_image_data(&to_rgb8(buf))
        .map_err(|e| format!("png data: {e}"))?;
    w.finish().map_err(|e| format!("png finish: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn png_round_trips_pixels() {
        let buf = [
            0x00FF0000, 0x0000FF00, 0x000000FF, 0x00123456, 0x00000000, 0x00FFFFFF,
        ];
        let path =
            std::env::temp_dir().join(format!("omni-desktop-dump-{}.png", std::process::id()));
        write_png(&path, &buf, 3, 2).unwrap();
        let dec = png::Decoder::new(std::io::BufReader::new(File::open(&path).unwrap()));
        let mut r = dec.read_info().unwrap();
        let mut out = vec![0; r.output_buffer_size().unwrap()];
        let info = r.next_frame(&mut out).unwrap();
        std::fs::remove_file(&path).ok();
        assert_eq!((info.width, info.height), (3, 2));
        assert_eq!(&out[..info.buffer_size()], to_rgb8(&buf).as_slice());
        assert!(write_png(&path, &buf, 2, 2).is_err());
    }
}
