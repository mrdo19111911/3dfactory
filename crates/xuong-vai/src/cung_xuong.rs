//! Mảnh CỨNG đi theo người bằng XƯƠNG (đường nhanh của app, THÊM — không thay `cung_theo::CungTheo`): mỗi MẢNH RỜI
//! (thành phần liên thông theo tam giác) bám MỘT xương thân, đỉnh = ma trận da của xương × đỉnh nghỉ. Kết quả trả dưới
//! dạng `Da` cứng (mỗi đỉnh một xương trọng số 1) → app dùng chung đường LBS trên GPU, CPU 0 ms.
//! Luật chọn xương (chung, không theo tên): dải TIẾP XÚC của mảnh rời — các đỉnh có |kc tới thân nghỉ| ≤ min +
//! `DAI_TIEP_XUC` (chỗ mảnh tựa lên thân: lòng giày, mặt trong khoá/giáp) — cộng trọng số da THÂN của đỉnh thân gần
//! điểm gần nhất; xương tổng lớn nhất (hoà → chỉ số nhỏ). Theo mảnh rời vì một mảnh GLB có thể chứa nhiều vật tách
//! nhau (đo 2026-12-15: `bo_cong_so` một mảnh = hai chiếc giày → cả đôi theo cẳng chân trái, chiếc phải xuyên khi squat).
//! Tất định (thứ tự đỉnh/tam giác).

use crate::kieu::{Da, Manh, ThanMac, TruongKc};
use xuong_va_cham::kc_luoi::KcLuoi;

/// Bề dày dải tiếp xúc (m).
pub const DAI_TIEP_XUC: f32 = 0.01;

/// Khoảng cách (m) dưới đó hai đỉnh coi như cùng một vật khi tìm mảnh rời (đường may/UV tách đỉnh trùng chỗ; vật ghép
/// nhiều mảnh sát nhau). ĐO 2026-12-15: không hàn, mảnh 'mao' của `vay_xanh_mu` vỡ thành hàng trăm mảnh rời gán
/// đùi/cánh tay/gốc lẫn lộn (vật bị xé khi cử động); hàn 1 mm vẫn còn hàng chục → 1 cm (hai chiếc giày cách xa vẫn tách).
pub const HAN_ROI: f32 = 0.01;

fn goc(cha: &mut [u32], mut i: u32) -> u32 {
    while cha[i as usize] != i {
        cha[i as usize] = cha[cha[i as usize] as usize];
        i = cha[i as usize];
    }
    i
}

fn noi(cha: &mut [u32], a: u32, b: u32) {
    let (a, b) = (goc(cha, a), goc(cha, b));
    if a != b {
        cha[a.max(b) as usize] = a.min(b);
    }
}

/// Mảnh rời: nhãn thành phần mỗi đỉnh (đánh số theo đỉnh nhỏ nhất, tăng dần) và số thành phần. Hai đỉnh cùng mảnh khi
/// chung tam giác hoặc cách nhau ≤ `HAN_ROI` (lưới ô băm, so 27 ô kề).
pub fn manh_roi(dinh: &[crate::kieu::Vec3], tam: &[[u32; 3]]) -> (Vec<u32>, usize) {
    let so_dinh = dinh.len();
    let mut cha: Vec<u32> = (0..so_dinh as u32).collect();
    for t in tam {
        (noi(&mut cha, t[0], t[1]), noi(&mut cha, t[0], t[2]));
    }
    let o = |p: crate::kieu::Vec3| { let q = (p / HAN_ROI).floor(); (q.x as i64, q.y as i64, q.z as i64) };
    let mut bang: std::collections::HashMap<(i64, i64, i64), Vec<u32>> = std::collections::HashMap::new();
    for (i, p) in dinh.iter().enumerate().filter(|x| x.1.is_finite()) {
        bang.entry(o(*p)).or_default().push(i as u32);
    }
    for (i, p) in dinh.iter().enumerate().filter(|x| x.1.is_finite()) {
        let (x, y, z) = o(*p);
        for k in 0..27i64 {
            let Some(ds) = bang.get(&(x + k % 3 - 1, y + k / 3 % 3 - 1, z + k / 9 - 1)) else { continue };
            for &j in ds.iter().filter(|&&j| j as usize > i && dinh[j as usize].distance(*p) <= HAN_ROI) {
                noi(&mut cha, i as u32, j);
            }
        }
    }
    let (mut nhan, mut so) = (vec![u32::MAX; so_dinh], 0usize);
    let mut nhan_goc = vec![u32::MAX; so_dinh];
    for i in 0..so_dinh as u32 {
        let r = goc(&mut cha, i) as usize;
        if nhan_goc[r] == u32::MAX {
            (nhan_goc[r], so) = (so as u32, so + 1);
        }
        nhan[i as usize] = nhan_goc[r];
    }
    (nhan, so)
}

/// Xương tiếp xúc của tập đỉnh `ids` của `m` (xem đầu tệp). `kc` = `KcLuoi` thân nghỉ.
pub fn xuong_tiep_xuc(m: &Manh, ids: &[u32], than: &ThanMac, kc: &KcLuoi) -> u32 {
    let d: Vec<f32> = ids.iter().map(|&i| kc.kc(m.dinh[i as usize]).0.abs()).collect();
    let dmin = d.iter().copied().fold(f32::INFINITY, f32::min);
    let mut tong = vec![0f64; than.khung.xuong.len()];
    for (&i, _) in ids.iter().zip(&d).filter(|x| *x.1 <= dmin + DAI_TIEP_XUC) {
        let (q, ti) = kc.diem_gan(m.dinh[i as usize]);
        let Some(t) = than.tam.get(ti as usize) else { continue };
        let v = t.iter().map(|&k| k as usize).min_by(|&a, &b| than.dinh[a].distance_squared(q).total_cmp(&than.dinh[b].distance_squared(q))).unwrap_or(0);
        let (xs, ws) = than.da.hang(v);
        xs.iter().zip(ws).for_each(|(&x, &w)| tong[x as usize] += w as f64);
    }
    (0..tong.len()).fold(0, |b, i| if tong[i] > tong[b] { i } else { b }) as u32
}

/// Da cứng của mảnh: mỗi mảnh rời một xương tiếp xúc. Trả (da, xương của từng mảnh rời).
pub fn da_cung(m: &Manh, than: &ThanMac, kc: &KcLuoi) -> (Da, Vec<u32>) {
    let (nhan, so) = manh_roi(&m.dinh, &m.tam);
    let mut ids: Vec<Vec<u32>> = vec![Vec::new(); so];
    nhan.iter().enumerate().for_each(|(i, &c)| ids[c as usize].push(i as u32));
    let xuong: Vec<u32> = ids.iter().map(|v| xuong_tiep_xuc(m, v, than, kc)).collect();
    let da = Da {
        con_tro: (0..=m.dinh.len() as u32).collect(),
        xuong: nhan.iter().map(|&c| xuong[c as usize]).collect(),
        trong_so: vec![1.0; m.dinh.len()],
    };
    (da, xuong)
}

#[cfg(test)]
mod thu {
    #[test]
    fn hai_manh_roi() {
        use crate::kieu::Vec3;
        let mut p: Vec<Vec3> = (0..7).map(|i| Vec3::new(i as f32, 0.0, 0.0)).collect();
        let tam = [[0, 1, 2], [4, 5, 6], [2, 3, 0]];
        assert_eq!(super::manh_roi(&p, &tam), (vec![0, 0, 0, 0, 1, 1, 1], 2));
        p[4] = p[3] + Vec3::splat(0.0004); // đỉnh trùng chỗ (đường may) → một mảnh
        assert_eq!(super::manh_roi(&p, &tam), (vec![0; 7], 1));
    }
}
