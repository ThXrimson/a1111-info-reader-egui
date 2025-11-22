use rexif::ExifTag;
use std::path::Path;

pub(crate) fn read_info<P: AsRef<Path>>(path: P) -> Result<String, Box<dyn std::error::Error>> {
    let buf = std::fs::read(&path)?;
    if is_png(&buf) {
        read_info_from_png(path)
    } else if is_jpeg(&buf) {
        read_info_from_jpg(path)
    } else {
        Err("unsupported file type".into())
    }
}

pub(crate) fn read_info_from_png<P: AsRef<Path>>(
    path: P,
) -> Result<String, Box<dyn std::error::Error>> {
    let file = std::fs::File::open(path)?;
    let mut buf_reader = std::io::BufReader::new(&file);
    let decoder = png::Decoder::new(&mut buf_reader);
    let reader = decoder.read_info()?;

    for chunk in &reader.info().uncompressed_latin1_text {
        if chunk.keyword == "parameters" {
            return Ok(chunk.text.to_string());
        }
    }
    Err("parameters not found".into())
}

pub(crate) fn read_info_from_jpg<P: AsRef<Path>>(
    path: P,
) -> Result<String, Box<dyn std::error::Error>> {
    let mut file = std::fs::File::open(path)?;
    let info = rexif::read_file(&mut file)?;
    for item in &info.entries {
        if item.tag == ExifTag::UserComment {
            return Ok(item.value_more_readable.to_string());
        }
    }
    Err("UserComment not found".into())
}

const PNG_SIG: [u8; 8] = *b"\x89PNG\x0d\x0a\x1a\x0a";
pub(crate) fn is_png(buf: &[u8]) -> bool {
    buf.starts_with(&PNG_SIG)
}

const JPEG_SIG: [u8; 2] = [0xff, 0xd8];
pub(crate) fn is_jpeg(buf: &[u8]) -> bool {
    buf.starts_with(&JPEG_SIG)
}
