//! Test đơn vị của `khop_tn` (LOI-2.5) trên tay giả tự dựng (không dùng `gia::`).

use super::*;
use crate::khung::{LopXuong, Xuong};
use crate::toan::khung_tu_dau_duoi;
use glam::Quat;

/// Tay giả 3 xương: vai (0,1.4,0) → khuỷu → cổ tay → đầu ngón; khuỷu gập sẵn `gap_do` độ về phía +z.
fn tay(gap_do: f32) -> BoKhung {
    let vai = Vec3::new(0.2, 1.4, 0.05);
    let khuyu = vai + Vec3::new(0.28, 0.0, 0.0); // nằm ngang ⟂ trục xoay Y → góc gập sẵn đúng bằng gap_do
    let huong = Quat::from_rotation_y(-gap_do.to_radians()) * (khuyu - vai).normalize();
    let co_tay = khuyu + huong * 0.25;
    let ngon = co_tay + huong * 0.08;
    let x = |ten: &str, cha, dau: Vec3, duoi: Vec3| Xuong {
        ten: ten.into(),
        cha,
        nghi: khung_tu_dau_duoi(dau, duoi, Vec3::new(0.0, 0.3, -1.0)).unwrap(),
        dai: (duoi - dau).length(),
        lop: LopXuong::Chinh,
    };
    let xuong = vec![
        x("canh_tay", None, vai, khuyu),
        x("cang_tay", Some(0), khuyu, co_tay),
        x("ban_tay", Some(1), co_tay, ngon),
    ];
    BoKhung::moi(xuong, vec![]).unwrap()
}

/// Ma trận thế giới khi xoay xương `i` (và con) quanh trục `truc` qua đầu `i` góc `goc` rad, phần còn lại nghỉ.
fn gap(k: &BoKhung, i: usize, truc: Vec3, goc: f32) -> Vec<Mat4> {
    let dau = k.dau(i);
    let r = Mat4::from_translation(dau) * Mat4::from_axis_angle(truc, goc) * Mat4::from_translation(-dau);
    (0..k.so_xuong()).map(|j| if j >= i { r * k.xuong[j].nghi } else { k.xuong[j].nghi }).collect()
}

#[test]
fn truc_vuong_goc_hai_doan() {
    for gap_do in [5.0f32, 20.0, 60.0, 120.0] {
        let k = tay(gap_do);
        let t = truc_ban_le_tu_nhien(&k, 1);
        assert!((t.length() - 1.0).abs() <= 1e-6);
        let (u, w) = ((k.dau(1) - k.dau(0)).normalize(), (k.duoi(1) - k.dau(1)).normalize());
        assert!(t.dot(u).abs() <= 1e-6 && t.dot(w).abs() <= 1e-6, "gập {gap_do}: {} {}", t.dot(u), t.dot(w));
    }
}

#[test]
fn gap_90_do_tuyet_doi() {
    for gap_do in [20.0f32, 45.0] {
        let k = tay(gap_do);
        let t = truc_ban_le_tu_nhien(&k, 1);
        assert!((goc_gap(&k, &gap(&k, 0, Vec3::X, 0.0), 1).to_degrees() - gap_do).abs() <= 0.01);
        let tg = gap(&k, 1, t, (90.0 - gap_do).to_radians());
        let g = goc_gap(&k, &tg, 1).to_degrees();
        assert!((g - 90.0).abs() <= 0.01, "gập sẵn {gap_do}: đo {g}");
        // Cả tay xoay theo vai: góc khuỷu không đổi, trục đi theo cánh tay.
        let q = Mat4::from_quat(Quat::from_euler(glam::EulerRot::XYZ, 0.7, -0.4, 1.2));
        let tg2: Vec<Mat4> = tg.iter().map(|m| q * *m).collect();
        assert!((goc_gap(&k, &tg2, 1).to_degrees() - 90.0).abs() <= 0.01);
    }
}

#[test]
fn thang_hang_dung_truc_x_va_co_dau() {
    let k = tay(0.0);
    let t = truc_ban_le_tu_nhien(&k, 1);
    assert!(t.abs_diff_eq(k.xuong[1].nghi.x_axis.truncate(), 1e-6));
    assert!(t.dot(k.xuong[1].nghi.y_axis.truncate()).abs() <= 1e-6);
    let g = goc_gap(&k, &gap(&k, 1, t, 90f32.to_radians()), 1).to_degrees();
    assert!((g - 90.0).abs() <= 0.01, "đo {g}");
    let g = goc_gap(&k, &gap(&k, 1, t, -30f32.to_radians()), 1).to_degrees();
    assert!((g + 30.0).abs() <= 0.01, "gập ngược đo {g}");
    // Xương gốc: trục X nghỉ, góc 0.
    assert!(truc_ban_le_tu_nhien(&k, 0).abs_diff_eq(k.xuong[0].nghi.x_axis.truncate(), 1e-6));
    assert_eq!(goc_gap(&k, &gap(&k, 0, Vec3::Z, 1.0), 0), 0.0);
}
