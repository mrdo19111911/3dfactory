//! Kiểm độc lập DONG-6.2 (agent kiểm): FK BVH TỰ VIẾT (ma trận 3×3, không dùng quaternion/đường của crate) so với
//! (a) golden Blender ≤ 0,1 mm, (b) `bvh_sang_cd` + FK lõi trên BVH ngẫu nhiên đủ 6 thứ tự Euler + trục z lên;
//! khứ hồi ghi→đọc (vị trí ≤ 1e-6 m, xoay ≤ 1e-6 rad, có khoá gimbal); ca xấu không panic.
use std::panic::{catch_unwind, AssertUnwindSafe};
use xuong_dong::gia::khung_gia;
use xuong_dong::xoay_tg::the_gioi_d;
use xuong_dong_nhap::kieu::*;

const CA: [&str; 4] = ["nguoi_zxy", "nguoi_yxz", "nho_xyz", "zlen_zyx"];

/// FK BVH độc lập: vị trí thế giới (mét, hệ glTF) của mọi khớp ở khung `f`. R = tích ma trận theo thứ tự kênh.
fn fk_bvh(b: &Bvh, u: f64, zlen: bool, f: usize) -> Vec<V3> {
    let tong: usize = b.nut.iter().map(|n| n.kenh.len()).sum();
    let hang = &b.du_lieu[f * tong..(f + 1) * tong];
    let (mut i, mut ra, mut g): (usize, Vec<V3>, Vec<(V3, M3)>) = (0, vec![], vec![]);
    for n in &b.nut {
        let (mut t, mut r, mut co_pos) = (n.lech, M3::IDENTITY, false);
        for k in &n.kenh {
            let v = hang[i];
            i += 1;
            match k {
                KenhBvh::Xpos | KenhBvh::Ypos | KenhBvh::Zpos => {
                    if !co_pos {
                        t = V3::ZERO; // có kênh vị trí → giá trị kênh THAY OFFSET (đủ 3 trục trong ca thử)
                        co_pos = true;
                    }
                    match k { KenhBvh::Xpos => t.x = v, KenhBvh::Ypos => t.y = v, _ => t.z = v }
                }
                KenhBvh::Xrot => r = r * M3::from_rotation_x(v.to_radians()),
                KenhBvh::Yrot => r = r * M3::from_rotation_y(v.to_radians()),
                KenhBvh::Zrot => r = r * M3::from_rotation_z(v.to_radians()),
            }
        }
        let (pc, rc) = n.cha.map_or((V3::ZERO, M3::IDENTITY), |c| g[c]);
        g.push((pc + rc * t, rc * r));
    }
    for (p, _) in &g {
        let p = *p * u;
        ra.push(if zlen { V3::new(p.x, p.z, -p.y) } else { p });
    }
    ra
}

fn dau_cd(k: &BoKhung, cd: &ChuyenDong, f: usize) -> Vec<V3> {
    the_gioi_d(k, cd, f).iter().map(|m| m.w_axis.truncate()).collect()
}

fn doc_golden(ca: &str) -> (Bvh, f64, DoiTruc, xuong_vang::kieu::Vang) {
    let v = xuong_vang::nap::nap("dong", &format!("bvh_{ca}")).unwrap().unwrap_or_else(|| panic!("THIẾU golden bvh_{ca}.npz"));
    let tep = v.chuoi("vao.tep_bvh").unwrap()[0].clone();
    let chu = std::fs::read_to_string(xuong_vang::nap::thu_muc_goc().join("dong").join(tep)).unwrap();
    let truc = if v.chuoi("vao.truc").unwrap()[0] == "z_len_sang_y_len" { DoiTruc::ZLenSangYLen } else { DoiTruc::GiuNguyen };
    let u = v.f64("vao.don_vi_m").unwrap()[0];
    (doc_bvh(&chu).unwrap(), u, truc, v)
}

#[test]
fn fk_tu_viet_va_rust_so_golden_blender() {
    for ca in CA {
        let (b, u, truc, v) = doc_golden(ca);
        let (k, cd) = bvh_sang_cd(&b, u, truc);
        let vt = v.f64("ra.vi_tri").unwrap();
        let nb = b.nut.len();
        assert_eq!(vt.len(), cd.so_khung * nb * 3, "{ca}");
        let (mut m_tay, mut m_rust) = (0f64, 0f64);
        for f in 0..cd.so_khung {
            let (a, c) = (fk_bvh(&b, u, truc == DoiTruc::ZLenSangYLen, f), dau_cd(&k, &cd, f));
            for j in 0..nb {
                let g = V3::from_slice(&vt[(f * nb + j) * 3..]);
                m_tay = m_tay.max((a[j] - g).length());
                m_rust = m_rust.max((c[j] - g).length());
            }
        }
        println!("{ca}: F={} B={nb}: FK tự viết vs Blender {:.5} mm; Rust vs Blender {:.5} mm", cd.so_khung, m_tay * 1e3, m_rust * 1e3);
        assert!(m_tay <= 1e-4 && m_rust <= 1e-4, "{ca}");
    }
}

/// Số giả ngẫu nhiên tất định (LCG).
struct Ngau(u64);
impl Ngau {
    fn u(&mut self, a: f64, b: f64) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        a + (b - a) * ((self.0 >> 11) as f64 / (1u64 << 53) as f64)
    }
}

/// BVH ngẫu nhiên: cây 9 khớp, thứ tự Euler ngẫu nhiên từng khớp, kênh vị trí ở gốc (trước hoặc sau kênh xoay) và ở 1 khớp con.
fn bvh_ngau_nhien(seed: u64) -> String {
    let mut r = Ngau(seed);
    let cha = [None, Some(0), Some(1), Some(2), Some(1), Some(4), Some(0), Some(6), Some(7)];
    let perm = ["XYZ", "XZY", "YXZ", "YZX", "ZXY", "ZYX"];
    let (mut kenh, mut off): (Vec<Vec<String>>, Vec<[f64; 3]>) = (vec![], vec![]);
    for j in 0..9 {
        let mut ks: Vec<String> = perm[(r.u(0.0, 5.999)) as usize].chars().map(|c| format!("{c}rotation")).collect();
        if j == 0 || j == 3 {
            let pos: Vec<String> = ["Xposition", "Yposition", "Zposition"].iter().map(|s| s.to_string()).collect();
            if j == 0 && r.u(0.0, 1.0) < 0.5 { ks.extend(pos) } else { ks.splice(0..0, pos); }
        }
        kenh.push(ks);
        off.push([r.u(-12.0, 12.0), r.u(-12.0, 12.0), r.u(-12.0, 12.0)]);
    }
    let mut s = String::from("HIERARCHY\n");
    fn ghi(j: usize, cha: &[Option<usize>], kenh: &[Vec<String>], off: &[[f64; 3]], s: &mut String) {
        s.push_str(&format!("{} n{j}\n{{\nOFFSET {} {} {}\nCHANNELS {} {}\n", if j == 0 { "ROOT" } else { "JOINT" }, off[j][0], off[j][1], off[j][2], kenh[j].len(), kenh[j].join(" ")));
        let con: Vec<usize> = (0..cha.len()).filter(|&c| cha[c] == Some(j)).collect();
        if con.is_empty() { s.push_str("End Site\n{\nOFFSET 0 6 0\n}\n"); }
        for c in con { ghi(c, cha, kenh, off, s); }
        s.push_str("}\n");
    }
    ghi(0, &cha, &kenh, &off, &mut s);
    s.push_str("MOTION\nFrames: 6\nFrame Time: 0.0333333\n");
    // Thứ tự dòng dữ liệu = thứ tự khớp xuất hiện trong văn bản (DFS) — cha ở trên đã là DFS? Cây trên: 0,1,2,3,4,5,6,7,8 KHÔNG phải DFS; tính lại.
    fn dfs(j: usize, cha: &[Option<usize>], o: &mut Vec<usize>) {
        o.push(j);
        for c in (0..cha.len()).filter(|&c| cha[c] == Some(j)) { dfs(c, cha, o); }
    }
    let mut thu_tu = vec![];
    dfs(0, &cha, &mut thu_tu);
    for _ in 0..6 {
        let row: Vec<String> = thu_tu.iter().flat_map(|&j| kenh[j].iter().map(|k| if k.contains("pos") { r.u(-30.0, 30.0) } else { r.u(-175.0, 175.0) }).collect::<Vec<_>>()).map(|x| x.to_string()).collect();
        s.push_str(&row.join(" "));
        s.push('\n');
    }
    s
}

#[test]
fn bvh_ngau_nhien_6_thu_tu_euler_fk_tu_viet() {
    let mut m = 0f64;
    for seed in 1..=40u64 {
        let chu = bvh_ngau_nhien(seed);
        let b = doc_bvh(&chu).unwrap_or_else(|e| panic!("seed {seed}: {e:?}"));
        for (zlen, truc) in [(false, DoiTruc::GiuNguyen), (true, DoiTruc::ZLenSangYLen)] {
            let (k, cd) = bvh_sang_cd(&b, 0.01, truc);
            for f in 0..6 {
                let (a, c) = (fk_bvh(&b, 0.01, zlen, f), dau_cd(&k, &cd, f));
                for j in 0..9 {
                    m = m.max((a[j] - c[j]).length());
                }
            }
        }
    }
    println!("40 BVH ngẫu nhiên × 2 trục × 6 khung × 9 khớp: Rust vs FK tự viết lệch lớn nhất {:.3e} m", m);
    assert!(m < 1e-5);
}

fn goc_q(a: Q, b: Q) -> f64 {
    let d = a.conjugate() * b;
    2.0 * V3::new(d.x, d.y, d.z).length().atan2(d.w.abs())
}
/// Độ lệch xoay thế giới W·R0ᵀ của xương `i` (không phụ thuộc roll).
fn delta_tg(k: &BoKhung, cd: &ChuyenDong, f: usize, i: usize) -> Q {
    let w = the_gioi_d(k, cd, f)[i];
    let r0 = M3::from_mat4(k.xuong[i].nghi.as_dmat4());
    Q::from_mat3(&(M3::from_mat4(w) * r0.transpose())).normalize()
}

/// Khứ hồi ghi→đọc trên khung giả 23 xương (roll ngẫu nhiên ≠ roll BVH) với chuyển động ngẫu nhiên + khoá gimbal + tịnh tiến.
#[test]
fn khu_hoi_ghi_doc_khung_gia() {
    for u in [1.0, 0.01] {
        let k = khung_gia(3, true, &[]);
        let n = k.so_xuong();
        let mut cd = ChuyenDong::nghi(&k, 9, 25.0, "kiem");
        cd.lap = false;
        let mut r = Ngau(7);
        for f in 0..9 {
            for i in 0..n {
                let ax = V3::new(r.u(-1.0, 1.0), r.u(-1.0, 1.0), r.u(-1.0, 1.0)).normalize();
                let mut q = Q::from_axis_angle(ax, r.u(-3.1, 3.1));
                if f == 3 { q = Q::from_axis_angle(V3::X, std::f64::consts::FRAC_PI_2) } // gimbal: cos b = 0 (ở hệ BVH tuỳ roll)
                if f == 4 && i % 2 == 0 { q = Q::IDENTITY }
                let o = cd.o(f, i);
                cd.xoay[o] = q.as_quat();
                if i == 0 || i == 5 || i == 11 { cd.tinh_tien[o] = glam::Vec3::new(r.u(-0.3, 0.3) as f32, r.u(-0.3, 0.3) as f32, r.u(-0.3, 0.3) as f32); }
            }
        }
        let chu = ghi_bvh(&k, &cd, u);
        let (k2, cd2) = bvh_sang_cd(&doc_bvh(&chu).expect("BVH ghi ra phải đọc lại được"), u, DoiTruc::GiuNguyen);
        assert_eq!((cd2.so_khung, k2.so_xuong()), (9, n));
        assert!((cd2.fps / cd.fps - 1.0).abs() < 1e-6, "fps {} vs {}", cd2.fps, cd.fps);
        let (mut mp, mut mr, mut mn) = (0f64, 0f64, 0f64);
        for i in 0..n {
            let i2 = k2.vi_tri(&k.xuong[i].ten).unwrap_or_else(|| panic!("mất xương {}", k.xuong[i].ten));
            mn = mn.max((k.dau(i) - k2.dau(i2)).length() as f64);
            for f in 0..9 {
                mp = mp.max((the_gioi_d(&k, &cd, f)[i].w_axis.truncate() - the_gioi_d(&k2, &cd2, f)[i2].w_axis.truncate()).length());
                mr = mr.max(goc_q(delta_tg(&k, &cd, f, i), delta_tg(&k2, &cd2, f, i2)));
            }
        }
        println!("khứ hồi (đơn vị {u}): nghỉ {mn:.2e} m; vị trí {mp:.2e} m; xoay thế giới {mr:.2e} rad");
        assert!(mn < 1e-6 && mp < 1e-6 && mr < 1e-6);
    }
}

/// Khứ hồi trên golden Blender: chuyển động cục bộ (xoay, tịnh tiến) quay lại ≤ 1e-6.
#[test]
fn khu_hoi_ghi_doc_golden() {
    for ca in CA {
        let (b, u, truc, _) = doc_golden(ca);
        let (k, cd) = bvh_sang_cd(&b, u, truc);
        let (k2, cd2) = bvh_sang_cd(&doc_bvh(&ghi_bvh(&k, &cd, u)).unwrap(), u, DoiTruc::GiuNguyen);
        let (mut mr, mut mt) = (0f64, 0f64);
        for i in 0..k.so_xuong() {
            let i2 = k2.vi_tri(&k.xuong[i].ten).unwrap();
            for f in 0..cd.so_khung {
                mr = mr.max(goc_q(delta_tg(&k, &cd, f, i), delta_tg(&k2, &cd2, f, i2)));
                mt = mt.max((the_gioi_d(&k, &cd, f)[i].w_axis - the_gioi_d(&k2, &cd2, f)[i2].w_axis).abs().max_element());
            }
        }
        println!("khứ hồi {ca}: xoay thế giới {mr:.2e} rad, vị trí {mt:.2e} m");
        assert!(mr < 1e-6 && mt < 1e-6, "{ca}");
    }
}

fn khong_panic<T>(ten: &str, f: impl FnOnce() -> T) -> Option<T> {
    let r = catch_unwind(AssertUnwindSafe(f));
    println!("{ten}: {}", if r.is_ok() { "không panic" } else { "PANIC" });
    r.ok()
}

#[test]
fn ca_xau_ghi_nhan_panic() {
    let nut = |ten: &str, cha, lech: V3| NutBvh { ten: ten.into(), cha, lech, kenh: vec![KenhBvh::Zrot, KenhBvh::Xrot, KenhBvh::Yrot], cuoi: None };
    let tot = Bvh { nut: vec![nut("a", None, V3::ZERO), nut("b", Some(0), V3::Y)], so_khung: 2, giay_moi_khung: 0.03, du_lieu: vec![0.0; 12] };
    let mut loi = 0;
    let mut chay = |ten: &str, b: Bvh, u: f64| loi += khong_panic(ten, || bvh_sang_cd(&b, u, DoiTruc::GiuNguyen)).is_none() as usize;
    chay("rỗng", Bvh::default(), 0.01);
    chay("0 khung", Bvh { so_khung: 0, du_lieu: vec![], ..tot.clone() }, 0.01);
    chay("dữ liệu ngắn", Bvh { du_lieu: vec![1.0; 4], ..tot.clone() }, 0.01);
    chay("so_khung lớn, dữ liệu rỗng", Bvh { so_khung: 1000, du_lieu: vec![], ..tot.clone() }, 0.01);
    chay("offset NaN", Bvh { nut: vec![nut("a", None, V3::NAN), nut("b", Some(0), V3::Y)], ..tot.clone() }, 0.01);
    chay("offset inf", Bvh { nut: vec![nut("a", None, V3::INFINITY), nut("b", Some(0), V3::Y)], ..tot.clone() }, 0.01);
    chay("offset 0 toàn bộ", Bvh { nut: vec![nut("a", None, V3::ZERO), nut("b", Some(0), V3::ZERO)], ..tot.clone() }, 0.01);
    chay("tên trùng", Bvh { nut: vec![nut("a", None, V3::ZERO), nut("a", Some(0), V3::Y), nut("a_1", Some(1), V3::Y)], du_lieu: vec![0.0; 18], ..tot.clone() }, 0.01);
    chay("dữ liệu NaN", Bvh { du_lieu: vec![f64::NAN; 12], ..tot.clone() }, 0.01);
    chay("góc 1e300", Bvh { du_lieu: vec![1e300; 12], ..tot.clone() }, 0.01);
    for u in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        chay(&format!("đơn vị {u}"), tot.clone(), u);
    }
    for g in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        chay(&format!("giây/khung {g}"), Bvh { giay_moi_khung: g, ..tot.clone() }, 0.01);
    }
    chay("cha trỏ về sau", Bvh { nut: vec![nut("a", Some(1), V3::ZERO), nut("b", None, V3::Y)], ..tot.clone() }, 0.01);
    // ghi_bvh: khung rỗng, cd lệch xương, fps xấu, tên có khoảng trắng.
    let (k, cd) = bvh_sang_cd(&tot, 0.01, DoiTruc::GiuNguyen);
    for (ten, c) in [("fps 0", ChuyenDong { fps: 0.0, ..cd.clone() }), ("fps NaN", ChuyenDong { fps: f32::NAN, ..cd.clone() }), ("cd ít xương", ChuyenDong { so_xuong: 1, ..cd.clone() }), ("cd 0 khung", ChuyenDong { so_khung: 0, ..cd.clone() })] {
        loi += khong_panic(ten, || ghi_bvh(&k, &c, 0.01)).is_none() as usize;
    }
    loi += khong_panic("ghi khung rỗng", || ghi_bvh(&BoKhung::rong(), &ChuyenDong::nghi(&BoKhung::rong(), 0, 30.0, "x"), 0.01)).is_none() as usize;
    for u in [0.0, f64::NAN, -2.0] {
        loi += khong_panic(&format!("ghi đơn vị {u}"), || ghi_bvh(&k, &cd, u)).is_none() as usize;
    }
    // Qua đường văn bản thật: OFFSET nan/inf có lọt qua doc_bvh rồi làm bvh_sang_cd panic không?
    for off in ["nan 0 0", "inf 0 0", "1e999 0 0"] {
        let chu = format!("HIERARCHY\nROOT a\n{{\nOFFSET {off}\nCHANNELS 3 Zrotation Xrotation Yrotation\nEnd Site\n{{\nOFFSET 0 1 0\n}}\n}}\nMOTION\nFrames: 1\nFrame Time: 0.03\n0 0 0\n");
        match doc_bvh(&chu) {
            Err(e) => println!("văn bản OFFSET {off}: doc_bvh từ chối ({e:?})"),
            Ok(b) => loi += khong_panic(&format!("văn bản OFFSET {off}: doc_bvh nhận → bvh_sang_cd"), || bvh_sang_cd(&b, 0.01, DoiTruc::GiuNguyen)).is_none() as usize * 100,
        }
    }
    println!("TỔNG ca panic: {loi} (+100 mỗi ca văn bản lọt)");
    assert_eq!(loi, 0, "sau sửa 2026-12-11 không ca nào được panic ({loi})");
}
