//! Mục TỒN ngoài lời (test `#[ignore]` chặt hơn lời MAT), không tính vào cổng.

use crate::cong_mat::SoDo;
use crate::cong_mat_chay::{chay_crate_ignored, tach_test, KqTest};

/// Một mục TỒN ngoài lời: test `#[ignore]` chặt hơn lời MAT; chạy riêng, KHÔNG tính vào cổng.
#[derive(Clone, Copy, Debug)]
pub struct Ton {
    pub muc: &'static str,
    pub goi: &'static str,
    pub file: &'static str,
    /// Tên test (bộ lọc của cargo, khớp chuỗi con).
    pub ten: &'static str,
}

/// Bảng TỒN. Không có `ham_chan_doan`/`ham_nhap_do`.
pub fn bang_ton() -> Vec<Ton> {
    let t = |muc, file, ten| Ton { muc, goi: "xuong-mat-vung", file, ten };
    vec![
        t("MAT-5.2", "mat_that", "khe_nham_theo_nhin"),
        t("MAT-5.2", "mi_xuyen_that", "mi_ngau_nhien_co_nghia"),
        t("MAT-5.2", "mi_xuyen_that", "mi_khong_xuyen_w_nho"),
    ]
}

/// Kết quả một mục TỒN. `trang`: "xanh" / "đỏ" / "chưa có test" / "lỗi: ...".
#[derive(Clone, Debug, PartialEq)]
pub struct KqTon {
    pub muc: &'static str,
    pub test: String,
    pub trang: String,
    pub so_do: Vec<SoDo>,
}

/// Kết luận một mục TỒN từ các test đã tách (`loi` = cả crate hỏng). Không tìm thấy test → "chưa có test".
pub fn ket_luan_ton(t: &Ton, kq: &[KqTest], loi: Option<&str>) -> KqTon {
    let test = format!("{}::{}::{}", t.goi, t.file, t.ten);
    let cua: Vec<&KqTest> = kq.iter().filter(|k| k.file == t.file && k.ten.ends_with(t.ten)).collect();
    let trang = if let Some(l) = loi {
        format!("lỗi: {l}")
    } else if cua.is_empty() {
        "chưa có test".to_string()
    } else if cua.iter().all(|k| k.xanh == Some(true)) {
        "xanh".to_string()
    } else {
        "đỏ".to_string()
    };
    KqTon { muc: t.muc, test, trang, so_do: cua.iter().flat_map(|k| k.so_do.iter().cloned()).collect() }
}

/// Chạy gộp theo crate các test `#[ignore]` của bảng TỒN (một lệnh cargo mỗi crate).
pub fn chay_ton(ts: &[Ton], release: bool) -> Vec<KqTon> {
    let mut kq_goi: Vec<(&str, Vec<KqTest>, Option<String>)> = Vec::new();
    for t in ts {
        if kq_goi.iter().any(|k| k.0 == t.goi) {
            continue;
        }
        let cua: Vec<&Ton> = ts.iter().filter(|x| x.goi == t.goi).collect();
        let mut files: Vec<&str> = cua.iter().map(|x| x.file).collect();
        files.sort_unstable();
        files.dedup();
        let loc: Vec<&str> = cua.iter().map(|x| x.ten).collect();
        eprintln!("... cargo test -p {} --ignored (TỒN, {} file test)", t.goi, files.len());
        kq_goi.push(match chay_crate_ignored(t.goi, &files, &loc, release) {
            Err(e) => (t.goi, Vec::new(), Some(e)),
            Ok((out, _)) if out.contains("could not compile") => (t.goi, Vec::new(), Some("KHÔNG BIÊN DỊCH được".into())),
            Ok((out, _)) => (t.goi, tach_test(&out), None),
        });
    }
    ts.iter()
        .filter_map(|t| kq_goi.iter().find(|k| k.0 == t.goi).map(|(_, kq, loi)| ket_luan_ton(t, kq, loi.as_deref())))
        .collect()
}

/// Khối in "TỒN ngoài lời" (không tính cổng).
pub fn in_ton(ks: &[KqTon]) -> String {
    let mut s = String::from("\nTỒN ngoài lời (không tính cổng)\n");
    for k in ks {
        let so: Vec<String> = k.so_do.iter().map(|d| format!("{}={}{}", d.khoa, d.so, if d.don_vi.is_empty() { String::new() } else { format!(" {}", d.don_vi) })).collect();
        s += &format!("  {:<8} {:<8} {}  [{}]\n", k.muc, k.trang, k.test, so.join("; "));
    }
    s
}
