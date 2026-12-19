//! Dùng chung cho `tests/cong.rs`, `tests/nen_cong.rs`, …: Antonia golden 54 xương, bộ gắn LBS, golden nền Python,
//! hàm chạy cổng có xương phụ (`chay.rs`).
#![allow(dead_code)]

use xuong_do_da::kieu::*;
use xuong_kieu::kieu::*;

mod chay;
#[allow(unused_imports)] // chỉ vài test dùng
pub use chay::{chay_phu, co_phu, so_o_dat};

pub fn antonia() -> NhanVat {
    nap_nv("lbs_antonia", "antonia").expect("đọc golden").expect("thiếu xuong/vang/da/lbs_antonia")
}

/// Nạp golden `xuong/vang/da/<ca>` (khoá như `lbs_antonia`: vao.dinh, vao.tam, vao.khung.*, vao.da.*, hệ glTF) thành
/// `NhanVat` tên `ten`. `Ok(None)` = chưa có golden. Dùng chung cho `antonia()` và `tests/ba_dang/dang.rs`.
pub fn nap_nv(ca: &str, ten: &str) -> Result<Option<NhanVat>, String> {
    let Some(g) = xuong_vang::nap::nap("da", ca).map_err(|e| format!("{e:?}"))? else { return Ok(None) };
    let u = |k: &str| g.i64(k).unwrap().into_iter().map(|x| x as u32).collect::<Vec<u32>>();
    let (t, cha, nghi, dai) = (g.chuoi("vao.khung.ten").unwrap(), g.i64("vao.khung.cha").unwrap(), g.mat4("vao.khung.nghi").unwrap(), g.f64("vao.khung.dai").unwrap());
    let xuong = (0..t.len())
        .map(|i| Xuong { ten: t[i].clone(), cha: (cha[i] >= 0).then(|| cha[i] as usize), nghi: nghi[i], dai: dai[i] as f32, lop: LopXuong::Chinh })
        .collect();
    let (vt, vx) = (g.chuoi("vao.khung.vrm_ten").unwrap(), g.i64("vao.khung.vrm_xuong").unwrap());
    let vrm = vt.iter().zip(&vx).map(|(t, &i)| (TenVrm::tu_ten(t).expect("tên VRM"), i as usize)).collect();
    let da = Da { con_tro: u("vao.da.con_tro"), xuong: u("vao.da.xuong"), trong_so: g.f32("vao.da.trong_so").unwrap() };
    Ok(Some(NhanVat {
        ten: ten.into(),
        dinh: g.vec3("vao.dinh").unwrap(),
        tam: u("vao.tam").chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect(),
        khung: BoKhung::moi(xuong, vrm).expect("khung"),
        da: Some(da),
        ..Default::default()
    }))
}

/// Cấu hình cổng MẶC ĐỊNH MỚI (đợt 13): như `CauHinhCong::default()` nhưng nền N v6. Khi `cong.rs` đổi mặc định sang
/// `BoNen::V6` thì hàm này = `CauHinhCong::default()`.
pub fn ch_cong() -> xuong_do_da::cong::CauHinhCong {
    xuong_do_da::cong::CauHinhCong { nen: xuong_do_da::nen_o::BoNen::V6, ..Default::default() }
}

/// Xương phụ #14 tường minh (đường mặc định cũ, nền v5): `them_theo(nv, &CauHinhPhu::DE_XUAT_14)`.
pub fn phu14(nv: &NhanVat) -> NhanVat {
    xuong_phu::cau_hinh::them_theo(nv, &xuong_phu::cau_hinh::CauHinhPhu::DE_XUAT_14).expect("dựng xương phụ #14")
}

pub fn lbs(nv: &NhanVat) -> Box<dyn GanDa> {
    let mut g = xuong_da::kieu::tao(xuong_da::kieu::CachGan::Lbs);
    g.chuan_bi(nv);
    g
}

/// Một ô của golden nền Python (`xuong/vang_py/sinh_da_do_nen.py`).
#[derive(Clone, Debug)]
pub struct OVang {
    pub tu_the: String,
    pub vung: String,
    pub v: f64,
    pub r: f64,
    pub dem: [i64; 5],
    pub canh_max: f64,
    pub loi: f64,
    pub lom: f64,
}

/// (các ô, lệch T/P mm, |V thân − 1|) của golden `ca` (vd "nen_antonia_phu_k0").
pub fn nap_nen(ca: &str) -> (Vec<OVang>, f64, f64) {
    let g = xuong_vang::nap::nap("da", ca).expect("đọc golden").unwrap_or_else(|| panic!("thiếu xuong/vang/da/{ca}"));
    let (t, v) = (g.chuoi("vao.o.tu_the").unwrap(), g.chuoi("vao.o.vung").unwrap());
    let f = |k: &str| g.f64(&format!("ra.o.{k}")).unwrap();
    let i = |k: &str| g.i64(&format!("ra.o.{k}")).unwrap();
    let (vv, r, cm, loi, lom) = (f("v"), f("r"), f("canh_max"), f("loi"), f("lom"));
    let d = ["lat", "xuyen", "nep", "gian2", "bep05"].map(i);
    let o = (0..t.len())
        .map(|k| OVang {
            tu_the: t[k].clone(),
            vung: v[k].clone(),
            v: vv[k],
            r: r[k],
            dem: [d[0][k], d[1][k], d[2][k], d[3][k], d[4][k]],
            canh_max: cm[k],
            loi: loi[k],
            lom: lom[k],
        })
        .collect();
    (o, g.f64("ra.chung.lech_tp_mm").unwrap()[0], g.f64("ra.chung.the_tich_than").unwrap()[0])
}

/// Bản sao `nv` phóng `s` lần quanh gốc (đỉnh, vị trí khớp nghỉ, độ dài xương).
pub fn phong(nv: &NhanVat, s: f32) -> NhanVat {
    let mut to = nv.clone();
    to.dinh.iter_mut().for_each(|p| *p *= s);
    let xuong = to
        .khung
        .xuong
        .iter()
        .map(|x| Xuong { nghi: Mat4::from_cols(x.nghi.x_axis, x.nghi.y_axis, x.nghi.z_axis, (x.nghi.w_axis.truncate() * s).extend(1.0)), dai: x.dai * s, ..x.clone() })
        .collect();
    to.khung = BoKhung::moi(xuong, to.khung.ten_vrm.clone()).unwrap();
    to
}

/// Tên VRM của xương tên `ten` trong khung `k`.
pub fn vrm_cua_ten(k: &BoKhung, ten: &str) -> String {
    k.vi_tri(ten).and_then(|i| k.vrm_cua(i)).map(|t| t.ten().to_string()).unwrap_or_default()
}

/// So một ô cổng với ô golden: V/r/cạnh ≤ 1e-4 tương đối, số đếm TRÙNG (kể cả xuyên — thước v3 bỏ tam giác
/// cắt/gần chạm lúc nghỉ nên hết lệch ±1 ở đầu/cổ), lồi/lõm ≤ 2e-3 mm (đỉnh lệch ≤ 1e-6 m). Trả mô tả lệch (rỗng = trùng).
pub fn lech_o(c: &ChiSo, g: &OVang) -> String {
    let gan = |a: f32, b: f64| (a as f64 - b).abs() <= 1e-4 * b.abs().max(1.0);
    let mm = |a: f32, b: f64| (a.is_nan() && b.is_nan()) || (a as f64 - b).abs() <= 2e-3;
    let dem = [c.lat, c.xuyen_them, c.nep_moi, c.gian2, c.bep05].map(|x| x as i64);
    let mut s = String::new();
    if !(gan(c.v_v0, g.v) && gan(c.r_r0, g.r) && gan(c.canh_max, g.canh_max)) {
        s += &format!(" V/r/cạnh {:.5}/{:.5}/{:.4} vs {:.5}/{:.5}/{:.4}", c.v_v0, c.r_r0, c.canh_max, g.v, g.r, g.canh_max);
    }
    if dem != g.dem {
        s += &format!(" đếm {dem:?} vs {:?}", g.dem);
    }
    if !(mm(c.loi_mm, g.loi) && mm(c.lom_mm, g.lom)) {
        s += &format!(" lồi/lõm {:+.4}/{:+.4} vs {:+.4}/{:+.4}", c.loi_mm, c.lom_mm, g.loi, g.lom);
    }
    s
}
