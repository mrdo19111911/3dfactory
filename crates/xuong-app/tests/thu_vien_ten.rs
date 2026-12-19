//! Thư viện mẫu — ca biên về tên tệp (biên bản GD-5.1): tên thiết bị Windows, tên quá dài, đuôi `.JSON` hoa,
//! tên không phải UTF-8, tệp bị khoá (bỏ nhanh + nhật ký). Chỉ ghi vào thư mục tạm hệ thống; tự xoá khi xong.
use std::path::PathBuf;
use std::time::Instant;
use xuong_app::kieu::DuAn;
use xuong_app::loi::NhatKy;
use xuong_app::thu_vien::{self, ten_tep, TOI_DA_TEN_TEP};

struct ThuMucTam(PathBuf);

impl ThuMucTam {
    fn moi(ten: &str) -> Self {
        let p = std::env::temp_dir().join(format!("xuong_tv_ten_{ten}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        ThuMucTam(p)
    }
}

impl Drop for ThuMucTam {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn du_an(k: usize) -> DuAn {
    let mut d = DuAn::default();
    d.toc = Some(format!("toc_{k}"));
    d
}

#[test]
fn ten_tep_tranh_ten_thiet_bi_va_cat_ngan() {
    for t in ["CON", "nul", "aux", "com1", "LPT1", "prn", "Com9", " lpt3 "] {
        let s = ten_tep(t);
        assert_eq!(s, format!("{}_mau", t.trim().to_ascii_lowercase()), "{t}");
    }
    assert_eq!(ten_tep("con."), "con_");
    assert_eq!(ten_tep("console"), "console");
    assert_eq!(ten_tep(""), "mau");
    assert_eq!(ten_tep(&"a".repeat(300)).len(), TOI_DA_TEN_TEP);
    // ký tự nhiều byte: cắt theo ký tự, không theo byte
    let s = ten_tep(&"日".repeat(250));
    assert_eq!(s.chars().count(), TOI_DA_TEN_TEP);
    assert!(s.is_ascii());
}

#[test]
fn luu_mau_ten_thiet_bi_va_ten_dai_ra_tep_doc_lai_duoc() {
    let tm = ThuMucTam::moi("thietbi");
    let dai = "a".repeat(300);
    let ten = ["CON", "nul", "aux", "com1", "LPT1", "prn", &dai, "Tóc ★ 日本語".repeat(40).as_str()].map(str::to_owned);
    for t in &ten {
        let m = thu_vien::luu_mau(&tm.0, "toc", t, &du_an(1)).unwrap_or_else(|e| panic!("{t:.12}: {e}"));
        assert!(m.duong.is_file(), "{:?}", m.duong);
        assert_eq!(m.ten, *t, "tên hiển thị giữ nguyên");
        assert!(m.duong.file_name().unwrap().len() <= TOI_DA_TEN_TEP + ".json".len());
    }
    let (mau, loi) = thu_vien::quet(&tm.0);
    assert!(loi.is_empty(), "{loi:?}");
    assert_eq!(mau.len(), ten.len());
    assert!(mau.iter().any(|m| m.id == "toc/con_mau" && m.ten == "CON"));
    // không lưu được (gốc là tệp) → lỗi nêu tên mẫu, dễ hiểu
    std::fs::write(tm.0.join("la_tep"), "x").unwrap();
    let e = thu_vien::luu_mau(&tm.0.join("la_tep"), "toc", "A", &du_an(1)).unwrap_err().to_string();
    assert!(e.contains("la_tep"), "{e}");
}

#[test]
fn duoi_hoa_duoc_nhan_kem_anh() {
    let tm = ThuMucTam::moi("hoa");
    let tot = thu_vien::luu_mau(&tm.0, "toc", "goc", &du_an(1)).unwrap();
    let chu = std::fs::read(&tot.duong).unwrap();
    std::fs::write(tm.0.join("toc").join("HOA.JSON"), &chu).unwrap();
    std::fs::write(tm.0.join("toc").join("HOA.PNG"), b"png").unwrap();
    std::fs::write(tm.0.join("toc").join("Vua.Json"), &chu).unwrap();
    let (mau, loi) = thu_vien::quet(&tm.0);
    assert!(loi.is_empty(), "{loi:?}");
    let hoa = mau.iter().find(|m| m.id == "toc/HOA").expect("HOA.JSON phải được nhận");
    assert_eq!(hoa.anh.as_ref().and_then(|p| p.file_name()).and_then(|t| t.to_str()), Some("HOA.PNG"));
    assert!(hoa.duong.ends_with("HOA.JSON"));
    assert!(mau.iter().any(|m| m.id == "toc/Vua"));
    assert_eq!(mau.len(), 3);
}

#[cfg(windows)]
#[test]
fn ten_khong_phai_utf8_bi_bo_va_ghi_nhat_ky() {
    use std::os::windows::ffi::OsStringExt;
    let tm = ThuMucTam::moi("utf8");
    let tot = thu_vien::luu_mau(&tm.0, "mat", "tot", &du_an(1)).unwrap();
    // "a<surrogate lẻ>.json": tên hợp lệ trên NTFS nhưng không phải UTF-8
    let mut w: Vec<u16> = vec![b'a' as u16, 0xD800];
    w.extend(".json".encode_utf16());
    let ten = std::ffi::OsString::from_wide(&w);
    std::fs::copy(&tot.duong, tm.0.join("mat").join(&ten)).unwrap();
    let mut nk = NhatKy::moi(Some(tm.0.join("xuong.log")));
    let mau = thu_vien::quet_ghi(&tm.0, &mut nk);
    assert_eq!(mau.len(), 1);
    assert_eq!(nk.so_loi(), 1, "{:?}", nk.xem());
    let log = std::fs::read_to_string(tm.0.join("xuong.log")).unwrap();
    assert!(log.contains("UTF-8"), "{log}");
}

#[cfg(windows)]
#[test]
fn tep_bi_khoa_bo_nhanh_va_ghi_nhat_ky() {
    use std::os::windows::fs::OpenOptionsExt;
    let tm = ThuMucTam::moi("khoa");
    let ds: Vec<_> = (0..10).map(|k| thu_vien::luu_mau(&tm.0, "than", &format!("m{k}"), &du_an(k)).unwrap()).collect();
    let khoa = std::fs::OpenOptions::new().read(true).write(true).share_mode(0).open(&ds[3].duong).unwrap();
    let mut nk = NhatKy::moi(Some(tm.0.join("xuong.log")));
    let t = Instant::now();
    let mau = thu_vien::quet_ghi(&tm.0, &mut nk);
    let ms = t.elapsed().as_secs_f64() * 1e3;
    println!("SO_DO 1 tệp khoá / 10 mẫu: {ms:.2} ms");
    assert_eq!((mau.len(), nk.so_loi()), (9, 1));
    let log = std::fs::read_to_string(tm.0.join("xuong.log")).unwrap();
    assert!(log.contains("m3.json") && log.contains("khoá"), "{log}");
    if !cfg!(debug_assertions) {
        assert!(ms <= 50.0, "quét có tệp khoá {ms:.2} ms > 50 ms");
    }
    drop(khoa);
    assert_eq!(thu_vien::quet(&tm.0).0.len(), 10);
}
