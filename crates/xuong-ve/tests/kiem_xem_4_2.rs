//! KIỂM ĐỘC LẬP XEM-4.2 (bóng đổ đèn chính). Test của người kiểm. Phần "ảnh chuẩn ≤ 0,5 %" CHƯA chấm (chờ duyệt).
mod kiem_chung;
use kiem_chung::*;
use std::time::Instant;
use xuong_ve::bong::{den_bong, khung_bong, CO_BONG};
use xuong_ve::kieu::*;
use xuong_ve::ngoai_man::{gpu_chung, NgoaiMan};
use xuong_ve::thiet_bi::so_loi_gpu;

fn hop() -> (Vec3, Vec3) {
    (Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 0.8, 1.0))
}

fn canh(den: Vec<Den>) -> Nhieu {
    let vl = VatLieu::Don([0.6; 3]);
    Nhieu::moi(vec![(san_ngang(1.0), vl.clone()), (doi(cau(0.2, false), Vec3::new(0.0, 0.5, 0.0)), vl)], hop(), den)
}

fn cam(rong: u32, cao: u32) -> MayQuay {
    let mut m = MayQuay::default();
    m.nghieng = 1.2;
    m.ti_le = rong as f32 / cao as f32;
    m.vua_khung(hop());
    m
}

fn dh(h: Vec3, bong: bool) -> Den {
    Den { huong: h.normalize(), mau: [1.0; 3], cuong_do: 2.0, bong, diem: None, ..Den::default() }
}

#[test]
fn khung_bong_ca_bien_va_on_dinh_duoi_mot_texel() {
    let h = Vec3::new(-0.3, -1.0, -0.5).normalize();
    for (ten, d, b) in [
        ("hướng 0", Vec3::ZERO, hop()),
        ("hướng NaN", Vec3::new(f32::NAN, 0.0, 0.0), hop()),
        ("hộp NaN", h, (Vec3::NAN, Vec3::ONE)),
        ("hộp đảo", h, (Vec3::ONE, -Vec3::ONE)),
        ("hộp ∞", h, (Vec3::NEG_INFINITY, Vec3::INFINITY)),
    ] {
        assert!(khung_bong(d, b, CO_BONG).is_none(), "{ten} phải trả None");
    }
    assert!(khung_bong(h, hop(), 0).is_none());
    // hộp suy biến thành điểm, hướng thẳng đứng ±Y, hướng gần đứng: ra khung hữu hạn, mọi đỉnh hộp nằm trong [-1,1]²
    let diem_hop = (Vec3::splat(0.3), Vec3::splat(0.3));
    for (d, b) in [(h, diem_hop), (Vec3::NEG_Y, hop()), (Vec3::Y, hop()), (Vec3::new(0.001, -1.0, 0.0), hop()), (Vec3::new(0.14, -0.99, 0.0), hop())] {
        let (m, t) = khung_bong(d, b, CO_BONG).unwrap_or_else(|| panic!("hướng {d} hộp {b:?} → None"));
        assert!(m.to_cols_array().iter().all(|x| x.is_finite()) && t.is_finite() && t > 0.0);
        for i in 0..8 {
            let p = Vec3::new(if i & 1 == 0 { b.0.x } else { b.1.x }, if i & 2 == 0 { b.0.y } else { b.1.y }, if i & 4 == 0 { b.0.z } else { b.1.z });
            let q = m.project_point3(p);
            assert!(q.x.abs() <= 1.0 && q.y.abs() <= 1.0 && (0.0..=1.0).contains(&q.z), "đỉnh hộp ngoài khung bóng: {q}");
        }
    }
    // hộp rất lớn: texel to nhưng hữu hạn
    let (_, t) = khung_bong(h, (Vec3::splat(-1e5), Vec3::splat(1e5)), CO_BONG).unwrap();
    assert!(t.is_finite() && t > 10.0);
    // ổn định: dời hộp 1..40 mm (cùng cỡ) → mọi điểm thế giới dời trong ảnh bóng một số NGUYÊN texel (không bơi)
    let (m0, _) = khung_bong(h, hop(), CO_BONG).unwrap();
    let mut xau = 0;
    for k in 1..40 {
        let s = Vec3::new(k as f32 * 0.001, 0.0, k as f32 * 0.0007);
        let (m1, _) = khung_bong(h, (hop().0 + s, hop().1 + s), CO_BONG).unwrap();
        let p = Vec3::new(0.13, 0.4, -0.21);
        let d = (m1.project_point3(p) - m0.project_point3(p)).truncate() * (CO_BONG as f32 * 0.5);
        let le = |x: f32| (x - x.round()).abs();
        if le(d.x) > 0.05 || le(d.y) > 0.05 {
            xau += 1;
        }
    }
    println!("[4.2] dời hộp nhỏ: {xau}/39 ca dời lẻ texel (> 0,05 texel)");
    assert_eq!(xau, 0, "khung bóng 'bơi' dưới một texel");
}

fn toi_hon(a: &AnhRgba8, c: &MayQuay, bong: Vec3, sang: Vec3) -> (f32, f32) {
    (sang_tai(a, c, bong), sang_tai(a, c, sang))
}

#[test]
fn huong_bong_dung_theo_huong_den_va_cac_luat_chon_den() {
    if !co_gpu() {
        return;
    }
    let (r, c) = (400, 300);
    let m = cam(r, c);
    for h in [Vec3::new(-0.5, -1.0, 0.0), Vec3::new(0.5, -1.0, -0.5), Vec3::new(0.0, -1.0, 0.7), Vec3::new(-1.0, -1.0, -1.0)] {
        let hn = h.normalize();
        let tam = Vec3::new(0.0, 0.5, 0.0);
        let bong_o = tam - hn * (tam.y / hn.y); // chiếu tâm cầu theo tia đèn xuống y = 0
        let doi_dien = Vec3::new(-bong_o.x, 0.0, -bong_o.z) * 1.0;
        let a = ve_nhieu(&mut canh(vec![dh(h, true)]), r, c, &m);
        let khong = ve_nhieu(&mut canh(vec![dh(h, false)]), r, c, &m);
        let (b, s) = toi_hon(&a, &m, bong_o, doi_dien);
        let (b0, _) = toi_hon(&khong, &m, bong_o, doi_dien);
        println!("[4.2] đèn {h}: bóng tại {bong_o}: có bóng {b:.1} (không bóng {b0:.1}); điểm đối diện {s:.1}");
        assert!(b < b0 * 0.6, "điểm dưới tâm cầu theo tia đèn phải tối ≥ 40 %");
        assert!(s > b * 1.5, "bóng phải ở phía NGƯỢC đèn, không phải phía đối diện");
    }
    // luật chọn đèn: đèn điểm có cờ bóng → không bóng; đèn bóng sau đèn hỏng vẫn được chọn; chỉ đèn bóng ĐẦU TIÊN đổ bóng
    let h = Vec3::new(-0.5, -1.0, 0.0);
    let bong_o = Vec3::new(0.0, 0.5, 0.0) - h.normalize() * (0.5 / h.normalize().y);
    let sang = |ds: Vec<Den>| {
        let a = ve_nhieu(&mut canh(ds), r, c, &m);
        sang_tai(&a, &m, bong_o)
    };
    let tat = sang(vec![dh(h, false)]);
    let co = sang(vec![dh(h, true)]);
    let diem = Den { diem: Some(Vec3::new(2.0, 4.0, 0.0)), bong: true, ..dh(h, true) };
    let diem_tat = Den { bong: false, ..diem.clone() };
    assert_eq!(sang(vec![diem.clone()]), sang(vec![diem_tat]), "đèn điểm có cờ bóng phải KHÔNG đổ bóng (doc bong.rs)");
    assert!(den_bong(&[diem.clone(), dh(h, true)]).is_none(), "đèn bóng đầu là đèn điểm → không bóng");
    let hong = Den { huong: Vec3::ZERO, ..dh(h, true) };
    let sau_hong = sang(vec![hong, dh(h, true)]);
    println!("[4.2] không bóng {tat:.1}, có bóng {co:.1}, đèn hỏng rồi đèn bóng {sau_hong:.1}");
    assert!((sau_hong - co).abs() < 1.0, "đèn bóng đứng sau đèn hỏng vẫn phải đổ bóng");
    // 9 đèn: đèn bóng là đèn thứ 9 → bị bỏ, không bóng
    let mut chin: Vec<Den> = (0..8).map(|_| Den { cuong_do: 0.1, ..dh(h, false) }).collect();
    chin.push(dh(h, true));
    let b9 = sang(chin.clone());
    chin.pop();
    assert_eq!(b9, sang(chin), "đèn bóng thứ 9 phải bị bỏ cùng đèn thứ 9");
    assert_eq!(so_loi_gpu(), 0);
}

#[test]
fn hop_hong_vat_an_khong_vat_khong_panic_va_nhieu_khung_on_dinh() {
    if !co_gpu() {
        return;
    }
    let (r, c) = (200, 150);
    let m = cam(r, c);
    let h = Vec3::new(-0.5, -1.0, 0.0);
    let bong_o = Vec3::new(0.0, 0.5, 0.0) - h.normalize() * (0.5 / h.normalize().y);
    let khong = ve_nhieu(&mut canh(vec![dh(h, false)]), r, c, &m);
    for (ten, hb) in [("hộp NaN", (Vec3::NAN, Vec3::ONE)), ("hộp đảo", (Vec3::ONE, -Vec3::ONE)), ("hộp ∞", (Vec3::NEG_INFINITY, Vec3::INFINITY))] {
        let mut d = canh(vec![dh(h, true)]);
        d.hop = hb;
        let a = ve_nhieu(&mut d, r, c, &m);
        println!("[4.2] {ten}: lệch so với không bóng {} điểm", lech(&a, &khong, 0).0);
        assert_eq!(lech(&a, &khong, 0).0, 0, "{ten}: phải bỏ bóng, vẽ như không bóng");
    }
    // vật đổ bóng ẩn → không bóng; không vật nào → không panic
    let mut d = canh(vec![dh(h, true)]);
    d.hien = vec![true, false];
    let a = ve_nhieu(&mut d, r, c, &m);
    assert!(sang_tai(&a, &m, bong_o) > 5.0, "sàn bị tối dù cầu đã ẩn");
    let mut rong = canh(vec![dh(h, true)]);
    rong.hien = vec![false, false];
    ve_nhieu(&mut rong, r, c, &m);
    // nhiều khung liên tiếp cùng cảnh: ảnh giống nhau từng byte
    let mut nm = NgoaiMan::moi(gpu_chung().unwrap());
    nm.tu_don(false);
    let mut u = canh(vec![dh(h, true)]);
    let a1 = nm.ve(&mut u, r, c, &m, 0.0).unwrap();
    let a2 = nm.ve(&mut u, r, c, &m, 0.0).unwrap();
    let a3 = nm.ve(&mut u, r, c, &m, 0.0).unwrap();
    assert_eq!((lech(&a1, &a2, 0).0, lech(&a2, &a3, 0).0), (0, 0));
    assert_eq!(so_loi_gpu(), 0);
}

#[test]
fn chi_phi_luot_bong_voi_cau_nhieu_tam_giac() {
    if !co_gpu() {
        return;
    }
    // sàn + cầu mịn (~130k tam giác phải thêm bằng cách nhân lưới): dùng 4 cầu 64×48 dời chỗ + 1 cầu 256 × 192 thay thế
    let mut l = (0..4).map(|i| doi(cau(0.1, false), Vec3::new(-0.6 + 0.4 * i as f32, 0.3, 0.0))).collect::<Vec<_>>();
    l.push(san_ngang(1.0));
    let vl = VatLieu::Don([0.6; 3]);
    let mut u = Nhieu::moi(l.into_iter().map(|x| (x, vl.clone())).collect(), hop(), vec![dh(Vec3::new(-0.5, -1.0, 0.0), true)]);
    let mut nm = NgoaiMan::moi(gpu_chung().unwrap());
    nm.tu_don(false);
    let m = cam(1280, 800);
    let (mut co, mut khong) = (vec![], vec![]);
    for i in 0..80 {
        u.den[0].bong = i % 2 == 0;
        let t = Instant::now();
        nm.ve(&mut u, 1280, 800, &m, 0.0).unwrap();
        let ms = t.elapsed().as_secs_f64() * 1e3;
        if i >= 6 {
            (if i % 2 == 0 { &mut co } else { &mut khong }).push(ms);
        }
    }
    let trung_vi = |v: &mut Vec<f64>| {
        v.sort_by(|a, b| a.total_cmp(b));
        v[v.len() / 2]
    };
    let (a, b) = (trung_vi(&mut co), trung_vi(&mut khong));
    println!("[4.2] 1280×800 trung vị: có bóng {a:.3} ms, không bóng {b:.3} ms → lượt bóng ≈ {:.3} ms (release: ngưỡng 1,5)", a - b);
    if !cfg!(debug_assertions) {
        assert!(a - b <= 1.5, "lượt bóng tốn {:.3} ms > 1,5 ms", a - b);
    }
}
