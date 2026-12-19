//! Phần soi của `ngoi_xom_cd.rs`: bẹp của MỘT ô nằm ở đâu (phía nếp/sau, dọc trục, phần góc gập f mà da theo) + bảng K
//! khớp cầu của chi (đã lưu / thô không kẹp) ở hàng φ 90/120.

use xuong_do_da::cong::{cat::cat_nhan_vat, chuan_bi_vung, gan_tu_the};
use xuong_do_da::gian::chi_tiet_gian;
use xuong_do_da::tu_the_chuan::bo_17;
use xuong_kieu::kieu::{GanDa, NhanVat, Vec3};
use xuong_phu::kieu::{GhiPhu, XuongPhu};

/// Phần góc gập (0 = theo thân, 1 = theo chi) của mọi xương: cây con của `i` = 1, múi khớp cầu/bản lề có `duoi` = tên
/// xương `i` = `he_so` của múi, còn lại 0.
fn phan_theo(nv: &NhanVat, i: usize) -> Vec<f32> {
    let kh = &nv.khung;
    let mut f = vec![0f32; kh.so_xuong()];
    f[i] = 1.0;
    for j in i + 1..kh.so_xuong() {
        if kh.xuong[j].cha.is_some_and(|c| f[c] == 1.0) {
            f[j] = 1.0;
        }
    }
    for g in GhiPhu::doc_tu(nv).unwrap_or_default().iter().filter(|g| g.duoi.as_deref() == Some(kh.xuong[i].ten.as_str())) {
        for (k, t) in g.ten.iter().enumerate() {
            if let Some(j) = kh.vi_tri(t) {
                f[j] = g.he_so.get(k).copied().unwrap_or(0.5);
            }
        }
    }
    f
}

/// Soi bẹp ô (`tu_the`, xương `vung`) của `nv` (cắt k = 6 như cổng).
pub fn soi_bep(nv0: &NhanVat, tao: &dyn Fn(&NhanVat) -> Box<dyn GanDa>, phu: &[Box<dyn XuongPhu>], tu_the: &str, vung: &str) {
    let nv = cat_nhan_vat(nv0, 6);
    let gan = tao(&nv);
    let bo = bo_17(&nv).unwrap();
    let t = bo.iter().find(|t| t.ten == tu_the).unwrap();
    let vk = t.vung.iter().find(|v| nv.khung.xuong[v.xuong].ten == vung).unwrap();
    let (dinh, tg, _) = gan_tu_the(&nv, gan.as_ref(), phu, t).unwrap();
    let vd = chuan_bi_vung(&nv, vk);
    let (kh, i) = (&nv.khung, vk.xuong);
    let p = kh.xuong[i].cha.unwrap();
    let a = kh.xuong[i].nghi.y_axis.truncate();
    let ap = (kh.xuong[p].nghi * tg[p].inverse()).transform_vector3(tg[i].y_axis.truncate());
    let phi = a.angle_between(ap).to_degrees();
    let f = (ap - a * ap.dot(a)).normalize_or_zero(); // phía nếp, hệ nghỉ
    let c0 = vd.tam_nghi;
    let da = nv.da.as_ref().unwrap();
    let pt = phan_theo(&nv, i);
    let theo = |v: u32| -> f32 {
        let (x, w) = da.hang(v as usize);
        x.iter().zip(w).map(|(b, w)| pt[*b as usize] * w).sum()
    };
    let ct = chi_tiet_gian(&nv.dinh, &dinh, &vd.tam_nhom);
    // [phía n/d][dọc: <−5, −5..5, 5..15, ≥15 cm] ; [phía][f: 0–¼, ¼–½, ½–¾, ¾–1]
    let (mut doc, mut fb) = ([[0u32; 4]; 2], [[0u32; 4]; 2]);
    let (mut sau, mut hist) = ([0u32; 3], [0u32; 6]);
    for (tri, &r) in vd.tam_nhom.iter().zip(&ct.ti_le_dt) {
        let g = tri.iter().map(|&v| nv.dinh[v as usize]).sum::<Vec3>() / 3.0;
        let ph = if (g - c0).dot(f) > 0.0 { 0 } else { 1 };
        if ph == 0 && r < 1.0 {
            hist[((r * 10.0) as usize).saturating_sub(4).min(5)] += 1; // <0,5 | 0,5–0,6 | … | ≥0,9
        }
        if r >= 0.5 {
            continue;
        }
        let t = (g - c0).dot(a) * 100.0;
        doc[ph][if t < -5.0 { 0 } else if t < 5.0 { 1 } else if t < 15.0 { 2 } else { 3 }] += 1;
        let fv = tri.iter().map(|&v| theo(v)).sum::<f32>() / 3.0;
        fb[ph][((fv * 4.0) as usize).min(3)] += 1;
        sau[if r < 0.3 { 0 } else if r < 0.4 { 1 } else { 2 }] += 1;
    }
    println!("  [{tu_the} {vung}] φ thật {phi:.1}° R {:.3} tam {} bẹp {} (r<0,3 {} · 0,3–0,4 {} · 0,4–0,5 {})",
             vd.ban_kinh, vd.tam_nhom.len(), ct.mat_na_bep.iter().filter(|b| **b).count(), sau[0], sau[1], sau[2]);
    println!("     bẹp phía NẾP dọc(<−5|−5..5|5..15|≥15 cm) {:?} f(0–¼|¼–½|½–¾|¾–1) {:?}", doc[0], fb[0]);
    println!("     bẹp phía SAU dọc {:?} f {:?}", doc[1], fb[1]);
    println!("     phía nếp tỉ lệ dt (<0,5|0,5–0,6|0,6–0,7|0,7–0,8|0,8–0,9|0,9–1) {hist:?}");
}

/// Bảng K khớp cầu của `duoi` = `vung`: hàng φ 90/120 đã lưu và thô (trần 5 ≈ không kẹp); r, h.
pub fn k_cau(nv: &NhanVat, vung: &str) {
    let hang = |k: &[f64], s: usize, i: usize| {
        let v = &k[i * s..(i + 1) * s];
        format!("{:+.3}..{:+.3}", v.iter().cloned().fold(9.0, f64::min), v.iter().cloned().fold(-9.0, f64::max))
    };
    for g in GhiPhu::doc_tu(nv).unwrap_or_default().iter().filter(|g| g.loai == "khop_cau" && g.duoi.as_deref() == Some(vung)) {
        let Some(b) = &g.bang_k else { continue };
        let tho = xuong_phu::can::bang_tho(nv, g, 5.0).unwrap();
        println!("     K cầu {vung}: r {:.4} h {:.4} ({} múi) lưu φ90 {} φ120 {} | thô φ90 {} φ120 {}", g.ban_kinh, g.rong,
                 g.ten.len(), hang(&b.k, b.so_psi, 3), hang(&b.k, b.so_psi, 4), hang(&tho, b.so_psi, 3), hang(&tho, b.so_psi, 4));
    }
}
