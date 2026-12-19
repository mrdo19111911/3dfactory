//! Bảng Markdown cho `xuong-phu/SO_SANH_PHU.md` (DA-2.9): lưới cấu hình đã dò và bảng nền ↔ đề xuất.

use super::chay::DongDo;
use super::tong::{so_voi_nen, DanhGia, TongChiSo, CHI_TIEU};
use std::fmt::Write;
use xuong_phu::cau_hinh::CauHinhPhu;

/// Mô tả ngắn một cấu hình: `K 0.15 · R 2 · V 3 · nới 0`.
pub fn ten_cau_hinh(c: &CauHinhPhu) -> String {
    let r = if c.rong_ban_le == c.rong_cau { format!("{}", c.rong_ban_le) } else { format!("{}/{}", c.rong_ban_le, c.rong_cau) };
    let n = if c.noi.dai == c.noi.vanh { format!("{}", c.noi.dai) } else { format!("{}/{}", c.noi.dai, c.noi.vanh) };
    format!("K {} · R {r} · V {} · nới {n}", c.k_tran, c.so_vong)
}

/// Các ô số của một `TongChiSo` theo thứ tự cột của `bang_luoi`.
fn o_so(t: &TongChiSo) -> String {
    format!(
        "{:.4} | {} | {} | {} | {:+.2} | {} | {}/{} | {}/{} | {:.4} | {:.3} | {} | {} | {} | {:.0}",
        t.v_xau, t.lat, t.xuyen, t.nep, t.loi_max, t.gian2, t.o_p_dat, t.so_o, t.o_n_dat, t.so_o, t.v_than, t.lech_cat,
        t.lat_cua("goi_120"), t.lat_cua("vai_150"), t.so_xuong, t.ms_dung
    )
}

fn danh_gia_chu(d: &DanhGia) -> String {
    let te = if d.te_hon.is_empty() {
        "—".to_string()
    } else {
        d.te_hon.iter().map(|(t, p)| format!("{} +{p:.0}%", t.replace('|', "\\|"))).collect::<Vec<_>>().join(", ")
    };
    format!("{} | {te} | {}", d.tot_hon.len(), if d.dat { "ĐẠT" } else { "—" })
}

/// Bảng mọi cấu hình đã dò của một dáng, so với dòng nền `nen` (chỉ số trong `dong`). Dòng lỗi ghi lỗi.
pub fn bang_luoi(dong: &[DongDo], nen: usize) -> String {
    let mut s = String::from(
        "| # | cấu hình | V xấu | lật Σ | xuyên Σ | nếp Σ | lồi max | giãn>2 Σ | ô P | ô N | \\|V thân−1\\| | lệch cắt mm | lật gối120 | lật vai150 | xương | ms dựng | tốt hơn | tệ hơn > 5 % | tiêu chuẩn |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n",
    );
    let goc = dong.get(nen).and_then(|d| d.kq.as_ref().ok());
    for (i, d) in dong.iter().enumerate() {
        let dau = if i == nen { " **(nền)**" } else { "" };
        match (&d.kq, goc) {
            (Ok(t), Some(g)) => {
                let _ = writeln!(s, "| {i} | {}{dau} | {} | {} |", ten_cau_hinh(&d.ch), o_so(t), danh_gia_chu(&so_voi_nen(g, t)));
            }
            (Ok(t), None) => {
                let _ = writeln!(s, "| {i} | {}{dau} | {} | — | — | — |", ten_cau_hinh(&d.ch), o_so(t));
            }
            (Err(e), _) => {
                let _ = writeln!(s, "| {i} | {} | lỗi: {e} |", ten_cau_hinh(&d.ch));
            }
        }
    }
    s
}

/// Số nguyên in không phần lẻ, còn lại 4 chữ số lẻ.
fn so(x: f64) -> String {
    if x.fract() == 0.0 && x.abs() < 1e9 { format!("{x:.0}") } else { format!("{x:.4}") }
}

/// Bảng chỉ tiêu × cột: mỗi cột (tên, nền, đề xuất) → "nền → đề xuất (±%)", cuối bảng là đánh giá của cột.
pub fn bang_so_sanh(cot: &[(&str, &TongChiSo, &TongChiSo)]) -> String {
    let mut s = String::from("| chỉ tiêu |");
    cot.iter().for_each(|(t, _, _)| s += &format!(" {t}: nền → đề xuất |"));
    s += "\n|---|";
    cot.iter().for_each(|_| s += "---|");
    s += "\n";
    for c in &CHI_TIEU {
        s += &format!("| {} |", c.ten.replace('|', "\\|"));
        for (_, n, m) in cot {
            let (a, b) = ((c.lay)(n), (c.lay)(m));
            let r = super::tong::doi_xau(a, b, c.lon_tot) * 100.0;
            let r = match r {
                r if !r.is_finite() => format!("{r}"),
                r if r < -1e-4 => format!("tốt hơn {:.1} %", -r),
                r if r > 1e-4 => format!("tệ hơn {r:.1} %"),
                _ => "như nền".into(),
            };
            s += &format!(" {} → {} ({r}) |", so(a), so(b));
        }
        s += "\n";
    }
    for (ten, f) in [("số xương", (|t: &TongChiSo| t.so_xuong as f64) as fn(&TongChiSo) -> f64),
                     ("ô N đạt", |t| t.o_n_dat as f64), ("lật gối 120", |t| t.lat_cua("goi_120") as f64),
                     ("lật vai 150", |t| t.lat_cua("vai_150") as f64)] {
        s += &format!("| {ten} (thông tin) |");
        cot.iter().for_each(|(_, n, m)| s += &format!(" {} → {} |", f(n), f(m)));
        s += "\n";
    }
    s += "| **tiêu chuẩn** |";
    for (_, n, m) in cot {
        s += &format!(" {} |", danh_gia_chu(&so_voi_nen(n, m)).replace(" | ", " · "));
    }
    s + "\n"
}
