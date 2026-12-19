//! Cổng MAT-10.1, phần ủy quyền: các phép đo trên MẶT THẬT (Antonia) hiện chỉ nằm trong `tests/` của các crate MAT con,
//! không gọi được từ thư viện. Cổng chạy đúng các test đó bằng `cargo test` (mã thoát = đạt/trượt) và gom vào bảng.
//! Mỗi `YTest` = một ý của lời MAT-10.1. Nhóm `Ham`, `PhoiHop` mặc định TẮT (chờ tầng hàm / MAT-6.3 sửa xong); bật bằng
//! cờ `--bat ham,phoi_hop` của `do_mat`.

use crate::cong_mat::{ChiSo, SoDo};
use crate::cong_mat_chay::{chay_crate, chay_crate_ignored, tach_dau_ra, tach_test, KqFile, KqTest};

/// Nhóm bật/tắt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nhom {
    /// Luôn chạy (khi có `--chay-test`).
    Chinh,
    /// Phụ thuộc tầng hàm: jawOpen giãn, jawLeft xuyên, hàm–môi (đang có tác giả sửa).
    Ham,
    /// Phụ thuộc MAT-6.3 (hình sửa phối hợp: combo 20, giãn theo lưới w).
    PhoiHop,
}

impl Nhom {
    pub fn ten(self) -> &'static str {
        match self {
            Nhom::Chinh => "chinh",
            Nhom::Ham => "ham",
            Nhom::PhoiHop => "phoi_hop",
        }
    }
}

/// Một ý: chạy `cargo test -p <goi> --test <t>...` (hoặc `--lib` khi `test` rỗng).
#[derive(Clone, Copy, Debug)]
pub struct YTest {
    pub muc: &'static str,
    pub ten: &'static str,
    pub goi: &'static str,
    pub test: &'static [&'static str],
    pub nhom: Nhom,
}

const fn y(muc: &'static str, ten: &'static str, goi: &'static str, test: &'static [&'static str], nhom: Nhom) -> YTest {
    YTest { muc, ten, goi, test, nhom }
}

/// Bảng ý ủy quyền. Ngưỡng nằm trong chính test (lấy từ `bien_do.rs` / lời `04_mat.md`), không lặp ở đây.
pub fn bang_y_test() -> Vec<YTest> {
    use Nhom::*;
    vec![
        y("MAT-1.4", "đối xứng lưới nghỉ thật: >= 98 % đỉnh mặt có cặp lệch < 0,5 mm", "xuong-mat", &["doi_xung_that"], Chinh),
        y("MAT-7.1", "52/52 núm lái >= 1 mm; <= 1,5 ms/khung trên mặt thật", "xuong-mat-khop", &["tron_that"], Chinh),
        y("MAT-7.2", "biên độ sàn 52 núm, nướng <= 300 ms, game vs phim <= 0,05 mm", "xuong-mat-khop", &["nuong_that"], Chinh),
        y("MAT-5.2", "mí: xuyên THÊM > 0,1 mm = 0, khe blink <= 0,3 mm", "xuong-mat-vung", &["mi_xuyen_that"], Chinh),
        y("MAT-5.2", "mí/nhãn cầu: biên độ, rò <= 0,05 mm, đối xứng p95 <= 0,1 mm", "xuong-mat-vung", &["mat_that"], Chinh),
        y("MAT-5.6", "môi: xuyên THÊM > 0,1 mm = 0, khe Press <= 0,3 / Close <= 0,5 mm", "xuong-mat-vung", &["moi_that"], Chinh),
        y("MAT-5.1", "mày/mũi/má: biên độ, đối xứng p95 <= 0,1 mm, rò <= 0,05 mm", "xuong-mat-vung", &["vung_that"], Chinh),
        y("MAT-5.8", "lưỡi: ra >= 15 mm, khép hàm không xuyên răng", "xuong-mat-vung", &["luoi_that"], Chinh),
        y("MAT-6.1", "lệch L3: RMS <= 1,0 mm, max <= 3 mm, 24 núm", "xuong-mat-khop", &["khop_l3_that"], Chinh),
        y("MAT-6.2", "hình sửa vs L3: RMS <= 0,2 mm, max <= 0,8 mm", "xuong-mat-khop", &["sua_that"], Chinh),
        y("MAT-7.3", "luật chặn B1: môi–cằm lệch <= 0,05 mm", "xuong-mat-xuong", &["b1"], Chinh),
        y("MAT-8.1", "nhìn theo: hội tụ <= 5 mm", "xuong-mat-song", &["nhin_theo_that"], Chinh),
        y("MAT-8.3", "viseme PP khe <= 0,5 mm, không lật hơn jawOpen riêng", "xuong-mat-song", &["viseme_that"], Chinh),
        y("MAT-8.4", "đồng phát âm: 40 ms >= 70 % đỉnh, đạo hàm <= 25 /s", "xuong-mat-song", &["dong_phat_that"], Chinh),
        y("MAT-9.2", "độ nén cạnh: p95 <= 0,3 ms", "xuong-mat-nep", &["nen_canh_that"], Chinh),
        y("MAT-5.7", "hàm: jawOpen khe 22–30 mm, tâm quay, jawLeft/Right xuyên THÊM = 0", "xuong-mat-vung", &["ham_that"], Ham),
        y("MAT-5.7", "hàm–môi: jawOpen một mình không xuyên THÊM > 0,1 mm", "xuong-mat-vung", &["ham_moi_that"], Ham),
        y("MAT-6.3", "hàm một mình: cạnh giãn <= 2x ở w trung gian (jawOpen giãn)", "xuong-mat-vung", &["ham_gian_that"], Ham),
        y("MAT-6.3", "combo 20: xuyên THÊM > 0,1 mm = 0, giãn <= 2x theo lưới w", "xuong-mat-khop", &["phoi_that"], PhoiHop),
    ]
}

/// Kết luận một ý từ kết quả các file test của nó (`kq` = các file đã chạy của crate; `loi_chung` = lý do cả crate hỏng).
pub fn ket_luan_y(y: &YTest, kq: &[KqFile], loi_chung: Option<&str>) -> ChiSo {
    let ten_y = format!("{}::{}", y.goi, y.test.join("+"));
    let cua_y: Vec<&KqFile> = y.test.iter().filter_map(|t| kq.iter().find(|k| k.ten == *t)).collect();
    if cua_y.len() < y.test.len() {
        return match loi_chung {
            Some(l) => ChiSo::dat_truot(y.muc, y.ten, false, format!("{ten_y}: {l}")),
            None => ChiSo::chua_chay(y.muc, y.ten, &format!("{ten_y}: không thấy kết quả file test (không chạy)")),
        };
    }
    let (qua, hong): (u32, u32) = cua_y.iter().fold((0, 0), |a, k| (a.0 + k.qua, a.1 + k.hong));
    let ten_hong: Vec<&str> = cua_y.iter().flat_map(|k| k.ten_hong.iter().map(String::as_str)).collect();
    let so_do: Vec<SoDo> = cua_y.iter().flat_map(|k| k.so_do.iter().cloned()).collect();
    let sap = cua_y.iter().any(|k| !k.co_ket_qua);
    let (dat, ghi) = if sap {
        (false, format!("{ten_y}: binary không in `test result` (sập/hết giờ)"))
    } else if hong > 0 {
        (false, format!("{ten_y}: {qua} qua, {hong} hỏng: {}", ten_hong.join(", ")))
    } else if qua == 0 {
        return ChiSo::chua_chay(y.muc, y.ten, &format!("{ten_y}: 0 test chạy (toàn #[ignore]?)"));
    } else {
        (true, format!("{ten_y}: {qua} test qua, {} số đo DO", so_do.len()))
    };
    let mut c = ChiSo::dat_truot(y.muc, y.ten, dat, ghi);
    c.so_do = so_do;
    c
}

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

/// Chạy gộp theo crate: mỗi crate một lệnh `cargo test` (nhiều `--test`), trả ChiSo theo đúng thứ tự `ys`.
pub fn chay_nhom(ys: &[YTest], release: bool) -> Vec<ChiSo> {
    let mut goi: Vec<&str> = Vec::new();
    for y in ys {
        if !goi.contains(&y.goi) {
            goi.push(y.goi);
        }
    }
    let mut kq_goi: Vec<(&str, Vec<KqFile>, Option<String>)> = Vec::new();
    for g in goi {
        let mut tests: Vec<&str> = ys.iter().filter(|y| y.goi == g).flat_map(|y| y.test.iter().copied()).collect();
        tests.sort_unstable();
        tests.dedup();
        eprintln!("... cargo test -p {g} ({} file test)", tests.len());
        let (kq, loi) = match chay_crate(g, &tests, release) {
            Err(e) => (Vec::new(), Some(e)),
            Ok((out, ok)) => {
                let kq = tach_dau_ra(&out);
                let loi = if out.contains("could not compile") {
                    Some("KHÔNG BIÊN DỊCH được".to_string())
                } else if !ok && kq.is_empty() {
                    Some("cargo thoát lỗi, không chạy được test".to_string())
                } else {
                    None
                };
                (kq, loi)
            }
        };
        kq_goi.push((g, kq, loi));
    }
    ys.iter()
        .map(|y| {
            match kq_goi.iter().find(|k| k.0 == y.goi) {
                Some((_, kq, loi)) => ket_luan_y(y, kq, loi.as_deref()),
                None => ChiSo::chua_chay(y.muc, y.ten, "crate chưa được chạy"),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bang_khong_trung_va_du_nhom() {
        let b = bang_y_test();
        assert!(b.iter().any(|y| y.nhom == Nhom::Ham) && b.iter().any(|y| y.nhom == Nhom::PhoiHop));
        for (i, a) in b.iter().enumerate() {
            assert!(!a.test.is_empty() && a.goi.starts_with("xuong-mat"));
            assert!(b[i + 1..].iter().all(|c| !(c.goi == a.goi && c.test == a.test)), "trùng {}::{:?}", a.goi, a.test);
        }
    }

    fn kq(ten: &str, qua: u32, hong: u32) -> KqFile {
        KqFile { ten: ten.into(), qua, hong, co_ket_qua: true, so_do: vec![SoDo { khoa: "k".into(), so: 1.0, don_vi: "mm".into() }], ..Default::default() }
    }

    #[test]
    fn ket_luan_dat_truot_chua_chay() {
        let y = &bang_y_test()[0];
        let c = ket_luan_y(y, &[kq("doi_xung_that", 1, 0)], None);
        assert_eq!((c.trang_thai.clone(), c.so_do.len()), (crate::cong_mat::TrangThai::Dat, 1));
        assert_eq!(ket_luan_y(y, &[kq("doi_xung_that", 1, 1)], None).trang_thai, crate::cong_mat::TrangThai::Truot);
        assert_eq!(ket_luan_y(y, &[kq("doi_xung_that", 0, 0)], None).nhan(), "CHƯA CHẠY");
        assert_eq!(ket_luan_y(y, &[], None).nhan(), "CHƯA CHẠY");
        assert_eq!(ket_luan_y(y, &[], Some("KHÔNG BIÊN DỊCH được")).nhan(), "TRƯỢT");
    }

    #[test]
    fn ton_bang_va_ket_luan() {
        let b = bang_ton();
        assert_eq!(b.len(), 3);
        assert!(b.iter().all(|t| !t.ten.starts_with("ham_")));
        let k = |ten: &str, xanh| KqTest { file: "mi_xuyen_that".into(), ten: ten.into(), xanh, so_do: vec![SoDo { khoa: "w".into(), so: 0.2, don_vi: "mm".into() }] };
        let r = ket_luan_ton(&b[2], &[k("mi_khong_xuyen_w_nho", Some(true))], None);
        assert_eq!((r.trang.as_str(), r.so_do.len()), ("xanh", 1));
        assert_eq!(ket_luan_ton(&b[1], &[k("mi_ngau_nhien_co_nghia", Some(false))], None).trang, "đỏ");
        assert_eq!(ket_luan_ton(&b[0], &[], None).trang, "chưa có test");
        assert!(ket_luan_ton(&b[0], &[], Some("x")).trang.starts_with("lỗi"));
        assert!(in_ton(&[r]).contains("TỒN ngoài lời (không tính cổng)"));
    }
}
