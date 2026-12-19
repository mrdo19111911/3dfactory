//! (c) Phá thử thật: lật một tam giác KHÔNG lật sát đoạn xương của ô `j` (phản chiếu một đỉnh qua đường thẳng của 2
//! đỉnh kia ⇒ pháp tuyến đảo), rồi so cờ bật: Δ theo ô phải đúng bằng Δ tập lật tính độc lập; Σ Δ = Δ tập lật.
use super::co_so::*;
use xuong_do_da::cong::gan_lat::lat_mot_o;
use xuong_kieu::kieu::*;

fn phan_chieu(moi: &mut [Vec3], t: &Tam, k: usize) {
    let (p, a, b) = (moi[t[k] as usize].as_dvec3(), moi[t[(k + 1) % 3] as usize].as_dvec3(), moi[t[(k + 2) % 3] as usize].as_dvec3());
    let u = (b - a).normalize();
    let h = a + u * (p - a).dot(u);
    moi[t[k] as usize] = (2.0 * h - p).as_vec3();
}

/// Trả số lỗi (0 = đúng kỳ vọng).
pub fn pha(nvk: &NhanVat, tt: &Tt, j: usize, nhan: &str, rieng: bool) -> usize {
    let vd = &tt.vds[j];
    let i = vd.vung.xuong;
    let (a, b) = (nvk.khung.dau(i).as_dvec3(), nvk.khung.duoi(i).as_dvec3());
    let h = hop(&tt.vds);
    let l0 = lat_set(nvk, &tt.m, &tt.moi, &h);
    let cu = chu(nvk, &tt.vds, 'A');
    let mut ung: Vec<&Tam> = vd.tam_nhom.iter().filter(|t| !l0.contains(*t) && (!rieng || cu[*t] == Some(j))).collect();
    ung.sort_by(|x, y| d_doan(cen(&nvk.dinh, x), a, b).total_cmp(&d_doan(cen(&nvk.dinh, y), a, b)));
    let Some(&t) = ung.first() else {
        println!("  PHA {nhan} ô {} : không có tam giác ứng viên", ten(nvk, i));
        return 0;
    };
    // thử 3 đỉnh, lấy cách làm ít tam giác kề bị lật theo nhất
    let mut tot: Option<(usize, Vec<Vec3>, std::collections::HashSet<Tam>)> = None;
    for k in 0..3 {
        let mut m2 = tt.moi.clone();
        phan_chieu(&mut m2, t, k);
        let l = lat_set(nvk, &tt.m, &m2, &h);
        if l.contains(t) && tot.as_ref().is_none_or(|x| l.len() < x.2.len()) {
            tot = Some((k, m2, l));
        }
    }
    let Some((_, m2, l1)) = tot else {
        println!("  PHA {nhan} ô {} : không lật được tam giác", ten(nvk, i));
        return 1;
    };
    let (truoc, sau) = (lat_mot_o(nvk, &tt.vds, &tt.m, &tt.moi), lat_mot_o(nvk, &tt.vds, &tt.m, &m2));
    let mut mong = vec![0i64; tt.vds.len()];
    for x in l1.difference(&l0) {
        mong[cu[x].unwrap()] += 1;
    }
    for x in l0.difference(&l1) {
        mong[cu[x].unwrap()] -= 1;
    }
    let dl: Vec<i64> = sau.iter().zip(&truoc).map(|(s, t)| *s as i64 - *t as i64).collect();
    let (tong, dset) = (dl.iter().sum::<i64>(), l1.len() as i64 - l0.len() as i64);
    let chu_t = cu[t].unwrap();
    let mut loi = 0;
    if dl != mong || tong != dset {
        loi += 1;
    }
    if chu_t == j && dl[j] < 1 {
        loi += 1;
    }
    let ghi = if chu_t == j { "chủ = chính ô".to_string() } else { format!("CHỦ LÀ Ô KHÁC: {}", ten(nvk, tt.vds[chu_t].vung.xuong)) };
    println!("  PHA {nhan:<18} ô {:<14} Δô[j]={:+} Δtổng={tong:+} (Δtập lật {dset:+}) theo ô tăng: {:?} · {ghi}{}",
             ten(nvk, i), dl[j], dl.iter().enumerate().filter(|x| *x.1 != 0).map(|(q, d)| format!("{}{:+}", ten(nvk, tt.vds[q].vung.xuong), d)).collect::<Vec<_>>(),
             if loi > 0 { " ← LỖI" } else { "" });
    loi
}
