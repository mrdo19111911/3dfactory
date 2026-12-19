//! Kiểm độc lập XEM-0.5: (1) kiểu Trs/Da/Hinh/KenhXuong/HoatAnh/TuThe của xuong-xem LÀ kiểu của xuong-kieu;
//! (2) lệch đỉnh gắn da so với đường lõi (lbs_dinh) ≤ 1e-6 m — rig ngẫu nhiên cỡ người + nguoi_khung.glb;
//! (3) lay_mau khớp lõi với hoạt ảnh hợp lệ, không panic với hoạt ảnh hỏng; (4) mọi file src/ và tests/ (trừ kiem_*) ≤ 300 dòng.
use glam::{Mat4, Quat, Vec3};
use std::path::{Path, PathBuf};
use xuong_xem::da::{cong_hinh, gan_da, the_gioi};
use xuong_xem::hoat::lay_mau;
use xuong_xem::kieu::*;

const NGUOI: &str = "D:/single-person-v4/xuong/luong/ra/nguoi_khung/nguoi_khung.glb";

struct Ng(u64);
impl Ng {
    fn f(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 40) as f32) / (1u64 << 24) as f32
    }
    fn n(&mut self, t: usize) -> usize {
        ((self.f() * t as f32) as usize).min(t - 1)
    }
    fn v(&mut self, k: f32) -> Vec3 {
        Vec3::new(self.f() - 0.5, self.f() - 0.5, self.f() - 0.5) * k
    }
    fn q(&mut self) -> Quat {
        Quat::from_euler(glam::EulerRot::XYZ, self.f() * 3.0, self.f() * 3.0, self.f() * 3.0)
    }
}

/// Rig cỡ người (đỉnh trong ~±0.9 m): cây xương sâu (cha = i-1 hoặc ngẫu nhiên gần), 1..=k xương/đỉnh.
fn rig(seed: u64, nd: usize, nx: usize, k: usize, sau: bool) -> NhanVat {
    let mut g = Ng(seed);
    let dinh: Vec<Vec3> = (0..nd).map(|_| g.v(1.8)).collect();
    let mut tg: Vec<Mat4> = vec![];
    let mut xuong = vec![];
    for i in 0..nx {
        let cha = if i == 0 { None } else if sau { Some(i - 1) } else { Some(g.n(i)) };
        let nghi = Trs { t: g.v(0.4), r: g.q(), s: Vec3::ONE + g.v(0.1) };
        let m = cha.map_or(Mat4::IDENTITY, |c| tg[c]) * nghi.ma_tran();
        tg.push(m);
        xuong.push(Xuong { ten: format!("x{i}"), cha, nghi, nghich_gan: m.inverse() });
    }
    let mut da = Da { con_tro: vec![0], ..Default::default() };
    for _ in 0..nd {
        let m = 1 + g.n(k);
        let ws: Vec<f32> = (0..m).map(|_| g.f() + 0.01).collect();
        let tong: f32 = ws.iter().sum();
        for w in ws {
            da.xuong.push(g.n(nx) as u32);
            da.trong_so.push(w / tong);
        }
        da.con_tro.push(da.xuong.len() as u32);
    }
    let hinh = (0..5).map(|h| Hinh { ten: format!("h{h}"), chi_so: (0..40).map(|_| g.n(nd) as u32).collect(), delta: (0..40).map(|_| g.v(0.05)).collect() }).collect();
    NhanVat { ten: "k".into(), dinh, tam: vec![], xuong, da: Some(da), hinh, hoat_anh: vec![] }
}

fn tu_the(nv: &NhanVat, hat: u64, dam: f32) -> TuThe {
    let mut g = Ng(hat);
    let mut tt = nv.tu_the_nghi();
    for c in &mut tt.cuc_bo {
        c.r = (c.r * Quat::from_euler(glam::EulerRot::XYZ, (g.f() - 0.5) * dam, (g.f() - 0.5) * dam, (g.f() - 0.5) * dam)).normalize();
        c.t += g.v(0.05);
    }
    tt.hinh.iter_mut().for_each(|h| *h = g.f());
    tt
}

fn lech(nv: &NhanVat, tt: &TuThe) -> f32 {
    let mut ra = LuoiRa::default();
    gan_da(nv, tt, &mut ra);
    let da = nv.da.as_ref().unwrap();
    let mut goc = vec![];
    cong_hinh(nv, tt, &mut goc);
    let ma: Vec<Mat4> = the_gioi(nv, tt).iter().zip(&nv.xuong).map(|(t, x)| *t * x.nghich_gan).collect();
    let mut loi = vec![];
    xuong_kieu::lbs::lbs_dinh(&goc, da, &ma, &mut loi);
    ra.dinh.iter().zip(&loi).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max)
}

#[test]
fn kieu_la_kieu_cua_xuong_kieu() {
    // Gán chéo hai hướng: biên dịch được ⇔ cùng một kiểu.
    let a: xuong_kieu::kieu::Trs = Trs::DON_VI;
    let _: Trs = a;
    let _: Da = xuong_kieu::kieu::Da::default();
    let _: xuong_kieu::kieu::Hinh = Hinh::default();
    let _: xuong_kieu::kieu::KenhXuong = KenhXuong::default();
    let _: xuong_kieu::kieu::HoatAnh = HoatAnh::default();
    let _: xuong_kieu::kieu::TuThe = TuThe::default();
    // và hàm lõi nhận thẳng kiểu của xem
    let nv = rig(1, 50, 5, 3, false);
    let mut tt = TuThe::default();
    xuong_kieu::doi_hoat::lay_mau_nghi(&[Trs::DON_VI; 5], 0, &HoatAnh::default(), 0.0, &mut tt);
    assert_eq!(nv.xuong.len(), 5);
}

#[test]
fn lech_dinh_so_voi_loi_duoi_1e6() {
    let mut lon = 0.0f32;
    let mut bao = vec![];
    for (seed, nd, nx, k, sau) in [(1u64, 3000usize, 30usize, 4usize, false), (2, 3000, 60, 12, false), (3, 2000, 25, 8, true), (4, 4000, 100, 6, false), (5, 1500, 15, 16, true)] {
        let nv = rig(seed, nd, nx, k, sau);
        let mut m = 0.0f32;
        for hat in 0..8 {
            m = m.max(lech(&nv, &tu_the(&nv, hat + seed * 100, [0.0, 0.3, 1.0, 2.5][hat as usize % 4])));
        }
        bao.push(format!("seed {seed} ({nd} đỉnh, {nx} xương, ≤{k}/đỉnh, sâu={sau}): {m:.3e}"));
        lon = lon.max(m);
    }
    println!("[XEM-0.5] lệch đỉnh gắn da / lõi (rig cỡ người):\n  {}", bao.join("\n  "));
    if Path::new(NGUOI).exists() {
        let nv = xuong_xem::doc::doc_glb(Path::new(NGUOI)).expect("đọc glb");
        let mut m = lech(&nv, &nv.tu_the_nghi());
        for ha in &nv.hoat_anh {
            for k in 0..ha.so_khung.min(60) {
                let mut tt = TuThe::default();
                lay_mau(&nv, ha, (k as f32 + 0.37) / ha.fps.max(1.0), &mut tt);
                m = m.max(lech(&nv, &tt));
            }
        }
        println!("[XEM-0.5] nguoi_khung.glb ({} đỉnh, {} xương, {} hoạt ảnh): lệch lớn nhất {m:.3e} m", nv.dinh.len(), nv.xuong.len(), nv.hoat_anh.len());
        lon = lon.max(m);
    }
    assert!(lon <= 1e-6, "lệch đỉnh lớn nhất {lon:.3e} m > 1e-6 m");
}

fn hoat_hop_le(g: &mut Ng, nv: &NhanVat, so_khung: usize) -> HoatAnh {
    let kenh = (0..nv.xuong.len()).filter(|i| i % 2 == 0).map(|i| KenhXuong {
        xuong: i,
        t: Some((0..so_khung).map(|_| g.v(0.3)).collect()),
        r: Some((0..so_khung).map(|_| g.q()).collect()),
        s: (i % 4 == 0).then(|| (0..so_khung).map(|_| Vec3::ONE + g.v(0.2)).collect()),
    }).collect();
    HoatAnh { ten: "h".into(), fps: 30.0, so_khung, kenh, hinh: vec![(1, (0..so_khung).map(|_| g.f()).collect())] }
}

#[test]
fn lay_mau_khop_loi_voi_hoat_anh_hop_le() {
    let nv = rig(7, 100, 12, 4, false);
    let mut g = Ng(9);
    let mut lon = 0.0f32;
    let nghi: Vec<Trs> = nv.xuong.iter().map(|x| x.nghi).collect();
    for so_khung in [1usize, 2, 7, 60] {
        let ha = hoat_hop_le(&mut g, &nv, so_khung);
        for _ in 0..200 {
            let giay = (g.f() - 0.3) * 4.0 * ha.dai_giay().max(1.0);
            let (mut a, mut b) = (TuThe::default(), TuThe::default());
            lay_mau(&nv, &ha, giay, &mut a);
            xuong_kieu::doi_hoat::lay_mau_nghi(&nghi, nv.hinh.len(), &ha, giay, &mut b);
            assert_eq!((a.cuc_bo.len(), a.hinh.len()), (b.cuc_bo.len(), b.hinh.len()));
            for (x, y) in a.cuc_bo.iter().zip(&b.cuc_bo) {
                lon = lon.max(x.t.distance(y.t)).max(x.s.distance(y.s)).max((x.r - y.r).length().min((x.r + y.r).length()));
            }
            for (x, y) in a.hinh.iter().zip(&b.hinh) {
                lon = lon.max((x - y).abs());
            }
        }
    }
    println!("[XEM-0.5] lay_mau vs lay_mau_nghi (hợp lệ, 800 mẫu): lệch lớn nhất {lon:.3e}");
    assert!(lon <= 1e-6, "{lon}");
}

#[test]
fn hoat_anh_hong_khong_panic() {
    let nv = rig(8, 60, 10, 3, false);
    let mut g = Ng(3);
    let q = |n: usize| Some((0..n).map(|_| Quat::IDENTITY).collect::<Vec<_>>());
    let v = |n: usize| Some((0..n).map(|_| Vec3::X).collect::<Vec<_>>());
    let ca: Vec<(&str, HoatAnh)> = vec![
        ("t ngắn hơn", HoatAnh { ten: "a".into(), fps: 30.0, so_khung: 10, kenh: vec![KenhXuong { xuong: 0, t: v(3), r: q(10), s: None }], hinh: vec![] }),
        ("r rỗng", HoatAnh { ten: "a".into(), fps: 30.0, so_khung: 10, kenh: vec![KenhXuong { xuong: 1, t: None, r: q(0), s: v(9) }], hinh: vec![] }),
        ("mọi kênh ngắn 1", HoatAnh { ten: "a".into(), fps: 30.0, so_khung: 5, kenh: (0..10).map(|i| KenhXuong { xuong: i, t: v(1), r: q(1), s: v(1) }).collect(), hinh: vec![(0, vec![0.5]), (1, vec![])] }),
        ("xương ngoài phạm vi", HoatAnh { ten: "a".into(), fps: 30.0, so_khung: 4, kenh: vec![KenhXuong { xuong: 999, t: v(4), r: q(4), s: v(4) }, KenhXuong { xuong: usize::MAX, t: v(4), r: None, s: None }], hinh: vec![(77, vec![0.0; 4])] }),
        ("so_khung = 0", HoatAnh { ten: "a".into(), fps: 30.0, so_khung: 0, kenh: vec![KenhXuong { xuong: 0, t: v(0), r: q(0), s: None }], hinh: vec![] }),
        ("fps = 0", HoatAnh { ten: "a".into(), fps: 0.0, so_khung: 3, kenh: vec![KenhXuong { xuong: 0, t: v(3), r: q(3), s: None }], hinh: vec![] }),
        ("fps NaN", HoatAnh { ten: "a".into(), fps: f32::NAN, so_khung: 3, kenh: vec![KenhXuong { xuong: 0, t: v(3), r: q(3), s: None }], hinh: vec![] }),
        ("fps âm", HoatAnh { ten: "a".into(), fps: -30.0, so_khung: 3, kenh: vec![], hinh: vec![] }),
        ("so_khung khổng lồ, kênh ngắn", HoatAnh { ten: "a".into(), fps: 30.0, so_khung: usize::MAX / 2, kenh: vec![KenhXuong { xuong: 0, t: v(2), r: q(2), s: None }], hinh: vec![] }),
        ("quaternion 0 / NaN", HoatAnh { ten: "a".into(), fps: 30.0, so_khung: 2, kenh: vec![KenhXuong { xuong: 0, t: Some(vec![Vec3::NAN; 2]), r: Some(vec![Quat::from_xyzw(0.0, 0.0, 0.0, 0.0), Quat::from_xyzw(f32::NAN, 0.0, 0.0, 1.0)]), s: Some(vec![Vec3::ZERO; 2]) }], hinh: vec![(0, vec![f32::NAN, f32::INFINITY])] }),
    ];
    let mut so = 0;
    for (ten, ha) in &ca {
        for giay in [0.0f32, 0.05, 1.0, -1.0, 1e9, -1e9, f32::NAN, f32::INFINITY, f32::NEG_INFINITY, f32::MAX, f32::MIN_POSITIVE] {
            let mut tt = TuThe::default();
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| lay_mau(&nv, ha, giay, &mut tt)));
            assert!(r.is_ok(), "panic: '{ten}' giay {giay}");
            assert_eq!((tt.cuc_bo.len(), tt.hinh.len()), (nv.xuong.len(), nv.hinh.len()), "'{ten}' giay {giay}: độ dài TuThe sai");
            so += 1;
            // xương không có kênh đầy đủ giữ nguyên nghỉ khi dữ liệu hỏng ở kênh đó
            if *ten == "t ngắn hơn" && giay.is_finite() {
                assert_eq!(tt.cuc_bo[3].t, nv.xuong[3].nghi.t, "xương không kênh phải giữ nghỉ");
            }
            // gắn da với tư thế đó cũng không panic
            let mut ra = LuoiRa::default();
            gan_da(&nv, &tt, &mut ra);
        }
    }
    // dùng lại `ra` có sẵn nhiều lần với kích cỡ khác nhau
    let mut tt = TuThe { cuc_bo: vec![Trs::DON_VI; 500], hinh: vec![1.0; 500] };
    lay_mau(&nv, &ca[0].1, 0.1, &mut tt);
    assert_eq!((tt.cuc_bo.len(), tt.hinh.len()), (nv.xuong.len(), nv.hinh.len()));
    let _ = g.f();
    println!("[XEM-0.5] hoạt ảnh hỏng: {so} tổ hợp (10 kiểu hỏng × 11 giây), 0 panic");
}

fn rs_files(d: &Path, ra: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(d).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            rs_files(&p, ra);
        } else if p.extension().is_some_and(|x| x == "rs") {
            ra.push(p);
        }
    }
}

#[test]
fn moi_file_khong_qua_300_dong() {
    let g = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut ds = vec![];
    rs_files(&g.join("src"), &mut ds);
    rs_files(&g.join("tests"), &mut ds);
    let mut qua = vec![];
    let mut dai_nhat = (0, String::new());
    for p in &ds {
        let ten = p.file_name().unwrap().to_string_lossy().to_string();
        if ten.starts_with("kiem_") {
            continue;
        }
        let n = std::fs::read_to_string(p).unwrap().lines().count();
        if n > dai_nhat.0 {
            dai_nhat = (n, ten.clone());
        }
        if n > 300 {
            qua.push(format!("{} ({n} dòng)", p.display()));
        }
    }
    println!("[XEM-0.5] {} file .rs (trừ kiem_*), dài nhất {} dòng ({})", ds.len(), dai_nhat.0, dai_nhat.1);
    assert!(qua.is_empty(), "file > 300 dòng: {qua:?}");
}
