//! Test tổng hợp `cung_theo` (mảnh cứng đi theo thân): thân trụ kín giả (`gia::than_tru`) được xoay/gập/phình,
//! mảnh hộp/dải cứng bám theo. Tiêu chí: mọi cạnh giữ độ dài (sai số ≤ 1e-5 tương đối), không đỉnh nào trong thân
//! (đo bằng trường ĐỘC LẬP: `KcHop` của thân tư thế hoặc trụ giải tích), theo đúng phép cứng khi thân cứng, tất định.

use xuong_kieu::kieu::Quat;
use xuong_va_cham::kc_hop::KcHop;
use xuong_va_cham::kc_luoi::KcLuoi;
use xuong_vai::cung_theo::{CungTheo, ThamSoCung};
use xuong_vai::gia::{than_tru, TruGiai, Y_DAY, Y_DINH};
use xuong_vai::kieu::{TruongKc, Vec3};

/// Hộp kín (8 đỉnh, 12 tam giác hướng ra) từ góc `a` tới góc `b`.
fn hop(a: Vec3, b: Vec3, goc: u32) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let d: Vec<Vec3> = (0..8).map(|i| Vec3::new(if i & 1 == 0 { a.x } else { b.x }, if i & 2 == 0 { a.y } else { b.y }, if i & 4 == 0 { a.z } else { b.z })).collect();
    let t = [[0, 2, 1], [1, 2, 3], [4, 5, 6], [5, 7, 6], [0, 1, 4], [1, 5, 4], [2, 6, 3], [3, 6, 7], [0, 4, 2], [2, 4, 6], [1, 3, 5], [3, 7, 5]];
    (d, t.iter().map(|t: &[u32; 3]| t.map(|i| i + goc)).collect())
}

/// Thân gập: phần y > 1.3 xoay `goc` quanh trục z qua (0, 1.3, 0), trộn tuyến tính trong dải 1.25–1.35.
fn gap(p: Vec3, goc: f32) -> Vec3 {
    let w = ((p.y - 1.25) / 0.1).clamp(0.0, 1.0);
    let j = Vec3::new(0.0, 1.3, 0.0);
    j + Quat::from_rotation_z(goc * w) * (p - j)
}

/// Sai số cạnh tương đối lớn nhất (|l − l0| / l0) của `x` so với `x0`.
fn sai_canh(x: &[Vec3], x0: &[Vec3], tam: &[[u32; 3]]) -> f32 {
    let mut m = 0.0f32;
    for t in tam {
        for k in 0..3 {
            let (a, b) = (t[k] as usize, t[(k + 1) % 3] as usize);
            let l0 = x0[a].distance(x0[b]);
            m = m.max((x[a].distance(x[b]) - l0).abs() / l0);
        }
    }
    m
}

/// Dựng `CungTheo` trên thân trụ nghỉ rồi đặt lên thân `tu_the`; trả (đỉnh, kết quả, số khối).
fn chay(dinh: &[Vec3], tam: &[[u32; 3]], tu_the: &[Vec3]) -> (Vec<Vec3>, xuong_vai::cung_theo::KetQuaCung, usize) {
    let t = than_tru();
    let ct = CungTheo::moi(dinh, tam, &t.dinh, &t.tam, &KcLuoi::moi(&t.dinh, &t.tam), ThamSoCung::default());
    let mut ra = Vec::new();
    let kq = ct.dat(tu_the, &KcLuoi::moi(tu_the, &t.tam), &mut ra);
    (ra, kq, ct.so_khoi())
}

fn kc_min(x: &[Vec3], kc: &dyn TruongKc) -> f32 {
    x.iter().map(|p| kc.kc(*p).0).fold(f32::INFINITY, f32::min)
}

#[test]
fn cung_theo_chuyen_dong_cung_ca_than() {
    let t = than_tru();
    let (q, d) = (Quat::from_axis_angle(Vec3::new(1.0, 2.0, 3.0).normalize(), 0.7), Vec3::new(0.1, -0.2, 0.3));
    let tt: Vec<Vec3> = t.dinh.iter().map(|p| q * *p + d).collect();
    let (dinh, tam) = hop(Vec3::new(-0.015, 1.5, 0.102), Vec3::new(0.015, 1.53, 0.132), 0);
    let (ra, kq, _) = chay(&dinh, &tam, &tt);
    for (a, b) in ra.iter().zip(&dinh) {
        assert!(a.distance(q * *b + d) < 1e-5, "không theo phép cứng của thân: {a} vs {}", q * *b + d);
    }
    assert!(sai_canh(&ra, &dinh, &tam) <= 1e-5);
    assert_eq!(kq.vong_max, 0, "không cần đẩy");
    assert!(kc_min(&ra, &KcHop::moi(&tt, &t.tam, 1e-6)) > 0.0);
}

#[test]
fn cung_theo_than_gap_theo_doan_tren() {
    let t = than_tru();
    let goc = 50f32.to_radians();
    let tt: Vec<Vec3> = t.dinh.iter().map(|p| gap(*p, goc)).collect();
    let (dinh, tam) = hop(Vec3::new(-0.015, 1.5, 0.102), Vec3::new(0.015, 1.53, 0.132), 0);
    let (ra, _, _) = chay(&dinh, &tam, &tt);
    for (a, b) in ra.iter().zip(&dinh) {
        assert!(a.distance(gap(*b, goc)) < 1e-4, "không theo đoạn trên: {a} vs {}", gap(*b, goc));
    }
    assert!(sai_canh(&ra, &dinh, &tam) <= 1e-5);
    assert!(kc_min(&ra, &KcHop::moi(&tt, &t.tam, 1e-6)) > 0.0, "xuyên thân");
}

#[test]
fn cung_theo_day_ra_khi_than_phinh() {
    // Dải cung ôm 120° quanh +z, r = 0.101 (hở 1 mm); thân phình 10 % → khớp cứng chỉ dời ~8 mm, hai đầu dải lọt
    // vào thân → phải tịnh tiến cứng ra ngoài.
    let t = than_tru();
    let tt: Vec<Vec3> = t.dinh.iter().map(|p| Vec3::new(p.x * 1.1, p.y, p.z * 1.1)).collect();
    let (nu, nv) = (13usize, 6usize);
    let mut dinh = Vec::new();
    for k in 0..nv {
        for j in 0..nu {
            let g = (-60.0 + 120.0 * j as f32 / (nu - 1) as f32).to_radians();
            dinh.push(Vec3::new(0.101 * g.sin(), 1.45 + 0.03 * k as f32, 0.101 * g.cos()));
        }
    }
    let mut tam = Vec::new();
    for k in 0..nv as u32 - 1 {
        for j in 0..nu as u32 - 1 {
            let (a, b, c, d) = (k * nu as u32 + j, k * nu as u32 + j + 1, (k + 1) * nu as u32 + j, (k + 1) * nu as u32 + j + 1);
            tam.extend([[a, b, c], [b, d, c]]);
        }
    }
    let (ra, kq, so) = chay(&dinh, &tam, &tt);
    assert_eq!(so, 1);
    assert!(kq.vong_max >= 1 && kq.doi_day_max > 0.0, "phải đẩy: {kq:?}");
    assert_eq!(kq.con_duoi, 0);
    assert!(sai_canh(&ra, &dinh, &tam) <= 1e-5, "biến dạng {}", sai_canh(&ra, &dinh, &tam));
    let tru = TruGiai { r: 0.11, y0: Y_DAY, y1: Y_DINH };
    assert!(kc_min(&ra, &tru) >= 0.0, "còn trong trụ phình: {}", kc_min(&ra, &tru));
}

#[test]
fn cung_theo_hai_khoi_di_rieng() {
    // Một lưới hai hộp xa nhau (như đôi giày): đoạn trên gập, đoạn dưới đứng → mỗi khối theo đoạn của nó.
    let t = than_tru();
    let goc = 40f32.to_radians();
    let tt: Vec<Vec3> = t.dinh.iter().map(|p| gap(*p, goc)).collect();
    let (mut dinh, mut tam) = hop(Vec3::new(-0.015, 1.5, 0.102), Vec3::new(0.015, 1.53, 0.132), 0);
    let (d2, t2) = hop(Vec3::new(-0.015, 1.0, 0.102), Vec3::new(0.015, 1.03, 0.132), 8);
    (dinh.extend(d2), tam.extend(t2));
    let (ra, _, so) = chay(&dinh, &tam, &tt);
    assert_eq!(so, 2);
    for (a, b) in ra.iter().zip(&dinh) {
        assert!(a.distance(gap(*b, goc)) < 1e-4, "khối không theo đoạn của nó: {a} vs {}", gap(*b, goc));
    }
    assert!(sai_canh(&ra, &dinh, &tam) <= 1e-5);
}

#[test]
fn cung_khop_ben_bo_neo_da_gap() {
    // 70 % neo đi theo một phép cứng, 30 % neo (da đang gập) lệch 3 cm → khớp bền theo phần đông, khớp thường lệch.
    let (q, d) = (Quat::from_rotation_y(0.8), Vec3::new(0.05, 0.1, -0.02));
    let p: Vec<Vec3> = (0..100).map(|i| Vec3::new((i % 10) as f32 * 0.01, (i / 10) as f32 * 0.01, ((i * 7) % 5) as f32 * 0.004)).collect();
    let mut dich: Vec<Vec3> = p.iter().map(|x| q * *x + d).collect();
    dich.iter_mut().skip(70).for_each(|x| *x += Vec3::new(0.0, -0.03, 0.02));
    let (k, l0, l1) = xuong_vai::cung_khop::khop_ben(&p, &dich);
    let sai = p.iter().take(70).map(|x| k.ap(*x).distance(q * *x + d)).fold(0.0f32, f32::max);
    assert!(sai < 1e-4, "khớp bền lệch phần đông {sai}");
    assert!(l0 > 1e-3 && l1 < 1e-4, "trung vị phần dư thường {l0} / bền {l1}");
}

#[test]
fn cung_theo_tat_dinh_trung_bit() {
    let t = than_tru();
    let tt: Vec<Vec3> = t.dinh.iter().map(|p| gap(Vec3::new(p.x * 1.05, p.y, p.z * 1.05), 0.6)).collect();
    let (dinh, tam) = hop(Vec3::new(-0.02, 1.33, 0.1), Vec3::new(0.02, 1.4, 0.13), 0);
    let (a, ka, _) = chay(&dinh, &tam, &tt);
    let (b, kb, _) = chay(&dinh, &tam, &tt);
    assert_eq!(ka, kb);
    assert!(a.iter().zip(&b).all(|(x, y)| x.to_array().map(f32::to_bits) == y.to_array().map(f32::to_bits)));
}
