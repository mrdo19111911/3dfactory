//! Phần 3: áp bảng mức A/B (viết lại độc lập) lên kết quả cổng của 3 cấu hình app + liệt kê 18 ô trượt.
use super::ctx::Ctx;
use std::fmt::Write;
use xuong_do_da::cong::{chay_cong_k, chuan_bi_vung, gan_tu_the, CauHinhCong};
use xuong_do_da::kieu::*;
use xuong_do_da::nguong::{kiem, nguong_p_o, nhan_mm, BangP};
use xuong_kieu::kieu::*;
use xuong_phu::kieu::XuongPhu;

pub fn ap_bang(ma: &str, nv: &NhanVat, tao: &dyn Fn(&NhanVat) -> Box<dyn GanDa>, phu: &[Box<dyn XuongPhu>], md: &mut String) {
    let cong = chay_cong_k(nv, tao, phu, CapCong::P, &CauHinhCong::default());
    let cx = Ctx::moi(nv, tao, phu);
    let (mut n_cu, mut n_a, mut n_b, mut doi_a, mut doi_b) = (0, 0, 0, 0, 0);
    let mut i = 0;
    let _ = writeln!(md, "\n### {ma}\n\n| ô | cũ trượt | A trượt | B trượt | dải/vùng | lật tổng→ngoài | bẹp | xuyên | dải |\n|---|---|---|---|---|---|---|---|---|");
    for t in &cx.bo {
        let (d, tg, m) = gan_tu_the(&cx.nvk, cx.gan.as_ref(), phu, t).expect("gắn");
        for v in &t.vung {
            let vrm = cx.vrm(v.xuong);
            let g = &cong.o[i];
            i += 1;
            let ca = super::ctx::Ca { ten: t.ten.clone(), vrm: vrm.clone(), vd: chuan_bi_vung(&cx.nvk, v), d: d.clone(), tg: tg.clone(), m: m.clone(), ng: nhan_mm(&nguong_p_o(BangP::Cu, &t.ten, &vrm), cx.s) };
            let dm = cx.pose0(&ca);
            assert_eq!(dm.cs, g.chi_so, "{ma} {} {vrm}: thước lại ≠ cổng", t.ten);
            let [cu, a, mut b] = cx.cham(&ca, &dm);
            assert_eq!(kiem(&dm.cs, &nhan_mm(&nguong_p_o(BangP::Moi, &t.ten, &vrm), cx.s)), g.truot, "{ma} {} {vrm}: kiem ≠ cổng", t.ten);
            // B chỉ khác A ở 3 loại ô; ô khác dùng A
            let b1 = (t.ten == "hang_90" || t.ten == "ngoi_xom") && vrm.contains("UpperLeg") || t.ten == "vai_150" && vrm.contains("UpperArm");
            if !b1 { b = a.clone(); }
            n_cu += cu.is_empty() as u32;
            n_a += a.is_empty() as u32;
            n_b += b.is_empty() as u32;
            doi_a += (cu.is_empty() != a.is_empty()) as u32;
            doi_b += (cu.is_empty() != b.is_empty()) as u32;
            if !cu.is_empty() || !a.is_empty() || b1 || cu.is_empty() != b.is_empty() {
                let nd = dm.dai.iter().filter(|&&x| x).count();
                let _ = writeln!(md, "| {}/{} | {:?} | {:?} | {:?} | {}/{} ({:.0} %) | {}→{} | {}→{} | {}→{} | |",
                    t.ten, vrm, cu, a, b, nd, dm.dai.len(), 100.0 * nd as f32 / dm.dai.len().max(1) as f32, dm.cs.lat, dm.lat_ng, dm.cs.bep05, dm.bep_ng, dm.cs.xuyen_them, dm.xuyen_ng);
            }
        }
    }
    let _ = writeln!(md, "\n**{ma}: P cũ {n_cu}/67, mức A {n_a}, mức B {n_b}; ô đổi trạng thái: A {doi_a}, B {doi_b}**");
    println!("{ma}: cũ {n_cu} A {n_a} B {n_b} (đổi A {doi_a}, B {doi_b})");
    let _ = kiem;
}
