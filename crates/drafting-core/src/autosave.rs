//! ไฟล์สำรองอัตโนมัติ (ไม่รู้จักตำแหน่งโฟลเดอร์; frontend ส่ง dir มาเอง)
use std::path::{Path, PathBuf};

pub fn new_autosave_id(n: usize) -> String {
    let ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    format!("{:x}-{}", ms, n)
}

pub fn write_atomic(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path)
}

pub fn remove_backup(dir: &Path, id: &str) {
    let _ = std::fs::remove_file(dir.join(format!("{id}.dxf")));
    let _ = std::fs::remove_file(dir.join(format!("{id}.meta")));
}

/// (ชื่อแท็บ, path ไฟล์จริงถ้ามี) จาก .meta ที่อยู่ข้างไฟล์สำรอง
pub fn read_backup_meta(dxf: &std::path::Path) -> (String, Option<PathBuf>) {
    let text = std::fs::read_to_string(dxf.with_extension("meta")).unwrap_or_default();
    let mut lines = text.lines();
    let title = lines
        .next()
        .filter(|t| !t.is_empty())
        .unwrap_or("Recovered drawing")
        .to_string();
    let orig = lines.next().filter(|p| !p.is_empty()).map(PathBuf::from);
    (title, orig)
}
