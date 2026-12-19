//! Chẩn đoán lật "chỉ 4 ngón" (cái nghỉ): mỗi tam giác lật — vùng, trọng số theo chuỗi (xương sửa tính cho xương chính
//! cùng tên gốc), độ lệch giữa các xương trong hàng, và hai phép đối chứng (chỉ ĐO, không sửa):
//! - "1 chuỗi": mỗi đỉnh chỉ giữ bàn + chuỗi ngón trội (chuẩn hoá lại) → hết lật ⇒ lật do TRỘN HAI CHUỖI;
//! - "bỏ sửa": mỗi xương sửa `<chính>_suaK` thay bằng xương chính cùng tên → hết lật ⇒ lật do xương sửa.
use crate::ctx::{Ca, Dang, CH, TAY};
use xuong_kieu::kieu::*;

/// Chuỗi (0 bàn, 1..5 ngón, 6 khác) của MỖI xương; xương sửa `<chính>_suaK` theo xương chính cùng tên.
pub fn chuoi_xuong(ca: &Ca) -> Vec<u8> {
    let k = &ca.nv.khung;
    (0..k.so_xuong()).map(|i| {
        let ten = &k.xuong[i].ten;
        let goc = ten.split("_sua").next().unwrap_or(ten);
        k.vi_tri(goc).map_or(ca.chuoi[i], |j| ca.chuoi[j])
    }).collect()
}

/// LBS một đỉnh với hàng (xương, w) cho trước: (vị trí, phần xoay trộn).
fn lbs1(d: &Dang, p: Vec3, hang: &[(u32, f32)]) -> (DVec3, DMat3) {
    let p = p.as_dvec3();
    hang.iter().fold((DVec3::ZERO, DMat3::ZERO), |(x, r), &(b, w)| {
        let m = d.mtd[b as usize].as_dmat4();
        (x + m.transform_point3(p) * w as f64, r + DMat3::from_mat4(m) * w as f64)
    })
}

/// Tam giác lật với hàm hàng `f(v)` (None = giữ hàng gốc).
fn lat_voi(ca: &Ca, d: &Dang, t: u32, f: &dyn Fn(u32) -> Vec<(u32, f32)>) -> bool {
    let tr = ca.nv.tam[t as usize];
    let ps: Vec<(DVec3, DMat3)> = tr.iter().map(|&v| lbs1(d, ca.nv.dinh[v as usize], &f(v))).collect();
    let q: Vec<DVec3> = tr.iter().map(|&v| ca.nv.dinh[v as usize].as_dvec3()).collect();
    let n0 = (q[1] - q[0]).cross(q[2] - q[0]);
    let n1 = (ps[1].0 - ps[0].0).cross(ps[2].0 - ps[0].0);
    let r = (ps[0].1 + ps[1].1 + ps[2].1) * (1.0 / 3.0);
    (r * n0).dot(n1) < 0.0
}

fn hang_goc(ca: &Ca, v: u32) -> Vec<(u32, f32)> {
    let (x, w) = ca.nv.da.as_ref().unwrap().hang(v as usize);
    x.iter().copied().zip(w.iter().copied()).collect()
}

/// In chẩn đoán từng tam giác lật của tay `s` trong tư thế `d`; trả (lật, hết lật khi "1 chuỗi", hết khi "bàn cứng").
pub fn chan_doan(ca: &Ca, d: &Dang, s: usize, chi_tiet: bool) -> [usize; 3] {
    let cx = chuoi_xuong(ca);
    let k = &ca.nv.khung;
    let chinh: Vec<u32> = (0..k.so_xuong()).map(|i| k.vi_tri(k.xuong[i].ten.split("_sua").next().unwrap()).unwrap_or(i) as u32).collect();
    let lat = ca.lat_tam(d, &ca.tam_tay[s]);
    let (mut het1, mut het_b) = (0, 0);
    for &t in &lat {
        let tr = ca.nv.tam[t as usize];
        let mut tb = [0f32; 7];
        for &v in &tr {
            for (b, w) in hang_goc(ca, v) { tb[cx[b as usize] as usize] += w / 3.0 }
        }
        let troi = (1..6).max_by(|&a, &b| tb[a].total_cmp(&tb[b])).unwrap();
        let mot = |v: u32| -> Vec<(u32, f32)> {
            let h: Vec<_> = hang_goc(ca, v).into_iter().filter(|&(b, _)| matches!(cx[b as usize] as usize, 0) || cx[b as usize] as usize == troi).collect();
            let tong: f32 = h.iter().map(|x| x.1).sum();
            h.into_iter().map(|(b, w)| (b, w / tong.max(1e-9))).collect()
        };
        let bc = |v: u32| -> Vec<(u32, f32)> {
            hang_goc(ca, v).into_iter().map(|(b, w)| (chinh[b as usize], w)).collect()
        };
        let (l1, lb) = (lat_voi(ca, d, t, &mot), lat_voi(ca, d, t, &bc));
        het1 += !l1 as usize;
        het_b += !lb as usize;
        if !chi_tiet { continue }
        // độ lệch: max khoảng cách giữa ảnh của đỉnh qua hai xương có w ≥ 0,05 (mm)
        let lech = tr.iter().map(|&v| {
            let p = ca.nv.dinh[v as usize].as_dvec3();
            let a: Vec<DVec3> = hang_goc(ca, v).iter().filter(|x| x.1 >= 0.05).map(|&(b, _)| d.mtd[b as usize].as_dmat4().transform_point3(p)).collect();
            a.iter().flat_map(|x| a.iter().map(move |y| x.distance(*y))).fold(0.0, f64::max) * 1e3
        }).fold(0.0, f64::max);
        let q: Vec<DVec3> = tr.iter().map(|&v| ca.nv.dinh[v as usize].as_dvec3()).collect();
        let p: Vec<DVec3> = tr.iter().map(|&v| d.dinh[v as usize].as_dvec3()).collect();
        let dt = |x: &[DVec3]| (x[1] - x[0]).cross(x[2] - x[0]).length();
        let w: Vec<String> = tr.iter().map(|&v| {
            let mut h = hang_goc(ca, v);
            h.sort_by(|a, b| b.1.total_cmp(&a.1));
            h.iter().take(4).map(|&(b, w)| format!("{}:{w:.2}", k.xuong[b as usize].ten)).collect::<Vec<_>>().join(",")
        }).collect();
        println!("    tam#{t:<6} {:<14} chuỗi tb [{}] lệch {lech:>5.1}mm dt {:.2} | 1chuỗi {} bỏsửa {} | {}",
                 ca.vung_tam(s, ca.tam_c(t)).0, (0..6).map(|c| format!("{}{:.2}", CH[c], tb[c])).collect::<Vec<_>>().join(" "),
                 dt(&p) / dt(&q).max(1e-30), if l1 { "LẬT" } else { "hết" }, if lb { "LẬT" } else { "hết" }, w.join(" ; "));
    }
    println!("  tay {}: lật {} · hết khi 1 chuỗi {het1} · hết khi bỏ sửa {het_b}", TAY[s], lat.len());
    [lat.len(), het1, het_b]
}

/// Đối chứng tư thế: 4 ngón dài gập quanh CÙNG một trục (trục đốt cùng bậc của ngón giữa), góc giữ nguyên, cái nghỉ.
/// Hết lật ⇒ lật do hai ngón kề quay quanh trục KHÁC nhau (ngón chụm lại), không do lệch tâm khớp.
pub fn cung_truc(ca: &Ca, s: usize) -> xuong_do_da::tu_the_chuan::TuTheChuan {
    let mut g = ca.tt_nam.clone();
    let truc: Vec<(usize, Vec3)> = g.ghi.iter().filter(|x| ca.chuoi[x.xuong] == 3 && ca.ben[x.xuong] == s as u8)
        .map(|x| (ca.dai[s][3].iter().position(|&b| b == x.xuong).unwrap_or(9), x.truc)).collect();
    for gh in g.ghi.iter_mut().filter(|x| (2..6).contains(&ca.chuoi[x.xuong]) && ca.ben[x.xuong] == s as u8) {
        let k = ca.dai[s][ca.chuoi[gh.xuong] as usize].iter().position(|&b| b == gh.xuong).unwrap_or(9);
        if let Some(t) = truc.iter().find(|t| t.0 == k) { gh.truc = t.1 }
    }
    crate::pose::bien_the(ca, &g, 1.0, 0.0)
}

/// 5 cạnh giãn nhất (dài mới / dài nghỉ) trong tam giác tay `s`: tỉ lệ, vùng trung điểm, chuỗi trội + phần chuỗi 2 đầu.
pub fn canh_gian(ca: &Ca, d: &Dang, s: usize) {
    let cx = chuoi_xuong(ca);
    let mut e: Vec<(f64, u32, u32)> = Vec::new();
    for &t in &ca.tam_tay[s] {
        let tr = ca.nv.tam[t as usize];
        for k in 0..3 {
            let (a, b) = (tr[k], tr[(k + 1) % 3]);
            let l0 = ca.nv.dinh[a as usize].distance(ca.nv.dinh[b as usize]) as f64;
            let l1 = d.dinh[a as usize].distance(d.dinh[b as usize]) as f64;
            e.push((l1 / l0.max(1e-12), a.min(b), a.max(b)));
        }
    }
    e.sort_by(|x, y| y.0.total_cmp(&x.0));
    e.dedup_by_key(|x| (x.1, x.2));
    for &(r, a, b) in e.iter().take(5) {
        let ph = |v: u32| {
            let mut tb = [0f32; 7];
            for (x, w) in hang_goc(ca, v) { tb[cx[x as usize] as usize] += w }
            (0..7).filter(|&c| tb[c] > 0.02).map(|c| format!("{}{:.2}", CH[c], tb[c])).collect::<Vec<_>>().join(" ")
        };
        let m = (ca.nv.dinh[a as usize] + ca.nv.dinh[b as usize]).as_dvec3() * 0.5;
        println!("    cạnh {a}-{b} ×{r:.3} {:<14} | {} || {}", ca.vung_tam(s, m).0, ph(a), ph(b));
    }
}
