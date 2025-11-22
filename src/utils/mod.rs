use std::path::PathBuf;

use image::ImageReader;

pub(crate) mod parse_info;
pub(crate) mod read_info;

pub(crate) fn is_valid_local_image_file(path_str: &str) -> Result<(), String> {
    // 1. 路径有效性 & 文件存在性检查
    let path = PathBuf::from(path_str);
    if !path.exists() {
        return Err(format!("文件不存在: {}", path_str));
    }

    if !path.is_file() {
        return Err(format!("路径不是一个文件: {}", path_str));
    }
    // 2. 尝试使用 image::ImageReader 自动识别格式并读取文件
    // ImageReader::open 会打开文件，并尝试通过文件头（Magic Bytes）识别格式
    match ImageReader::open(&path) {
        Ok(reader) => {
            // 3. 检查是否成功识别了格式
            // 这一步是关键，如果 image crate 无法识别文件头，它会返回一个 Reader
            // 但 reader.format() 会是 None。
            if reader.format().is_none() {
                // 此时文件可能不是一个已知图片格式，或者文件头被损坏。
                // 也可以根据需要只允许特定的格式，例如：
                /*
                if reader.format() != Some(image::ImageFormat::Png) &&
                   reader.format() != Some(image::ImageFormat::Jpeg) {
                       return Err(format!("不支持的图片格式（根据扩展名/文件头判断）: {:?}", reader.format()));
                }
                */
                return Err(format!(
                    "无法识别文件格式（可能不是图片或文件头损坏）: {}",
                    path_str
                ));
            }
            // 4. 尝试进行解码（可选但推荐）
            // 这一步会尝试将图片数据加载到内存中，是判断 "合法性" 的最终标准。
            // 如果文件内容损坏，或者格式识别错误，decode() 会失败。
            match reader.decode() {
                Ok(_) => {
                    // 成功解码，文件被认为是合法的图片文件
                    Ok(())
                }
                Err(e) => Err(format!("文件内容损坏或解码失败: {}", e)),
            }
        }
        Err(e) => {
            // 打开文件失败（权限问题、IO 错误等）
            Err(format!("无法打开文件进行读取: {}", e))
        }
    }
}
