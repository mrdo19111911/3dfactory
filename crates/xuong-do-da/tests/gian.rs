//! DA-3.9 — giãn/co (tỉ lệ diện tích, giãn > 2, bẹp < 0,5, tỉ lệ cạnh). Dữ liệu giả + so đáp án `do_*.npz`.

mod chung_lat;

use std::sync::OnceLock;

use chung_lat::*;
use xuong_do_da::gian::*;
use xuong_kieu::kieu::*;

/// Ngưỡng tương đối cho số thực (DA-3.9).
const TD: f64 = 1e-4;

/// 4 tam giác rời nhau (vuông góc cạnh 1 trong mặt z = 0), bản mới co giãn từng cái.
fn bon_tam() -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let mut d = Vec::new();
    for k in 0..4 {
        let o = Vec3::new(3.0 * k as f32, 0.0, 0.0);
        d.extend([o, o + Vec3::X, o + Vec3::Y]);
    }
    (d, (0..4u32).map(|k| [3 * k, 3 * k + 1, 3 * k + 2]).collect())
}

#[test]
fn gia_dien_tich_va_canh() {
    let (nghi, tam) = bon_tam();
    // hệ số (sx, sy) của từng tam giác: dt = sx·sy
    let he_so = [(2.0f32, 1.0f32), (1.5, 1.5), (0.4, 1.0), (0.5, 1.0)];
    let mut moi = nghi.clone();
    for (k, (sx, sy)) in he_so.iter().enumerate() {
        let o = nghi[3 * k];
        for j in 0..3 {
            let p = nghi[3 * k + j] - o;
            moi[3 * k + j] = o + Vec3::new(p.x * sx, p.y * sy, 0.0) + Vec3::Z * 5.0;
        }
    }
    let ct = chi_tiet_gian(&nghi, &moi, &tam);
    for (k, (sx, sy)) in he_so.iter().enumerate() {
        assert!((ct.ti_le_dt[k] - (*sx * *sy) as f64).abs() < 1e-6, "tam {k}: {}", ct.ti_le_dt[k]);
        // cạnh p0p1 dọc x, p2p0 dọc y
        assert!((ct.ti_le_canh[k][0] - *sx as f64).abs() < 1e-6);
        assert!((ct.ti_le_canh[k][2] - *sy as f64).abs() < 1e-6);
    }
    // dt = 2 KHÔNG giãn (so ngặt), 2,25 giãn; 0,4 bẹp, 0,5 KHÔNG bẹp.
    assert_eq!(ct.mat_na_gian, vec![false, true, false, false]);
    assert_eq!(ct.mat_na_bep, vec![false, false, true, false]);
    let kq = do_gian(&nghi, &moi, &tam);
    assert_eq!((kq.gian_tren_2, kq.bep_duoi_05), (1, 1));
    assert!((kq.canh_min - 0.4).abs() < 1e-6 && (kq.canh_max - 2.0).abs() < 1e-6, "{kq:?}");
    assert!((kq.dt_min - 0.4).abs() < 1e-6 && (kq.dt_max - 2.25).abs() < 1e-6);
}

/// Xoay + dời cứng: mọi tỉ lệ = 1, không giãn/bẹp; tam giác suy biến lúc nghỉ dùng mẫu 1e-18.
#[test]
fn gia_cung_va_suy_bien() {
    let (nghi, tam) = bon_tam();
    let m = Mat4::from_rotation_translation(Quat::from_rotation_y(1.1), Vec3::new(0.3, -2.0, 1.0));
    let moi: Vec<Vec3> = nghi.iter().map(|p| m.transform_point3(*p)).collect();
    let kq = do_gian(&nghi, &moi, &tam);
    assert_eq!((kq.gian_tren_2, kq.bep_duoi_05), (0, 0));
    assert!((kq.canh_min - 1.0).abs() < 1e-5 && (kq.canh_max - 1.0).abs() < 1e-5);
    let suy = vec![Vec3::ZERO, Vec3::X, Vec3::X * 2.0];
    let ct = chi_tiet_gian(&suy, &[Vec3::ZERO, Vec3::X, Vec3::Y], &[[0, 1, 2]]);
    assert!(ct.ti_le_dt[0] > 1e17 && ct.mat_na_gian[0]);
}

fn so_thuc_o(t: &mut ThongKe, r: f64, v: f64, mo_ta: impl FnOnce() -> String) {
    let l = lech_td(r, v);
    t.o(l <= TD || (r - v).abs() <= 1e-12, l, mo_ta);
}

fn so_mat_na(t: &mut ThongKe, r: &[bool], v: &[bool], mo_ta: impl FnOnce(usize) -> String) {
    let khac = r.iter().zip(v).filter(|(a, b)| a != b).count() + r.len().abs_diff(v.len());
    t.o(khac == 0, 0.0, || mo_ta(khac));
}

/// Thống kê (tat, bat) tính MỘT lần cho cả hai test đáp án.
fn thong_ke() -> &'static [ThongKe; 2] {
    static TK: OnceLock<[ThongKe; 2]> = OnceLock::new();
    TK.get_or_init(|| {
        let mut tk = [ThongKe::default(), ThongKe::default()];
        moi_ca(|ca| {
            for (b, t) in ca.bien.iter().zip(tk.iter_mut()) {
                for g in &ca.nhom {
                    t.so_nhom += 1;
                    let ct = chi_tiet_gian_f64(&ca.dinh_nghi, &b.dinh_moi, &g.tam);
                    let kq = ct.tong_ket();
                    let k = |s: &str| khoa_ra(b.ten, &g.ten, s);
                    let ten = |s: &str| format!("{}/{}/{} {s}", ca.ten, b.ten, g.ten);
                    for (s, dem) in [("gian", kq.gian_tren_2), ("bep", kq.bep_duoi_05)] {
                        let dv = so_nguyen(&ca.v, &k(s));
                        t.o(dem as i64 == dv, (dem as i64 - dv).abs() as f64, || ten(&format!("{dem} ≠ {dv}")));
                    }
                    so_mat_na(t, &ct.mat_na_gian, &mat_na(&ca.v, &k("mat_na_gian")), |n| ten(&format!("mat_na_gian khác {n}")));
                    so_mat_na(t, &ct.mat_na_bep, &mat_na(&ca.v, &k("mat_na_bep")), |n| ten(&format!("mat_na_bep khác {n}")));
                    so_thuc_o(t, ct.canh_min(), so_thuc(&ca.v, &k("canh_min")), || ten("canh_min"));
                    so_thuc_o(t, ct.canh_max(), so_thuc(&ca.v, &k("canh_max")), || ten("canh_max"));
                    let dt = ca.v.f64(&k("ti_le_dien_tich")).expect("ti_le_dien_tich");
                    assert_eq!(dt.len(), ct.ti_le_dt.len(), "{}", ten("số tam giác"));
                    for (i, (r, v)) in ct.ti_le_dt.iter().zip(&dt).enumerate() {
                        so_thuc_o(t, *r, *v, || ten(&format!("ti_le_dien_tich[{i}] {r} ≠ {v}")));
                    }
                    let tc = ca.v.f64(&k("ti_le_canh")).expect("ti_le_canh");
                    assert_eq!(tc.len(), 3 * ct.ti_le_canh.len(), "{}", ten("ti_le_canh"));
                    for (i, (r, v)) in ct.ti_le_canh.iter().flatten().zip(&tc).enumerate() {
                        so_thuc_o(t, *r, *v, || ten(&format!("ti_le_canh[{}][{}] {r} ≠ {v}", i / 3, i % 3)));
                    }
                }
            }
        });
        tk
    })
}

#[test]
fn vang_tat_gian() {
    let t = &thong_ke()[0];
    t.in_ra("DA-3.9 tat (gian, bep, mặt nạ, canh_min/max, ti_le_dien_tich, ti_le_canh)");
    assert!(t.lech.is_empty(), "tat lệch {} ô", t.lech.len());
}

#[test]
fn tam_vang_bat_gian() {
    let t = &thong_ke()[1];
    t.in_ra("DA-3.9 bat TẠM (gian, bep, mặt nạ, canh_min/max, ti_le_dien_tich, ti_le_canh)");
    assert!(t.lech.is_empty(), "bat lệch {} ô", t.lech.len());
}
