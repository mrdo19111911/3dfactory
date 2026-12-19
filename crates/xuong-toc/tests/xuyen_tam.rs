//! G-9 lõi "chồng theo mắt + chiếu xuyên tâm" (`xuyen_tam`, `can_dau_mau::{tam_xuyen_tam, doi_theo_mat, bang_dau_mau, dat_xuyen_tam}`) bằng hình giả.
use std::f32::consts::{PI, TAU};
use std::time::Instant;
use xuong_toc::can_dau_mau::{bang_dau_mau, dat_theo_dau_mau, dat_xuyen_tam, doi_theo_mat, tam_xuyen_tam};
use xuong_toc::do_can::day_va_do;
use xuong_toc::kieu::{LuoiToc, Mat4, TruongKc, Vec3};
use xuong_toc::nguon_toc::ap_ma_tran;
use xuong_toc::xuyen_tam::{BangXuyenTam, KcLuong, ThamSoXt};
use xuong_va_cham::kc_hop::KcHop;

/// Elip bán trục `r` (n vĩ độ × 2n kinh độ): (đỉnh, tam giác hướng ra).
fn elip_luoi(r: Vec3, n: usize) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let mut d = Vec::new();
    for i in 0..=n {
        for j in 0..2 * n {
            let (th, ph) = (PI * i as f32 / n as f32, PI * j as f32 / n as f32);
            d.push(Vec3::new(th.sin() * ph.cos(), th.cos(), th.sin() * ph.sin()) * r);
        }
    }
    let id = |i: usize, j: usize| (i * 2 * n + j % (2 * n)) as u32;
    let mut t = Vec::new();
    for i in 0..n {
        for j in 0..2 * n {
            for mut tg in [[id(i, j), id(i + 1, j), id(i + 1, j + 1)], [id(i, j), id(i + 1, j + 1), id(i, j + 1)]] {
                let [a, b, c] = tg.map(|k| d[k as usize]);
                if (b - a).cross(c - a).dot(a + b + c) < 0.0 { tg.swap(1, 2) }
                t.push(tg);
            }
        }
    }
    (d, t)
}

fn elip(r: Vec3) -> KcHop {
    let (d, t) = elip_luoi(r, 48);
    KcHop::moi(&d, &t, 1e-7)
}

/// Điểm tóc giả: nửa trên, cao −2…140 mm trên mặt cầu bán kính 0,09 (tất định).
fn diem() -> Vec<Vec3> {
    (0..4000u32).map(|k| {
        let (u, w, h) = ((k as f32 * 0.618_034).fract(), (k as f32 * 0.754_877).fract(), (k as f32 * 0.569_840).fract());
        let (th, ph) = (u * 1.4, w * TAU);
        Vec3::new(th.sin() * ph.cos(), th.cos(), th.sin() * ph.sin()) * (0.088 + h * 0.142)
    }).collect()
}

fn bit(p: Vec3) -> [u32; 3] {
    p.to_array().map(f32::to_bits)
}

/// Hình giả cầu → elip. Lưới mịn (bước 2°, σ 4° như bản thử): lệch ≤ 0,5 mm; mặc định G-9 (bước 3°, σ 8°) làm trơn mạnh hơn nên lệch cho phép tới 0,75 mm.
#[test]
fn cau_sang_elip_luoi_min() {
    cau_sang_elip(ThamSoXt { buoc_do: 2.0, sigma_do: 4.0, ..ThamSoXt::default() }, 0.0005);
}

#[test]
fn cau_sang_elip_mac_dinh() {
    cau_sang_elip(ThamSoXt::default(), 0.00075);
}

fn cau_sang_elip(ts: ThamSoXt, tran: f32) {
    let (mau, dich) = (elip(Vec3::splat(0.09)), elip(Vec3::new(0.095, 0.083, 0.1)));
    let b = BangXuyenTam::dung(&mau, &dich, Vec3::ZERO, &ts);
    let goc = diem();
    let mut p = goc.clone();
    let so = b.ap(&mut p);
    let (mut gan, mut xa, mut te) = (0, 0, 0.0f32);
    for (a, q) in goc.iter().zip(&p) {
        let dm = mau.kc(*a).0;
        if dm <= ts.gan {
            te = te.max((dich.kc(*q).0 - dm).abs());
            gan += 1;
        }
        if a.length() - 0.09 >= ts.xa {
            assert_eq!(bit(*a), bit(*q), "đỉnh cao ≥ xa trên da mẫu bị dời");
            xa += 1;
        }
    }
    println!("{so:?}; hợp lệ {:?}; {gan} đỉnh gần (lệch lớn nhất {:.3} mm), {xa} đỉnh xa", b.hop_le, te * 1e3);
    assert!(te <= tran, "lệch {:.3} mm", te * 1e3);
    assert!(gan > 500 && xa > 500 && so.so_dinh > gan);
}

fn hop_dau_elip(r: Vec3) -> (Vec3, Vec3) {
    (-r, r)
}

#[test]
fn dau_mau_trung_da_thi_trung_bit_dat_theo_dau_mau() {
    let r = Vec3::new(0.095, 0.083, 0.1);
    let (d, t) = elip_luoi(r, 24);
    let dau_mau = LuoiToc { dinh: d.clone(), tam: t.clone(), vat_lieu: vec![0; t.len()] };
    let toc = LuoiToc { dinh: diem(), tam: vec![], vat_lieu: vec![] };
    for m in [Mat4::IDENTITY, Mat4::from_scale_rotation_translation(Vec3::splat(1.03), Default::default(), Vec3::new(0.003, 0.002, -0.001))] {
        // da đích = đầu mẫu sau `m` (cùng 1e-6 như `bang_dau_mau`) ⇒ r_A = r_B từng bit
        let dm: Vec<Vec3> = d.iter().map(|&p| m.transform_point3(p)).collect();
        let da = KcHop::moi(&dm, &t, 1e-6);
        let bang = bang_dau_mau(&dau_mau, m, 0.0, hop_dau_elip(r), &da, &ThamSoXt::default());
        let (a, so_a, xt, _) = dat_xuyen_tam(&toc, m, 0.0, &bang, &da, 1e-3);
        let (b, so_b) = dat_theo_dau_mau(&toc, m, &da, 1e-3);
        assert_eq!(xt.so_dinh, 0);
        assert_eq!(a.dinh.len(), b.dinh.len());
        assert!(a.dinh.iter().zip(&b.dinh).all(|(x, y)| bit(*x) == bit(*y)));
        assert_eq!(so_a, so_b);
    }
}

#[test]
fn doi_theo_mat_co_va_doi() {
    let m = Mat4::from_scale_rotation_translation(Vec3::splat(1.1), Default::default(), Vec3::new(0.001, 0.02, -0.01));
    let mat = Vec3::new(0.03, 0.04, 0.08);
    let dy = doi_theo_mat(m, mat, 0.12);
    assert!((dy - (0.12 - (1.1 * 0.04 + 0.02))).abs() < 1e-6, "{dy}");
    assert_eq!(doi_theo_mat(Mat4::IDENTITY, mat, 0.04), 0.0);
    assert_eq!(doi_theo_mat(m, mat, f32::NAN), 0.0);
    assert_eq!(doi_theo_mat(m, Vec3::new(0.0, f32::NAN, 0.0), 0.1), 0.0);
    assert_eq!(doi_theo_mat(m, mat, f32::INFINITY), 0.0);
}

#[test]
fn tam_xuyen_tam_tu_hop_dau() {
    let o = tam_xuyen_tam((Vec3::new(-0.08, 0.0, -0.09), Vec3::new(0.1, 0.24, 0.11)));
    let kq = Vec3::new(0.01, 0.24 - 0.095, 0.01);
    assert!((o - kq).length() < 1e-6, "{o:?}");
}

#[test]
fn bang_khong_phu_thuoc_so_luong() {
    let (mau, dich) = (elip(Vec3::splat(0.09)), elip(Vec3::new(0.095, 0.083, 0.1)));
    let ts = ThamSoXt::default();
    let o = Vec3::new(0.0, 0.01, 0.0);
    let dung = |nl: usize| {
        let t0 = Instant::now();
        let b = BangXuyenTam::dung_n(KcLuong::Nhieu(&mau), KcLuong::Nhieu(&dich), o, &ts, nl);
        println!("dựng bảng {nl} luồng: {:.0} ms, hợp lệ {:?}", t0.elapsed().as_secs_f64() * 1e3, b.hop_le);
        b
    };
    let (b1, b4, b7) = (dung(1), dung(4), dung(7));
    let t0 = Instant::now();
    let btu = BangXuyenTam::dung(&mau, &dich, o, &ts);
    println!("dựng bảng `dung` (trường không báo song_song, làm trơn chia luồng): {:.0} ms", t0.elapsed().as_secs_f64() * 1e3);
    for b in [&b4, &b7, &btu] {
        assert!(b1.trung_bit(b));
    }
    let mut p = diem();
    p.extend((0..300).map(|k| Vec3::new(k as f32 * 1e-3 - 0.15, 0.05, 0.02)));
    for q in p {
        let (u1, h1) = b1.doi(q);
        for b in [&b4, &b7, &btu] {
            let (u, h) = b.doi(q);
            assert_eq!((u.to_bits(), bit(h)), (u1.to_bits(), bit(h1)));
        }
    }
}

#[test]
fn lipschitz_duoi_1_tren_luoi_diem() {
    let (mau, dich) = (elip(Vec3::splat(0.09)), elip(Vec3::new(0.095, 0.083, 0.1)));
    let b = BangXuyenTam::dung(&mau, &dich, Vec3::ZERO, &ThamSoXt::default());
    let (buoc, k) = (0.004f32, 38i32); // lưới 77³, ±152 mm
    let idx = |i: i32, j: i32, l: i32| (((i + k) * (2 * k + 1) + (j + k)) * (2 * k + 1) + (l + k)) as usize;
    let mut u = vec![Vec3::ZERO; (2 * k + 1).pow(3) as usize];
    for i in -k..=k { for j in -k..=k { for l in -k..=k {
        let (d, h) = b.doi(Vec3::new(i as f32, j as f32, l as f32) * buoc);
        u[idx(i, j, l)] = h * d;
    } } }
    let mut lon = 0.0f32;
    for i in -k..k { for j in -k..k { for l in -k..k {
        let a = u[idx(i, j, l)];
        for (di, dj, dl) in [(1, 0, 0), (0, 1, 0), (0, 0, 1)] {
            lon = lon.max((a - u[idx(i + di, j + dj, l + dl)]).length() / buoc);
        }
    } } }
    println!("Lip(u) lớn nhất trên lưới kề: {lon:.3}");
    assert!(lon < 1.0, "Lip {lon}");
}

/// Dữ liệu chung cho hai bài `dy != 0`: đầu mẫu elip, da đích elip khác, `m` có co + dời, tóc giả.
fn bo_dy() -> (LuoiToc, LuoiToc, Mat4, f32, (Vec3, Vec3), KcHop) {
    let (d, t) = elip_luoi(Vec3::splat(0.09), 24);
    let dau_mau = LuoiToc { dinh: d, vat_lieu: vec![0; t.len()], tam: t };
    let toc = LuoiToc { dinh: diem(), tam: vec![], vat_lieu: vec![] };
    let m = Mat4::from_scale_rotation_translation(Vec3::splat(1.04), Default::default(), Vec3::new(0.002, 0.004, -0.001));
    let r = Vec3::new(0.095, 0.083, 0.1);
    (dau_mau, toc, m, 0.012, hop_dau_elip(r), elip(r))
}

/// `dat_xuyen_tam` với `dy != 0` = đúng dãy tay: áp `m` → cộng `dy` vào y → `bang.ap` → `day_va_do`, trùng từng bit.
#[test]
fn dat_xuyen_tam_dy_khac_0_trung_bit_day_tay() {
    let (dau_mau, toc, m, dy, hop, da) = bo_dy();
    let bang = bang_dau_mau(&dau_mau, m, dy, hop, &da, &ThamSoXt::default());
    let (a, so_a, xt_a, _) = dat_xuyen_tam(&toc, m, dy, &bang, &da, 1e-3);
    let mut d = ap_ma_tran(&toc, m);
    d.dinh.iter_mut().for_each(|p| p.y += dy);
    let xt_b = bang.ap(&mut d.dinh);
    let so_b = day_va_do(&mut d.dinh, &da, 1e-3);
    assert_eq!(a.dinh.len(), d.dinh.len());
    assert!(a.dinh.iter().zip(&d.dinh).all(|(x, y)| bit(*x) == bit(*y)));
    assert_eq!((so_a, xt_a), (so_b, xt_b));
    // `dy` có tác dụng thật: bỏ `dy` thì kết quả khác, và bảng phải đã dời đầu mẫu (xt.so_dinh > 0)
    let (kdy, ..) = dat_xuyen_tam(&toc, m, 0.0, &bang, &da, 1e-3);
    assert!(a.dinh.iter().zip(&kdy.dinh).any(|(x, y)| bit(*x) != bit(*y)));
    assert!(xt_a.so_dinh > 0, "{xt_a:?}");
}

/// `bang_dau_mau` với `dy != 0` trùng bit bảng dựng tay từ đầu mẫu đã dời (một luồng), khác bảng `dy = 0`.
#[test]
fn bang_dau_mau_dy_khac_0_trung_bit_dung_tay() {
    let (dau_mau, _, m, dy, hop, da) = bo_dy();
    let ts = ThamSoXt::default();
    let b = bang_dau_mau(&dau_mau, m, dy, hop, &da, &ts);
    let mut d = ap_ma_tran(&dau_mau, m);
    d.dinh.iter_mut().for_each(|p| p.y += dy);
    let kc = KcHop::moi(&d.dinh, &d.tam, 1e-6);
    let tay = BangXuyenTam::dung_n(KcLuong::Nhieu(&kc), KcLuong::tu(&da), tam_xuyen_tam(hop), &ts, 1);
    assert!(b.hop_le.0 > 0 && b.trung_bit(&tay));
    assert!(!b.trung_bit(&bang_dau_mau(&dau_mau, m, 0.0, hop, &da, &ts)), "dy phải làm bảng đổi");
}
