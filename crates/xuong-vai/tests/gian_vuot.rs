//! Thước giãn vượt thân (VAI-3.6) trên dữ liệu giả: thân = lưới phẳng 10×10 cm, áo = lưới phẳng cách 2 mm.

use xuong_vai::gian_vuot::{do_canh, do_vuot, ti_so_da, ThamSoVuot, ThanNghi};
use xuong_vai::kieu::Vec3;

fn luoi(n: usize, dz: f32) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let mut d = Vec::new();
    for j in 0..=n {
        for i in 0..=n {
            d.push(Vec3::new(i as f32 * 0.01, j as f32 * 0.01, dz));
        }
    }
    let mut t = Vec::new();
    let w = (n + 1) as u32;
    for j in 0..n as u32 {
        for i in 0..n as u32 {
            let k = j * w + i;
            t.push([k, k + 1, k + w]);
            t.push([k + 1, k + w + 1, k + w]);
        }
    }
    (d, t)
}

fn bien(d: &[Vec3], f: impl Fn(Vec3) -> Vec3) -> Vec<Vec3> {
    d.iter().map(|&p| f(p)).collect()
}

#[test]
fn ao_theo_dung_than_vuot_bang_0() {
    let (than, tam_than) = luoi(10, 0.0);
    let (ao, tam_ao) = luoi(10, 0.002);
    // Thân giãn 1,5 lần theo x, xoay nhẹ quanh z: áo biến dạng y hệt.
    let f = |p: Vec3| Vec3::new(p.x * 1.5 + 0.1 * p.y, p.y, p.z);
    let (than2, ao2) = (bien(&than, f), bien(&ao, f));
    let tn = ThanNghi::moi(&than, &tam_than);
    let t = do_vuot(&tn, &than2, &ao, &ao2, &tam_ao, &ThamSoVuot::default());
    assert!(t.so_canh > 100 && t.khong_tim == 0);
    assert!(t.vuot_max.abs() < 1e-3, "vượt max {}", t.vuot_max);
    assert!(t.tho_max > 0.4, "giãn thô phải lớn (thân cũng giãn): {}", t.tho_max);
}

#[test]
fn ao_keo_gap_doi_so_voi_than_vuot_100() {
    let (than, tam_than) = luoi(10, 0.0);
    let (ao, tam_ao) = luoi(10, 0.002);
    let than2 = bien(&than, |p| Vec3::new(p.x * 1.5, p.y, p.z));
    let ao2 = bien(&ao, |p| Vec3::new(p.x * 3.0, p.y * 2.0, p.z)); // gấp đôi thân theo cả x và y
    let tn = ThanNghi::moi(&than, &tam_than);
    let (c, _, _) = do_canh(&tn, &than2, &ao, &ao2, &tam_ao, &ThamSoVuot::default());
    // Cạnh dọc x: áo ×3, thân ×1,5 → vượt 100 %; cạnh dọc y: áo ×2, thân ×1 → vượt 100 %.
    for e in c.iter().filter(|e| (ao[e.a as usize].y - ao[e.b as usize].y).abs() < 1e-6) {
        assert!((e.vuot - 1.0).abs() < 1e-3, "{e:?}");
    }
    for e in c.iter().filter(|e| (ao[e.a as usize].x - ao[e.b as usize].x).abs() < 1e-6) {
        assert!((e.vuot - 1.0).abs() < 1e-3, "{e:?}");
    }
}

#[test]
fn ti_so_da_theo_huong() {
    let t0 = [Vec3::ZERO, Vec3::X, Vec3::Y];
    let t1 = t0.map(|p| Vec3::new(p.x * 2.0, p.y, 0.0));
    assert!((ti_so_da(t0, t1, Vec3::X).unwrap() - 2.0).abs() < 1e-5);
    assert!((ti_so_da(t0, t1, Vec3::Y).unwrap() - 1.0).abs() < 1e-5);
    assert!((ti_so_da(t0, t1, Vec3::new(1.0, 1.0, 0.0)).unwrap() - 2.5f32.sqrt()).abs() < 1e-5);
    assert!(ti_so_da(t0, t1, Vec3::Z).is_none());
}

#[test]
fn bo_canh_ngan() {
    let (than, tam_than) = luoi(10, 0.0);
    let (ao, tam_ao) = luoi(10, 0.002);
    let tn = ThanNghi::moi(&than, &tam_than);
    let ts = ThamSoVuot { l0_toi_thieu: 0.05, ..Default::default() };
    let (c, ngan, _) = do_canh(&tn, &than, &ao, &ao, &tam_ao, &ts);
    assert!(c.is_empty() && ngan > 0);
}
