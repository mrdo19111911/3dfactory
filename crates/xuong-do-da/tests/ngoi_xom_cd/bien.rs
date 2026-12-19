//! Biến thể xương phụ cho chẩn đoán ngồi xổm (tắt từng nhóm, quét #20) + in ô chi dưới. Dùng chung với `ngoi_xom_cong.rs`.
#![allow(dead_code)]

use xuong_do_da::kieu::*;
use xuong_kieu::kieu::NhanVat;
use xuong_phu::cau_hinh::{noi_theo, them_xoan, CauHinhPhu};
use xuong_phu::cau_hinh_16::do_lai_cau_doan;
use xuong_phu::cau_hinh_18::{do_lai_ban_le_goc, MAC_DINH};
use xuong_phu::cau_hinh_20::{tach_goc, them_theo_20, BanLe20, CauHinhPhu20, KhopCauGoc};
use xuong_phu::chuoi::them_chuoi;
use xuong_phu::kieu::{GhiPhu, LoiPhu, LuatPhu, XuongPhu};

/// Ô chi dưới in đủ chỉ số.
pub const O_IN: [(&str, &str); 8] = [
    ("ngoi_xom", "thigh.L"), ("ngoi_xom", "thigh.R"), ("hang_90", "thigh.L"), ("hang_90", "thigh.R"),
    ("goi_120", "shin.L"), ("goi_120", "shin.R"), ("ngoi_xom", "shin.L"), ("ngoi_xom", "shin.R"),
];

pub fn in_o(o: &KetQuaTuThe) {
    let c = &o.chi_so;
    println!("  {:9} {:8} V {:.3} r {:.3} lat {:3} xuyen {:3} nep {:3} gian {:3} bep {:3} cmax {:.2} cmin {:.2} loi {:.2} lom {:.2} | {:?}",
             o.tu_the, o.vung, c.v_v0, c.r_r0, c.lat, c.xuyen_them, c.nep_moi, c.gian2, c.bep05, c.canh_max, c.canh_min,
             c.loi_mm, c.lom_mm, o.truot);
}

pub fn in_o_chi_duoi(kq: &KetQuaCong) {
    for (t, v) in O_IN {
        if let Some(o) = kq.o.iter().find(|o| o.tu_the == t && o.vung == v) {
            in_o(o);
        }
    }
}

/// Khớp cầu theo #14 nhưng CHỈ các khớp KHÔNG phải gốc (bỏ háng) — tách tác dụng xương phụ háng.
struct CauKhongGoc(KhopCauGoc);

impl XuongPhu for CauKhongGoc {
    fn loai(&self) -> &'static str {
        "khop_cau"
    }
    fn luat_mac_dinh(&self, k: &xuong_kieu::kieu::BoKhung) -> Vec<LuatPhu> {
        tach_goc(k, &xuong_phu::luat::luat_khop_mac_dinh(k)).1
    }
    fn them(&self, nv: &NhanVat, luat: &[LuatPhu]) -> Result<(NhanVat, Vec<GhiPhu>), LoiPhu> {
        self.0.them(nv, luat)
    }
    fn tinh(&self, g: &GhiPhu, k: &xuong_kieu::kieu::BoKhung, tt: &mut xuong_kieu::kieu::TuThe) -> Result<(), LoiPhu> {
        self.0.tinh(g, k, tt)
    }
}

fn kc(c: CauHinhPhu) -> KhopCauGoc {
    KhopCauGoc { c, rong_goc: c.rong_cau, vong_goc: c.so_vong, tran_dai: f64::INFINITY }
}

/// Sau chuỗi: nới → #16 → #18 (như `them_mac_dinh`).
fn sau(nv: NhanVat) -> NhanVat {
    let c = MAC_DINH.co_so;
    let x = noi_theo(&nv, &c).unwrap();
    let x = if GhiPhu::doc_tu(&x).unwrap().iter().any(|g| g.loai == "khop_cau") { do_lai_cau_doan(&x, c.k_tran).unwrap() } else { x };
    if GhiPhu::doc_tu(&x).unwrap().iter().any(|g| g.loai == "ban_le") { do_lai_ban_le_goc(&x, &MAC_DINH).unwrap() } else { x }
}

/// (tên, nhân vật có phụ hay không — `None` = không xương phụ). Tắt từng nhóm trên chuỗi mặc định (#14 + #18 + #16).
pub fn tat_tung_nhom(goc: &NhanVat) -> Vec<(String, NhanVat, bool)> {
    let c = MAC_DINH.co_so;
    let xoan = them_xoan(goc).unwrap();
    let bl = || Box::new(BanLe20(c)) as Box<dyn XuongPhu>;
    let cau = || Box::new(kc(c)) as Box<dyn XuongPhu>;
    vec![
        ("APP".into(), xuong_phu::cau_hinh::them_mac_dinh(goc).unwrap(), true),
        ("#14".into(), xuong_phu::cau_hinh::them_theo(goc, &CauHinhPhu::DE_XUAT_14).unwrap(), true),
        ("KHONG_PHU (B_LBS)".into(), goc.clone(), false),
        ("chi xoắn".into(), xoan.clone(), true),
        ("xoắn+bản lề (bỏ khớp cầu)".into(), sau(them_chuoi(&xoan, &[bl()]).unwrap()), true),
        ("xoắn+khớp cầu (bỏ bản lề)".into(), sau(them_chuoi(&xoan, &[cau()]).unwrap()), true),
        ("bỏ khớp cầu HÁNG".into(), sau(them_chuoi(&xoan, &[bl(), Box::new(CauKhongGoc(kc(c)))]).unwrap()), true),
        ("bỏ xoắn".into(), sau(them_chuoi(goc, &[bl(), cau()]).unwrap()), true),
    ]
}

/// Quét #20: `NX_QUET="rong,vong,tran_dai,k_tran;…"` (0 = không đặt; tran_dai 0 = không kẹp). Mặc định một bộ nhỏ.
pub fn quet_20(goc: &NhanVat) -> Vec<(String, NhanVat, bool)> {
    let s = std::env::var("NX_QUET").unwrap_or_else(|_| {
        "2,0,0,0;2.5,0,0.5,0;3,0,0.5,0;4,0,0.5,0;3,0,0,0;0,4,0,0;0,5,0,0;3,5,0.5,0;0,0,0,0.2;0,0,0,0.3".into()
    });
    let mut ra = Vec::new();
    for m in s.split(';').filter(|x| !x.trim().is_empty()) {
        let ch = cau_hinh(m);
        ra.push((format!("#20[{m}]"), them_theo_20(goc, &ch).unwrap(), true));
    }
    ra
}

/// "rong,vong,tran_dai,k_tran[,α,β,γ]" → `CauHinhPhu20` trên `MAC_DINH` (0 = không đặt; có α,β,γ → `hinh_goc`).
pub fn cau_hinh(m: &str) -> CauHinhPhu20 {
    let x: Vec<f64> = m.split(',').map(|t| t.trim().parse().unwrap()).collect();
    let g = |i: usize| x.get(i).copied().unwrap_or(0.0);
    CauHinhPhu20 {
        co_so: MAC_DINH,
        rong_goc: (g(0) > 0.0).then_some(g(0)),
        vong_goc: (g(1) > 0.0).then_some(g(1) as usize),
        tran_dai_goc: if g(2) > 0.0 { g(2) } else { f64::INFINITY },
        k_tran_goc: (g(3) > 0.0).then_some(g(3)),
        hinh_goc: (x.len() >= 7).then(|| [g(4), g(5), g(6)]),
    }
}
