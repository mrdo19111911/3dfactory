//! Đo cho test MAT-9.2: UV giả chiếu thẳng khớp theo mốc, tương quan Pearson, thống kê thời gian.

use xuong_kieu::kieu::Vec3;
use xuong_mat_nep::kieu::VungNep;
use xuong_mat_nep::vung_dinh::uv_chieu_thang;
use xuong_mat_nep::vung_nep::mat_na;

/// UV GIẢ cho mặt thật (cách chấm dùng tạm, chờ UV da thật): chiếu thẳng, tỉ lệ ĐẲNG HƯỚNG, đặt sao cho
/// mốc `glabella` rơi đúng tâm mặt nạ giữa mày và trung điểm (`sublabiale`, `pogonion`) rơi đúng tâm mặt nạ cằm
/// (theo v); u = 0,5 tại x của glabella. Chỉ lấy đỉnh da quay ra trước (pháp tuyến nghỉ z > 0,3).
pub fn uv_mat(nen: &[Vec3], tam: &[[u32; 3]], moc: &[(String, u32)]) -> Vec<[f32; 2]> {
    let lay = |t: &str| moc.iter().find(|m| m.0 == t).map(|m| nen[m.1 as usize]).unwrap_or_else(|| panic!("thiếu mốc {t}"));
    let g = lay("glabella");
    let c = (lay("sublabiale") + lay("pogonion")) * 0.5;
    let (mg, mc) = (mat_na(VungNep::GiuaMay).tam, mat_na(VungNep::Cam).tam);
    let s = (g.y - c.y) / (mc[1] - mg[1]);
    let y1 = g.y + mg[1] * s;
    let x0 = g.x - mg[0] * s;
    let mut phap = vec![Vec3::ZERO; nen.len()];
    for t in tam {
        let [a, b, d] = t.map(|i| nen[i as usize]);
        let n = (b - a).cross(d - a);
        t.iter().for_each(|&i| phap[i as usize] += n);
    }
    let chon: Vec<bool> = phap.iter().map(|n| n.normalize_or_zero().z > 0.3).collect();
    uv_chieu_thang(nen, &chon, [x0, y1 - s, x0 + s, y1])
}

/// Hệ số tương quan Pearson.
pub fn pearson(a: &[f64], b: &[f64]) -> f64 {
    let n = a.len() as f64;
    let (ma, mb) = (a.iter().sum::<f64>() / n, b.iter().sum::<f64>() / n);
    let (mut sab, mut saa, mut sbb) = (0.0, 0.0, 0.0);
    for (x, y) in a.iter().zip(b) {
        sab += (x - ma) * (y - mb);
        saa += (x - ma) * (x - ma);
        sbb += (y - mb) * (y - mb);
    }
    sab / (saa * sbb).sqrt().max(1e-300)
}

/// Spearman = Pearson trên hạng (hạng trung bình cho giá trị bằng nhau).
pub fn spearman(a: &[f64], b: &[f64]) -> f64 {
    pearson(&hang(a), &hang(b))
}

fn hang(x: &[f64]) -> Vec<f64> {
    let mut id: Vec<usize> = (0..x.len()).collect();
    id.sort_by(|&i, &j| x[i].total_cmp(&x[j]));
    let mut r = vec![0.0; x.len()];
    let mut i = 0;
    while i < id.len() {
        let mut j = i;
        while j + 1 < id.len() && x[id[j + 1]] == x[id[i]] {
            j += 1;
        }
        (i..=j).for_each(|k| r[id[k]] = (i + j) as f64 / 2.0);
        i = j + 1;
    }
    r
}

/// (trung vị, p95, max) của mẫu (ms).
pub fn tv_p95(mut t: Vec<f64>) -> (f64, f64, f64) {
    t.sort_by(f64::total_cmp);
    (t[t.len() / 2], t[(t.len() * 95 / 100).min(t.len() - 1)], t[t.len() - 1])
}
