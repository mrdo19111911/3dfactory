//! MAT-3.3 trên dữ liệu thật Antonia (tách theo vật liệu thật). Đáp án "tâm cầu mắt" tự dựng ĐỘC LẬP trong test:
//! khớp cầu đại số trên riêng đỉnh LÒNG TRẮNG (ô vật liệu 8, không có giác mạc lồi); so thêm khớp rigify
//! `joint_eye.*_head` (`vang/nguon/mat_khop`) để tham khảo.

mod chung;

use glam::{DMat4, DVec3, DVec4, Mat4};
use xuong_mat_tach::kieu::{ChaNgoai, Vec3};
use xuong_mat_tach::tach::tach;
use xuong_mat_tach::tu_the_phu::{ap_tu_the, quay_quanh};
use xuong_mat_tach::xuong_phu::dung_xuong_phu;

/// Khớp cầu đại số, không cắt ngoại lai (viết riêng cho test).
fn cau(p: &[Vec3]) -> (DVec3, f64) {
    let (mut a, mut b) = (DMat4::ZERO, DVec4::ZERO);
    for x in p.iter().map(|v| v.as_dvec3()) {
        let h = DVec4::new(x.x, x.y, x.z, 1.0);
        a += DMat4::from_cols(h * h.x, h * h.y, h * h.z, h * h.w);
        b += h * x.length_squared();
    }
    let s = a.inverse() * b; // |p|² = s·[p,1] → tâm = s.xyz / 2
    let c = s.truncate() / 2.0;
    (c, (s.w + c.length_squared()).sqrt())
}

#[test]
fn xuong_phu_antonia() {
    let Some(d) = chung::nap() else { return };
    let Some((nv, hv, _)) = chung::nap_vat_lieu(&d) else { return };
    let Some(vl) = chung::mo("mat", "vat_lieu_mat") else { return };
    let Some(kh) = chung::mo("nguon", "mat_khop") else { return };
    let o_mat = vl.i64("ra.vat_lieu_mat").unwrap();
    let kq = tach(&nv, &d.nhom).unwrap();
    let dinh = &nv.dinh;
    let t0 = std::time::Instant::now();
    let xp = dung_xuong_phu(&kq, dinh).unwrap();
    println!("DO xuong_phu_dung_ms={:.2} ms", t0.elapsed().as_secs_f64() * 1e3);
    println!("dựng xương riêng: {:.2} ms", t0.elapsed().as_secs_f64() * 1e3);
    let ten: Vec<&str> = xp.xuong.iter().map(|x| x.ten.as_str()).collect();
    assert_eq!(ten, ["mat.L", "mat.R", "rang_tren", "rang_duoi", "luoi.0", "luoi.1", "luoi.2", "luoi.3", "luoi.4"]);
    assert_eq!(xp.cha_ngoai[3], Some(ChaNgoai::Ham));
    assert_eq!(xp.cha_ngoai[4], Some(ChaNgoai::Ham));
    xp.da.kiem(dinh.len(), xp.xuong.len()).unwrap();

    // Đỉnh lòng trắng (ô 8) theo thứ tự tam giác GỐC (tam gốc t thuộc mặt t/2).
    let mut long_trang = vec![false; dinh.len()];
    for (k, t) in nv.tam.iter().enumerate() {
        if o_mat[hv[k] / 2] == 8 {
            t.iter().for_each(|&i| long_trang[i as usize] = true);
        }
    }
    let (kt, kv) = (kh.chuoi("ra.ten").unwrap(), kh.vec3("ra.vi_tri").unwrap());
    for (b, ben, khop) in [(0, "cau_mat_L", "joint_eye.L_head"), (1, "cau_mat_R", "joint_eye.R_head")] {
        let cs = &kq.tim(ben).unwrap().dinh_goc;
        let lt: Vec<Vec3> = cs.iter().filter(|&&i| long_trang[i as usize]).map(|&i| dinh[i as usize]).collect();
        let (c, r) = cau(&lt);
        let h = xp.xuong[b].dau.vi_tri(dinh);
        let lech = (h.as_dvec3() - c).length() * 1e3;
        let rig = kv[kt.iter().position(|x| x == khop).unwrap()];
        println!("{}: tâm xương {h:?}; tâm cầu lòng trắng ({} đỉnh) lệch {lech:.4} mm, r = {:.3} mm; khớp rigify lệch {:.4} mm",
            xp.xuong[b].ten, lt.len(), r * 1e3, (rig.as_dvec3() - c).length() * 1e3);
        assert!(lech <= 0.5, "tâm mắt lệch {lech} mm");
        // Quay mắt 35° quanh 3 trục: bán kính cầu (khớp lại trên lòng trắng đã quay) giữ ±0,01 mm.
        for truc in [Vec3::Y, Vec3::X, Vec3::new(1.0, -1.0, 0.0)] {
            let mut rieng = vec![Mat4::IDENTITY; xp.xuong.len()];
            rieng[b] = quay_quanh(h, truc, 35f32.to_radians());
            let p = ap_tu_the(&xp, dinh, Mat4::IDENTITY, Mat4::IDENTITY, &rieng).unwrap();
            let lt2: Vec<Vec3> = cs.iter().filter(|&&i| long_trang[i as usize]).map(|&i| p[i as usize]).collect();
            let (c2, r2) = cau(&lt2);
            let dr = (r2 - r).abs() * 1e3;
            println!("  quay 35° quanh {truc:?}: Δr = {dr:.6} mm, tâm cầu dời {:.4} mm", (c2 - c).length() * 1e3);
            assert!(dr <= 0.01, "bán kính lệch {dr} mm");
        }
    }

    // Hàm quay 20° quanh khớp joint_jaw_head (+ đẩy 3 mm): răng dưới + lưỡi đi cứng (lệch 0, sai số f32).
    let tru = kv[kt.iter().position(|x| x == "joint_jaw_head").unwrap()];
    let ham = quay_quanh(tru, Vec3::X, 20f32.to_radians()) * Mat4::from_translation(Vec3::Z * 0.003);
    let p = ap_tu_the(&xp, dinh, Mat4::IDENTITY, ham, &[]).unwrap();
    let lech = |ten: &str, m: Mat4| kq.tim(ten).unwrap().dinh_goc.iter().map(|&i| p[i as usize].distance(m.transform_point3(dinh[i as usize]))).fold(0f32, f32::max);
    for ten in ["rang_duoi", "luoi"] {
        println!("{ten}: lệch khỏi biến đổi cứng của hàm max {:.3e} m", lech(ten, ham));
        assert!(lech(ten, ham) <= 1e-6);
    }
    for ten in ["rang_tren", "cau_mat_L", "cau_mat_R", "mong_mat_L", "mong_mat_R", "da", "loi"] {
        assert_eq!(lech(ten, Mat4::IDENTITY), 0.0, "{ten} không được theo hàm");
    }
    let z: Vec<f32> = xp.xuong[4..].iter().map(|x| x.dau.vi_tri(dinh).z).collect();
    println!("khớp lưỡi z: {z:?}");
    assert!(z.windows(2).all(|w| w[1] > w[0]));
}
