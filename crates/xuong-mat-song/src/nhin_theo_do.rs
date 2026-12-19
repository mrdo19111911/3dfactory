//! Mô hình thuận và phép đo cho MAT-8.1: từ 8 núm eyeLook* → phép quay nhãn cầu (đúng cách vùng nhãn cầu
//! quay xương, `xuong_mat_vung::nhan_cau::quay_nhin`) → trục mắt trong thế giới → khoảng cách tới điểm nhìn.
//! Dùng cho test (dữ liệu giả lẫn thật) và cho người gọi muốn kiểm hướng nhìn thực tế.

use crate::kieu::{GioiHanMat, GocMat, MatDau, TrongNut, Trs, Vec3};
use crate::nhin_theo::NUT_NHIN;
use glam::Quat;

/// Phép quay nhãn cầu (hệ đầu) của góc `g`: véc-tơ trục–góc (−dọc, ngang, 0) rad.
pub fn quay_tu_goc(g: GocMat) -> Quat {
    Quat::from_scaled_axis(Vec3::new(-g.doc.to_radians(), g.ngang.to_radians(), 0.0))
}

/// Góc (độ) mà 4 núm nhìn của bên `ben` tạo ra (log-quat tuyến tính, như bảng lái MAT-5.3).
pub fn goc_tu_nut(w: &TrongNut, ben: usize, gh: &GioiHanMat) -> GocMat {
    let [xuong, vao, ra, len] = NUT_NHIN[ben & 1].map(|n| w[n.chi_so()]);
    let ra_ngoai = (ra - vao) * gh.ngang;
    GocMat { ngang: if ben == 0 { ra_ngoai } else { -ra_ngoai }, doc: len * gh.len - xuong * gh.xuong }
}

/// Trục mắt trong thế giới sau khi lái bằng `w`: (tâm, hướng đơn vị).
pub fn truc_the_gioi(dau: &Trs, m: &MatDau, w: &TrongNut, ben: usize, gh: &GioiHanMat) -> (Vec3, Vec3) {
    let tam = dau.t + dau.r * (dau.s * m.tam);
    let huong = dau.r * (quay_tu_goc(goc_tu_nut(w, ben, gh)) * m.truc.normalize_or_zero());
    (tam, huong.normalize_or_zero())
}

/// Khoảng cách (m) từ `p` tới tia (gốc `o`, hướng đơn vị `d`); điểm sau lưng gốc tính tới gốc.
pub fn kc_toi_tia(p: Vec3, o: Vec3, d: Vec3) -> f32 {
    let s = (p - o).dot(d).max(0.0);
    p.distance(o + d * s)
}

/// Trung điểm đoạn vuông góc chung của hai đường (o1, d1), (o2, d2); song song → trung điểm hai gốc.
/// Tính f64: hai trục mắt gần song song (≈ 3,5° ở 1 m) nên 1 − b² triệt tiêu mạnh trong f32 (sai ~0,1 mm).
pub fn diem_hoi_tu(o1: Vec3, d1: Vec3, o2: Vec3, d2: Vec3) -> Vec3 {
    let (o1, d1, o2, d2) = (o1.as_dvec3(), d1.as_dvec3().normalize_or_zero(), o2.as_dvec3(), d2.as_dvec3().normalize_or_zero());
    let r = o1 - o2;
    let (b, c, e) = (d1.dot(d2), d1.dot(r), d2.dot(r));
    let mau = 1.0 - b * b;
    if mau < 1e-14 {
        return ((o1 + o2) * 0.5).as_vec3();
    }
    let (s, t) = ((b * e - c) / mau, (e - b * c) / mau);
    ((o1 + d1 * s + o2 + d2 * t) * 0.5).as_vec3()
}

/// Số đo hội tụ một khung: [khoảng cách điểm → trục L, → trục R] và điểm hội tụ → điểm (m).
pub fn do_hoi_tu(diem: Vec3, dau: &Trs, mat: &[MatDau; 2], w: &TrongNut, gh: &GioiHanMat) -> ([f32; 2], f32) {
    let (ol, dl) = truc_the_gioi(dau, &mat[0], w, 0, gh);
    let (or, dr) = truc_the_gioi(dau, &mat[1], w, 1, gh);
    ([kc_toi_tia(diem, ol, dl), kc_toi_tia(diem, or, dr)], diem_hoi_tu(ol, dl, or, dr).distance(diem))
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::gia::hai_mat_dau;
    use crate::nhin_theo::nhin_theo_dau;

    /// Điểm cách giữa hai mắt `kc` m, lệch `lech` độ khỏi hướng nhìn thẳng của đầu, theo phương vị `pv` độ.
    fn diem_lech(dau: &Trs, mat: &[MatDau; 2], kc: f32, lech: f32, pv: f32) -> Vec3 {
        let (l, p) = (lech.to_radians(), pv.to_radians());
        let huong = Vec3::new(l.sin() * p.cos(), l.sin() * p.sin(), l.cos());
        let giua = (mat[0].tam + mat[1].tam) * 0.5;
        dau.t + dau.r * (dau.s * giua) + dau.r * huong * kc
    }

    #[test]
    fn hoi_tu_1m_lech_20_do_moi_phuong_vi_va_dau_quay() {
        let gh = GioiHanMat::MAC_DINH;
        let mut mat = hai_mat_dau();
        let dau_ds = [
            Trs::DON_VI,
            Trs { t: Vec3::new(0.1, 1.5, -0.2), r: Quat::from_euler(glam::EulerRot::YXZ, 0.5, -0.3, 0.2), s: Vec3::ONE },
        ];
        let (mut lon, mut lon_truc) = (0.0f32, 0.0f32);
        for nghieng in [false, true] {
            if nghieng {
                // Trục nghỉ hơi lệch +z (mắt thật không nhìn đúng +z): cách giải vẫn phải đúng.
                mat[0].truc = Vec3::new(0.05, -0.03, 1.0).normalize();
                mat[1].truc = Vec3::new(-0.05, -0.03, 1.0).normalize();
            }
            for dau in &dau_ds {
                for k in 0..24 {
                    let diem = diem_lech(dau, &mat, 1.0, 20.0, 15.0 * k as f32);
                    let mut w = [0.0f32; 52];
                    let kq = nhin_theo_dau(diem, dau, &mat, GocMat::default(), &gh, &mut w);
                    assert!(!kq.kep[0] && !kq.kep[1], "20° trong tầm, không được kẹp: {kq:?}");
                    let (kc, hoi) = do_hoi_tu(diem, dau, &mat, &w, &gh);
                    lon_truc = lon_truc.max(kc[0]).max(kc[1]);
                    lon = lon.max(hoi);
                }
            }
        }
        eprintln!("giả: điểm → trục lớn nhất {:.5} mm; điểm hội tụ → điểm {:.5} mm", lon_truc * 1e3, lon * 1e3);
        let lon = lon.max(lon_truc);
        assert!(lon <= 5e-3, "{} mm", lon * 1e3);
    }
}
