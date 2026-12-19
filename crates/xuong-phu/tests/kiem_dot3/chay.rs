//! Chạy chuỗi Rust (xoắn → bản lề → khớp cầu) từng bước trên `vao.*` của golden; giữ nhân vật sau MỖI bước.
#![allow(dead_code)]

use std::sync::OnceLock;

use xuong_kieu::kieu::NhanVat;
use xuong_phu::ban_le::BanLe;
use xuong_phu::khop_cau::KhopCau;
use xuong_phu::kieu::{GhiPhu, XuongPhu};
use xuong_phu::xoan::Xoan;

use super::*;

pub struct Ca {
    pub v0: NhanVat,
    /// sau xoắn / sau bản lề (CHƯA có khớp cầu) / sau khớp cầu (chưa ghi_chu) / cuối (đã ghi_chu).
    pub n1: NhanVat,
    pub n2: NhanVat,
    pub n3: NhanVat,
    pub nf: NhanVat,
    pub g1: Vec<GhiPhu>,
    pub g2: Vec<GhiPhu>,
    pub g3: Vec<GhiPhu>,
}

/// Chạy chuỗi từ nhân vật `v0` với `xoan`, `ban_le`, `cau` (k_toi_da tuỳ ý).
pub fn chay_tu(v0: &NhanVat, k: Option<usize>) -> Ca {
    let (xo, bl, kc) = (Xoan { so_doan: 3, k_toi_da: k }, BanLe { k_toi_da: k }, KhopCau { k_toi_da: k });
    let (n1, g1) = xo.them(v0, &xo.luat_mac_dinh(&v0.khung)).unwrap();
    let (n2, g2) = bl.them(&n1, &bl.luat_mac_dinh(&n1.khung)).unwrap();
    let (n3, g3) = kc.them(&n2, &kc.luat_mac_dinh(&n2.khung)).unwrap();
    let mut nf = n3.clone();
    GhiPhu::them_vao(&[g1.clone(), g2.clone(), g3.clone()].concat(), &mut nf).unwrap();
    Ca { v0: v0.clone(), n1, n2, n3, nf, g1, g2, g3 }
}

pub fn chay(ca: &str) -> Ca {
    chay_tu(&nv_goc(&mut G::mo(ca)), None)
}

/// Antonia chạy một lần, dùng chung giữa các test.
pub fn antonia() -> &'static Ca {
    static A: OnceLock<Ca> = OnceLock::new();
    A.get_or_init(|| chay("phu_antonia"))
}

/// Ghi sửa khớp của Python (từ `ra.phu_json`): (tren, duoi, là_cầu, tên, phần, bán kính, rộng, hình, bảng K 7×8).
pub struct Py {
    pub tren: String,
    pub duoi: String,
    pub cau: bool,
    pub ten: Vec<String>,
    pub phan: Vec<f64>,
    pub ban_kinh: f64,
    pub rong: f64,
    pub hinh: Vec<f64>,
    pub bang: Vec<f64>,
}

pub fn ghi_py(g: &mut G) -> Vec<Py> {
    let s = g.mot("ra.phu_json");
    muc_json(&s, "sua").into_iter().map(|(tren, _, duoi, m)| {
        let t = &m[m.find("\"ten\": [").unwrap() + 8..];
        Py { tren, duoi, cau: m.contains("\"kieu\": \"cau\""),
             ten: t[..t.find(']').unwrap()].split(',').map(|x| x.trim().trim_matches('"').to_string()).collect(),
             phan: so_json(&m, "phan"), ban_kinh: so_json(&m, "ban_kinh")[0], rong: so_json(&m, "rong")[0],
             hinh: so_json(&m, "hinh"), bang: so_json(&m, "bang_k") }
    }).collect()
}

/// Lệch bảng K Rust (đã làm tròn) so với bảng `py`: (lớn nhất hàng φ < 180°, lớn nhất hàng φ = 180°, số ô > 1e-9).
pub fn so_bang(r: &[f64], py: &[f64]) -> (f64, f64, usize) {
    let (mut a, mut b, mut dem) = (0.0f64, 0.0f64, 0);
    for (i, (x, y)) in r.iter().zip(py).enumerate() {
        let l = (x - y).abs();
        dem += (l > 1e-9) as usize;
        if i / 8 == 6 { b = b.max(l) } else { a = a.max(l) }
    }
    (a, b, dem)
}
