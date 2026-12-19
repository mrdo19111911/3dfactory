//! Chuẩn so phủ: tỉ lệ đỉnh mà một phồng/lõm THUẦN XUYÊN TÂM A mm bị thước lồi/lõm của ô bắt (đỉnh d_nền + A > trần N),
//! cho cả 67 ô cổng; để biết độ phủ của hai ô vai_150 (thước mới) so với ô thường.
use super::chung::{nvk, tu_the_gan};
use super::phong::thuoc;
use xuong_do_da::cong::{chuan_bi_vung, ban_kinh_vung::ti_le_co};
use xuong_do_da::kieu::*;
use xuong_do_da::nen_o::{la_tam_theo_cha, nen_o_voi, nguong_o_voi, BoNen};
use xuong_do_da::nguong::nhan_mm;
use xuong_do_da::tu_the_chuan::bo_17;
use xuong_kieu::kieu::*;

#[test]
fn do_phu_67_o() {
    let nv = nvk();
    let s = ti_le_co(&nv.dinh);
    let mut ra: Vec<(String, [f64; 4])> = Vec::new();
    for t in bo_17(&nv).unwrap() {
        let (d, tg, mtd) = tu_the_gan(&nv, &t);
        for v in &t.vung {
            let vd = chuan_bi_vung(&nv, v);
            let vrm = nv.khung.vrm_cua(v.xuong).map(|x| x.ten()).unwrap_or("");
            let (nen, ng) = (nen_o_voi(BoNen::V6, &t.ten, vrm).unwrap(), nhan_mm(&nguong_o_voi(BoNen::V6, &t.ten, vrm, CapCong::N), s));
            let (Some(nl), Some(nm), Some(tl), Some(tm)) = (nen.loi, nen.lom, ng.loi_max_mm, ng.lom_min_mm) else { continue };
            let c1 = tg[v.xuong].w_axis.truncate();
            let b = thuoc(&nv, &vd, &mtd, &d, c1, la_tam_theo_cha(&t.ten, vrm));
            if b.is_empty() { continue }
            let pc = |a: f64, loi: bool| b.iter().filter(|x| if loi { x.1 * 1000.0 + a > tl as f64 } else { x.1 * 1000.0 - a < tm as f64 }).count() as f64 / b.len() as f64;
            let _ = (nl, nm);
            ra.push((format!("{}/{}", t.ten, nv.khung.xuong[v.xuong].ten), [pc(3.0, true), pc(5.0, true), pc(3.0, false), pc(5.0, false)]));
        }
    }
    let mut cot = |i: usize, ten: &str| {
        let mut x: Vec<f64> = ra.iter().map(|r| r.1[i]).collect();
        x.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let vai: Vec<String> = ra.iter().filter(|r| r.0.starts_with("vai_150")).map(|r| format!("{:.0}%", 100.0 * r.1[i])).collect();
        println!("DO k3_phu67 {ten}: {} ô | min {:.0}% trung vị {:.0}% max {:.0}% | vai_150 {vai:?}", x.len(), 100.0 * x[0], 100.0 * x[x.len() / 2], 100.0 * x[x.len() - 1]);
    };
    cot(0, "phồng 3mm");
    cot(1, "phồng 5mm");
    cot(2, "lõm 3mm");
    cot(3, "lõm 5mm");
}
