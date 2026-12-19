//! G-10 R6 / R6b "không vượt lớp trên" (lõi `day_mat`) trên da giả mặt cầu R 90 mm. Tệp riêng vì `tests/day_mat.rs` đã 260 dòng (trần 300).
//! So "trước R6" bằng chính mã lượt 7 trong bản sao lưu (`#[path]`), không chép lại.
use xuong_toc::day_mat::{day_mat, KHE_LOP, NANG_TRAN};
use xuong_toc::kieu::{TruongKc, Vec3};

/// Cho `#[path]` mã cũ: nó gọi `crate::kieu`.
mod kieu {
    pub use xuong_toc::kieu::*;
}
#[path = "../../../ke_hoach/bao_cao/giao_dien_sao_luu_2026-12-15/toc_day_mat_9/crates/xuong-toc/src/day_mat.rs"]
#[allow(dead_code)]
mod cu;

const R: f32 = 0.09;
const KHE: f32 = 0.0005;

struct Cau;
impl TruongKc for Cau {
    fn kc(&self, p: Vec3) -> (f32, Vec3) {
        (p.length() - R, p.normalize_or_zero())
    }
}

fn bit(v: &[Vec3]) -> Vec<[u32; 3]> {
    v.iter().map(|p| p.to_array().map(f32::to_bits)).collect()
}

/// Tam giác đều cạnh `l`, ba đỉnh ở bán kính `r` quanh +Y (như `tests/day_mat.rs`).
fn lot() -> Vec<Vec3> {
    let (l, r) = (0.040f32, R + 0.001);
    let al = (l / (3f32.sqrt() * r)).asin();
    (0..3).map(|k| {
        let ph = k as f32 * std::f32::consts::TAU / 3.0;
        Vec3::new(ph.cos() * al.sin(), al.cos(), -ph.sin() * al.sin()) * r
    }).collect()
}

/// Tam giác nằm ngang (song song mặt y = 0) tâm `c`, bán kính ngoại tiếp `r`.
fn phu(c: Vec3, r: f32) -> Vec<Vec3> {
    (0..3).map(|k| {
        let ph = 0.3 + k as f32 * std::f32::consts::TAU / 3.0;
        c + Vec3::new(ph.cos(), 0.0, ph.sin()) * r
    }).collect()
}

fn tat_ca(_: Vec3) -> bool {
    true
}

#[test]
fn manh_lot_duoi_tam_phu_khong_vuot_va_dem_lop_chan() {
    // lớp lót: mảnh 40 mm võng ~2 mm dưới da (cần nâng ~2,6 mm); tấm phủ to nằm ngang trên da ở y = R + 0,6 mm (cách mảnh lót ~2,6 mm)
    let l = lot();
    let yc = R + 0.0006;
    let mut d0 = l.clone();
    d0.extend(phu(Vec3::new(0.0, yc, 0.0), 0.2));
    let t = [[0u32, 1, 2], [3, 4, 5]];
    let mut d = d0.clone();
    let so = day_mat(&mut d, &t, &Cau, KHE, &tat_ca);
    println!("lót dưới tấm phủ: {so:?}");
    assert_eq!((so.so_tam_thieu, so.so_tam_vuot, so.so_tam_lop_chan, so.so_dinh_lop_chan), (1, 0, 1, 3), "{so:?}");
    assert!(so.thieu_con <= 1e-5 && so.nang_max > 0.001, "{so:?}");
    assert_eq!(bit(&d[3..]), bit(&d0[3..]), "tấm phủ không đổi");
    // không đỉnh / điểm nào của mảnh lót vượt mặt dưới tấm phủ trừ khe lớp (mặt phẳng y = yc)
    let n = 20;
    let cao = (0..=n).flat_map(|i| (0..=n - i).map(move |j| (i, j))).map(|(i, j)| ((d[0] * i as f32 + d[1] * j as f32 + d[2] * (n - i - j) as f32) / n as f32).y).fold(f32::MIN, f32::max);
    assert!(cao <= yc - KHE_LOP + 2e-6, "cao nhất {:.4} mm, mặt phủ {:.4} mm", cao * 1e3, yc * 1e3);
    // vẫn thiếu khe (đo độc lập ở trọng tâm): đúng là bị chặn chứ không phải đủ
    assert!(Cau.kc((d[0] + d[1] + d[2]) / 3.0).0 < KHE - 1e-4);
}

#[test]
fn khong_tam_phu_nang_nhu_cu_trung_bit_truoc_r6() {
    // mảnh lót một mình; thêm tấm phủ ngoài tầm (12 mm > 8,3 mm); hai tam giác chung đỉnh; đường may (bản sao trùng vị trí)
    let l = lot();
    let ngoai: Vec<Vec3> = l.iter().copied().chain(phu(Vec3::new(0.0, l[0].y + 0.012, 0.0), 0.2)).collect();
    let e = (((l[0] + l[1]) / 2.0) * 2.0 - l[2]).normalize() * (R + 0.001);
    let may = vec![l[0], l[1], l[2], l[0], l[1], e];
    let ca: [(&str, Vec<Vec3>, Vec<[u32; 3]>); 3] = [
        ("một mảnh", l.clone(), vec![[0, 1, 2]]),
        ("phủ ngoài tầm", ngoai, vec![[0, 1, 2], [3, 4, 5]]),
        ("đường may", may, vec![[0, 1, 2], [3, 4, 5]]),
    ];
    for (ten, d0, t) in ca {
        let (mut a, mut b) = (d0.clone(), d0.clone());
        let so = day_mat(&mut a, &t, &Cau, KHE, &tat_ca);
        let c = cu::day_mat(&mut b, &t, &Cau, KHE, &tat_ca);
        println!("{ten}: {so:?}");
        assert!(so.so_dinh_nang > 0, "{ten}: đề phải có nâng");
        assert_eq!(bit(&a), bit(&b), "{ten}: khác bit với trước R6");
        let cu_ = (c.so_tam_xet, c.so_tam_thieu, c.so_tam_bo, c.so_tam_vuot, c.so_dinh_nang, c.thieu_dau, c.nang_max, c.thieu_con, c.so_luot);
        assert_eq!((so.so_tam_xet, so.so_tam_thieu, so.so_tam_bo, so.so_tam_vuot, so.so_dinh_nang, so.thieu_dau, so.nang_max, so.thieu_con, so.so_luot), cu_, "{ten}");
        assert_eq!((so.so_dinh_lop_chan, so.so_tam_lop_chan), (0, 0), "{ten}");
    }
}

#[test]
fn tia_tu_trung_diem_canh_chan_manh_to() {
    // tấm phủ NHỎ (bán kính 6 mm) nằm trên trung điểm cạnh 0–1, xa cả ba đỉnh: chỉ tia từ điểm mẫu trên cạnh gặp nó
    // (cạnh 40 mm có thể chia 5 ô: điểm mẫu gần nhất cách trung điểm 4 mm, nên tấm phủ phải rộng hơn thế)
    let l = lot();
    let m = (l[0] + l[1]) / 2.0;
    let yc = (R * R - m.x * m.x - m.z * m.z).sqrt() + 0.0006;
    let mut d0 = l.clone();
    d0.extend(phu(Vec3::new(m.x, yc, m.z), 0.006));
    assert!(l.iter().all(|p| (p.x - m.x).hypot(p.z - m.z) > 0.012), "đề: tấm phủ không nằm trên đỉnh nào");
    let t = [[0u32, 1, 2], [3, 4, 5]];
    let mut d = d0.clone();
    // tấm phủ không được xét (trọng tâm ngoài vùng `xet`) nhưng vẫn là lớp trên của tia
    let c = Vec3::new(m.x, yc, m.z);
    let so = day_mat(&mut d, &t, &Cau, KHE, &|p: Vec3| p.distance(c) > 0.004);
    println!("trung điểm cạnh: {so:?}");
    assert_eq!((so.so_tam_xet, so.so_tam_lop_chan, so.so_tam_vuot), (1, 1, 0), "{so:?}");
    assert_eq!(bit(&d[3..]), bit(&d0[3..]), "tấm phủ không đổi");
    assert!(so.so_dinh_lop_chan >= 1 && so.thieu_con <= 1e-5 && so.nang_max < NANG_TRAN, "{so:?}");
    let m1 = (d[0] + d[1]) / 2.0;
    assert!(m1.y <= yc - KHE_LOP + 2e-6, "trung điểm lên {:.4} mm, tấm phủ {:.4} mm", m1.y * 1e3, yc * 1e3);
    // đối chứng: không có tấm phủ thì trung điểm lên quá mặt ấy
    let mut e = l.clone();
    day_mat(&mut e, &[[0, 1, 2]], &Cau, KHE, &tat_ca);
    assert!((e[0] + e[1]).y / 2.0 > yc, "đề: không phủ thì trung điểm phải vượt mặt tấm phủ");
}

/// Tấm nằm ngang (song song mặt y = 0) ở độ cao `y`, bán kính ngoại tiếp `rho`, cùng pha với `lot()` (đỉnh nằm trên phương đỉnh của mảnh lót).
fn ngang(y: f32, rho: f32) -> Vec<Vec3> {
    (0..3).map(|k| {
        let ph = k as f32 * std::f32::consts::TAU / 3.0;
        Vec3::new(ph.cos() * rho, y, -ph.sin() * rho)
    }).collect()
}

/// Điểm lưới `n` ô (cả đỉnh) của tam giác `v`.
fn luoi(v: &[Vec3], n: usize) -> Vec<Vec3> {
    (0..=n).flat_map(|i| (0..=n - i).map(move |j| (i, j))).map(|(i, j)| (v[0] * i as f32 + v[1] * j as f32 + v[2] * (n - i - j) as f32) / n as f32).collect()
}

/// R6b: mảnh lót (`lot()`, võng ~2 mm dưới da) dưới tấm ngoài nằm ngang cách nó `khe_lop` theo phương đứng, tấm ngoài CŨNG chìm
/// (rộng hơn 15 % để tia từ đỉnh mảnh lót gặp ruột tấm ngoài). Trả (hình trước, hình sau, số đo).
fn hai_tam_chim(khe_lop: f32) -> (Vec<Vec3>, Vec<Vec3>, xuong_toc::day_mat::DoMat) {
    let l = lot();
    let rho = l[0].x.hypot(l[0].z) * 1.15;
    let mut d0 = l.clone();
    d0.extend(ngang(l[0].y + khe_lop, rho));
    assert!(Cau.kc((d0[3] + d0[4] + d0[5]) / 3.0).0 < -0.0005, "đề: tấm ngoài phải chìm dưới da");
    let mut d = d0.clone();
    let so = day_mat(&mut d, &[[0, 1, 2], [3, 4, 5]], &Cau, KHE, &tat_ca);
    (d0, d, so)
}

/// Khoảng (m) từ điểm `p` của mảnh lót theo tia gốc → p tới mặt phẳng tấm ngoài `w` (nằm ngang vì ba đỉnh nâng như nhau).
fn khe_toi(p: Vec3, w: &[Vec3]) -> f32 {
    let yc = (w[0].y + w[1].y + w[2].y) / 3.0;
    assert!((w[0].y - yc).abs() < 1e-6 && (w[1].y - yc).abs() < 1e-6, "tấm ngoài phải còn nằm ngang");
    yc / p.normalize().y - p.length()
}

#[test]
fn r6b_hai_tam_cung_chim_ca_hai_duoc_nang_thu_tu_giu() {
    let (d0, d, so) = hai_tam_chim(0.0012);
    println!("hai tấm cùng chìm: {so:?}");
    let nang = |i: usize| d[i].distance(d0[i]);
    // tấm ngoài: không ai chặn ⇒ nâng đủ khe (lưới 2 mm cách da ≥ 0,2 mm như cổng (a))
    assert!(nang(3) > 0.001 && luoi(&d[3..], 20).iter().all(|&p| Cau.kc(p).0 >= 0.0002), "tấm ngoài chưa đủ khe: {so:?}");
    // tấm trong: được nâng (không kẹt ở 0), nằm sát dưới tấm ngoài: khe ≥ KHE_LOP − 0,05 mm, và không xa hơn KHE_LOP + 0,1 mm
    assert!(nang(0) > 0.001, "tấm trong kẹt: nâng {:.3} mm", nang(0) * 1e3);
    let k: Vec<f32> = luoi(&d[..3], 20).iter().map(|&p| khe_toi(p, &d[3..])).collect();
    let (kmin, kmax) = (k.iter().copied().fold(f32::MAX, f32::min), k.iter().copied().fold(f32::MIN, f32::max));
    println!("khe tấm trong → tấm ngoài: {:.4}..{:.4} mm", kmin * 1e3, kmax * 1e3);
    assert!(kmin >= KHE_LOP - 5e-5, "thứ tự đảo / quá sát: khe nhỏ nhất {:.4} mm", kmin * 1e3);
    assert!(kmin <= KHE_LOP + 1e-4, "tấm trong không theo sát tấm ngoài: khe nhỏ nhất {:.4} mm", kmin * 1e3);
    // tấm trong còn thiếu khe vì lớp trên chặn: không tính vào thieu_con
    assert_eq!((so.so_tam_thieu, so.so_tam_lop_chan, so.so_tam_vuot), (2, 1, 0), "{so:?}");
    assert!(so.thieu_con <= 1e-5 && so.nang_max <= NANG_TRAN, "{so:?}");
}

#[test]
fn r6b_hai_mat_sat_nhau_cung_len() {
    // hai mặt của một thẻ tóc cách nhau 0,1 mm, cùng chìm: R6 cho mặt trong trần 0 (kẹt); R6b phải cho cả hai lên
    let (d0, d, so) = hai_tam_chim(0.0001);
    println!("hai mặt sát nhau: {so:?}");
    let (a, b) = (d[0].distance(d0[0]), d[3].distance(d0[3]));
    assert!(a > 0.001 && b > 0.001, "mặt trong {:.3} mm, mặt ngoài {:.3} mm", a * 1e3, b * 1e3);
    let kmin = luoi(&d[..3], 20).iter().map(|&p| khe_toi(p, &d[3..])).fold(f32::MAX, f32::min);
    assert!(kmin >= KHE_LOP - 5e-5, "thứ tự đảo: khe nhỏ nhất {:.4} mm", kmin * 1e3);
    assert!(luoi(&d[3..], 20).iter().all(|&p| Cau.kc(p).0 >= 0.0002), "mặt ngoài chưa đủ khe");
    assert!(so.thieu_con <= 1e-5, "{so:?}");
}
