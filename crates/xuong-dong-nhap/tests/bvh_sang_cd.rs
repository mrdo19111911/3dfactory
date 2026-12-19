//! DONG-6.2: `euler_sang_q` (6 thứ tự), BVH → (BoKhung, ChuyenDong) so FK BVH độc lập, ca đặc biệt
//! (vị trí sau xoay, khớp con 6 kênh, khớp 0 kênh, gốc 3 kênh), cm → m, đổi trục, và so golden Blender ≤ 0,1 mm.

use xuong_dong::xoay_tg::the_gioi_d;
use xuong_dong_nhap::gia::{bvh_hop_le, BVH_6KENH_MOI_KHOP, BVH_NHO};
use xuong_dong_nhap::kieu::*;

const X: KenhBvh = KenhBvh::Xrot;
const Y: KenhBvh = KenhBvh::Yrot;
const Z: KenhBvh = KenhBvh::Zrot;

/// Ma trận xoay quanh trục của kênh (tự nhân, không qua quaternion).
fn mr(k: KenhBvh, do_: f64) -> M3 {
    let a = do_.to_radians();
    match k {
        KenhBvh::Xrot => M3::from_rotation_x(a),
        KenhBvh::Yrot => M3::from_rotation_y(a),
        _ => M3::from_rotation_z(a),
    }
}

/// Đầu xương thế giới mọi khung (f64): [f][b].
fn dau_tg(k: &BoKhung, cd: &ChuyenDong) -> Vec<Vec<V3>> {
    (0..cd.so_khung).map(|f| the_gioi_d(k, cd, f).iter().map(|m| m.w_axis.truncate()).collect()).collect()
}

/// FK BVH độc lập theo đặc tả: G = G_cha · T(t) · R, t = kênh vị trí (thay OFFSET) hoặc OFFSET; R = tích ma trận
/// theo thứ tự kênh. Trả đầu khớp [f][j] (mét, sau đổi trục p → C·p).
fn fk_tham_chieu(b: &Bvh, u: f64, truc: DoiTruc) -> Vec<Vec<V3>> {
    let tong: usize = b.nut.iter().map(|n| n.kenh.len()).sum();
    (0..b.so_khung)
        .map(|f| {
            let mut i = f * tong;
            let mut g: Vec<M4> = Vec::new();
            for n in &b.nut {
                let (mut t, mut r) = (n.lech, M3::IDENTITY);
                for k in &n.kenh {
                    let v = b.du_lieu[i];
                    i += 1;
                    match k {
                        KenhBvh::Xpos => t.x = v,
                        KenhBvh::Ypos => t.y = v,
                        KenhBvh::Zpos => t.z = v,
                        _ => r = r * mr(*k, v),
                    }
                }
                let l = M4::from_translation(t * u) * M4::from_mat3(r);
                g.push(match n.cha {
                    Some(c) => g[c] * l,
                    None => l,
                });
            }
            g.iter()
                .map(|m| {
                    let p = m.w_axis.truncate();
                    if truc == DoiTruc::ZLenSangYLen { V3::new(p.x, p.z, -p.y) } else { p }
                })
                .collect()
        })
        .collect()
}

fn sai_max(a: &[Vec<V3>], b: &[Vec<V3>]) -> f64 {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).flat_map(|(x, y)| x.iter().zip(y).map(|(p, q)| (*p - *q).length())).fold(0.0, f64::max)
}

#[test]
fn euler_sau_thu_tu_kenh() {
    let hoan_vi = [[X, Y, Z], [X, Z, Y], [Y, X, Z], [Y, Z, X], [Z, X, Y], [Z, Y, X]];
    let goc = [[170.0, -95.0, 33.0], [90.0, 45.0, -90.0], [-179.9, 0.5, 120.0], [10.0, 20.0, 30.0]];
    let mut sai: f64 = 0.0;
    for hv in hoan_vi {
        for g in goc {
            let mong = mr(hv[0], g[0]) * mr(hv[1], g[1]) * mr(hv[2], g[2]);
            let co_vi_tri = [KenhBvh::Xpos, hv[0], KenhBvh::Ypos, hv[1], hv[2], KenhBvh::Zpos];
            for kenh in [&hv[..], &co_vi_tri[..]] {
                let m = M3::from_quat(euler_sang_q(&g, kenh));
                sai = sai.max((m - mong).to_cols_array().iter().fold(0.0, |s: f64, v| s.max(v.abs())));
            }
        }
    }
    println!("euler 6 thứ tự: sai ma trận max = {sai:.3e}");
    assert!(sai <= 1e-12, "sai {sai}");
}

#[test]
fn bvh_gia_khop_fk_tham_chieu() {
    for (ten, chu) in bvh_hop_le() {
        let b = doc_bvh(&chu).unwrap();
        for truc in [DoiTruc::GiuNguyen, DoiTruc::ZLenSangYLen] {
            let (k, cd) = bvh_sang_cd(&b, 0.01, truc);
            cd.kiem(&k).unwrap();
            let sai = sai_max(&dau_tg(&k, &cd), &fk_tham_chieu(&b, 0.01, truc));
            println!("{ten} {truc:?}: sai đầu khớp max = {sai:.3e} m");
            assert!(sai <= 1e-6, "{ten}: {sai}");
        }
    }
}

#[test]
fn cm_sang_m_va_doi_truc() {
    let b = doc_bvh(BVH_NHO).unwrap();
    let (k, cd) = bvh_sang_cd(&b, 0.01, DoiTruc::GiuNguyen);
    assert_eq!((k.so_xuong(), cd.so_khung), (2, 2));
    assert!((cd.fps as f64 - 1.0 / 0.0333333).abs() < 1e-3);
    let d = dau_tg(&k, &cd);
    assert!((d[0][0] - V3::new(0.0, 0.9, 0.0)).length() < 1e-6);
    assert!((d[0][1] - V3::new(0.0, 1.0, 0.0)).length() < 1e-6);
    assert!((k.xuong[1].dai - 0.1).abs() < 1e-6, "xương Spine dài tới End Site");
    let (kz, cdz) = bvh_sang_cd(&b, 0.01, DoiTruc::ZLenSangYLen);
    assert!((dau_tg(&kz, &cdz)[0][0] - V3::new(0.0, 0.0, -0.9)).length() < 1e-6);
}

#[test]
fn khop_con_6_kenh_thay_offset() {
    let (k, cd) = bvh_sang_cd(&doc_bvh(BVH_6KENH_MOI_KHOP).unwrap(), 0.01, DoiTruc::GiuNguyen);
    let d = dau_tg(&k, &cd);
    assert!((d[1][0] - V3::new(0.05, 0.9, 0.0)).length() < 1e-6);
    assert!((d[1][1] - V3::new(0.05, 1.01, 0.0)).length() < 1e-6, "Spine = gốc + kênh (0, 11, 0) cm");
}

const VI_TRI_SAU: &str = "HIERARCHY\nROOT Hips\n{\n OFFSET 0 90 0\n CHANNELS 6 Zrotation Xrotation Yrotation Xposition Yposition Zposition\n JOINT Mid\n {\n  OFFSET 0 10 0\n  CHANNELS 0\n  JOINT Tip\n  {\n   OFFSET 0 10 0\n   CHANNELS 3 Zrotation Xrotation Yrotation\n   End Site\n   {\n    OFFSET 0 5 0\n   }\n  }\n }\n}\nMOTION\nFrames: 2\nFrame Time: 0.05\n0 0 0 0 90 0 0 0 0\n90 0 0 1 2 3 0 30 0\n";

#[test]
fn vi_tri_sau_xoay_va_khop_0_kenh() {
    let b = doc_bvh(VI_TRI_SAU).unwrap();
    let (k, cd) = bvh_sang_cd(&b, 0.01, DoiTruc::GiuNguyen);
    cd.kiem(&k).unwrap();
    let d = dau_tg(&k, &cd);
    assert!((d[1][0] - V3::new(0.01, 0.02, 0.03)).length() < 1e-6, "gốc = kênh vị trí");
    assert!((d[1][1] - V3::new(-0.09, 0.02, 0.03)).length() < 1e-6, "Rz(90°)·(0, 0,1, 0)");
    assert!((d[1][2] - V3::new(-0.19, 0.02, 0.03)).length() < 1e-6);
    assert!(cd.xoay[cd.o(1, 1)].abs_diff_eq(glam::Quat::IDENTITY, 1e-7), "khớp 0 kênh không xoay");
    assert!(sai_max(&d, &fk_tham_chieu(&b, 0.01, DoiTruc::GiuNguyen)) <= 1e-6);
}

#[test]
fn so_golden_blender() {
    for ca in ["nguoi_zxy", "nguoi_yxz", "nho_xyz", "zlen_zyx"] {
        let Some(v) = xuong_vang::nap::nap("dong", &format!("bvh_{ca}")).unwrap() else {
            panic!("thiếu golden Blender dong/bvh_{ca}.npz — sinh lại bằng script Python của DONG-6.2 trước khi chạy test");
        };
        let tep = v.chuoi("vao.tep_bvh").unwrap()[0].clone();
        let chu = std::fs::read_to_string(xuong_vang::nap::thu_muc_goc().join("dong").join(&tep)).unwrap();
        let truc = match v.chuoi("vao.truc").unwrap()[0].as_str() {
            "z_len_sang_y_len" => DoiTruc::ZLenSangYLen,
            _ => DoiTruc::GiuNguyen,
        };
        let u = v.f64("vao.don_vi_m").unwrap()[0];
        let (k, cd) = bvh_sang_cd(&doc_bvh(&chu).unwrap(), u, truc);
        let ten = v.chuoi("ra.ten_xuong").unwrap();
        let vt = v.f64("ra.vi_tri").unwrap();
        assert_eq!(vt.len(), cd.so_khung * ten.len() * 3);
        assert!((cd.fps as f64 / v.f64("ra.fps").unwrap()[0] - 1.0).abs() < 1e-6);
        let d = dau_tg(&k, &cd);
        let mut sai: f64 = 0.0;
        for f in 0..cd.so_khung {
            for (j, t) in ten.iter().enumerate() {
                let o = (f * ten.len() + j) * 3;
                let b = k.vi_tri(t).unwrap_or_else(|| panic!("{ca}: thiếu xương {t}"));
                sai = sai.max((d[f][b] - V3::new(vt[o], vt[o + 1], vt[o + 2])).length());
            }
        }
        println!("golden Blender {ca}: F={} B={} sai vị trí khớp max = {:.4} mm", cd.so_khung, ten.len(), sai * 1e3);
        assert!(sai <= 1e-4, "{ca}: {sai} m");
    }
}
