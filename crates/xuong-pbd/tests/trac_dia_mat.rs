//! Gói sửa VAI-3.5: trắc địa nguồn ảo (`trac_dia_mat`), neo nhiều ghim (`neo_nhieu`), kéo đối xứng (`buoc`).

use xuong_pbd::buoc::BoGiai;
use xuong_pbd::kieu::{Ghim, ThamSoVai, Vec3};
use xuong_pbd::neo_nhieu::{dung_neo_nhieu, SO_NEO};
use xuong_pbd::neo_xa::trac_dia;
use xuong_pbd::trac_dia_mat::{cap_nhat_tam, trac_dia_mat};
use xuong_pbd::{dung, gia, so_do};

/// Lưới vuông n × n ô cạnh 1 m (mặt phẳng y = 0) rung đỉnh trong ±0,35 ô (xác định) → tam giác không đều.
fn luoi_rung(n: usize) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let (mut d, t) = gia::luoi_vuong(n, 1.0, Vec3::ZERO);
    let mut s = 0x9E37_79B9u64;
    let o = 1.0 / n as f32;
    for p in d.iter_mut() {
        let mut r = || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            ((s >> 40) as f32 / (1u64 << 24) as f32 - 0.5) * 0.7 * o
        };
        let (dx, dz) = (r(), r());
        if p.x > 1e-4 && p.x < 1.0 - 1e-4 && p.z > 1e-4 && p.z < 1.0 - 1e-4 {
            (p.x, p.z) = (p.x + dx, p.z + dz);
        }
    }
    (d, t)
}

#[test]
fn cap_nhat_tam_dung_voi_nguon_diem_tren_mat_phang() {
    // Nguồn tại S = (0.3, −0.8); a = (0, 0), b = (1, 0), m = (0.4, 0.7).
    let (s, a, b, m) = ([0.3f64, -0.8], [0.0f64, 0.0], [1.0f64, 0.0], [0.4f64, 0.7]);
    let d = |p: [f64; 2], q: [f64; 2]| ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2)).sqrt();
    let kq = cap_nhat_tam(d(s, a), d(s, b), d(a, b), d(a, m), d(b, m));
    assert!((kq - d(s, m)).abs() < 1e-12, "{kq} vs {}", d(s, m));
    // Đường thẳng không cắt cạnh → lùi về hai đường cạnh.
    let m2 = [3.0, 0.5];
    assert_eq!(cap_nhat_tam(d(s, a), d(s, b), 1.0, d(a, m2), d(b, m2)), (d(s, a) + d(a, m2)).min(d(s, b) + d(b, m2)));
}

#[test]
fn trac_dia_mat_sat_khoang_cach_that_tren_luoi_khong_deu() {
    let (d, t) = luoi_rung(40);
    let (_, k, u) = dung::dung(&d, &t, 0.2);
    let g = [Ghim { dinh: 0, dich: d[0], mem: 0.0 }];
    let (kc, nguon) = trac_dia_mat(d.len(), &k, &u, &g);
    let (kc_canh, _) = trac_dia(d.len(), &k, &g);
    let mut ti: Vec<f64> = (1..d.len()).map(|i| kc[i] / d[i].distance(d[0]) as f64).collect();
    ti.sort_by(|a, b| a.total_cmp(b));
    // Mặt phẳng: khoảng cách thật = Euclid. Không chặt hơn thật (sai số làm tròn), p90 lệch < 1 %.
    assert!(ti[0] > 1.0 - 1e-5, "nhỏ hơn thật: {}", ti[0]);
    assert!(ti[ti.len() * 9 / 10] < 1.01, "p90 {}", ti[ti.len() * 9 / 10]);
    assert!((0..d.len()).all(|i| kc[i] <= kc_canh[i] && nguon[i] == 0));
}

#[test]
fn neo_nhieu_ghim_trai_rong_va_xac_dinh() {
    let (d, t) = gia::luoi_vuong(20, 0.2, Vec3::ZERO);
    let (_, k, u) = dung::dung(&d, &t, 0.2);
    // Ghim cả cạnh trên (21 đỉnh): mỗi đỉnh tự do có tới SO_NEO neo, khoảng cách ≥ Euclid tới ghim.
    let g: Vec<Ghim> = (0..21).map(|i| Ghim { dinh: i, dich: d[i as usize], mem: 0.0 }).collect();
    let n = dung_neo_nhieu(d.len(), &k, &u, &g, SO_NEO);
    assert_eq!(n, dung_neo_nhieu(d.len(), &k, &u, &g, SO_NEO));
    for i in 21..d.len() as u32 {
        let cua: Vec<_> = n.iter().filter(|x| x.dinh == i).collect();
        assert!(!cua.is_empty() && cua.len() <= SO_NEO, "đỉnh {i}: {} neo", cua.len());
        for x in cua {
            assert!(x.d as f64 >= d[i as usize].distance(g[x.ghim as usize].dich) as f64 * (1.0 - 1e-5));
        }
    }
    assert!(n.iter().all(|x| x.dinh >= 21));
}

/// Kéo Gauss–Seidel MỘT chiều + cập nhật vận tốc tự rung lớn dần trên lưới không đều (proxy 5000 đỉnh: giãn
/// 0 → 35 % sau 2 s không trọng lực). Quét đối xứng: vải đứng yên phải đứng yên. Đo lưới này (50 × 50 ô,
/// 240 khung): một chiều giãn 4e-3, động năng 3,8e-6 J (70 × 70: giãn 134 %); đối xứng 5e-7, 3e-16 J.
#[test]
fn vai_dung_yen_khong_tu_rung() {
    let (d, t) = luoi_rung(50);
    let (mut v, k, u) = dung::dung(&d, &t, 0.2);
    let g: Vec<Ghim> = (0..51).map(|i| Ghim { dinh: i, dich: d[i as usize], mem: 0.0 }).collect();
    let ts = ThamSoVai { trong_luc: Vec3::ZERO, ..ThamSoVai::default() };
    let mut bg = BoGiai::voi_so_luong(1);
    for _ in 0..240 {
        bg.buoc(&mut v, &k, &u, &g, &gia::KhongVat, &ts, 1.0 / 60.0).unwrap();
    }
    let s = so_do::do_vai(&v, &k, ts.trong_luc);
    assert!(s.gian_max < 1e-4 && s.dong_nang < 1e-10, "giãn {} động năng {}", s.gian_max, s.dong_nang);
}
