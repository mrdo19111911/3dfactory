//! Kiểm `neo_xa` (neo tầm xa cho ghim cứng, gói sửa VAI-1.8).

use xuong_pbd::kieu::*;
use xuong_pbd::neo_xa::{dung_neo_xa, giai_neo_xa, NeoXa};
use xuong_pbd::{dung, gia};

#[test]
fn chuoi_khoang_cach_trac_dia() {
    let (v, k) = gia::chuoi_hat(6, 0.1);
    let g = [Ghim { dinh: 0, dich: v.x[0], mem: 0.0 }];
    let n = dung_neo_xa(6, &k, &g);
    assert_eq!(n.len(), 5);
    for (j, nx) in n.iter().enumerate() {
        assert_eq!((nx.dinh, nx.ghim), (j as u32 + 1, 0));
        assert!((nx.d - 0.1 * (j + 1) as f32).abs() < 1e-6, "{nx:?}");
    }
    // Ghim mềm không sinh neo.
    assert!(dung_neo_xa(6, &k, &[Ghim { mem: 1e-3, ..g[0] }]).is_empty());
}

#[test]
fn dai_hai_ghim_chon_ghim_gan_hoa_thi_chi_so_nho() {
    let (dinh, tam) = gia::dai_20cm();
    let (_, k, _) = dung::dung(&dinh, &tam, 0.2);
    let g = [20u32, 0].map(|i| Ghim { dinh: i, dich: dinh[i as usize], mem: 0.0 });
    let n = dung_neo_xa(dinh.len(), &k, &g);
    assert_eq!(n.len(), dinh.len() - 2);
    // Đỉnh 1 gần ghim đỉnh 0 (chỉ số ghim 1); đỉnh 19 gần ghim đỉnh 20 (chỉ số 0); đỉnh 10 cách đều → ghim 0.
    let tim = |i: u32| *n.iter().find(|x| x.dinh == i).unwrap();
    assert_eq!(tim(1).ghim, 1);
    assert_eq!(tim(19).ghim, 0);
    assert_eq!(tim(10).ghim, 0);
    assert!((tim(10).d - 0.1).abs() < 1e-6);
    // Mọi d ≥ khoảng cách Euclid lúc nghỉ (đồ thị không đi tắt).
    for x in &n {
        let e = (dinh[x.dinh as usize] - g[x.ghim as usize].dich).length();
        assert!(x.d >= e * (1.0 - 1e-6), "{x:?} {e}");
    }
    assert_eq!(n, dung_neo_xa(dinh.len(), &k, &g));
}

#[test]
fn giai_mot_phia() {
    let g = [Ghim { dinh: 0, dich: Vec3::ZERO, mem: 0.0 }];
    let nx = NeoXa { dinh: 1, ghim: 0, d: 1.0 };
    let w = [0.0, 1.0];
    // Trong bán kính: không đổi bit.
    let mut x = vec![Vec3::ZERO, Vec3::new(0.3, 0.4, 0.0)];
    assert!(giai_neo_xa(&mut x, &w, &nx, &g));
    assert_eq!(x[1], Vec3::new(0.3, 0.4, 0.0));
    // Ngoài: kéo về mặt cầu, giữ hướng.
    x[1] = Vec3::new(0.0, -3.0, 0.0);
    assert!(giai_neo_xa(&mut x, &w, &nx, &g));
    assert!((x[1] - Vec3::new(0.0, -1.0, 0.0)).length() < 1e-6);
    // Đỉnh w = 0 không dời; chỉ số sai / NaN → false, không ghi.
    let mut y = vec![Vec3::ZERO, Vec3::new(0.0, -3.0, 0.0)];
    assert!(giai_neo_xa(&mut y, &[0.0, 0.0], &nx, &g));
    assert_eq!(y[1].y, -3.0);
    assert!(!giai_neo_xa(&mut y, &w, &NeoXa { ghim: 5, ..nx }, &g));
    y[1] = Vec3::new(f32::NAN, 0.0, 0.0);
    assert!(!giai_neo_xa(&mut y, &w, &nx, &g));
}
