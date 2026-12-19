//! Áp lệnh lái (hình L3 + khối cứng) lên lưới (port `_arkit_ap.py` + `DuLieuMat.khop`). Tính bên trong bằng f64
//! cùng thứ tự phép tính như numpy; `ap` (f32) chỉ đổi kiểu ở đầu vào/ra quanh `ap_f64`.

use xuong_kieu::kieu::{DVec3, KhopDinh};

use crate::cong_thuc::{KhoiCung, LenhLai};
use crate::kieu::{Hinh, KhopRigify, LoiMat, NhomTrongSo, Vec3};

/// Vị trí khớp trên lưới = Σ w·đỉnh / Σ w + lệch (Python `DuLieuMat.khop`: trung bình có trọng số; trùng
/// `KhopDinh::vi_tri` khi Σ w = 1). Σ w ≈ 0 → chỉ còn lệch.
pub fn vi_tri_khop(k: &KhopDinh, dinh: &[DVec3]) -> DVec3 {
    let mut tong = DVec3::ZERO;
    let mut tong_w = 0.0;
    for (&i, &w) in k.chi_so.iter().zip(&k.trong_so) {
        tong += dinh[i as usize] * w as f64;
        tong_w += w as f64;
    }
    let lech = k.lech.as_dvec3();
    if tong_w.abs() > 1e-10 { tong / tong_w + lech } else { lech }
}

/// Tâm quay của khối = Σ hệ số × vị trí khớp trên `dinh` (Python `lai_ngay`: `sum(w * khop[k] ...)`).
pub fn tam_khoi(khoi: &KhoiCung, khop: &KhopRigify, dinh: &[DVec3]) -> Result<DVec3, LoiMat> {
    let mut tam = DVec3::ZERO;
    for (ten, he_so) in &khoi.tam {
        let k = khop.tim(ten).ok_or_else(|| LoiMat::ThieuDuLieu(format!("khớp '{ten}'")))?;
        tam += vi_tri_khop(k, dinh) * *he_so;
    }
    Ok(tam)
}

/// Trọng số đầy (n đỉnh) của khối = min(1, Σ hệ số × trọng số nhóm) (Python `_trong_so_khoi`).
pub fn trong_so_khoi(khoi: &KhoiCung, nhom: &NhomTrongSo, n: usize) -> Result<Vec<f64>, LoiMat> {
    let mut w = vec![0.0f64; n];
    for (ten, he_so) in &khoi.nhom {
        let (dinh, ts) = nhom.nhom(ten).ok_or_else(|| LoiMat::ThieuDuLieu(format!("nhóm trọng số '{ten}'")))?;
        for (&i, &t) in dinh.iter().zip(ts) {
            w[i as usize] += he_so * t as f64;
        }
    }
    w.iter_mut().for_each(|x| *x = x.min(1.0));
    Ok(w)
}

/// Ma trận quay (theo hàng) từ trục-góc, đúng công thức `dong_hoc.q_tu_truc_goc` + `q_thanh_ma_tran`.
fn ma_tran(v: DVec3) -> [[f64; 3]; 3] {
    let goc = v.length();
    let he_so = if goc > 1e-12 { (goc / 2.0).sin() / goc } else { 0.5 };
    let (x, y, z, w) = (v.x * he_so, v.y * he_so, v.z * he_so, (goc / 2.0).cos());
    let d = (x * x + y * y + z * z + w * w).sqrt();
    let (x, y, z, w) = (x / d, y / d, z / d, w / d);
    [
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - z * w), 2.0 * (x * z + y * w)],
        [2.0 * (x * y + z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - x * w)],
        [2.0 * (x * z - y * w), 2.0 * (y * z + x * w), 1.0 - 2.0 * (x * x + y * y)],
    ]
}

/// Áp một khối cứng lên `out` tại chỗ; tâm đã tính sẵn (Python `bien_dang`, nhánh xương).
fn ap_khoi(out: &mut [DVec3], khoi: &KhoiCung, tam: DVec3, w: &[f64]) {
    let r = ma_tran(khoi.truc_goc);
    for (x, &wi) in out.iter_mut().zip(w) {
        if wi == 0.0 {
            continue; // Python: x + 0·(moi − x) = x đúng từng bit
        }
        let p = *x - tam;
        let q = DVec3::new(
            r[0][0] * p.x + r[0][1] * p.y + r[0][2] * p.z,
            r[1][0] * p.x + r[1][1] * p.y + r[1][2] * p.z,
            r[2][0] * p.x + r[2][1] * p.y + r[2][2] * p.z,
        );
        let moi = q + tam + khoi.doi;
        *x += (moi - *x) * wi;
    }
}

/// Áp lệnh lên lưới `nen` (f64) → `out`. Thứ tự: cộng các hình L3 (hệ số f32 × delta f32 như numpy), rồi từng
/// khối cứng; tâm khối tính trên `nen` (lưới vào, như Python `lai_ngay(…, dinh=nen)`).
pub fn ap_f64(
    nen: &[DVec3], lenh: &LenhLai, l3: &[Hinh], nhom: &NhomTrongSo, khop: &KhopRigify, out: &mut Vec<DVec3>,
) -> Result<(), LoiMat> {
    out.clear();
    out.extend_from_slice(nen);
    if !lenh.hinh.is_empty() {
        let mut gop = vec![DVec3::ZERO; nen.len()];
        for &(i, k) in &lenh.hinh {
            let h = l3.get(i).ok_or_else(|| LoiMat::ThieuDuLieu(format!("hình L3 số {i}")))?;
            for (&c, d) in h.chi_so.iter().zip(&h.delta) {
                let o = gop.get_mut(c as usize).ok_or(LoiMat::KichThuoc { vat: h.ten.clone(), can: c as usize + 1, co: nen.len() })?;
                *o += (*d * k).as_dvec3();
            }
        }
        out.iter_mut().zip(&gop).for_each(|(x, g)| *x += *g);
    }
    for khoi in &lenh.khoi {
        let tam = tam_khoi(khoi, khop, nen)?;
        let w = trong_so_khoi(khoi, nhom, nen.len())?;
        ap_khoi(out, khoi, tam, &w);
    }
    Ok(())
}

/// Như `ap_f64` cho lưới f32 (tính f64 bên trong, ép f32 ở đầu ra).
pub fn ap(
    nen: &[Vec3], lenh: &LenhLai, l3: &[Hinh], nhom: &NhomTrongSo, khop: &KhopRigify, out: &mut Vec<Vec3>,
) -> Result<(), LoiMat> {
    let nen64: Vec<DVec3> = nen.iter().map(|p| p.as_dvec3()).collect();
    let mut ra = Vec::with_capacity(nen.len());
    ap_f64(&nen64, lenh, l3, nhom, khop, &mut ra)?;
    out.clear();
    out.extend(ra.iter().map(|p| p.as_vec3()));
    Ok(())
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::cong_thuc::cong_thuc;
    use crate::gia::dau_gia;
    use crate::kieu::NutArkit;

    #[test]
    fn ap_hinh_dau_gia() {
        let g = dau_gia();
        let l = cong_thuc(NutArkit::MouthSmileLeft, 1.0, &g.l3, &g.khop).unwrap();
        let mut out = Vec::new();
        ap(&g.nv.dinh, &l, &g.l3, &g.nhom, &g.khop, &mut out).unwrap();
        let lon = out.iter().zip(&g.nv.dinh).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max);
        assert!(lon > 0.003 && lon.is_finite(), "{lon}");
    }

    #[test]
    fn khoi_quay_quanh_tam() {
        // 3 đỉnh; khớp "k" = trung bình đỉnh 0 và 1 (trọng số chưa chuẩn hoá); nhóm "g" phủ đỉnh 2 trọng số 0,6.
        let nen = [DVec3::new(-1.0, 0.0, 0.0), DVec3::new(1.0, 0.0, 0.0), DVec3::new(0.0, 0.0, 1.0)];
        let mut khop = KhopRigify::default();
        khop.them("k", KhopDinh { chi_so: vec![0, 1], trong_so: vec![2.0, 2.0], lech: Vec3::ZERO });
        let mut nhom = NhomTrongSo::rong();
        nhom.them("g", &[2], &[0.6]);
        let khoi = KhoiCung {
            xuong: "x".into(), nhom: vec![("g".into(), 2.0)], tam: vec![("k".into(), 1.0)],
            truc_goc: DVec3::new(std::f64::consts::FRAC_PI_2, 0.0, 0.0), doi: DVec3::new(0.0, 0.0, 0.5),
        };
        let lenh = LenhLai { hinh: vec![], khoi: vec![khoi] };
        let mut out = Vec::new();
        ap_f64(&nen, &lenh, &[], &nhom, &khop, &mut out).unwrap();
        // w = min(1, 2·0,6) = 1; quay 90° quanh +x: (0, 0, 1) → (0, −1, 0), rồi dời +0,5 z.
        assert!((out[2] - DVec3::new(0.0, -1.0, 0.5)).length() < 1e-12, "{:?}", out[2]);
        assert_eq!(&out[..2], &nen[..2]);
        nhom = NhomTrongSo::rong();
        assert!(matches!(ap_f64(&nen, &lenh, &[], &nhom, &khop, &mut out), Err(LoiMat::ThieuDuLieu(_))));
    }
}
