//! X12 (đợt 1812d): hàm thuần `noi_suy_da` / `noi_suy_hinh` trên lưới nhỏ tự dựng (ống, cầu, hai tấm).
//! Tiêu chí: `ks_xuat.txt` mục 8.4 "X1 chia_da", "X1 chia_hinh".
use xuong_app::ghep::chia_da::noi_suy_da;
use xuong_app::ghep::chia_hinh::noi_suy_hinh;
use xuong_chia::{lap_bang, BangChia, ThamSo};
use xuong_kieu::kieu::{Da, Hinh, Vec3};

/// Ống bán kính r, `vong` đỉnh mỗi vòng (+1 đỉnh lặp ở đường may UV), `doc` vòng.
fn ong(r: f32, vong: u32, doc: u32) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let mut dinh = Vec::new();
    for j in 0..doc {
        for i in 0..=vong {
            let a = std::f32::consts::TAU * i as f32 / vong as f32;
            dinh.push(Vec3::new(r * a.cos(), 0.05 * j as f32, r * a.sin()));
        }
    }
    let c = vong + 1;
    let mut tam = Vec::new();
    for j in 0..doc - 1 {
        for i in 0..vong {
            let (a, b, d, e) = (j * c + i, j * c + i + 1, (j + 1) * c + i, (j + 1) * c + i + 1);
            tam.extend([[a, d, b], [b, d, e]]);
        }
    }
    (dinh, tam)
}

/// Cầu UV bán kính r.
fn cau(r: f32, kinh: u32, vi: u32) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let mut dinh = Vec::new();
    for j in 0..=vi {
        let t = std::f32::consts::PI * j as f32 / vi as f32;
        for i in 0..=kinh {
            let p = std::f32::consts::TAU * i as f32 / kinh as f32;
            dinh.push(Vec3::new(r * t.sin() * p.cos(), r * t.cos(), r * t.sin() * p.sin()));
        }
    }
    let c = kinh + 1;
    let mut tam = Vec::new();
    for j in 0..vi {
        for i in 0..kinh {
            let (a, b, d, e) = (j * c + i, j * c + i + 1, (j + 1) * c + i, (j + 1) * c + i + 1);
            tam.extend([[a, b, d], [b, e, d]]);
        }
    }
    (dinh, tam)
}

/// Hai tấm vuông chung cạnh x = 0, gập 30° (mỗi tấm 2 tam giác, đỉnh cạnh chung tách riêng mỗi tấm).
fn hai_tam() -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let g = 30f32.to_radians();
    let dinh = vec![
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 0.1),
        Vec3::new(-0.1, 0.0, 0.0),
        Vec3::new(-0.1, 0.0, 0.1),
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 0.1),
        Vec3::new(0.1 * g.cos(), 0.1 * g.sin(), 0.0),
        Vec3::new(0.1 * g.cos(), 0.1 * g.sin(), 0.1),
    ];
    (dinh, vec![[0, 1, 2], [2, 1, 3], [4, 6, 5], [5, 6, 7]])
}

fn ts() -> ThamSo {
    ThamSo { goc_do: 2.0, so_luot: 2, ..ThamSo::default() }
}

/// Da thử: đỉnh i nghe 1–3 xương (trong 5), giảm dần, Σw = 1; đỉnh chia hết cho 7 rỗng.
fn da_thu(n: usize) -> Da {
    let mut da = Da { con_tro: vec![0], ..Da::default() };
    for i in 0..n {
        if i % 7 != 0 {
            let w: &[f32] = match i % 3 {
                0 => &[1.0],
                1 => &[0.7, 0.3],
                _ => &[0.5, 0.3, 0.2],
            };
            for (j, &x) in w.iter().enumerate() {
                da.xuong.push(((i / 4 + j) % 5) as u32);
                da.trong_so.push(x);
            }
        }
        da.con_tro.push(da.xuong.len() as u32);
    }
    da
}

fn kiem_da(bang: &BangChia, goc: &Da, ra: &Da, k: usize) {
    assert_eq!(ra.so_dinh(), bang.so_dinh());
    ra.kiem(bang.so_dinh(), 5).expect("da sau chia hợp lệ");
    let n = bang.so_dinh_goc as usize;
    for i in 0..n {
        assert_eq!(ra.hang(i), goc.hang(i), "đỉnh gốc {i} chép nguyên");
    }
    for (j, &[a, b]) in bang.cha.iter().enumerate() {
        let v = n + j;
        let (x, w) = ra.hang(v);
        assert!(w.len() <= k, "đỉnh {v}: {} xương > {k}", w.len());
        assert!(w.windows(2).all(|p| p[0] >= p[1]), "đỉnh {v} không giảm dần: {w:?}");
        let mut xs = x.to_vec();
        xs.sort_unstable();
        xs.dedup();
        assert_eq!(xs.len(), x.len(), "đỉnh {v}: xương lặp");
        let rong = |c: u32| ra.hang(c as usize).1.is_empty();
        if rong(a) && rong(b) {
            assert!(w.is_empty(), "hai cha rỗng → con rỗng");
        } else {
            let s: f64 = w.iter().map(|&x| x as f64).sum();
            assert!((s - 1.0).abs() <= 1e-6, "đỉnh {v}: Σw = {s}");
        }
    }
}

#[test]
fn chia_da_tren_ong_cau_hai_tam() {
    for (ten, (dinh, tam)) in [("ống", ong(0.05, 12, 6)), ("cầu", cau(0.1, 12, 8)), ("hai tấm", hai_tam())] {
        let bang = lap_bang(&dinh, &tam, &ts());
        assert!(!bang.khong_chia(), "{ten}: phải có tam giác bị chia");
        let da = da_thu(dinh.len());
        let k = da.nhieu_nhat();
        let ra = noi_suy_da(&bang, &da, k);
        kiem_da(&bang, &da, &ra, k);
        assert!(ra.nhieu_nhat() <= k, "{ten}: K đủ dùng không tăng");
        // giới hạn chặt hơn: 2 xương
        kiem_da(&bang, &da, &noi_suy_da(&bang, &da, 2), 2);
        assert_eq!(noi_suy_da(&bang, &da, k), ra, "{ten}: tất định");
    }
}

#[test]
fn chia_da_k_nho_cat_bot() {
    let (dinh, tam) = cau(0.1, 12, 8);
    let bang = lap_bang(&dinh, &tam, &ts());
    let da = da_thu(dinh.len());
    let ra = noi_suy_da(&bang, &da, 1);
    let n = bang.so_dinh_goc as usize;
    assert!((n..bang.so_dinh()).all(|v| ra.hang(v).1.len() <= 1));
    assert!((n..bang.so_dinh()).all(|v| ra.hang(v).1.iter().all(|&w| w == 1.0)));
}

/// Kiểm nút gạt sau chia (tiêu chí X1 chia_hinh).
fn kiem_hinh(bang: &BangChia, dinh: &[Vec3], h: &Hinh) -> Hinh {
    let ra = noi_suy_hinh(bang, dinh, h);
    assert_eq!(ra.ten, h.ten);
    assert!(ra.chi_so.windows(2).all(|c| c[0] < c[1]), "chỉ số tăng ngặt");
    assert!(ra.chi_so.iter().all(|&i| (i as usize) < bang.so_dinh()));
    assert_eq!(&ra.chi_so[..h.chi_so.len()], &h.chi_so[..], "chỉ số gốc giữ nguyên");
    assert_eq!(&ra.delta[..h.delta.len()], &h.delta[..]);
    assert!(ra.delta.iter().all(|d| d.is_finite()), "không NaN");
    // tại w = 1: lưới đã chia + delta == dat_dinh(lưới gốc + delta)
    let (mut nghi, mut gat, mut p) = (Vec::new(), Vec::new(), Vec::new());
    bang.dat_dinh(dinh, &[], &mut nghi, &mut p);
    let mut d_goc = dinh.to_vec();
    h.chi_so.iter().zip(&h.delta).for_each(|(&i, d)| d_goc[i as usize] += *d);
    bang.dat_dinh(&d_goc, &[], &mut gat, &mut p);
    ra.chi_so.iter().zip(&ra.delta).for_each(|(&i, d)| nghi[i as usize] += *d);
    let lech = nghi.iter().zip(&gat).map(|(a, b)| a.distance(*b)).fold(0.0f32, f32::max);
    assert!(lech <= 1e-6, "lệch tại w = 1: {lech}");
    assert!(ra.delta[h.delta.len()..].iter().all(|d| d.length_squared() > 1e-14), "đỉnh mới giữ thưa");
    ra
}

#[test]
fn chia_hinh_cach_b() {
    for (ten, (dinh, tam)) in [("ống", ong(0.05, 12, 6)), ("cầu", cau(0.1, 12, 8)), ("hai tấm", hai_tam())] {
        let bang = lap_bang(&dinh, &tam, &ts());
        assert!(!bang.khong_chia(), "{ten}");
        // phồng theo pháp tuyến hướng tâm ở nửa số đỉnh
        let chi_so: Vec<u32> = (0..dinh.len() as u32).filter(|i| i % 2 == 0).collect();
        let delta = chi_so.iter().map(|&i| Vec3::new(dinh[i as usize].x, 0.0, dinh[i as usize].z).normalize_or_zero() * 0.01 + Vec3::Y * 0.002).collect();
        let h = Hinh { ten: "phong".into(), chi_so, delta };
        let ra = kiem_hinh(&bang, &dinh, &h);
        assert!(ra.chi_so.len() > h.chi_so.len(), "{ten}: có đỉnh mới chịu nút gạt");
        // dời một đỉnh
        kiem_hinh(&bang, &dinh, &Hinh { ten: "mot".into(), chi_so: vec![1], delta: vec![Vec3::new(0.0, 0.0, 0.004)] });
    }
}

#[test]
fn chia_hinh_rong_va_toan_0() {
    let (dinh, tam) = cau(0.1, 12, 8);
    let bang = lap_bang(&dinh, &tam, &ts());
    let rong = noi_suy_hinh(&bang, &dinh, &Hinh { ten: "rong".into(), ..Hinh::default() });
    assert_eq!(rong, Hinh { ten: "rong".into(), ..Hinh::default() }, "rỗng → rỗng cùng tên");
    let khong = Hinh { ten: "khong".into(), chi_so: vec![2, 5, 9], delta: vec![Vec3::ZERO; 3] };
    assert_eq!(noi_suy_hinh(&bang, &dinh, &khong), khong, "delta toàn 0 → không thêm đỉnh mới");
    // bảng không chia: chép nguyên
    let khong_chia = lap_bang(&dinh, &tam, &ThamSo { so_luot: 0, ..ThamSo::default() });
    let h = Hinh { ten: "x".into(), chi_so: vec![3], delta: vec![Vec3::X * 0.01] };
    assert_eq!(noi_suy_hinh(&khong_chia, &dinh, &h), h);
}
