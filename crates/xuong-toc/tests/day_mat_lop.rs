//! G-10 R7 bước 3 NÂNG: trần lớp trên (tia theo pháp tuyến da vào lưới đã chia, lặp Jacobi) + luật một lớp, trên da giả mặt cầu R 90 mm.
use xuong_toc::day_mat::{day_mat, DoMat, KHE_LOP, NANG_TRAN};
use xuong_toc::kieu::{TruongKc, Vec3};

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

/// Tam giác đều cạnh 40 mm, ba đỉnh ở bán kính R + 1 mm quanh +Y (võng ~2 mm dưới da).
fn lot() -> Vec<Vec3> {
    let (l, r) = (0.040f32, R + 0.001);
    let al = (l / (3f32.sqrt() * r)).asin();
    (0..3).map(|k| {
        let ph = k as f32 * std::f32::consts::TAU / 3.0;
        Vec3::new(ph.cos() * al.sin(), al.cos(), -ph.sin() * al.sin()) * r
    }).collect()
}

/// Tam giác nằm ngang ở độ cao `y`, bán kính ngoại tiếp `rho`, cùng pha với `lot()`.
fn ngang(y: f32, rho: f32) -> Vec<Vec3> {
    (0..3).map(|k| {
        let ph = k as f32 * std::f32::consts::TAU / 3.0;
        Vec3::new(ph.cos() * rho, y, -ph.sin() * rho)
    }).collect()
}

fn tat_ca(_: Vec3) -> bool {
    true
}

/// Lưới hai tam giác (lót + tấm ngang) qua `day_mat`: (hình trước, hình sau, tam giác sau, gốc, số đo).
fn chay(y: f32, rho: f32) -> (Vec<Vec3>, Vec<Vec3>, Vec<[u32; 3]>, Vec<u32>, DoMat) {
    let mut d0 = lot();
    d0.extend(ngang(y, rho));
    let mut d = d0.clone();
    let (c, so) = day_mat(&mut d, &[[0, 1, 2], [3, 4, 5]], &Cau, KHE, &tat_ca);
    (d0, d, c.tam, c.goc, so)
}

/// Giao tia (o, h) với tam giác (hai mặt): t > 0.
fn tia(o: Vec3, h: Vec3, v: [Vec3; 3]) -> Option<f32> {
    let (e1, e2) = (v[1] - v[0], v[2] - v[0]);
    let p = h.cross(e2);
    let det = e1.dot(p);
    let s = o - v[0];
    let (u, q) = (s.dot(p) / det, s.cross(e1));
    let (w, t) = (h.dot(q) / det, e2.dot(q) / det);
    (det.abs() > 1e-14 && u >= 0.0 && w >= 0.0 && u + w <= 1.0 && t > 0.0).then_some(t)
}

/// Khe nhỏ nhất (theo pháp tuyến da) từ đỉnh của các tam giác gốc 0 tới các tam giác gốc 1, sau nâng.
fn khe_lop(d: &[Vec3], t: &[[u32; 3]], goc: &[u32]) -> f32 {
    let tren: Vec<[Vec3; 3]> = t.iter().zip(goc).filter(|x| *x.1 == 1).map(|x| x.0.map(|i| d[i as usize])).collect();
    let duoi: Vec<u32> = t.iter().zip(goc).filter(|x| *x.1 == 0).flat_map(|x| *x.0).collect();
    duoi.iter().filter_map(|&i| tren.iter().filter_map(|&v| tia(d[i as usize], d[i as usize].normalize(), v)).reduce(f32::min)).fold(f32::MAX, f32::min)
}

#[test]
fn lot_duoi_tam_phu_khong_vuot_va_dem_lop_chan() {
    // tấm phủ to nằm ngang trên da ở y = R + 0,6 mm (không chìm: không đánh dấu, không đổi); mảnh lót cần nâng ~2,6 mm ở giữa
    let yc = R + 0.0006;
    let (d0, d, t, goc, so) = chay(yc, 0.2);
    println!("lót dưới tấm phủ: {so:?}");
    assert_eq!((so.so_tam_chia, so.so_tam_vuot), (1, 0), "{so:?}");
    assert!(so.so_dinh_lop_chan >= 1 && so.so_tam_lop_chan >= 1 && so.nang_max > 0.001, "{so:?}");
    assert_eq!(bit(&d[3..6]), bit(&d0[3..]), "tấm phủ không đổi");
    assert!(t.contains(&[3, 4, 5]), "tấm phủ không bị cắt");
    let k = khe_lop(&d, &t, &goc);
    println!("khe lót → phủ nhỏ nhất {:.4} mm", k * 1e3);
    assert!(k >= KHE_LOP - 2e-6, "đỉnh mảnh lót vượt trần lớp: khe {:.4} mm", k * 1e3);
}

#[test]
fn phu_ngoai_tam_tia_khong_doi_gi() {
    // tấm phủ cao hơn 12 mm (> NANG_TRAN + KHE_LOP): kết quả mảnh lót trùng từng bit với khi không có tấm phủ
    let l = lot();
    let (_, a, ta, _, sa) = chay(l[0].y + 0.012, 0.2);
    let mut b = l.clone();
    let (cb, sb) = day_mat(&mut b, &[[0, 1, 2]], &Cau, KHE, &tat_ca);
    println!("phủ ngoài tầm: {sa:?}");
    assert_eq!((sa.so_dinh_lop_chan, sa.so_tam_lop_chan, sa.so_tam_chia, sa.so_dinh_them), (0, 0, sb.so_tam_chia, sb.so_dinh_them));
    assert!(sa.so_dinh_nang > 0 && sa.nang_max == sb.nang_max, "{sa:?} / {sb:?}");
    // đỉnh mới của lưới hai mảnh = đỉnh mới của lưới một mảnh (dời chỉ số 3)
    assert_eq!(bit(&a[6..]), bit(&b[3..]));
    assert_eq!(ta.len(), cb.tam.len() + 1);
}

#[test]
fn hai_tam_cung_chim_ca_hai_len_thu_tu_giu() {
    // tấm ngoài nằm ngang cách mảnh lót 1,2 mm theo phương đứng, CŨNG chìm, rộng hơn 15 %
    let l = lot();
    let (d0, d, t, goc, so) = chay(l[0].y + 0.0012, l[0].x.hypot(l[0].z) * 1.15);
    println!("hai tấm cùng chìm: {so:?}");
    assert!(Cau.kc((d0[3] + d0[4] + d0[5]) / 3.0).0 < -0.0005, "đề: tấm ngoài phải chìm dưới da");
    assert!(so.so_tam_chia == 2 && so.nang_max <= NANG_TRAN && so.so_dinh_lop_chan >= 1, "{so:?}");
    let nang_lot = d.iter().enumerate().filter(|&(i, _)| i >= 6).map(|(_, p)| Cau.kc(*p).0).fold(f32::MIN, f32::max);
    assert!(nang_lot > 0.0, "đỉnh mới phải lên trên da");
    let k = khe_lop(&d, &t, &goc);
    println!("khe lót → ngoài nhỏ nhất {:.4} mm", k * 1e3);
    assert!(k >= KHE_LOP - 5e-5, "thứ tự đảo: khe nhỏ nhất {:.4} mm", k * 1e3);
}

#[test]
fn hai_mat_sat_nhau_la_mot_lop_cung_len() {
    // hai mặt một thẻ tóc cách nhau 0,1 mm (< KHE_LOP, song song): luật một lớp ⇒ không chặn nhau, cả hai lên đủ khe
    let l = lot();
    let (d0, d, t, goc, so) = chay(l[0].y + 0.0001, l[0].x.hypot(l[0].z) * 1.15);
    println!("hai mặt sát nhau: {so:?}");
    assert!(so.so_tam_chia == 2 && so.thieu_con <= 1e-5, "{so:?}");
    assert_eq!((so.so_dinh_lop_chan, so.so_tam_lop_chan), (0, 0), "{so:?}");
    for g in 0..2u32 {
        let tg: Vec<[u32; 3]> = t.iter().zip(&goc).filter(|x| *x.1 == g).map(|x| *x.0).collect();
        let thap = tg.iter().flat_map(|tr| tr.map(|i| Cau.kc(d[i as usize]).0)).fold(f32::MAX, f32::min);
        assert!(thap >= KHE - 1e-5, "mặt {g}: đỉnh thấp nhất {:.4} mm", thap * 1e3);
    }
    assert_eq!(d0.len(), 6);
}
