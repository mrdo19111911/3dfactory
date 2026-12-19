//! Nạp đáp án bộ đo da `xuong/vang/da/do_*.npz` (19 file, DA-0.3) cho test lat / gian / nep.
//! Thiếu thư mục hoặc thiếu file → HỎNG rõ ràng (không bỏ qua). Nạp TỪNG file rồi bỏ (tiết kiệm bộ nhớ).
//! Khoá: `vao.dinh_nghi`, `vao.tam`, `vao.nhom.<g>.tam` (chỉ số tam giác của nhóm), `vao.<bien>.{ma_tran_da,
//! dinh_moi}`, `vao.<bien>.da.{con_tro,xuong,trong_so}`; đầu ra `ra.<bien>.nhom.<g>.*` (số vô hướng shape (1,)).
#![allow(dead_code)]

use std::path::PathBuf;

use xuong_kieu::kieu::*;
use xuong_vang::kieu::Vang;

/// Số file đáp án bộ đo phải có.
pub const SO_TEP: usize = 19;
/// Hai biến thể: `tat` (đã chốt, bắt buộc) và `bat` (TẠM, xương phụ đang sửa).
pub const BIEN: [&str; 2] = ["tat", "bat"];

pub struct Bien {
    pub ten: &'static str,
    pub da: Da,
    pub ma_tran: Vec<DMat4>,
    pub dinh_moi: Vec<DVec3>,
}

pub struct Nhom {
    pub ten: String,
    pub tam: Vec<[u32; 3]>,
}

pub struct Ca {
    pub ten: String,
    pub v: Vang,
    pub dinh_nghi: Vec<DVec3>,
    pub nhom: Vec<Nhom>,
    pub bien: Vec<Bien>,
}

/// Danh sách 19 file `do_*.npz` (sắp theo tên); thiếu → panic.
pub fn ds_tep() -> Vec<PathBuf> {
    let thu_muc = xuong_vang::nap::thu_muc_goc().join("da");
    let rd = std::fs::read_dir(&thu_muc).unwrap_or_else(|e| panic!("THIẾU thư mục đáp án {}: {e}", thu_muc.display()));
    let mut ds: Vec<PathBuf> = rd
        .filter_map(|x| x.ok().map(|x| x.path()))
        .filter(|p| {
            let t = p.file_name().and_then(|t| t.to_str()).unwrap_or("");
            t.starts_with("do_") && t.ends_with(".npz")
        })
        .collect();
    ds.sort();
    assert_eq!(ds.len(), SO_TEP, "cần {SO_TEP} file do_*.npz trong {}, có {}", thu_muc.display(), ds.len());
    ds
}

fn dvec3(a: Vec<f64>) -> Vec<DVec3> {
    a.chunks_exact(3).map(|c| DVec3::new(c[0], c[1], c[2])).collect()
}

fn u32s(v: &Vang, k: &str) -> Vec<u32> {
    v.i64(k).unwrap_or_else(|e| panic!("{k}: {e}")).into_iter().map(|x| x as u32).collect()
}

fn nap_bien(v: &Vang, ten: &'static str) -> Bien {
    let p = |k: &str| format!("vao.{ten}.{k}");
    let da = Da {
        con_tro: u32s(v, &p("da.con_tro")),
        xuong: u32s(v, &p("da.xuong")),
        trong_so: v.f32(&p("da.trong_so")).expect("da.trong_so"),
    };
    let m = v.f64(&p("ma_tran_da")).expect("ma_tran_da");
    let ma_tran = m.chunks_exact(16).map(|c| DMat4::from_cols_slice(c).transpose()).collect();
    Bien { ten, da, ma_tran, dinh_moi: dvec3(v.f64(&p("dinh_moi")).expect("dinh_moi")) }
}

/// Nạp một file đáp án.
pub fn nap_ca(p: &PathBuf) -> Ca {
    let v = Vang::mo(p).unwrap_or_else(|e| panic!("không nạp được {}: {e}", p.display()));
    let ten = p.file_stem().unwrap().to_string_lossy().into_owned();
    let tam_all: Vec<[u32; 3]> = u32s(&v, "vao.tam").chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
    let mut nhom = Vec::new();
    for k in v.khoa() {
        if let Some(g) = k.strip_prefix("vao.nhom.").and_then(|s| s.strip_suffix(".tam")) {
            let tam = u32s(&v, &k).iter().map(|&i| tam_all[i as usize]).collect();
            nhom.push(Nhom { ten: g.to_string(), tam });
        }
    }
    assert!(!nhom.is_empty(), "{ten}: không có nhóm đo");
    let dinh_nghi = dvec3(v.f64("vao.dinh_nghi").expect("vao.dinh_nghi"));
    let bien = BIEN.iter().map(|b| nap_bien(&v, b)).collect();
    Ca { ten, v, dinh_nghi, nhom, bien }
}

/// Chạy `f` trên từng file (nạp xong bỏ ngay).
pub fn moi_ca(mut f: impl FnMut(&Ca)) {
    for p in ds_tep() {
        let ca = nap_ca(&p);
        f(&ca);
    }
}

/// Khoá đầu ra `ra.<bien>.nhom.<g>.<ten>`.
pub fn khoa_ra(bien: &str, nhom: &str, ten: &str) -> String {
    format!("ra.{bien}.nhom.{nhom}.{ten}")
}

pub fn so_nguyen(v: &Vang, k: &str) -> i64 {
    v.i64(k).unwrap_or_else(|e| panic!("{k}: {e}"))[0]
}

pub fn so_thuc(v: &Vang, k: &str) -> f64 {
    v.f64(k).unwrap_or_else(|e| panic!("{k}: {e}"))[0]
}

pub fn mat_na(v: &Vang, k: &str) -> Vec<bool> {
    v.i64(k).unwrap_or_else(|e| panic!("{k}: {e}")).into_iter().map(|x| x != 0).collect()
}

/// Lệch tương đối |r − v| / max(|v|, 1e-30).
pub fn lech_td(r: f64, v: f64) -> f64 {
    (r - v).abs() / v.abs().max(1e-30)
}

/// Thống kê so một biến thể.
#[derive(Clone, Debug, Default)]
pub struct ThongKe {
    pub so_nhom: usize,
    pub so_o: usize,
    pub lech: Vec<String>,
    pub lech_max: f64,
}

impl ThongKe {
    /// Ghi một ô: `dat` = trùng/đạt ngưỡng; `do_lech` = độ lệch (để lấy max).
    pub fn o(&mut self, dat: bool, do_lech: f64, mo_ta: impl FnOnce() -> String) {
        self.so_o += 1;
        self.lech_max = self.lech_max.max(do_lech);
        if !dat {
            self.lech.push(mo_ta());
        }
    }

    pub fn in_ra(&self, ten: &str) {
        println!(
            "{ten}: {} nhóm, {} ô, {} trùng, {} lệch, lệch lớn nhất {:.3e}",
            self.so_nhom, self.so_o, self.so_o - self.lech.len(), self.lech.len(), self.lech_max
        );
        for l in self.lech.iter().take(20) {
            println!("  LỆCH {l}");
        }
    }
}
