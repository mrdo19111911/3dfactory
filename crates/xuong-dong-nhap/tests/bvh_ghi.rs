//! DONG-6.2: khứ hồi ghi_bvh → doc_bvh → bvh_sang_cd ra cùng chuyển động THẾ GIỚI (khung giả có roll, clip
//! ngẫu nhiên góc lớn; BVH giả của `gia`; khoá gimbal). Sai hướng ≤ 1e-6 rad, sai vị trí khớp ≤ 1e-6 m.

use glam::{Quat, Vec3};
use xuong_dong::gia::khung_gia;
use xuong_dong::huong::xoay_nghi;
use xuong_dong::xoay_tg::the_gioi_d;
use xuong_dong_nhap::gia::bvh_hop_le;
use xuong_dong_nhap::kieu::*;

/// Số ngẫu nhiên [-1, 1) xorshift (hạt cố định).
struct Ngau(u64);
impl Ngau {
    fn so(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
    }
    fn v3(&mut self) -> V3 {
        V3::new(self.so(), self.so(), self.so())
    }
}

/// Clip ngẫu nhiên: mọi xương xoay trục ngẫu nhiên góc tới ~π; gốc + một xương con có tịnh tiến.
fn clip_ngau_nhien(k: &BoKhung, so_khung: usize, hat: u64) -> ChuyenDong {
    let mut r = Ngau(hat.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut cd = ChuyenDong::nghi(k, so_khung, 30.0, "ngau_nhien");
    for f in 0..so_khung {
        for b in 0..k.so_xuong() {
            let o = cd.o(f, b);
            let truc = r.v3().try_normalize().unwrap_or(V3::X);
            cd.xoay[o] = Q::from_axis_angle(truc, r.so().abs() * 3.1).as_quat();
            if b == 0 || b == 5 {
                cd.tinh_tien[o] = (r.v3() * 0.3).as_vec3();
            }
        }
    }
    cd
}

/// (sai hướng max rad, sai vị trí max m) giữa (k1, cd1) và (k2, cd2), ghép xương theo tên.
/// Hướng: D = R_thế_giới · R0ᵀ (xoay so với nghỉ, không phụ thuộc roll), so góc của D1ᵀ·D2.
fn so_sanh(k1: &BoKhung, cd1: &ChuyenDong, k2: &BoKhung, cd2: &ChuyenDong) -> (f64, f64) {
    assert_eq!((cd1.so_khung, k1.so_xuong()), (cd2.so_khung, k2.so_xuong()));
    let ghep: Vec<usize> = k1.xuong.iter().map(|x| k2.vi_tri(&x.ten).expect("cùng tên xương")).collect();
    let (mut sh, mut sv) = (0.0f64, 0.0f64);
    for f in 0..cd1.so_khung {
        let (w1, w2) = (the_gioi_d(k1, cd1, f), the_gioi_d(k2, cd2, f));
        for (b1, &b2) in ghep.iter().enumerate() {
            sv = sv.max((w1[b1].w_axis - w2[b2].w_axis).truncate().length());
            let d1 = M3::from_mat4(w1[b1]) * xoay_nghi(k1, b1).transpose();
            let d2 = M3::from_mat4(w2[b2]) * xoay_nghi(k2, b2).transpose();
            let q = Q::from_mat3(&(d1.transpose() * d2)).normalize();
            sh = sh.max(2.0 * V3::new(q.x, q.y, q.z).length().min(1.0).asin());
        }
    }
    (sh, sv)
}

fn khu_hoi(k: &BoKhung, cd: &ChuyenDong, u: f64) -> (BoKhung, ChuyenDong) {
    let chu = ghi_bvh(k, cd, u);
    let b = doc_bvh(&chu).unwrap_or_else(|e| panic!("đọc lại BVH vừa ghi lỗi: {e:?}"));
    bvh_sang_cd(&b, u, DoiTruc::GiuNguyen)
}

#[test]
fn khu_hoi_khung_gia_co_roll() {
    for (hat, co_ngon, u) in [(0, true, 0.01), (1, true, 1.0), (2, false, 0.01), (3, true, 0.025)] {
        let k = khung_gia(hat, co_ngon, &[]);
        let cd = clip_ngau_nhien(&k, 20, hat + 7);
        let (k2, cd2) = khu_hoi(&k, &cd, u);
        cd2.kiem(&k2).unwrap();
        assert!((cd2.fps - cd.fps).abs() < 1e-4);
        let (sh, sv) = so_sanh(&k, &cd, &k2, &cd2);
        println!("khung_gia hạt {hat} ngón {co_ngon} đơn vị {u}: B={} sai hướng {sh:.3e} rad, vị trí {sv:.3e} m", k.so_xuong());
        assert!(sh <= 1e-6 && sv <= 1e-6, "hạt {hat}: {sh} rad, {sv} m");
    }
}

#[test]
fn khu_hoi_bvh_gia() {
    for (ten, chu) in bvh_hop_le() {
        for truc in [DoiTruc::GiuNguyen, DoiTruc::ZLenSangYLen] {
            let (k, cd) = bvh_sang_cd(&doc_bvh(&chu).unwrap(), 0.01, truc);
            let (k2, cd2) = khu_hoi(&k, &cd, 0.01);
            let (sh, sv) = so_sanh(&k, &cd, &k2, &cd2);
            println!("{ten} {truc:?}: sai hướng {sh:.3e} rad, vị trí {sv:.3e} m");
            assert!(sh <= 1e-6 && sv <= 1e-6, "{ten}: {sh} rad, {sv} m");
        }
    }
}

#[test]
fn khu_hoi_khoa_gimbal() {
    let k = khung_gia(4, false, &[]);
    let mut cd = ChuyenDong::nghi(&k, 4, 24.0, "gimbal");
    for f in 0..4 {
        for b in 0..k.so_xuong() {
            // R thế giới = Rz(a)·Rx(±90°)·Ry(c) → góc ZXY đúng ở khoá gimbal.
            let bx = if f % 2 == 0 { 90f64 } else { -90.0 };
            let r = Q::from_rotation_z((10.0 * b as f64).to_radians())
                * Q::from_rotation_x(bx.to_radians())
                * Q::from_rotation_y((25.0 * f as f64 - 30.0).to_radians());
            let r0 = Q::from_mat3(&xoay_nghi(&k, b)).normalize();
            let o = cd.o(f, b);
            cd.xoay[o] = (r0.inverse() * r * r0).normalize().as_quat();
        }
    }
    let (k2, cd2) = khu_hoi(&k, &cd, 0.01);
    let (sh, sv) = so_sanh(&k, &cd, &k2, &cd2);
    println!("khoá gimbal: sai hướng {sh:.3e} rad, vị trí {sv:.3e} m");
    assert!(sh <= 1e-6 && sv <= 1e-6);
}

#[test]
fn dinh_dang_ghi() {
    let k = khung_gia(5, false, &[]);
    let mut cd = clip_ngau_nhien(&k, 3, 9);
    for o in 0..cd.tinh_tien.len() {
        if o % cd.so_xuong != 0 {
            cd.tinh_tien[o] = Vec3::ZERO;
        }
    }
    cd.xoay[0] = Quat::IDENTITY;
    let chu = ghi_bvh(&k, &cd, 0.01);
    let b = doc_bvh(&chu).unwrap();
    let la = (0..k.so_xuong()).filter(|&i| k.con(i).next().is_none()).count();
    assert_eq!(b.nut.iter().filter(|n| n.cuoi.is_some()).count(), la, "End Site ở mọi xương lá");
    assert_eq!(b.nut[0].kenh.len(), 6);
    assert!(b.nut[1..].iter().all(|n| n.kenh == [KenhBvh::Zrot, KenhBvh::Xrot, KenhBvh::Yrot]));
    assert_eq!(b.so_khung, 3);
    assert!(chu.starts_with("HIERARCHY\nROOT "));
}
