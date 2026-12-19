//! Dọn đường sau làm mượt (luật chung, không theo tên đường): gộp điểm liền nhau trùng nhau và cắt "vòng thắt"
//! — đoạn đường đi ra rồi quay lại gần đúng chỗ cũ (nhánh cụt đảo hướng ~180°). Cùng các hàm đo dùng cho test:
//! số cặp điểm trùng, góc quay tại từng điểm.
//!
//! Luật cắt: hai điểm i < j cùng một đoạn mốc (không cắt qua điểm ghim), cách nhau < `VONG_TOI_DA` mà độ dài
//! cung giữa chúng > 3 × dây cung → bỏ các điểm giữa, nối thẳng i → j (đường cong thật bước ≤ 1 mm chỉ vướng
//! luật này khi quay > ~150° tại một điểm, tức là đảo chiều). i nhỏ nhất, j xa nhất mà dây i → j vẫn gần bám da
//! (`LECH_CAT`) nên cắt sát gốc nhánh nhất.

use crate::be_mat::BeMat;
use crate::duong_muot::{DuongMuot, R_CONG_MIN};
use crate::duong_tinh::lech_day;
use crate::kieu::Vec3;

/// Hai điểm liền nhau gần hơn mức này (mét) coi là trùng.
pub const TRUNG_TOI_DA: f32 = 5.0e-5;
/// Hai điểm không liền nhau gần hơn mức này mà đường giữa chúng vòng xa → vòng thắt (mét).
pub const VONG_TOI_DA: f32 = 1.0e-3;
/// Dây cung thay cho vòng bị cắt được lệch da tới mức này (mét; 1/5 ngưỡng MAT-4.2) — `tinh_chinh` chèn điểm
/// qua nếp gập sau đó. Lớn hơn thì vòng là đường vòng thật qua đáy khe (khe môi), không cắt.
pub const LECH_CAT: f32 = 2.0e-5;
/// Góc quay (độ) coi là đảo hướng; test khẳng định mọi điểm KHÔNG ghim quay nhỏ hơn mức này.
pub const GOC_DAO_HUONG: f32 = 150.0;

/// Số cặp điểm liền nhau (kể cả cặp khép nếu `kin`) cách nhau < `TRUNG_TOI_DA`.
pub fn so_diem_trung(p: &[Vec3], kin: bool) -> usize {
    let n = p.len();
    let so_cap = if kin && n > 2 { n } else { n.saturating_sub(1) };
    (0..so_cap).filter(|&i| p[i].distance(p[(i + 1) % n]) < TRUNG_TOI_DA).count()
}

/// Góc quay (độ) tại từng điểm: góc giữa hướng vào và hướng ra (0 = đi thẳng, 180 = quay ngược). Bỏ qua cặp
/// điểm trùng khi lấy hướng. Đầu/cuối đường hở = 0.
pub fn goc_quay(p: &[Vec3], kin: bool) -> Vec<f32> {
    let n = p.len();
    let mut ra = vec![0.0f32; n];
    if n < 3 {
        return ra;
    }
    let lay = |i: usize, buoc: isize| -> Option<Vec3> {
        // Điểm khác p[i] gần nhất theo chiều `buoc` (bỏ điểm trùng).
        let mut k = i as isize;
        for _ in 0..n {
            k += buoc;
            if !kin && (k < 0 || k >= n as isize) {
                return None;
            }
            let q = p[k.rem_euclid(n as isize) as usize];
            if q.distance(p[i]) >= TRUNG_TOI_DA {
                return Some(q);
            }
        }
        None
    };
    for (i, g) in ra.iter_mut().enumerate() {
        if let (Some(a), Some(b)) = (lay(i, -1), lay(i, 1)) {
            let (u, v) = ((p[i] - a).normalize(), (b - p[i]).normalize());
            *g = u.dot(v).clamp(-1.0, 1.0).acos().to_degrees();
        }
    }
    ra
}

/// Tìm một khúc [a, b] (chỉ số điểm, gồm hai đầu) cần bỏ; không có → None. `bam(i, j)` = dây cung i → j bám
/// da (không bắc qua khe) không.
fn tim_cat(p: &[Vec3], la_ghim: &[bool], kin: bool, bam: impl Fn(usize, usize) -> bool) -> Option<(usize, usize)> {
    let n = p.len();
    if kin && n > 3 && !la_ghim[n - 1] && p[n - 1].distance(p[0]) < TRUNG_TOI_DA {
        return Some((n - 1, n - 1));
    }
    // Điểm trùng liền nhau: bỏ điểm không ghim.
    for i in 0..n.saturating_sub(1) {
        if p[i].distance(p[i + 1]) < TRUNG_TOI_DA {
            if !la_ghim[i + 1] {
                return Some((i + 1, i + 1));
            }
            if !la_ghim[i] {
                return Some((i, i));
            }
        }
    }
    let mut cum = vec![0.0f32; n];
    for i in 1..n {
        cum[i] = cum[i - 1] + p[i - 1].distance(p[i]);
    }
    // Vòng thắt: i nhỏ nhất (sát gốc nhánh nhất), j xa nhất mà dây i → j bám da; bỏ các điểm giữa, giữ i và j.
    for i in 0..n {
        for j in (i + 2..n).rev() {
            let kc = p[i].distance(p[j]);
            let vong = kc < VONG_TOI_DA && cum[j] - cum[i] > 3.0 * kc + TRUNG_TOI_DA;
            if vong && !la_ghim[i + 1..j].iter().any(|&g| g) && bam(i, j) {
                return Some((i + 1, j - 1));
            }
        }
    }
    None
}

/// Dọn tại chỗ: bỏ điểm trùng và vòng thắt, giữ mọi điểm ghim (chỉ số ghim được dời theo). Trả số điểm đã bỏ.
/// Sau khi dọn, dây cung nối hai bên chỗ cắt có thể dài hơn bước: gọi lại `duong_tinh::tinh_chinh`.
pub fn don_duong(be: &BeMat, d: &mut DuongMuot, kin: bool) -> usize {
    let mut bo = 0;
    loop {
        let p: Vec<Vec3> = d.diem.iter().map(|x| be.vi_tri(x)).collect();
        let mut la_ghim = vec![false; p.len()];
        d.ghim.iter().filter(|&&g| g < p.len()).for_each(|&g| la_ghim[g] = true);
        if !kin && !p.is_empty() {
            la_ghim[0] = true;
            la_ghim[p.len() - 1] = true;
        }
        // Cắt vòng chỉ khi dây nối hai bên gần bám da (lệch ≤ max(mức cong cho phép như `giu_bam`, `LECH_CAT`)):
        // miếng vá khe của `va_khe` trông như vòng nhưng là đường thật qua đáy khe, cắt đi thì dây bắc qua khe.
        let bam = |i: usize, j: usize| {
            let (t, s) = (&d.diem[i], &d.diem[j]);
            let dai = be.vi_tri(t).distance(be.vi_tri(s));
            lech_day(be, t, s, None) <= (dai * dai / (8.0 * R_CONG_MIN)).max(LECH_CAT)
        };
        let Some((a, b)) = tim_cat(&p, &la_ghim, kin, bam) else { return bo };
        let so = b - a + 1;
        d.diem.drain(a..=b);
        d.ghim.iter_mut().filter(|g| **g > b).for_each(|g| *g -= so);
        bo += so;
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::be_mat::DiemTam;
    use xuong_mat_hinh::gia::mang_phang;

    #[test]
    fn gop_trung_va_cat_nhanh_quay_lai() {
        let (dinh, tam) = mang_phang(11, 0.001);
        let be = BeMat::moi(&dinh, &tam).unwrap();
        // Điểm tại đỉnh (x = i mm, y = j mm): hàng j = 0 đi từ 0 → 8 mm, có nhánh đi lên y = 3 mm rồi quay lại ở x = 4.
        let tai = |i: u32, j: u32| be.tai_dinh(j * 11 + i).unwrap();
        let mut diem: Vec<DiemTam> = (0..=4).map(|i| tai(i, 0)).collect();
        diem.extend([tai(4, 0), tai(4, 0)]); // hai điểm trùng
        diem.extend((1..=3).map(|j| tai(4, j)).chain((0..=2).rev().map(|j| tai(4, j))));
        diem.extend((5..=8).map(|i| tai(i, 0)));
        let cuoi = diem.len() - 1;
        let mut d = DuongMuot { diem, ghim: vec![0, 2, cuoi] };
        let p0: Vec<Vec3> = d.diem.iter().map(|x| be.vi_tri(x)).collect();
        assert_eq!(so_diem_trung(&p0, false), 2);
        assert!(goc_quay(&p0, false).iter().any(|&g| g > 170.0));
        let bo = don_duong(&be, &mut d, false);
        let p: Vec<Vec3> = d.diem.iter().map(|x| be.vi_tri(x)).collect();
        assert_eq!(p.len(), 9, "bỏ {bo}: {p:?}");
        assert!(p.iter().enumerate().all(|(i, q)| q.abs_diff_eq(Vec3::new(i as f32 * 0.001, 0.0, 0.0), 1e-7)));
        assert_eq!(d.ghim, vec![0, 2, 8]);
        assert_eq!(so_diem_trung(&p, false), 0);
        assert!(goc_quay(&p, false).iter().all(|&g| g < 1e-3));
    }

    #[test]
    fn khong_cat_qua_ghim_va_khong_dung_cung_that() {
        let (dinh, tam) = mang_phang(11, 0.001);
        let be = BeMat::moi(&dinh, &tam).unwrap();
        let tai = |i: u32, j: u32| be.tai_dinh(j * 11 + i).unwrap();
        // Góc vuông + đường quay lại nhưng chỗ quay là điểm ghim: giữ nguyên.
        let diem: Vec<DiemTam> = [(0, 0), (1, 0), (2, 0), (2, 1), (2, 2), (1, 0)].iter().map(|&(i, j)| tai(i, j)).collect();
        let mut d = DuongMuot { diem: diem.clone(), ghim: vec![0, 4, 5] };
        assert_eq!(don_duong(&be, &mut d, false), 0);
        assert_eq!(d.diem, diem);
        // Vòng kín: điểm cuối trùng điểm đầu → bỏ điểm cuối.
        let mut v = DuongMuot { diem: [(0, 0), (3, 0), (3, 3), (0, 0)].iter().map(|&(i, j)| tai(i, j)).collect(), ghim: vec![0] };
        assert_eq!(don_duong(&be, &mut v, true), 1);
        assert_eq!(v.diem.len(), 3);
    }
}
