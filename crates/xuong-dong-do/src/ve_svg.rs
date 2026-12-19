//! Ảnh SVG người que: vài khung của một chuyển động đặt cạnh nhau (XML hợp lệ, < 1 MB).
//!
//! Nhìn NGANG từ bên trái nhân vật (trục ngang ảnh = +z TRUOC sang phải, trục dọc = +y lên). Mỗi khung một ô
//! cùng tỉ lệ (khung bao chung của mọi khung được vẽ); mỗi xương một đoạn đầu cha → đầu con (bên trái xanh,
//! phải đỏ, giữa đen), sàn y = 0 kẻ xám. Toạ độ in 1 chữ số thập phân ⇒ 53 xương × 8 khung cỡ vài chục KB.
//! Khung ngoài clip bị bỏ; điểm không hữu hạn → đoạn đó bỏ qua (không ghi "NaN" vào XML).

use crate::kieu::{Ben, BoKhung, ChuyenDong, M4, SAN, V3};
use std::fmt::Write;
use xuong_dong::xoay_tg::the_gioi_d;

/// Cạnh ô vẽ mỗi khung (px).
const O: f64 = 220.0;
/// Lề trong ô (px).
const LE: f64 = 12.0;

/// `n` chỉ số khung trải đều trên clip `so_khung` khung (gồm khung đầu; bỏ trùng). Clip rỗng → rỗng.
pub fn khung_deu(so_khung: usize, n: usize) -> Vec<usize> {
    if so_khung == 0 || n == 0 {
        return Vec::new();
    }
    let mut ra: Vec<usize> = (0..n).map(|i| i * so_khung / n).collect();
    ra.dedup();
    ra
}

/// Thoát ký tự đặc biệt XML.
pub fn thoat_xml(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '&' => "&amp;".to_string(),
            '<' => "&lt;".to_string(),
            '>' => "&gt;".to_string(),
            '"' => "&quot;".to_string(),
            '\'' => "&apos;".to_string(),
            c if (c as u32) < 0x20 && c != '\n' && c != '\t' => " ".to_string(),
            c => c.to_string(),
        })
        .collect()
}

fn mau(k: &BoKhung, i: usize) -> &'static str {
    match k.vrm_cua(i).and_then(|t| t.ben()) {
        Some(Ben::Trai) => "#1f6fd1",
        Some(Ben::Phai) => "#d13a1f",
        None => "#222",
    }
}

/// SVG (chuỗi) vẽ các khung `ds_khung` của `cd` nhìn ngang, kèm `tieu_de`.
pub fn ve_nguoi_que(k: &BoKhung, cd: &ChuyenDong, ds_khung: &[usize], tieu_de: &str) -> String {
    let n_ok = cd.so_xuong == k.so_xuong() && cd.xoay.len() >= cd.so_khung * cd.so_xuong;
    let khung: Vec<usize> = if n_ok { ds_khung.iter().copied().filter(|&f| f < cd.so_khung).collect() } else { vec![] };
    let tg: Vec<Vec<M4>> = khung.iter().map(|&f| the_gioi_d(k, cd, f)).collect();
    let diem = |w: &[M4], i: usize| -> V3 { w[i].w_axis.truncate() };
    let (mut lo, mut hi) = (glam::DVec2::splat(f64::INFINITY), glam::DVec2::splat(f64::NEG_INFINITY));
    for w in &tg {
        for i in 0..w.len() {
            let p = diem(w, i);
            if p.is_finite() {
                lo = lo.min(glam::DVec2::new(p.z, p.y));
                hi = hi.max(glam::DVec2::new(p.z, p.y));
            }
        }
    }
    lo.y = lo.y.min(SAN);
    let co = (hi - lo).max_element();
    let ti = if co.is_finite() && co > 1e-9 { (O - 2.0 * LE) / co } else { 1.0 };
    let (rong, cao) = (O * khung.len().max(1) as f64, O + 28.0);
    let mut s = String::new();
    let _ = write!(
        s,
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{rong:.0}\" height=\"{cao:.0}\" viewBox=\"0 0 {rong:.0} {cao:.0}\">\n<rect width=\"100%\" height=\"100%\" fill=\"#fff\"/>\n<text x=\"6\" y=\"18\" font-family=\"sans-serif\" font-size=\"14\">{}</text>\n",
        thoat_xml(tieu_de)
    );
    for (o, (w, &f)) in tg.iter().zip(&khung).enumerate() {
        let ox = o as f64 * O;
        let xy = |p: V3| (ox + LE + (p.z - lo.x) * ti, 28.0 + O - LE - (p.y - lo.y) * ti);
        let (sx0, sy) = xy(V3::new(0.0, SAN, lo.x));
        let _ = writeln!(s, "<g><line x1=\"{sx0:.1}\" y1=\"{sy:.1}\" x2=\"{:.1}\" y2=\"{sy:.1}\" stroke=\"#bbb\"/>", ox + O - LE);
        let _ = writeln!(s, "<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"sans-serif\" font-size=\"11\">f{f}</text>", ox + LE, 40.0);
        for i in 0..w.len() {
            let Some(c) = k.xuong[i].cha else { continue };
            let (a, b) = (diem(w, c), diem(w, i));
            if !(a.is_finite() && b.is_finite()) {
                continue;
            }
            let ((x1, y1), (x2, y2)) = (xy(a), xy(b));
            let _ = writeln!(s, "<line x1=\"{x1:.1}\" y1=\"{y1:.1}\" x2=\"{x2:.1}\" y2=\"{y2:.1}\" stroke=\"{}\" stroke-width=\"2\"/>", mau(k, i));
        }
        s.push_str("</g>\n");
    }
    s.push_str("</svg>\n");
    s
}
