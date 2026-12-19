//! Kiểm độc lập (người kiểm, không phải tác giả): gắn da so với LBS ngây thơ, pháp tuyến,
//! đọc GLB thật (nghỉ = gốc, trọng số, lặp kín). Phần còn lại (file cắt cụt / hỏng, đường dẫn có dấu,
//! nạp lại nóng, biên hoạt ảnh, đo người thật) ở `kiem_doc_lap_2.rs`.
use glam::{EulerRot, Mat4, Quat, Vec3};
use std::path::Path;
use xuong_xem::da::gan_da;
use xuong_xem::doc::doc_glb;
use xuong_xem::hoat::lay_mau;
use xuong_xem::kieu::*;

const NGUOI: &str = "D:/single-person-v4/xuong/luong/ra/nguoi_khung/nguoi_khung.glb";

/// xorshift64* tất định.
struct Rng(u64);
impl Rng {
    fn u(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545F4914F6CDD1D)
    }
    fn f(&mut self) -> f32 {
        (self.u() >> 40) as f32 / (1u64 << 24) as f32
    }
    fn n(&mut self, k: usize) -> usize {
        (self.u() % k as u64) as usize
    }
    fn v(&mut self) -> Vec3 {
        Vec3::new(self.f() - 0.5, self.f() - 0.5, self.f() - 0.5)
    }
}

/// Nhân vật ngẫu nhiên: 40 xương (cây ngẫu nhiên, co giãn KHÔNG đều), mỗi đỉnh 12–20 xương, 5 nút gạt.
fn nv_ngau(hat: u64) -> NhanVat {
    let mut g = Rng(hat);
    let nx = 40;
    let mut tg: Vec<Mat4> = vec![];
    let mut xuong = vec![];
    for i in 0..nx {
        let cha = if i == 0 { None } else { Some(g.n(i)) };
        let s = Vec3::new(0.8 + 0.4 * g.f(), 0.8 + 0.4 * g.f(), 0.8 + 0.4 * g.f());
        let nghi = Trs { t: g.v() * 0.4, r: Quat::from_euler(EulerRot::ZYX, g.f() * 3.0, g.f(), g.f()), s };
        let m = cha.map_or(Mat4::IDENTITY, |c: usize| tg[c]) * nghi.ma_tran();
        tg.push(m);
        xuong.push(Xuong { ten: format!("b{i}"), cha, nghi, nghich_gan: m.inverse() });
    }
    let nd = 3000;
    let dinh: Vec<Vec3> = (0..nd).map(|_| g.v() * 1.8).collect();
    let tam = (0..4000).map(|_| [g.n(nd) as u32, g.n(nd) as u32, g.n(nd) as u32]).collect();
    let mut da = Da { con_tro: vec![0], ..Default::default() };
    for _ in 0..nd {
        let k = 12 + g.n(9); // 12..=20
        let w: Vec<f32> = (0..k).map(|_| g.f() + 1e-3).collect();
        let s: f32 = w.iter().sum();
        for x in w {
            da.xuong.push(g.n(nx) as u32);
            da.trong_so.push(x / s);
        }
        da.con_tro.push(da.xuong.len() as u32);
    }
    let hinh = (0..5)
        .map(|k| Hinh { ten: format!("h{k}"), chi_so: (0..500).map(|_| g.n(nd) as u32).collect(), delta: (0..500).map(|_| g.v() * 0.1).collect() })
        .collect();
    NhanVat { ten: "ngau".into(), dinh, tam, xuong, da: Some(da), hinh, hoat_anh: vec![] }
}

/// Thế giới của xương i, đệ quy theo cha (không dùng thứ tự mảng).
fn tg_de_quy(nv: &NhanVat, tt: &TuThe, i: usize) -> Mat4 {
    let m = tt.cuc_bo[i].ma_tran();
    match nv.xuong[i].cha {
        Some(c) => tg_de_quy(nv, tt, c) * m,
        None => m,
    }
}

/// LBS ngây thơ: p' = Σ w · (W_j · IBM_j · p), nhân từng xương riêng.
fn lbs_ngay_tho(nv: &NhanVat, tt: &TuThe) -> Vec<Vec3> {
    let mut p = nv.dinh.clone();
    for (h, &w) in nv.hinh.iter().zip(&tt.hinh) {
        for (&i, &d) in h.chi_so.iter().zip(&h.delta) {
            p[i as usize] += w * d;
        }
    }
    let Some(da) = &nv.da else { return p };
    let s: Vec<Mat4> = (0..nv.xuong.len()).map(|j| tg_de_quy(nv, tt, j) * nv.xuong[j].nghich_gan).collect();
    (0..p.len())
        .map(|i| {
            let (a, b) = (da.con_tro[i] as usize, da.con_tro[i + 1] as usize);
            if a == b {
                return p[i];
            }
            (a..b).map(|k| da.trong_so[k] * s[da.xuong[k] as usize].transform_point3(p[i])).sum()
        })
        .collect()
}

fn lech_max(a: &[Vec3], b: &[Vec3]) -> f32 {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).map(|(x, y)| (*x - *y).length()).fold(0.0, f32::max)
}

#[test]
fn k1_gan_da_trung_lbs_ngay_tho_12_20_xuong() {
    for hat in [7u64, 99, 2026] {
        let nv = nv_ngau(hat);
        let mut g = Rng(hat ^ 0xABCD);
        let mut tt = nv.tu_the_nghi();
        for c in &mut tt.cuc_bo {
            c.r = (c.r * Quat::from_euler(EulerRot::XYZ, g.f() * 2.0 - 1.0, g.f() * 2.0 - 1.0, g.f() * 2.0 - 1.0)).normalize();
            c.t += g.v() * 0.1;
        }
        tt.hinh = (0..nv.hinh.len()).map(|_| g.f() * 1.5 - 0.25).collect();
        let mut ra = LuoiRa::default();
        gan_da(&nv, &tt, &mut ra);
        let l = lech_max(&ra.dinh, &lbs_ngay_tho(&nv, &tt));
        println!("[K1] hat {hat}: nhieu_nhat={} lech_max={l:e}", nv.da.as_ref().unwrap().nhieu_nhat());
        assert!(l < 1e-4, "lệch {l}");
        assert!(ra.phap.iter().all(|n| (n.length() - 1.0).abs() < 1e-4));
    }
}

/// Cầu UV quấn ngược chiều kim đồng hồ nhìn từ ngoài (như glTF).
fn cau(nv_: usize, nu: usize, tam: Vec3, r: f32) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let mut p = vec![tam + Vec3::Y * r];
    for i in 1..nv_ {
        let th = std::f32::consts::PI * i as f32 / nv_ as f32;
        for j in 0..nu {
            let ph = std::f32::consts::TAU * j as f32 / nu as f32;
            p.push(tam + r * Vec3::new(th.sin() * ph.cos(), th.cos(), -th.sin() * ph.sin()));
        }
    }
    p.push(tam - Vec3::Y * r);
    let id = |i: usize, j: usize| (1 + (i - 1) * nu + j % nu) as u32;
    let mut t = vec![];
    for j in 0..nu {
        t.push([0, id(1, j), id(1, j + 1)]);
        let day = (p.len() - 1) as u32;
        t.push([day, id(nv_ - 1, j + 1), id(nv_ - 1, j)]);
    }
    for i in 1..nv_ - 1 {
        for j in 0..nu {
            t.push([id(i, j), id(i + 1, j), id(i + 1, j + 1)]);
            t.push([id(i, j), id(i + 1, j + 1), id(i, j + 1)]);
        }
    }
    (p, t)
}

#[test]
fn k1_phap_tuyen_cau_va_ong_huong_ra_ngoai() {
    let tam = Vec3::new(0.3, 1.0, -0.2);
    let (dinh, tg) = cau(24, 32, tam, 0.5);
    // gắn cứng cả cầu vào 1 xương, xoay 70° + dời: pháp tuyến vẫn phải chĩa ra ngoài
    let n = dinh.len();
    let x = Xuong { ten: "x".into(), cha: None, nghi: Trs::DON_VI, nghich_gan: Mat4::IDENTITY };
    let da = Da { con_tro: (0..=n as u32).collect(), xuong: vec![0; n], trong_so: vec![1.0; n] };
    let nv = NhanVat { ten: "cau".into(), dinh, tam: tg, xuong: vec![x], da: Some(da), ..Default::default() };
    let mut tt = nv.tu_the_nghi();
    tt.cuc_bo[0] = Trs { t: Vec3::new(1.0, 0.0, 2.0), r: Quat::from_rotation_x(1.2), s: Vec3::ONE };
    let mut ra = LuoiRa::default();
    gan_da(&nv, &tt, &mut ra);
    let tam_moi = tt.cuc_bo[0].ma_tran().transform_point3(tam);
    let mut it = 1.0f32;
    for (p, nn) in ra.dinh.iter().zip(&ra.phap) {
        assert!((nn.length() - 1.0).abs() < 1e-5);
        it = it.min(nn.dot((*p - tam_moi).normalize()));
    }
    println!("[K1] cầu: cos nhỏ nhất giữa pháp tuyến và hướng tâm→đỉnh = {it:.4}");
    assert!(it > 0.95);
    // ống của nhân vật giả, gập khuỷu: pháp tuyến hướng ra xa trục
    let nv = xuong_xem::gia::nhan_vat_gia(24, 60);
    gan_da(&nv, &nv.tu_the_nghi(), &mut ra);
    let mut it = 1.0f32;
    for (p, nn) in ra.dinh.iter().zip(&ra.phap) {
        let ra_ngoai = Vec3::new(0.0, p.y - xuong_xem::gia::CAO, p.z).normalize();
        it = it.min(nn.dot(ra_ngoai));
    }
    println!("[K1] ống: cos nhỏ nhất = {it:.4}");
    assert!(it > 0.7);
}

fn nguoi() -> Option<NhanVat> {
    Path::new(NGUOI).exists().then(|| doc_glb(Path::new(NGUOI)).expect("đọc được"))
}

#[test]
fn k2_glb_that_nghi_trong_so_chi_so_lap_kin() {
    let Some(nv) = nguoi() else { return };
    let mut ra = LuoiRa::default();
    gan_da(&nv, &nv.tu_the_nghi(), &mut ra);
    let l = lech_max(&ra.dinh, &nv.dinh);
    let da = nv.da.as_ref().unwrap();
    let mut tong_lech = 0.0f32;
    let mut dinh_khong_xuong = 0;
    for c in da.con_tro.windows(2) {
        let (a, b) = (c[0] as usize, c[1] as usize);
        if a == b {
            dinh_khong_xuong += 1;
            continue;
        }
        tong_lech = tong_lech.max((da.trong_so[a..b].iter().sum::<f32>() - 1.0).abs());
        assert!(da.xuong[a..b].iter().all(|&x| (x as usize) < nv.xuong.len()));
    }
    assert!(nv.tam.iter().flatten().all(|&i| (i as usize) < nv.dinh.len()));
    for h in &nv.hinh {
        assert!(h.chi_so.iter().all(|&i| (i as usize) < nv.dinh.len()));
    }
    println!("[K2] đỉnh {} tam {} xương {} max xương/đỉnh {} | nghỉ lệch gốc {l:e} m | |Σw−1| max {tong_lech:e} | đỉnh không xương {dinh_khong_xuong}",
        nv.dinh.len(), nv.tam.len(), nv.xuong.len(), da.nhieu_nhat());
    assert!(l < 1e-4 && tong_lech < 1e-5);
    // lặp kín: độ nhảy khung cuối → khung 0 so với bước thường
    let ha = &nv.hoat_anh[0];
    let mut tt = TuThe::default();
    let mut khung: Vec<Vec<Vec3>> = vec![];
    for k in 0..ha.so_khung {
        lay_mau(&nv, ha, k as f32 / ha.fps, &mut tt);
        gan_da(&nv, &tt, &mut ra);
        khung.push(ra.dinh.clone());
    }
    let buoc: Vec<f32> = (0..ha.so_khung).map(|k| lech_max(&khung[k], &khung[(k + 1) % ha.so_khung])).collect();
    let mut sx = buoc[..ha.so_khung - 1].to_vec();
    sx.sort_by(f32::total_cmp);
    let (trung_vi, lon_nhat) = (sx[sx.len() / 2], sx[sx.len() - 1]);
    let nhay = buoc[ha.so_khung - 1];
    println!("[K2] '{}' {} khung @ {} fps: bước thường trung vị {trung_vi:.4} m, lớn nhất {lon_nhat:.4} m; khung cuối→0 {nhay:.4} m; khung0 vs cuối {:.4}",
        ha.ten, ha.so_khung, ha.fps, lech_max(&khung[0], &khung[ha.so_khung - 1]));
    assert!(nhay <= lon_nhat * 1.5 + 1e-4, "nhảy khi lặp");
    // khung F/fps phải trùng khung 0
    lay_mau(&nv, ha, ha.dai_giay(), &mut tt);
    gan_da(&nv, &tt, &mut ra);
    assert!(lech_max(&ra.dinh, &khung[0]) < 1e-4);
}
