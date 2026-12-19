//! DONG-5.4: xếp lớp cộng + mặt nạ nhóm xương.

use glam::{Quat, Vec3};
use xuong_dong::gia::khung_gia;
use xuong_dong_tron::gia::clip_con_lac_gia;
use xuong_dong_tron::kieu::*;
use xuong_dong_tron::lop::{lam_mem_bien, mat_na_co_ban, nhom_co_ban, NhomCoBan};

/// So từng bit xoay + tịnh tiến + nút gạt.
fn bang_bit(a: &ChuyenDong, b: &ChuyenDong, chi_xuong: Option<usize>) {
    assert_eq!((a.so_khung, a.so_xuong, a.fps.to_bits(), a.lap), (b.so_khung, b.so_xuong, b.fps.to_bits(), b.lap));
    for f in 0..a.so_khung {
        for x in 0..a.so_xuong {
            if chi_xuong.is_some_and(|c| c != x) {
                continue;
            }
            let o = a.o(f, x);
            let (qa, qb) = (a.xoay[o].to_array().map(f32::to_bits), b.xoay[o].to_array().map(f32::to_bits));
            assert_eq!(qa, qb, "xoay khung {f} xương {x}");
            assert_eq!(a.tinh_tien[o].to_array().map(f32::to_bits), b.tinh_tien[o].to_array().map(f32::to_bits));
        }
    }
    assert_eq!(a.hinh, b.hinh);
}

/// Góc có dấu quanh trục x (rad) của quaternion chỉ xoay quanh x.
fn goc_x(q: Quat) -> f64 {
    2.0 * (q.x as f64).atan2(q.w as f64)
}

/// Clip một xương `b` xoay quanh x góc A·sin(2π·hz·k/fps) (+ nút gạt "tho" = góc).
fn clip_sin(k: &BoKhung, b: usize, a: f64, hz: f64, f: usize, fps: f32, lap: bool) -> ChuyenDong {
    let mut cd = ChuyenDong::nghi(k, f, fps, "sin");
    cd.lap = lap;
    let mut tho = Vec::new();
    for i in 0..f {
        let g = a * (std::f64::consts::TAU * hz * i as f64 / fps as f64).sin();
        let o = cd.o(i, b);
        cd.xoay[o] = Quat::from_rotation_x(g as f32);
        cd.tinh_tien[o] = Vec3::new(0.0, g as f32 * 0.01, 0.0);
        tho.push(g as f32);
    }
    cd.hinh.push(("tho".into(), tho));
    cd
}

fn don_vi(cd: &ChuyenDong) {
    let x = cd.xoay.iter().map(|q| (q.length() - 1.0).abs()).fold(0.0f32, f32::max);
    assert!(x <= 1e-6, "|q| lệch {x}");
}

#[test]
fn lop_nghi_mat_na_0_trong_so_0_giu_tung_bit() {
    let k = khung_gia(0, true, &[]);
    let goc = clip_con_lac_gia(&k, 40);
    let nghi = ChuyenDong::nghi(&k, 17, 24.0, "nghi");
    let mot = vec![1.0; k.so_xuong()];
    bang_bit(&cong_lop(&goc, &nghi, &mot, 1.0), &goc, None);
    let ngu = k.vrm_xuong(TenVrm::Chest).unwrap();
    let lop = clip_sin(&k, ngu, 0.3, 0.7, 25, 24.0, true);
    bang_bit(&cong_lop(&goc, &lop, &mot, 0.0), &goc, None);
    let mut mn = mot.clone();
    mn[ngu] = 0.0;
    let ra = cong_lop(&goc, &lop, &mn, 1.0);
    bang_bit(&ra, &goc, Some(ngu));
    don_vi(&ra);
    // Khác số xương: lớp ít xương hơn → không panic, xương ngoài phạm vi giữ gốc.
    let k2 = khung_gia(0, false, &[]);
    let ngan = clip_sin(&k2, 1, 0.3, 1.0, 10, 30.0, true);
    let ra = cong_lop(&goc, &ngan, &mot, 1.0);
    bang_bit(&ra, &goc, Some(k.so_xuong() - 1));
}

#[test]
fn muoi_do_w1_va_w_nua() {
    let k = khung_gia(0, false, &[]);
    let b = k.vrm_xuong(TenVrm::LeftLowerArm).unwrap();
    let goc = ChuyenDong::nghi(&k, 10, 30.0, "nghi");
    let mut lop = goc.clone();
    for f in 0..10 {
        let o = lop.o(f, b);
        lop.xoay[o] = Quat::from_rotation_x(10f32.to_radians());
    }
    let mot = vec![1.0; k.so_xuong()];
    let r1 = cong_lop(&goc, &lop, &mot, 1.0);
    let sai = r1.xoay.iter().zip(&lop.xoay).map(|(a, b)| (*a - *b).length()).fold(0.0f32, f32::max);
    println!("w=1: sai lệch so với lớp = {sai:e}");
    assert!(sai <= 1e-7);
    let r5 = cong_lop(&goc, &lop, &mot, 0.5);
    let g = goc_x(r5.xoay[r5.o(3, b)]).to_degrees();
    println!("w=0,5: góc = {g:.8}°");
    assert!((g - 5.0).abs() <= 1e-4);
    don_vi(&r5);
}

#[test]
fn di_cong_tho_bien_do_ngu_bang_tong() {
    let k = khung_gia(0, false, &[]);
    let b = k.vrm_xuong(TenVrm::Chest).unwrap();
    let (a1, a2) = (0.15, 0.05);
    let goc = clip_sin(&k, b, a1, 1.0, 60, 30.0, true);
    let lop = clip_sin(&k, b, a2, 0.25, 120, 30.0, true);
    let ra = cong_lop(&goc, &lop, &mat_na_nhom(&k, &[TenVrm::Chest], false), 1.0);
    let mut sai_max: f64 = 0.0;
    for f in 0..60 {
        let (g1, g2) = (goc_x(goc.xoay[goc.o(f, b)]), goc_x(lop.xoay[lop.o(f, b)]));
        let g = goc_x(ra.xoay[ra.o(f, b)]);
        let sai = (g - (g1 + g2)).abs() / (g1.abs() + g2.abs()).max(1e-3);
        sai_max = sai_max.max(sai);
        let h = ra.hinh[0].1[f] as f64;
        assert!((h - (goc.hinh[0].1[f] + lop.hinh[0].1[f]) as f64).abs() <= 1e-6);
    }
    println!("đi + thở: sai lệch tương đối max = {:.3e}", sai_max);
    assert!(sai_max <= 0.01);
    don_vi(&ra);
}

#[test]
fn khac_fps_va_do_dai() {
    let k = khung_gia(0, false, &[]);
    let b = k.vrm_xuong(TenVrm::Spine).unwrap();
    let goc = clip_sin(&k, b, 0.2, 0.5, 60, 30.0, true);
    let mot = vec![1.0; k.so_xuong()];
    for lap in [true, false] {
        let lop = clip_sin(&k, b, 0.1, 1.25, 20, 24.0, lap);
        let ra = cong_lop(&goc, &lop, &mot, 1.0);
        assert_eq!((ra.so_khung, ra.fps, ra.lap), (60, 30.0, true));
        let mut nhay: f64 = 0.0;
        for f in 0..60 {
            let t = f as f64 / 30.0;
            let ky_vong = goc_x(goc.xoay[goc.o(f, b)]) + goc_x(lay_mau(&lop, t).cuc_bo[b].r);
            let g = goc_x(ra.xoay[ra.o(f, b)]);
            assert!((g - ky_vong).abs() <= 1e-6, "lap={lap} khung {f}: {g} vs {ky_vong}");
            if f > 0 {
                nhay = nhay.max((g - goc_x(ra.xoay[ra.o(f - 1, b)])).abs());
            }
            if !lap && t >= (19.0 / 24.0) {
                let cuoi = goc_x(lop.xoay[lop.o(19, b)]);
                assert!((g - goc_x(goc.xoay[goc.o(f, b)]) - cuoi).abs() <= 1e-6, "kẹp cuối");
            }
        }
        println!("lap={lap}: bước nhảy góc lớn nhất giữa hai khung = {nhay:.4} rad");
        assert!(nhay < 0.06, "liên tục");
        don_vi(&ra);
    }
}

#[test]
fn mat_na_nhom_dung_ben_va_phan_hoach() {
    for (ngon, bo) in [(true, vec![]), (false, vec![TenVrm::UpperChest, TenVrm::LeftShoulder, TenVrm::Neck])] {
        let k = khung_gia(1, ngon, &bo);
        let nhom = nhom_co_ban(&k);
        for b in 0..k.so_xuong() {
            let tong: f64 = NhomCoBan::TAT_CA.iter().map(|g| mat_na_co_ban(&k, &[*g])[b]).sum();
            assert_eq!(tong, 1.0, "xương {b} phải thuộc đúng 1 nhóm");
            match k.vrm_cua(b).and_then(|t| t.ben().map(|s| (t, s))) {
                Some((t, Ben::Trai)) if t != TenVrm::LeftEye => {
                    assert!(!matches!(nhom[b], NhomCoBan::TayPhai | NhomCoBan::NgonPhai), "{t:?} lẫn bên")
                }
                Some((t, Ben::Phai)) if t != TenVrm::RightEye => {
                    assert!(!matches!(nhom[b], NhomCoBan::TayTrai | NhomCoBan::NgonTrai), "{t:?} lẫn bên")
                }
                _ => {}
            }
        }
        let tay = k.vrm_xuong(TenVrm::LeftUpperArm).unwrap();
        assert_eq!(nhom[tay], NhomCoBan::TayTrai);
        let goc_tay = if ngon { TenVrm::LeftShoulder } else { TenVrm::LeftUpperArm };
        let m = mat_na_nhom(&k, &[goc_tay], true);
        assert_eq!(m[k.vrm_xuong(TenVrm::LeftHand).unwrap()], 1.0);
        assert_eq!(m[k.vrm_xuong(TenVrm::RightHand).unwrap()], 0.0);
        if ngon {
            let i = k.vrm_xuong(TenVrm::LeftIndexDistal).unwrap();
            assert_eq!((m[i], nhom[i]), (1.0, NhomCoBan::NgonTrai));
            assert_eq!(mat_na_nhom(&k, &[goc_tay], false)[i], 0.0);
        }
    }
}

#[test]
fn lam_mem_bien_giam_dan() {
    let k = khung_gia(0, false, &[]);
    let v = |t| k.vrm_xuong(t).unwrap();
    let m = lam_mem_bien(&k, &mat_na_nhom(&k, &[TenVrm::LeftHand], false), 2);
    let ds = [m[v(TenVrm::LeftHand)], m[v(TenVrm::LeftLowerArm)], m[v(TenVrm::LeftUpperArm)], m[v(TenVrm::LeftShoulder)]];
    println!("làm mềm 2 bậc: {ds:?}");
    assert!((ds[0] - 1.0).abs() < 1e-12 && (ds[1] - 2.0 / 3.0).abs() < 1e-12 && (ds[2] - 1.0 / 3.0).abs() < 1e-12);
    assert!(ds[3].abs() < 1e-12 && m[v(TenVrm::RightHand)] == 0.0);
}
