//! ตรวจเวอร์ชันใหม่จากข้อมูล GitHub Releases (ส่วนที่ไม่เกี่ยวกับเครือข่าย: อ่าน JSON และเทียบเวอร์ชัน)

#[derive(Debug, Clone, PartialEq)]
pub struct Release {
    pub tag: String,
    pub url: String,
}

/// อ่านสตริง JSON ที่เริ่มหลังเครื่องหมาย " เปิดที่ `start`; คืน (ข้อความ, ตำแหน่งของ " ปิด)
fn read_string(json: &str, start: usize) -> Option<(String, usize)> {
    let mut out = String::new();
    let mut it = json.get(start..)?.char_indices();
    while let Some((off, c)) = it.next() {
        match c {
            '"' => return Some((out, start + off)),
            '\\' => match it.next()?.1 {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'u' => {
                    let hex: String = (0..4).filter_map(|_| it.next().map(|x| x.1)).collect();
                    out.push(char::from_u32(u32::from_str_radix(&hex, 16).ok()?)?);
                }
                c => out.push(c),
            },
            c => out.push(c),
        }
    }
    None
}

/// ค่าของคีย์ข้อความระดับบนสุดใน JSON ของ GitHub (`"tag_name": "v0.2.0"`) โดยไม่พึ่ง crate JSON
/// อ่านเฉพาะค่าสตริงที่ไม่ซ้อนอยู่ใน object/array ย่อย (นับระดับปีกกาให้)
fn top_level_string(json: &str, key: &str) -> Option<String> {
    let b = json.as_bytes();
    let mut depth = 0i32;
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'{' | b'[' => depth += 1,
            b'}' | b']' => depth -= 1,
            b'"' => {
                let (s, end) = read_string(json, i + 1)?;
                i = end;
                if depth == 1 && s == key {
                    let mut k = i + 1;
                    while k < b.len() && matches!(b[k], b' ' | b':' | b'\n' | b'\r' | b'\t') {
                        k += 1;
                    }
                    return if k < b.len() && b[k] == b'"' { read_string(json, k + 1).map(|r| r.0) } else { None };
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// อ่านข้อมูล release จากคำตอบของ `/releases/latest`; draft/prerelease ไม่นับ
pub fn parse_release(json: &str) -> Option<Release> {
    if json.contains("\"draft\":true") || json.contains("\"draft\": true") {
        return None;
    }
    let tag = top_level_string(json, "tag_name")?;
    let url = top_level_string(json, "html_url").unwrap_or_default();
    Some(Release { tag, url })
}

/// "v1.2.3" / "1.2" → ตัวเลขแต่ละส่วน (ส่วนที่ตามหลัง - หรือ + ถูกตัดทิ้ง)
fn parse_version(v: &str) -> Option<Vec<u64>> {
    let v = v.trim().trim_start_matches(['v', 'V']);
    let core = v.split(['-', '+']).next()?;
    let parts: Option<Vec<u64>> = core.split('.').map(|p| p.parse().ok()).collect();
    parts.filter(|p| !p.is_empty())
}

/// `latest` ใหม่กว่า `current` ไหม (อ่านเวอร์ชันไม่ได้ = ไม่ใหม่กว่า)
pub fn is_newer(current: &str, latest: &str) -> bool {
    let (Some(mut a), Some(mut b)) = (parse_version(current), parse_version(latest)) else {
        return false;
    };
    let n = a.len().max(b.len());
    a.resize(n, 0);
    b.resize(n, 0);
    b > a
}
