//! Test trường dời 14 núm trên môi giả (`gia_moi`): hữu hạn, gương trái/phải, không thêm xuyên, biên độ.

use super::*;
use crate::gia_moi::moi_gia;
use crate::moi_do::{khe_cot, vung_do, xuyen_dinh, xuyen_them};
use crate::moi_dung::dung_hinh_moi;
use crate::moi_kieu::NUT_MOI;

/// Chỉ số đỉnh gương (x → −x) trên môi giả.
fn guong(dinh: &[Vec3]) -> Vec<usize> {
    dinh.iter()
        .map(|p| {
            let q = Vec3::new(-p.x, p.y, p.z);
            (0..dinh.len()).min_by(|&a, &b| dinh[a].distance_squared(q).total_cmp(&dinh[b].distance_squared(q))).unwrap_or(0)
        })
        .collect()
}

fn lat(v: Vec3) -> Vec3 {
    Vec3::new(-v.x, v.y, v.z)
}

#[test]
fn moi_num_huu_han_guong_khong_xuyen() {
    let g = moi_gia();
    let ts = ThamSoMoi::default();
    let h = dung_hinh_moi(&g.dinh, &g.tam, &g.moc, &ts).unwrap();
    let vd = vung_do(&h, &g.tam, 0.9);
    let goc = xuyen_dinh(&g.dinh, &g.tam, &vd);
    let gg = guong(&g.dinh);
    let mut truong_cua = std::collections::HashMap::new();
    for n in NUT_MOI.iter().copied().filter(|&n| n != NutArkit::MouthClose) {
        let d = truong(&h, &g.dinh, n).unwrap();
        assert_eq!(d.len(), g.dinh.len());
        assert!(d.iter().all(|v| v.is_finite()), "{n:?}");
        // Môi giả là một lớp da, không có lòng môi sau mép: cuộn (trượt qua mép vào lòng môi) không có chỗ nên đứng yên.
        let cuon = matches!(n, NutArkit::MouthRollUpper | NutArkit::MouthRollLower);
        assert!(cuon || d.iter().any(|v| v.length() > 1e-3), "{n:?} không dời gì");
        let sau: Vec<Vec3> = g.dinh.iter().zip(&d).map(|(a, b)| *a + *b).collect();
        let x = xuyen_them(&goc, &xuyen_dinh(&sau, &g.tam, &vd));
        assert!(x <= 1e-4, "{n:?} thêm xuyên {x}");
        truong_cua.insert(n, d);
    }
    use NutArkit::*;
    for (l, r) in [(MouthUpperUpLeft, MouthUpperUpRight), (MouthLowerDownLeft, MouthLowerDownRight), (MouthPressLeft, MouthPressRight), (MouthLeft, MouthRight)] {
        let (dl, dr) = (&truong_cua[&l], &truong_cua[&r]);
        let lech = (0..dl.len()).map(|i| lat(dl[i]).distance(dr[gg[i]])).fold(0.0, f32::max);
        assert!(lech < 1e-6, "{l:?}/{r:?} lệch gương {lech}");
    }
    for n in [MouthPucker, MouthFunnel, MouthShrugUpper, MouthShrugLower, MouthRollUpper, MouthRollLower] {
        let d = &truong_cua[&n];
        let lech = (0..d.len()).map(|i| lat(d[i]).distance(d[gg[i]])).fold(0.0, f32::max);
        assert!(lech < 1e-6, "{n:?} không tự đối xứng: {lech}");
    }
}

#[test]
fn bien_do_tren_moi_gia() {
    let g = moi_gia();
    let ts = ThamSoMoi::default();
    let h = dung_hinh_moi(&g.dinh, &g.tam, &g.moc, &ts).unwrap();
    let [ex, ey, _] = h.truc;
    let d = |n| truong(&h, &g.dinh, n).unwrap();
    use NutArkit::*;
    assert!(d(MouthUpperUpLeft)[h.nua_tren[0] as usize].dot(ey) > 0.004);
    assert!(d(MouthUpperUpLeft)[h.nua_tren[1] as usize].length() < 1e-4, "bên phải gần như đứng yên");
    assert!(-d(MouthLowerDownRight)[h.nua_duoi[1] as usize].dot(ey) > 0.004);
    assert!(d(MouthShrugUpper)[h.giua_tren as usize].dot(ey) > 0.003);
    assert!(d(MouthShrugLower)[h.giua_duoi as usize].dot(ey) > 0.003);
    let trai = d(MouthLeft);
    assert!([h.khoe[0], h.khoe[1], h.giua_tren, h.giua_duoi].iter().all(|&i| trai[i as usize].dot(ex) > 0.005));
    let chu = d(MouthPucker);
    assert!(-chu[h.khoe[0] as usize].dot(ex) > 0.006 && chu[h.khoe[1] as usize].dot(ex) > 0.006);
    // Press: không mở khe, gờ trên–dưới bên trái xích lại ≥ 1 mm.
    let p = d(MouthPressLeft);
    let sau: Vec<Vec3> = g.dinh.iter().zip(&p).map(|(a, b)| *a + *b).collect();
    let vd = vung_do(&h, &g.tam, 0.9);
    assert!(khe_cot(&sau, &h, &vd, 0.15, 0.75, 6) < 1e-4);
    let cao = |v: &[Vec3]| (v[h.nua_tren[0] as usize] - v[h.nua_duoi[0] as usize]).dot(ey);
    assert!(cao(&g.dinh) - cao(&sau) > 0.001);
    // Ngoài mặt nạ (xa miệng) không dời.
    let xa = (0..g.dinh.len()).find(|&i| h.m[i] == 0.0 && h.s[i] > 0.02).unwrap();
    assert_eq!(d(MouthFunnel)[xa], Vec3::ZERO);
}

#[test]
fn loi_kich_thuoc_va_kep_goc_cuon() {
    let g = moi_gia();
    let ts = ThamSoMoi::default();
    let h = dung_hinh_moi(&g.dinh, &g.tam, &g.moc, &ts).unwrap();
    // Lưới ngắn hơn hình môi: lỗi, không panic (trước đây Roll panic).
    for n in [NutArkit::MouthRollUpper, NutArkit::MouthFunnel] {
        assert!(truong(&h, &g.dinh[..g.dinh.len() - 1], n).is_err());
    }
    // Góc cuộn kẹp ≤ nửa vòng: đặt 4 rad cho kết quả như π.
    let qua = ThamSoMoi { cuon_goc: 4.0, ..ts };
    let du = ThamSoMoi { cuon_goc: crate::moi_kieu::CUON_TOI_DA, ..ts };
    let (h2, h3) = (dung_hinh_moi(&g.dinh, &g.tam, &g.moc, &qua).unwrap(), dung_hinh_moi(&g.dinh, &g.tam, &g.moc, &du).unwrap());
    let (a, b) = (truong(&h2, &g.dinh, NutArkit::MouthRollUpper).unwrap(), truong(&h3, &g.dinh, NutArkit::MouthRollUpper).unwrap());
    assert!(a.iter().zip(&b).all(|(x, y)| x.distance(*y) < 1e-9));
}
