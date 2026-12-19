//! (1) lồi/lõm thật của ô đùi/cánh tay ở app, app+GOC_GON, mốc; N v6 có chấm không; (4) tác động đề xuất lớp (i).
use super::de_xuat::p_moi;
use super::sv::*;
use std::fmt::Write;
use xuong_do_da::cong::{ban_kinh_vung::ti_le_co, chay_cong_k, cat::cat_nhan_vat, CauHinhCong};
use xuong_do_da::kieu::*;
use xuong_do_da::nen_o::{nen_o, nguong_o_voi, BoNen};
use xuong_do_da::nguong::{kiem, nhan_mm};

fn vrm_cua(nvk: &xuong_kieu::kieu::NhanVat, ten_xuong: &str) -> String {
    nvk.khung.xuong.iter().position(|b| b.ten == ten_xuong).and_then(|i| nvk.khung.vrm_cua(i)).map(|t| t.ten().to_string()).unwrap_or_default()
}

pub fn chay() -> String {
    let mut md = String::new();
    let ch = CauHinhCong::default();
    let _ = writeln!(md, "## Nền N v6 (ô soi): lồi/lõm nền → ngưỡng N (cỡ Antonia)\n\n| ô | nền lồi | nền lõm | N lồi ≤ | N lõm ≥ |\n|---|---|---|---|---|");
    for (t, v) in [("hang_90", "leftUpperLeg"), ("hang_90", "rightUpperLeg"), ("ngoi_xom", "leftUpperLeg"), ("ngoi_xom", "rightUpperLeg"), ("vai_150", "leftUpperArm"), ("vai_150", "rightUpperArm")] {
        let (n, g) = (nen_o(t, v).unwrap(), nguong_o_voi(BoNen::V6, t, v, CapCong::N));
        let _ = writeln!(md, "| {t}/{v} | {:.2} | {:.2} | {:.2} | {:.2} |", n.loi.unwrap(), n.lom.unwrap(), g.loi_max_mm.unwrap(), g.lom_min_mm.unwrap());
    }
    let (mut tong, mut bang) = (String::new(), String::new());
    let _ = writeln!(bang, "\n## Số đo thật lồi/lõm (mm) + chấm ở P (bảng mới A) và N\n\n| mốc | ô | lồi | lõm | P hiện | N chấm lồi/lõm | N trượt chung | P trượt chung |\n|---|---|---|---|---|---|---|---|");
    for d in cac_doi(true) {
        let t0 = std::time::Instant::now();
        let phu = phu_cua(d.phu);
        let kq = chay_cong_k(&d.nv, &|n| gan_lbs(n), &phu, CapCong::P, &ch);
        let nvk = cat_nhan_vat(&d.nv, ch.k);
        let s = ti_le_co(&nvk.dinh);
        let (mut p0, mut p1, mut n0) = (0, 0, 0);
        let mut moi_dat = Vec::new();
        for o in &kq.o {
            let v = vrm_cua(&nvk, &o.vung);
            let np = nhan_mm(&nguong_o_voi(BoNen::V6, &o.tu_the, &v, CapCong::N), s);
            let tn = kiem(&o.chi_so, &np);
            let tp1 = kiem(&o.chi_so, &nhan_mm(&p_moi(&o.tu_the, &v), s));
            p0 += o.truot.is_empty() as u32;
            p1 += tp1.is_empty() as u32;
            n0 += tn.is_empty() as u32;
            if o.truot.is_empty() && !tp1.is_empty() {
                moi_dat.push(format!("{}/{v} {tp1:?}", o.tu_the));
            }
            if o_can_soi(&o.tu_the, &v) {
                let nl: Vec<_> = tn.iter().filter(|x| x.starts_with("loi") || x.starts_with("lom")).collect();
                let _ = writeln!(bang, "| {} | {}/{v} | {:.2} | {:.2} | {:?} | {:?} | {} | {} |", d.ma, o.tu_the, o.chi_so.loi_mm, o.chi_so.lom_mm,
                    nhan_mm(&p_moi(&o.tu_the, &v), s).loi_max_mm, nl, tn.len(), o.truot.len());
            }
        }
        let _ = writeln!(tong, "- {}: P /67 hiện {p0} → có lớp (i) {p1}; N /67 hiện {n0}; ô đạt→trượt do lớp (i): {moi_dat:?} ({:.0} s)", d.ma, t0.elapsed().as_secs_f64());
    }
    md + &bang + "\n## Tác động lớp (i) (P)\n\n" + &tong
}
