//! Phần in chẩn đoán của `khuyu18_cd.rs`: bảng K bản lề (đã lưu / thô không kẹp), soi một ô (góc gập thật, cặp xuyên
//! theo phía nếp/duỗi và theo đoạn, đỉnh lồi max), so ô với nền.

use crate::chung_cong::lbs;
use xuong_do_da::cong::{cat::cat_nhan_vat, chuan_bi_vung, gan_tu_the};
use xuong_do_da::kieu::*;
use xuong_do_da::tu_the_chuan::bo_17;
use xuong_do_da::xuyen::{cap_tu_xuyen, tam_cham};
use xuong_kieu::kieu::{NhanVat, Vec3};
use xuong_phu::kieu::GhiPhu;

fn hang(k: &[f64], so_psi: usize, i: usize) -> String {
    let v = &k[i * so_psi..(i + 1) * so_psi];
    let (mn, mx) = (v.iter().cloned().fold(9.0, f64::min), v.iter().cloned().fold(-9.0, f64::max));
    format!("{:.3}..{:.3}", mn, mx)
}

/// Bảng K bản lề: đã lưu và thô (trần 5,0 ≈ không kẹp), hàng φ 90..180; hình học đoạn chi.
pub fn bang_ban_le(nv: &NhanVat) {
    let kh = &nv.khung;
    for g in GhiPhu::doc_tu(nv).unwrap().iter().filter(|g| g.loai == "ban_le") {
        let (Some(b), Some(d)) = (&g.bang_k, g.duoi.as_deref()) else { continue };
        let (it, id) = (kh.vi_tri(&g.tren).unwrap(), kh.vi_tri(d).unwrap());
        let tho = xuong_phu::can::bang_tho(nv, g, 5.0).unwrap();
        let luu: Vec<String> = (3..b.so_phi).map(|i| hang(&b.k, b.so_psi, i)).collect();
        let th: Vec<String> = (3..b.so_phi).map(|i| hang(&tho, b.so_psi, i)).collect();
        println!("  K {:10} r {:.4} rong {:.4} dai tren {:.3} duoi {:.3} r/dai_duoi {:.3}\n     lưu φ90..180: {}\n     thô φ90..180: {}",
                 d, g.ban_kinh, g.rong, kh.xuong[it].dai, kh.xuong[id].dai, g.ban_kinh / kh.xuong[id].dai,
                 luu.join(" | "), th.join(" | "));
    }
}

/// Bảng K bản lề đã lưu (gọn).
pub fn in_k_ban_le(nv: &NhanVat) {
    for g in GhiPhu::doc_tu(nv).unwrap().iter().filter(|g| g.loai == "ban_le") {
        let Some(b) = &g.bang_k else { continue };
        let h: Vec<String> = (3..b.so_phi).map(|i| hang(&b.k, b.so_psi, i)).collect();
        println!("  K {:10} {}", g.duoi.as_deref().unwrap_or(""), h.join(" | "));
    }
}

/// Soi ô `tu_the`/`vung`: góc gập thật, phân loại cặp xuyên (đoạn T/D × phía nếp/duỗi), đỉnh lồi max.
pub fn soi_o(nv0: &NhanVat, tu_the: &str, vung: &str) {
    let nv = cat_nhan_vat(nv0, 6);
    let gan = lbs(&nv);
    let bo = bo_17(&nv).unwrap();
    let t = bo.iter().find(|t| t.ten == tu_the).unwrap();
    let vk = t.vung.iter().find(|v| nv.khung.xuong[v.xuong].ten == vung).unwrap();
    let (dinh, tg, _) = gan_tu_the(&nv, gan.as_ref(), &xuong_phu::chuoi::mac_dinh(), t).unwrap();
    let vd = chuan_bi_vung(&nv, vk);
    let (kh, i) = (&nv.khung, vk.xuong);
    let p = kh.xuong[i].cha.unwrap();
    let a = kh.xuong[i].nghi.y_axis.truncate();
    let ve_nghi = kh.xuong[p].nghi * tg[p].inverse();
    let ap = ve_nghi.transform_vector3(tg[i].y_axis.truncate());
    let phi = a.angle_between(ap).to_degrees();
    let f = (ap - a * ap.dot(a)).normalize_or_zero(); // phía nếp (hướng đầu xa đi tới), hệ nghỉ
    let c0 = vd.tam_nghi;
    let da = nv.da.as_ref().unwrap();
    let mut nhanh = vec![false; kh.so_xuong()];
    nhanh[i] = true;
    for j in i + 1..kh.so_xuong() {
        nhanh[j] = kh.xuong[j].cha.is_some_and(|c| nhanh[c]);
    }
    let doan = |v: u32| -> char {
        let (x, w) = da.hang(v as usize);
        let s: f32 = x.iter().zip(w).filter(|(b, _)| nhanh[**b as usize]).map(|(_, w)| *w).sum();
        if s >= 0.5 { 'D' } else { 'T' }
    };
    let phia = |q: Vec3| if (q - c0).dot(f) > 0.0 { 'n' } else { 'd' };
    let tam = &vd.tam_nhom;
    let bo_n = tam_cham(&nv.dinh, tam);
    let cap: Vec<(u32, u32)> = cap_tu_xuyen(&dinh, tam).into_iter().filter(|&(x, y)| !bo_n[x as usize] && !bo_n[y as usize]).collect();
    let mut dem = std::collections::BTreeMap::<String, (usize, f32)>::new();
    for &(x, y) in &cap {
        let mut nhan = Vec::new();
        let mut tt = 0.0;
        for k in [x, y] {
            let tri = tam[k as usize];
            let g = tri.iter().map(|&v| nv.dinh[v as usize]).sum::<Vec3>() / 3.0;
            nhan.push(format!("{}{}", doan(tri[0]), phia(g)));
            tt += (g - c0).dot(a) * 0.5;
        }
        nhan.sort();
        let e = dem.entry(nhan.join("-")).or_insert((0, 0.0));
        e.0 += 1;
        e.1 += tt;
    }
    let ds: Vec<String> = dem.iter().map(|(k, (n, t))| format!("{k}:{n} (t̄ {:+.0} mm)", t / *n as f32 * 1000.0)).collect();
    // Lồi max.
    let c1 = tg[i].w_axis.truncate();
    let mut best = (f32::MIN, 0u32);
    for &v in &vd.dinh_mom {
        let r0 = (nv.dinh[v as usize] - c0).length();
        if r0 < vd.ban_kinh_mom {
            let d = (dinh[v as usize] - c1).length() - r0;
            if d > best.0 {
                best = (d, v);
            }
        }
    }
    let q = nv.dinh[best.1 as usize];
    println!("  [{tu_the} {vung}] φ thật {phi:.1}°  R {:.3}  tam {}  xuyên {} cặp: {}", vd.ban_kinh, tam.len(), cap.len(), ds.join(", "));
    println!("     lồi max {:.2} mm ở đỉnh {} ({}{}, t {:+.0} mm, lệch nếp {:+.0} mm)", best.0 * 1000.0, best.1, doan(best.1),
             phia(q), (q - c0).dot(a) * 1000.0, (q - c0).dot(f) * 1000.0);
}

/// So từng ô với nền: ô đạt → trượt, và chỉ số tệ hơn > 5 % (đếm: thêm ≥ 1 và > 5 %; mm/tỉ lệ: > 5 % phần lệch).
pub fn so_voi(nen: &[KetQuaTuThe], moi: &[KetQuaTuThe]) {
    let (mut hong, mut tot, mut te) = (Vec::new(), Vec::new(), Vec::new());
    for (a, b) in nen.iter().zip(moi) {
        let ten = format!("{}/{}", a.tu_the, a.vung);
        if a.truot.is_empty() && !b.truot.is_empty() {
            hong.push(format!("{ten} {:?}", b.truot));
        }
        if !a.truot.is_empty() && b.truot.is_empty() {
            tot.push(ten.clone());
        }
        let (x, y) = (&a.chi_so, &b.chi_so);
        let dem = [("lat", x.lat, y.lat), ("xuyen", x.xuyen_them, y.xuyen_them), ("nep", x.nep_moi, y.nep_moi),
                   ("gian", x.gian2, y.gian2), ("bep", x.bep05, y.bep05)];
        for (k, u, v) in dem {
            if v > u && (v - u) as f32 > 0.05 * u as f32 {
                te.push(format!("{ten} {k} {u}→{v}"));
            }
        }
        let so = [("|V-1|", (x.v_v0 - 1.0).abs(), (y.v_v0 - 1.0).abs()), ("loi", x.loi_mm, y.loi_mm),
                  ("-lom", -x.lom_mm, -y.lom_mm), ("cmax", x.canh_max, y.canh_max)];
        for (k, u, v) in so {
            if v > u && v - u > 0.05 * u.abs().max(1e-3) {
                te.push(format!("{ten} {k} {u:.3}→{v:.3}"));
            }
        }
    }
    println!("  MỚI TRƯỢT {hong:?}\n  MỚI ĐẠT {tot:?}\n  TỆ HƠN >5% ({}): {te:?}", te.len());
}
