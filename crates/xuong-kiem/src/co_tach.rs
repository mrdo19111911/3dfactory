//! KIEM-1.8 (phần của `co_file`): bộ tách từ tố + đếm độ dài hàm bằng std, bỏ qua chuỗi (`"…"`, `r#"…"#`,
//! `b"…"`), ký tự (`'{'`, `'\''`), lifetime (`'a`) và chú thích (`//`, `/* */` lồng). Khai báo qua `#[path]` trong
//! `co_file.rs` (không sửa `lib.rs`).

/// Từ tố có nghĩa cho bộ đếm hàm: một từ (định danh/số) hoặc một dấu `{ } ( ) [ ] ;`.
enum To {
    Tu(String),
    Dau(u8),
}

/// Số byte của ký tự UTF-8 bắt đầu bằng byte `b`.
fn do_dai_utf8(b: u8) -> usize {
    1 + usize::from(b >= 0xc0) + usize::from(b >= 0xe0) + usize::from(b >= 0xf0)
}

/// Bỏ chú thích khối (lồng được) bắt đầu ở `i` (`/*`); trả vị trí ngay sau `*/` ngoài cùng.
fn bo_chu_thich(b: &[u8], mut i: usize, dong: &mut usize) -> usize {
    let mut sau = 0usize;
    while i < b.len() {
        match (b[i], b.get(i + 1).copied().unwrap_or(0)) {
            (b'/', b'*') => (sau, i) = (sau + 1, i + 2),
            (b'*', b'/') if sau == 1 => return i + 2,
            (b'*', b'/') => (sau, i) = (sau - 1, i + 2),
            (c, _) => (*dong, i) = (*dong + usize::from(c == b'\n'), i + 1),
        }
    }
    i
}

/// Bỏ chuỗi thường; `i` là vị trí ngay sau `"` mở. Trả vị trí ngay sau `"` đóng.
fn bo_chuoi(b: &[u8], mut i: usize, dong: &mut usize) -> usize {
    while i < b.len() {
        if b[i] == b'"' {
            return i + 1;
        }
        let buoc = if b[i] == b'\\' { 2 } else { 1 };
        *dong += b[i..(i + buoc).min(b.len())].iter().filter(|&&c| c == b'\n').count();
        i += buoc;
    }
    i
}

/// Bỏ chuỗi thô (sau tiền tố `r`/`br`/`cr`); `i` trỏ vào `#` đầu hoặc `"`. Trả vị trí ngay sau `"#…#` đóng.
fn bo_chuoi_tho(b: &[u8], mut i: usize, dong: &mut usize) -> usize {
    let thang = b[i..].iter().take_while(|&&c| c == b'#').count();
    i += thang + 1;
    while i < b.len() {
        if b[i] == b'"' && b.len() >= i + 1 + thang && b[i + 1..i + 1 + thang].iter().all(|&c| c == b'#') {
            return i + 1 + thang;
        }
        *dong += usize::from(b[i] == b'\n');
        i += 1;
    }
    i
}

/// Ở `'` tại `i`: ký tự (`'x'`, `'\''`, `'\u{7b}'`) thì bỏ trọn; lifetime (`'a`) thì chỉ bỏ dấu `'`.
fn bo_nhay_don(b: &[u8], i: usize) -> usize {
    if b.get(i + 1) == Some(&b'\\') {
        return i + 4 + b.get(i + 3..).unwrap_or(&[]).iter().take_while(|&&c| c != b'\'' && c != b'\n').count();
    }
    match b.get(i + 1) {
        Some(&c) if b.get(i + 1 + do_dai_utf8(c)) == Some(&b'\'') => i + 2 + do_dai_utf8(c),
        _ => i + 1,
    }
}

/// Byte thuộc định danh/số (byte ≥ 0x80 coi là chữ Unicode).
fn la_chu(c: u8) -> bool {
    c == b'_' || c.is_ascii_alphanumeric() || c >= 0x80
}

/// Tách nội dung thành từ tố kèm dòng (từ 1); chuỗi, ký tự, chú thích không sinh từ tố nào.
fn tach_to(s: &str) -> Vec<(To, usize)> {
    let b = s.as_bytes();
    let mut ra = Vec::new();
    let (mut i, mut dong) = (0usize, 1usize);
    while i < b.len() {
        let c = b[i];
        match c {
            b'/' if b.get(i + 1) == Some(&b'/') => i += b[i..].iter().take_while(|&&c| c != b'\n').count(),
            b'/' if b.get(i + 1) == Some(&b'*') => i = bo_chu_thich(b, i, &mut dong),
            b'"' => i = bo_chuoi(b, i + 1, &mut dong),
            b'\'' => i = bo_nhay_don(b, i),
            b'{' | b'}' | b'(' | b')' | b'[' | b']' | b';' => {
                ra.push((To::Dau(c), dong));
                i += 1;
            }
            _ if la_chu(c) => {
                let dau = i;
                i += b[i..].iter().take_while(|&&c| la_chu(c)).count();
                let tu = &s[dau..i];
                if matches!(tu, "r" | "br" | "cr") && b[i..].iter().find(|&&c| c != b'#') == Some(&b'"') {
                    i = bo_chuoi_tho(b, i, &mut dong);
                } else {
                    ra.push((To::Tu(tu.to_string()), dong));
                }
            }
            _ => {
                dong += usize::from(c == b'\n');
                i += 1;
            }
        }
    }
    ra
}

/// Từ ngay sau tên hàm: tìm `{` mở thân (ngoài mọi ngoặc của chữ ký) rồi trả dòng của `}` đóng thân.
/// Gặp `;` trước thân (khai báo trong trait / `extern`) hoặc hết tệp → `None`.
fn dong_dong_than(to: &[(To, usize)]) -> Option<usize> {
    let (mut chu_ky, mut than) = (0i32, 0i32);
    for (t, dong) in to {
        let To::Dau(c) = t else { continue };
        if than > 0 {
            than += i32::from(*c == b'{') - i32::from(*c == b'}');
            if than == 0 {
                return Some(*dong);
            }
            continue;
        }
        match c {
            b'{' if chu_ky == 0 => than = 1,
            b'(' | b'[' | b'{' => chu_ky += 1,
            b')' | b']' | b'}' if chu_ky > 0 => chu_ky -= 1,
            b';' if chu_ky == 0 => return None,
            b')' | b']' | b'}' => return None,
            _ => {}
        }
    }
    None
}

/// KIEM-1.8: danh sách hàm `(tên, dòng bắt đầu từ 1, số dòng gồm cả dòng `fn` và `}` đóng)`; đếm ngoặc `{}`
/// bỏ qua chuỗi, ký tự và chú thích. Hàm lồng, hàm trong `impl`/`trait`/`macro_rules!` đều tính;
/// khai báo không thân và kiểu con trỏ hàm `fn(u32)` bỏ qua.
pub fn ham_dai(noi_dung: &str) -> Vec<(String, usize, usize)> {
    let to = tach_to(noi_dung);
    let mut ra = Vec::new();
    for k in 0..to.len() {
        let ((To::Tu(t), dau), Some((To::Tu(ten), _))) = (&to[k], to.get(k + 1)) else { continue };
        if t != "fn" {
            continue;
        }
        if let Some(cuoi) = dong_dong_than(&to[k + 2..]) {
            ra.push((ten.clone(), *dau, cuoi - dau + 1));
        }
    }
    ra
}
