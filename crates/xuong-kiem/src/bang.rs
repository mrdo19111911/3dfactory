//! KIEM-1.9 — in bảng kết quả cổng, xuất JSON, tính mã thoát.
//! Bảng căn cột theo số ký tự (không theo byte) để chữ có dấu thẳng hàng.

use crate::kieu::{KetQuaCong, TrangThai};

/// Chữ in cho một trạng thái.
pub fn chu_trang_thai(t: TrangThai) -> &'static str {
    match t {
        TrangThai::Dat => "ĐẠT",
        TrangThai::Truot => "TRƯỢT",
        TrangThai::BoQua => "BỎ QUA",
        TrangThai::LoiChay => "LỖI CHẠY",
    }
}

/// Đệm phải chuỗi tới `rong` ký tự.
fn dem(s: &str, rong: usize) -> String {
    let n = s.chars().count();
    format!("{s}{}", " ".repeat(rong.saturating_sub(n)))
}

/// KIEM-1.9 (KIEM-4.2): bảng chữ, cột ID (kèm `[ten]` nếu có) | miền | đo | ngưỡng | kết quả | giây, chữ kết quả
/// `ĐẠT` / `TRƯỢT` / `BỎ QUA` / `LỖI CHẠY`; dòng cuối tổng `n ĐẠT, n TRƯỢT, …`.
/// Sau bảng: ghi chú của cổng không đạt (nếu có).
pub fn in_bang(ket_qua: &[KetQuaCong]) -> String {
    let tieu_de = ["ID", "miền", "đo", "ngưỡng", "kết quả", "giây"];
    let hang: Vec<[String; 6]> = ket_qua
        .iter()
        .map(|k| {
            [
                if k.ten.is_empty() { k.id.clone() } else { format!("{} [{}]", k.id, k.ten) },
                k.mien.clone(),
                k.do_duoc.map_or_else(|| "-".into(), |x| format!("{x}")),
                k.nguong.clone(),
                chu_trang_thai(k.trang_thai).into(),
                format!("{:.2}", k.giay),
            ]
        })
        .collect();
    let mut rong = tieu_de.map(|t| t.chars().count());
    for h in &hang {
        for (r, o) in rong.iter_mut().zip(h) {
            *r = (*r).max(o.chars().count());
        }
    }
    let dong = |o: &[String]| -> String {
        let s: Vec<String> = o.iter().zip(rong).map(|(x, r)| dem(x, r)).collect();
        format!("{}\n", s.join(" | ").trim_end())
    };
    let mut ra = dong(&tieu_de.map(String::from));
    ra.push_str(&format!("{}\n", rong.map(|r| "-".repeat(r)).join("-+-")));
    for h in &hang {
        ra.push_str(&dong(h));
    }
    let dem_tt = |t| ket_qua.iter().filter(|k| k.trang_thai == t).count();
    ra.push_str(&format!(
        "Tổng {} cổng: {} ĐẠT, {} TRƯỢT, {} BỎ QUA, {} LỖI CHẠY\n",
        ket_qua.len(),
        dem_tt(TrangThai::Dat),
        dem_tt(TrangThai::Truot),
        dem_tt(TrangThai::BoQua),
        dem_tt(TrangThai::LoiChay)
    ));
    if ket_qua.is_empty() {
        ra.push_str("CẢNH BÁO: 0 cổng được chạy (bộ lọc --mien/--muc không khớp hoặc kiem/cong trống) → không tính là đạt\n");
    }
    for k in ket_qua.iter().filter(|k| !k.ghi_chu.is_empty() && k.trang_thai != TrangThai::Dat) {
        let ten = if k.ten.is_empty() { k.id.clone() } else { format!("{} [{}]", k.id, k.ten) };
        ra.push_str(&format!("  {} [{}]: {}\n", ten, chu_trang_thai(k.trang_thai), k.ghi_chu));
    }
    ra
}

/// KIEM-1.9: mảng JSON các `KetQuaCong` (`serde_json`, trạng thái dạng `"dat"|"truot"|"bo_qua"|"loi_chay"`).
/// Số không hữu hạn → `null` (serde_json tự làm).
pub fn json(ket_qua: &[KetQuaCong]) -> String {
    serde_json::to_string_pretty(ket_qua).unwrap_or_else(|_| "[]".to_string())
}

/// KIEM-1.9: 0 khi mọi cổng Dat/BoQua; 1 khi có Truot hoặc LoiChay, hoặc khi danh sách rỗng
/// (không cho "đạt rỗng"). (Mã 2 dành cho "chưa làm"/tham số sai.)
pub fn ma_thoat(ket_qua: &[KetQuaCong]) -> i32 {
    let co_hong = ket_qua.iter().any(|k| matches!(k.trang_thai, TrangThai::Truot | TrangThai::LoiChay));
    i32::from(ket_qua.is_empty() || co_hong)
}

#[cfg(test)]
mod test {
    use super::*;

    fn kq(id: &str, t: TrangThai) -> KetQuaCong {
        KetQuaCong { id: id.into(), ten: String::new(), mien: "gia".into(), trang_thai: t, do_duoc: None, nguong: "mã thoát 0".into(), giay: 0.1, ghi_chu: "x".into(), ma_thoat: Some(0), stderr_cuoi: String::new(), stdout_cuoi: String::new(), tang: Default::default() }
    }

    #[test]
    fn bang_can_cot_va_ma_thoat() {
        let ds = vec![kq("A", TrangThai::Dat), kq("BBBB", TrangThai::LoiChay)];
        let b = in_bang(&ds);
        let dong: Vec<&str> = b.lines().collect();
        // Cột "kết quả" bắt đầu cùng vị trí ký tự ở tiêu đề và mọi hàng.
        let vt = |d: &str, s: &str| d.find(s).map(|i| d[..i].chars().count());
        assert_eq!(vt(dong[0], "kết quả"), vt(dong[2], "ĐẠT"));
        assert_eq!(vt(dong[2], "ĐẠT"), vt(dong[3], "LỖI CHẠY"));
        assert!(b.contains("Tổng 2 cổng: 1 ĐẠT, 0 TRƯỢT, 0 BỎ QUA, 1 LỖI CHẠY"));
        assert_eq!(ma_thoat(&ds), 1);
        assert_eq!(ma_thoat(&[kq("A", TrangThai::Dat), kq("B", TrangThai::BoQua)]), 0);
        assert_eq!(ma_thoat(&[]), 1);
        assert!(in_bang(&[]).contains("CẢNH BÁO: 0 cổng"));
        assert_eq!(json(&[]).trim(), "[]");
    }
}
