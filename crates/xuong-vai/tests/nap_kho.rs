//! Test VAI-2.1: đọc `_ket_qua.json` (giả + thật) và `KhoThuMuc::nap` với `DocGlb` giả dựa trên `KhoGia`.

use std::path::{Path, PathBuf};
use xuong_vai::gia::KhoGia;
use xuong_vai::kieu::{BoDo, DocGlb, KhoDo, LoaiManh, LopDo};
use xuong_vai::kieu::MucKho;
use xuong_vai::nap_kho::{doc_ket_qua, doc_ket_qua_dem, muc_loai_tru, trong_bo_di, KhoThuMuc};
use xuong_vai::tu_khoa_manh::bo_loai_tru;

/// Kho thật `quan_ao/_ket_qua.json` có 27 bộ; 4 bộ thuộc diện LOẠI CỨNG (huyen__harley_ao_vay,
/// huyen2_harley_vay_moi__…, huyen2_suon_xam_sua__…, japanese_school_uniform__…) bị lọc khi nạp.
/// Mọi phép chấm trên kho thật dùng N = 27 − 4 = 23 bộ còn lại (gồm 3 bộ có "girl" đã được người dùng duyệt
/// là người lớn — KHÔNG thuộc diện loại).
const SO_BO_THAT_GOC: usize = 27;
const SO_BO_LOAI_THAT: usize = 4;
/// 2026-12-14: bộ `bo_do_mai` người dùng bỏ 18/11 (file đã chuyển sang `_bo_di`), nay `ok = false` trong `_ket_qua.json`
/// → trình nạp bỏ qua thêm đúng 1 bộ: N = 27 − 4 − 1 = 22.
const SO_BO_TAT_THAT: usize = 1;
const N_BO_THAT_DUNG: usize = SO_BO_THAT_GOC - SO_BO_LOAI_THAT - SO_BO_TAT_THAT;
const SO_BO_GIRL_DA_DUYET: usize = 3;

const JSON_GIA: &str = r#"{
  "so_bo": 4,
  "bo": [
    {"bo": "ao", "file": "a__ao.glb", "ok": true, "nguon": "E:/x/a.glb",
     "manh": ["Ao|Vai", "Quan|Vai2"], "tri": 1024, "bbox": [[0,0,0],[1,1,1]], "MB": 1.5},
    {"bo": "cu", "file": "_bo_di/b__cu.glb", "ok": true, "manh": ["X|Y"], "tri": 5},
    {"bo": "hong", "file": "c__hong.glb", "ok": false, "manh": [], "tri": 0},
    {"bo": "vay", "file": "d__vay.glb", "manh": ["Vay|Vai"], "tri": 1024, "ghi_chu": "khác"}
  ]
}"#;

#[test]
fn doc_json_gia_dung_so_muc_va_truong() {
    let m = doc_ket_qua(JSON_GIA).unwrap();
    assert_eq!(m.iter().map(|x| x.ten.as_str()).collect::<Vec<_>>(), ["ao", "vay"]);
    assert_eq!(m[0].file, "a__ao.glb");
    assert_eq!(m[0].nguon, "E:/x/a.glb");
    assert_eq!(m[0].manh, ["Ao|Vai", "Quan|Vai2"]);
    assert_eq!(m[0].so_tam, 1024);
    assert_eq!(m[1].nguon, "", "thiếu `nguon` → chuỗi rỗng");
    assert_eq!(m[1].manh.len(), 1);
    // Lặp lại: hai lần đọc cho kết quả y hệt.
    assert_eq!(m, doc_ket_qua(JSON_GIA).unwrap());
}

#[test]
fn json_hong_hoac_thieu_truong_tra_loi() {
    let hong = [
        "",
        "{",
        "[]",
        r#"{"bo": 3}"#,
        r#"{"bo": [1]}"#,
        r#"{"bo": [{"file": "a.glb", "manh": [], "tri": 1}]}"#,
        r#"{"bo": [{"bo": "a", "manh": [], "tri": 1}]}"#,
        r#"{"bo": [{"bo": "a", "file": "a.glb", "tri": 1}]}"#,
        r#"{"bo": [{"bo": "a", "file": "a.glb", "manh": [1], "tri": 1}]}"#,
        r#"{"bo": [{"bo": "a", "file": "a.glb", "manh": []}]}"#,
        r#"{"bo": [{"bo": "a", "file": "a.glb", "manh": [], "tri": -1}]}"#,
        r#"{"bo": [{"bo": "a", "file": "a.glb", "manh": [], "tri": 1.5}]}"#,
        r#"{"bo": [{"bo": "a", "file": "a.glb", "manh": [], "tri": 99999999999}]}"#,
        r#"{"bo": [{"bo": "a", "file": "a.glb", "manh": [], "tri": 1, "ok": "co"}]}"#,
        r#"{"bo": [{"bo": "a", "file": "a.glb", "manh": [], "tri": 1},
                   {"bo": "a", "file": "b.glb", "manh": [], "tri": 1}]}"#,
    ];
    for s in hong {
        assert!(doc_ket_qua(s).is_err(), "phải lỗi: {s}");
    }
    assert_eq!(doc_ket_qua(r#"{"bo": []}"#).unwrap(), vec![]);
}

#[test]
fn nhan_bo_di_ca_hai_kieu_gach() {
    assert!(trong_bo_di("_bo_di/a.glb"));
    assert!(trong_bo_di(r"x\_bo_di\a.glb"));
    assert!(!trong_bo_di("a_bo_di.glb"));
}

/// DocGlb giả: tên file "x__<ten_bo_gia>.glb" → bộ tương ứng của `KhoGia` (loại/lớp đặt lệch để kiểm reset).
struct DocGia;

impl DocGlb for DocGia {
    fn doc(&self, duong: &Path) -> Result<BoDo, String> {
        let ten = duong.file_stem().and_then(|s| s.to_str()).and_then(|s| s.split("__").nth(1)).unwrap_or("");
        let mut bo = KhoGia.nap(ten)?;
        for m in &mut bo.manh {
            m.loai = LoaiManh::Cung;
            m.lop = LopDo::PhuKien;
        }
        Ok(bo)
    }
}

#[test]
fn nap_qua_doc_glb_gia_kiem_khop() {
    let json = r#"{"bo": [
      {"bo": "ao", "file": "x__bo_ao_tru.glb", "manh": ["ao_tru|m"], "tri": 1024},
      {"bo": "sai_manh", "file": "x__bo_vay_non.glb", "manh": ["a|b", "c|d"], "tri": 1024},
      {"bo": "sai_tam", "file": "x__bo_vay_non.glb", "manh": ["a|b"], "tri": 1000}
    ]}"#;
    let kho = KhoThuMuc { goc: PathBuf::from("goc_gia"), muc: doc_ket_qua(json).unwrap(), doc: Box::new(DocGia), so_bo_loai: 0 };
    assert_eq!(kho.liet_ke(), ["ao", "sai_manh", "sai_tam"]);
    let bo = kho.nap("ao").unwrap();
    assert_eq!(bo.ten, "ao");
    assert_eq!(bo.nguon, Path::new("goc_gia").join("x__bo_ao_tru.glb").display().to_string());
    assert_eq!((bo.manh[0].loai, bo.manh[0].lop), (LoaiManh::default(), LopDo::default()));
    assert!(kho.nap("sai_manh").is_err());
    assert!(kho.nap("sai_tam").is_err());
    assert!(kho.nap("khong_co").is_err());
}

/// DocGlb không dùng tới (test file thật chỉ đọc json).
struct KhongDoc;

impl DocGlb for KhongDoc {
    fn doc(&self, duong: &Path) -> Result<BoDo, String> {
        Err(format!("chưa có bộ đọc GLB: {}", duong.display()))
    }
}

#[test]
fn doc_file_that_quan_ao() {
    let goc = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../quan_ao");
    if !goc.join("_ket_qua.json").is_file() {
        assert!(std::env::var("XUONG_CHO_THIEU_THAN_A").is_ok_and(|v| v == "1"), "THIẾU DỮ LIỆU: không có {}", goc.join("_ket_qua.json").display());
        eprintln!("bỏ qua: không có {}", goc.join("_ket_qua.json").display());
        return;
    }
    let kho = KhoThuMuc::mo(&goc, Box::new(KhongDoc)).unwrap();
    let so_manh: usize = kho.muc.iter().map(|m| m.manh.len()).sum();
    let so_tam: u64 = kho.muc.iter().map(|m| u64::from(m.so_tam)).sum();
    let thieu = kho.file_thieu();
    println!("kho thật: {} bộ, {} mảnh, {} tam giác", kho.muc.len(), so_manh, so_tam);
    println!("GLB thiếu ({}): {:?}", thieu.len(), thieu.iter().map(|m| &m.file).collect::<Vec<_>>());
    println!("loại cứng: {} bộ; dùng N = {}", kho.so_bo_loai, kho.muc.len());
    assert_eq!(kho.so_bo_loai as usize, SO_BO_LOAI_THAT);
    assert_eq!(kho.muc.len(), N_BO_THAT_DUNG);
    assert!(kho.muc.iter().all(|m| !muc_loai_tru(m)), "bộ loại cứng lọt ra");
    // 3 bộ có "girl" (sci-fi-girl ×2, topless_sexy_girl_with_heels) người dùng đã duyệt là người lớn → phải có mặt.
    let girl = kho.muc.iter().filter(|m| format!("{}{}{}", m.ten, m.file, m.nguon).to_lowercase().contains("girl")).count();
    assert_eq!(girl, SO_BO_GIRL_DA_DUYET);
    assert!(kho.muc.iter().all(|m| !m.manh.is_empty() && m.so_tam > 0));
    assert_eq!(kho.liet_ke(), KhoThuMuc::mo(&goc, Box::new(KhongDoc)).unwrap().liet_ke());
}

#[test]
fn khong_bo_loai_tru_nao_lot_ra() {
    let json = r#"{"bo": [
      {"bo": "a", "file": "x__bo_ao_tru.glb", "manh": ["m"], "tri": 1024},
      {"bo": "b", "file": "huyen__b.glb", "manh": ["m"], "tri": 1},
      {"bo": "c", "file": "huyen2_x__c.glb", "manh": ["m"], "tri": 1},
      {"bo": "d", "file": "japanese_school_uniform__d.glb", "manh": ["m"], "tri": 1},
      {"bo": "e", "file": "e.glb", "nguon": "D:/Downloads/Huyen.glb", "manh": ["m"], "tri": 1},
      {"bo": "hoc_sinh_f", "file": "f.glb", "manh": ["m"], "tri": 1},
      {"bo": "g", "file": "chuyen__g.glb", "manh": ["m"], "tri": 1},
      {"bo": "h", "file": "sci_fi_girl__h.glb", "nguon": "D:/x/sci-fi-girl.glb", "manh": ["m"], "tri": 1}
    ]}"#;
    let (m, so) = doc_ket_qua_dem(json).unwrap();
    assert_eq!(m.iter().map(|x| x.ten.as_str()).collect::<Vec<_>>(), ["a", "g", "h"], "bộ 'girl' đã duyệt không bị loại");
    assert_eq!(so, 5);
    assert!(m.iter().all(|x| !bo_loai_tru(&x.ten) && !bo_loai_tru(&x.file) && !bo_loai_tru(&x.nguon)));
    // Kho dựng tay có lẫn mục loại cứng: liet_ke không trả, nap từ chối.
    let mut muc = m.clone();
    muc.push(MucKho { ten: "lot".into(), file: "huyen__lot.glb".into(), manh: vec!["m".into()], so_tam: 1, ..Default::default() });
    let kho = KhoThuMuc { goc: PathBuf::from("goc_gia"), muc, doc: Box::new(DocGia), so_bo_loai: so };
    assert_eq!(kho.liet_ke(), ["a", "g", "h"]);
    assert!(kho.nap("lot").is_err());
}
