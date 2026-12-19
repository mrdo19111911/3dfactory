//! Hồ sơ trọng số da GỐC ngón (vùng lồi của ô .01, tay trái) theo vị trí dọc đốt 1 t = (p − tâm)·ŷ / R_mỏm, 4 khoảng:
//! trung bình trọng số bàn, phần quay hiệu dụng φ của chuỗi mình (xương chính 1; xương sửa có ghi trên = bàn → phần gập f
//! của nó), chuỗi kề (ngón dài khác), ngón cái, khác.
use crate::ctx::Ca;
use xuong_phu::kieu::GhiPhu;

/// Phần gập f của xương sửa thuộc ghi "ngon" có `tren` là bàn (chuỗi 0); None = không phải.
fn phan_gap(ca: &Ca, cx: &[u8]) -> Vec<Option<f32>> {
    let kh = &ca.nv.khung;
    let mut f = vec![None; kh.so_xuong()];
    for g in GhiPhu::doc_tu(&ca.nv).unwrap_or_default().iter().filter(|g| g.loai == "ngon") {
        if kh.vi_tri(&g.tren).is_none_or(|t| cx[t] != 0) {
            continue;
        }
        for (k, t) in g.ten.iter().enumerate() {
            if let Some(j) = kh.vi_tri(t) {
                f[j] = Some(g.he_so.get(k).copied().unwrap_or(0.5));
            }
        }
    }
    f
}

pub fn ho_so(ma: &str, ca: &Ca) {
    let cx = crate::chan::chuoi_xuong(ca);
    let f = phan_gap(ca, &cx);
    let (kh, da) = (&ca.nv.khung, ca.nv.da.as_ref().unwrap());
    for (ten, s, vd) in ca.o.iter().filter(|(t, s, _)| *s == 0 && t.contains(".01") && !t.to_lowercase().contains("thumb")) {
        let _ = s;
        let i = vd.vung.xuong;
        let c = cx[i];
        let y = kh.xuong[i].nghi.y_axis.truncate();
        let mut tong = [[0f64; 6]; 4]; // bàn, φ, mình (tổng), kề, cái, số đỉnh
        for &v in &vd.dinh_mom {
            let t = (ca.nv.dinh[v as usize] - vd.tam_nghi).dot(y) / vd.ban_kinh_mom;
            let k = (((t + 1.0) * 2.0).floor() as i64).clamp(0, 3) as usize;
            let (xs, ws) = da.hang(v as usize);
            for (&b, &w) in xs.iter().zip(ws) {
                let (b, w) = (b as usize, w as f64);
                match cx[b] {
                    0 => tong[k][0] += w,
                    x if x == c => {
                        tong[k][1] += w * f[b].unwrap_or(1.0) as f64;
                        tong[k][2] += w;
                    }
                    1 => tong[k][4] += w,
                    2..=5 => tong[k][3] += w,
                    _ => {}
                }
            }
            tong[k][5] += 1.0;
        }
        let o: Vec<String> = tong.iter().enumerate().map(|(k, x)| {
            let n = x[5].max(1.0);
            format!("t[{:+.1},{:+.1}) n{} bàn {:.2} φ {:.2} mình {:.2} kề {:.2} cái {:.2}", -1.0 + k as f64 * 0.5,
                    -0.5 + k as f64 * 0.5, x[5], x[0] / n, x[1] / n, x[2] / n, x[3] / n, x[4] / n)
        }).collect();
        println!("  TS {ma:<10} {ten:<14} R_mỏm {:.1} mm | {}", vd.ban_kinh_mom * 1e3, o.join(" | "));
    }
}
