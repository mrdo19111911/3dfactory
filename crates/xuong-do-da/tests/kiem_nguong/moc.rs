//! Công bằng của mốc A18: mật độ tam giác trong vùng ô (bẹp/lật là số ĐẾM tuyệt đối), đối xứng lưới (lệch T/P = 0,000?).
use super::ctx::Ctx;
use super::{antonia, lbs, nap};
use std::collections::HashMap;
use std::fmt::Write;
use xuong_do_da::cong::{cat::cat_nhan_vat, chay_cong_k, CauHinhCong};
use xuong_do_da::kieu::*;
use xuong_kieu::kieu::*;
use xuong_phu::kieu::XuongPhu;

fn doi_xung(nv: &NhanVat) -> (usize, usize, f32) {
    let q = |p: Vec3| ((p.x * 1e4).round() as i64, (p.y * 1e4).round() as i64, (p.z * 1e4).round() as i64);
    let mut m: HashMap<(i64, i64, i64), Vec3> = HashMap::new();
    for p in &nv.dinh { m.insert(q(*p), *p); }
    let (mut khop, mut tot, mut lech) = (0, 0, 0f32);
    for p in nv.dinh.iter().filter(|p| p.x.abs() > 1e-3) {
        tot += 1;
        let g = Vec3::new(-p.x, p.y, p.z);
        // tìm trong ô lân cận
        let (a, b, c) = q(g);
        let mut best = f32::MAX;
        for (da, db, dc) in [(0, 0, 0), (1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)] {
            if let Some(u) = m.get(&(a + da, b + db, c + dc)) { best = best.min(u.distance(g)); }
        }
        if best < 1e-3 { khop += 1; lech = lech.max(best); }
    }
    (khop, tot, lech * 1000.0)
}

pub fn chay() -> String {
    let khong: Vec<Box<dyn XuongPhu>> = Vec::new();
    let goc = antonia();
    let a18 = nap::nhan_vat("moc_a18");
    let mut md = String::from("## Mốc A18 vs Antonia: mật độ vùng + đối xứng\n\n");
    for (ma, nv) in [("Antonia", &goc), ("A18", &a18)] {
        let (k, t, l) = doi_xung(nv);
        let nvk = cat_nhan_vat(nv, 6);
        let _ = writeln!(md, "- {ma}: {} đỉnh, {} tam giác; đỉnh có gương (≤ 1 mm) {k}/{t}, lệch gương lớn nhất (trong số khớp) {l:.3} mm", nvk.dinh.len(), nvk.tam.len());
    }
    let _ = writeln!(md, "\n| ô | n tam giác Antonia | n tam giác A18 | tỉ lệ | bẹp A (Antonia LBS thuần) | bẹp A18 | A18 quy về mật độ Antonia | lật A / A18 | quy đổi |\n|---|---|---|---|---|---|---|---|---|");
    let ca = chay_cong_k(&goc, &lbs, &khong, CapCong::P, &CauHinhCong::default());
    let cb = chay_cong_k(&a18, &lbs, &khong, CapCong::P, &CauHinhCong::default());
    let (xa, xb) = (Ctx::moi(&goc, &lbs, &khong), Ctx::moi(&a18, &lbs, &khong));
    let mut i = 0;
    for t in &xa.bo {
        for v in &t.vung {
            let vrm = xa.vrm(v.xuong);
            let (ga, gb) = (&ca.o[i], &cb.o[i]);
            i += 1;
            let hop = (t.ten == "hang_90" || t.ten == "ngoi_xom") && vrm.contains("UpperLeg") || t.ten == "vai_150" && vrm.contains("UpperArm") || t.ten == "khuyu_140" || t.ten == "goi_120";
            if !hop { continue; }
            let na = xuong_do_da::cong::chuan_bi_vung(&xa.nvk, v).tam_nhom.len();
            let vb = xb.bo.iter().find(|u| u.ten == t.ten).and_then(|u| u.vung.iter().find(|w| xb.vrm(w.xuong) == vrm));
            let Some(vb) = vb else { continue };
            let nb = xuong_do_da::cong::chuan_bi_vung(&xb.nvk, vb).tam_nhom.len();
            let r = nb as f32 / na as f32;
            let _ = writeln!(md, "| {}/{} | {na} | {nb} | {r:.2} | {} | {} | {:.0} | {} / {} | lật quy {:.0} |", t.ten, vrm, ga.chi_so.bep05, gb.chi_so.bep05, gb.chi_so.bep05 as f32 / r, ga.chi_so.lat, gb.chi_so.lat, gb.chi_so.lat as f32 / r);
        }
    }
    md
}
