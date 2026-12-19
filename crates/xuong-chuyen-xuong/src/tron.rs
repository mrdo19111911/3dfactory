//! Nội suy trọng số gắn da và độ dời nút gạt theo toạ độ trọng tâm của điểm bám.

use crate::luoi_o::Trung;
use glam::Vec3;
use xuong_kieu::da::Da;
use xuong_kieu::luoi::Hinh;

/// Da mới: mỗi đỉnh = Σ bary_j · hàng(đỉnh j của tam giác bám), gộp theo xương, giữ `k` xương nặng nhất
/// (hoà: chỉ số xương nhỏ trước), chuẩn hoá tổng = 1 (f64). `k = 0` = không cắt. Ba hàng rỗng ⇒ hàng rỗng.
pub fn tron_da(da: &Da, tam: &[[u32; 3]], trung: &[Trung], k: usize) -> Da {
    let mut ra = Da { con_tro: Vec::with_capacity(trung.len() + 1), ..Default::default() };
    ra.con_tro.push(0);
    let mut o: Vec<(u32, f64)> = Vec::new();
    for t in trung {
        o.clear();
        for (j, &v) in tam[t.tam as usize].iter().enumerate() {
            let b = t.bary[j] as f64;
            if b <= 0.0 {
                continue;
            }
            let (xs, ws) = da.hang(v as usize);
            o.extend(xs.iter().zip(ws).map(|(&x, &w)| (x, b * w as f64)));
        }
        o.sort_by_key(|e| e.0);
        // Gộp cùng xương (đã sắp theo xương).
        let mut m = 0;
        for i in 0..o.len() {
            if m > 0 && o[m - 1].0 == o[i].0 {
                o[m - 1].1 += o[i].1;
            } else {
                o[m] = o[i];
                m += 1;
            }
        }
        o.truncate(m);
        o.retain(|e| e.1 > 0.0);
        o.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        if k > 0 {
            o.truncate(k);
        }
        let tong: f64 = o.iter().map(|e| e.1).sum();
        for &(x, w) in &o {
            ra.xuong.push(x);
            ra.trong_so.push((w / tong) as f32);
        }
        ra.con_tro.push(ra.xuong.len() as u32);
    }
    ra
}

/// Nút gạt mới (giữ dạng THƯA như kiểu gốc): độ dời đỉnh mới = Σ bary_j · độ dời(đỉnh j); chỉ ghi đỉnh khác 0.
pub fn tron_hinh(hinh: &[Hinh], n_cu: usize, tam: &[[u32; 3]], trung: &[Trung]) -> Vec<Hinh> {
    let mut day = vec![Vec3::ZERO; n_cu];
    hinh.iter()
        .map(|h| {
            for (&i, &d) in h.chi_so.iter().zip(&h.delta) {
                day[i as usize] = d;
            }
            let mut ra = Hinh { ten: h.ten.clone(), ..Default::default() };
            for (i, t) in trung.iter().enumerate() {
                let tg = tam[t.tam as usize];
                let d = (0..3).fold(Vec3::ZERO, |s, j| s + t.bary[j] * day[tg[j] as usize]);
                if d != Vec3::ZERO {
                    ra.chi_so.push(i as u32);
                    ra.delta.push(d);
                }
            }
            for &i in &h.chi_so {
                day[i as usize] = Vec3::ZERO;
            }
            ra
        })
        .collect()
}
