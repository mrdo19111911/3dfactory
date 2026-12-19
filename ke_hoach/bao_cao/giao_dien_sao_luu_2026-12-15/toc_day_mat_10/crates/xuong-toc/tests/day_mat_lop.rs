//! G-10 R6 "không vượt lớp trên" (lõi `day_mat`) trên da giả mặt cầu R 90 mm. Tệp riêng vì `tests/day_mat.rs` đã 260 dòng (trần 300).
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
