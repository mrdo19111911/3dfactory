//! Bán kính an toàn cho capsule: max(trung vị × 1,15, phân vị 75 %) từng xương (cùng cách chọn đỉnh như `Ca::do_ban_kinh`).
use crate::ctx::{doan_xuong, kc_doan_diem, Ca};

/// Bán kính theo phân vị `p` (NaN nếu xương không có đỉnh).
pub fn phan_vi(ca: &Ca, p: f64) -> Vec<f64> {
    let (nv, k) = (&ca.nv, &ca.nv.khung);
    let da = nv.da.as_ref().unwrap();
    let mut ds: Vec<Vec<f64>> = vec![Vec::new(); k.so_xuong()];
    for v in 0..nv.dinh.len() {
        let mut m: Vec<(usize, f32)> = Vec::new();
        let (xs, ws) = da.hang(v);
        for (&b, &w) in xs.iter().zip(ws) {
            if let Some(c) = ca.chinh[b as usize].filter(|&c| ca.ben[c] < 2 && (1..6).contains(&ca.chuoi[c])) {
                match m.iter_mut().find(|e| e.0 == c) { Some(e) => e.1 += w, None => m.push((c, w)) }
            }
        }
        if let Some(&(c, _)) = m.iter().find(|e| e.1 >= 0.6) {
            let (a, b) = doan_xuong(&k.xuong[c].nghi, k.xuong[c].dai);
            let (d, t) = kc_doan_diem(nv.dinh[v].as_dvec3(), a, b);
            if t > 0.02 && t < 0.98 { ds[c].push(d) }
        }
    }
    ds.iter_mut().map(|d| { d.sort_by(|a, b| a.total_cmp(b)); if d.is_empty() { f64::NAN } else { d[((d.len() - 1) as f64 * p) as usize] } }).collect()
}

/// Bán kính an toàn: mọi cặp hở ≥ 0 với bán kính này thì cũng ≥ 0 với ×1,15 và với phân vị 75 %.
pub fn an_toan(ca: &Ca) -> Vec<f64> {
    let p75 = phan_vi(ca, 0.75);
    ca.bk.iter().zip(&p75).map(|(b, p)| (b * 1.15).max(*p)).collect()
}
