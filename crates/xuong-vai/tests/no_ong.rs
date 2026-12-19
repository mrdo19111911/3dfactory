//! Test giả nhanh cho nở ống mảnh Cứng (`no_ong`, lượt 7 2026-12-16): ống HẸP và LỆCH quanh một trụ "chân" → sau nở
//! không đỉnh nào xuyên, không cạnh nào giãn > 2×, hai vòng kề nhau có bán kính chênh nhỏ; mảnh không dạng ống → None.

use xuong_vai::kieu::{TruongKc, Vec3};
use xuong_vai::no_ong::no_ong;

/// Trường kc của trụ đứng bán kính `r` quanh trục y qua (x0, 0, 0) (kc có dấu, pháp tuyến hướng ra).
struct Tru {
    x0: f32,
    r: f32,
}

impl TruongKc for Tru {
    fn kc(&self, p: Vec3) -> (f32, Vec3) {
        let d = Vec3::new(p.x - self.x0, 0.0, p.z);
        let l = d.length();
        (l - self.r, if l > 1e-9 { d / l } else { Vec3::X })
    }
}

/// Ống vòng: `so_vong` vòng cách 1 cm từ y = 0,05, mỗi vòng `so_goc` đỉnh, bán kính `r(vòng)`, tâm x = `x0`.
fn ong(so_vong: usize, so_goc: usize, x0: f32, r: impl Fn(usize) -> f32) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let mut d = Vec::new();
    for i in 0..so_vong {
        for j in 0..so_goc {
            let g = j as f32 / so_goc as f32 * std::f32::consts::TAU;
            d.push(Vec3::new(x0 + r(i) * g.cos(), 0.05 + i as f32 * 0.01, r(i) * g.sin()));
        }
    }
    let mut t = Vec::new();
    for i in 0..so_vong as u32 - 1 {
        for j in 0..so_goc as u32 {
            let (a, b) = (i * so_goc as u32 + j, i * so_goc as u32 + (j + 1) % so_goc as u32);
            t.push([a, b, a + so_goc as u32]);
            t.push([b, b + so_goc as u32, a + so_goc as u32]);
        }
    }
    (d, t)
}

fn than_tru(x0: f32, r: f32) -> Vec<Vec3> {
    (0..60).flat_map(|i| (0..32).map(move |j| { let g = j as f32 / 32.0 * std::f32::consts::TAU; Vec3::new(x0 + r * g.cos(), i as f32 * 0.01, r * g.sin()) })).collect()
}

#[test]
fn ong_hep_lech_no_ra_khong_xuyen_khong_gian() {
    let kc = Tru { x0: 0.0, r: 0.05 };
    let than = than_tru(0.0, 0.05);
    // Ống hẹp dần (4,6 → 4,2 cm) và lệch 1 cm sang +x: một phía cắm sâu vào trụ.
    let (p, tam) = ong(40, 24, 0.01, |i| 0.046 - 0.0001 * i as f32);
    let khe = 0.005;
    let (q, tin) = no_ong(&p, &than, &kc, khe).expect("phải nhận là ống");
    assert_eq!(q.len(), p.len());
    let kc_min = q.iter().map(|x| kc.kc(*x).0).fold(f32::INFINITY, f32::min);
    assert!(kc_min >= khe - 1e-3, "còn sát/xuyên: kc min {kc_min} ({tin})");
    let gian = tam.iter().flat_map(|t| (0..3).map(move |k| (t[k] as usize, t[(k + 1) % 3] as usize))).filter(|&(a, b)| q[a].distance(q[b]) > 2.0 * p[a].distance(p[b])).count();
    assert_eq!(gian, 0, "cạnh giãn > 2× ({tin})");
    // Bán kính trung bình mỗi vòng quanh tâm vòng: hai vòng kề chênh < 5 %.
    let r_vong: Vec<f32> = (0..40).map(|i| {
        let v = &q[i * 24..(i + 1) * 24];
        let c = v.iter().fold(Vec3::ZERO, |a, x| a + *x) / 24.0;
        v.iter().map(|x| Vec3::new(x.x - c.x, 0.0, x.z - c.z).length()).sum::<f32>() / 24.0
    }).collect();
    for w in r_vong.windows(2) {
        assert!((w[1] / w[0] - 1.0).abs() < 0.05, "vòng kề chênh: {r_vong:?}");
    }
    assert!(r_vong.iter().all(|&r| r < 0.05 * 1.3), "nở quá tay: {r_vong:?} ({tin})");
}

#[test]
fn manh_khong_dang_ong_giu_nguyen() {
    let kc = Tru { x0: 0.0, r: 0.05 };
    // Ống ngắn mà rộng (dài 4 cm, bán kính 8 cm): tỉ dài < 2.
    let (p, _) = ong(5, 24, 0.0, |_| 0.08);
    assert!(no_ong(&p, &than_tru(0.0, 0.05), &kc, 0.005).is_none());
}
