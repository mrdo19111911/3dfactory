//! (a) N có chấm lồi/lõm ô đùi + vai 150 · (b) lồi/lõm thật, độ nhạy k, P /67 và N /67 trước/sau lớp (i).
use super::doi::*;
use crate::chung_cong::lbs;
use std::fmt::Write;
use xuong_do_da::cong::{ban_kinh_vung::ti_le_co, cat::cat_nhan_vat, chay_cong_k, CauHinhCong};
use xuong_do_da::kieu::*;
use xuong_do_da::nen_o::{nen_o, nguong_o_voi, BoNen};
use xuong_do_da::nguong::{kiem, nguong_p_o, nhan_mm, BangP};

pub const LOP_I: [(&str, f32, f32); 3] = [("hang_90", 1.0, -6.5), ("ngoi_xom", 1.0, -8.5), ("vai_150", 6.5, -6.5)];
const SOI: [(&str, &str); 6] = [("hang_90", "leftUpperLeg"), ("hang_90", "rightUpperLeg"), ("ngoi_xom", "leftUpperLeg"), ("ngoi_xom", "rightUpperLeg"), ("vai_150", "leftUpperArm"), ("vai_150", "rightUpperArm")];

pub fn la_soi(t: &str, v: &str) -> bool {
    SOI.contains(&(t, v))
}

fn p_moi(t: &str, v: &str) -> Nguong {
    let mut n = nguong_p_o(BangP::Moi, t, v);
    if let (true, Some(&(_, l, m))) = (la_soi(t, v), LOP_I.iter().find(|x| x.0 == t)) {
        (n.loi_max_mm, n.lom_min_mm) = (Some(l), Some(m));
    }
    n
}

fn cong(nv: &xuong_kieu::kieu::NhanVat, phu: bool, cap: CapCong, k: usize) -> KetQuaCong {
    chay_cong_k(nv, &|n| lbs(n), &phu_cua(phu), cap, &CauHinhCong { k, ..Default::default() })
}

pub fn chay() -> String {
    let mut md = String::new();
    let app = &cac_doi(false)[0];
    // (a)
    let _ = writeln!(md, "## (a) Nền N v6 + ngưỡng N thật của cổng (chạy chay_cong_k N trên APP)\n\n| ô | nền lồi | nền lõm | cổng N lồi ≤ | cổng N lõm ≥ | ép lồi=50 → trượt 'loi'? | ép lõm=−50 → 'lom'? |\n|---|---|---|---|---|---|---|");
    let kn = cong(&app.nv, true, CapCong::N, 6);
    for (t, v) in SOI {
        let n = nen_o(t, v).expect("nền");
        let nvk = cat_nhan_vat(&app.nv, 6);
        let vr = |o: &xuong_do_da::kieu::KetQuaTuThe| vrm_ten(&nvk, nvk.khung.xuong.iter().position(|x| x.ten == o.vung).unwrap());
        let o = kn.o.iter().find(|o| o.tu_the == t && vr(o) == v).expect("ô");
        let ten = vr(o);
        let (mut a, mut b) = (o.chi_so.clone(), o.chi_so.clone());
        (a.loi_mm, b.lom_mm) = (50.0, -50.0);
        let ng = &o.nguong;
        let _ = writeln!(md, "| {t}/{ten} | {:.2} | {:.2} | {:?} | {:?} | {} | {} |", n.loi.unwrap(), n.lom.unwrap(), ng.loi_max_mm, ng.lom_min_mm, kiem(&a, ng).contains(&"loi".to_string()), kiem(&b, ng).contains(&"lom".to_string()));
    }
    // (b) lồi/lõm thật, mọi đối tượng, P chạy
    let doi = cac_doi(true);
    let mut bang = String::from("\n## (b) lồi/lõm thật (mm) của 6 ô (+ chấm P hiện / P+(i) / N) và P, N /67\n\n| mốc | ô | lồi | lõm | P hiện | P+(i) | N |\n|---|---|---|---|---|---|---|\n");
    let (mut tong, mut diag) = (String::new(), String::from("\n### Vì sao 6 ô trượt P ở APP (chẩn đoán)\n\n"));
    for d in &doi {
        let kq = cong(&d.nv, d.phu, CapCong::P, 6);
        let nvk = cat_nhan_vat(&d.nv, 6);
        let s = ti_le_co(&nvk.dinh);
        let (mut p0, mut p1, mut n0, mut moi) = (0, 0, 0, Vec::new());
        for o in &kq.o {
            let v = vrm_ten(&nvk, nvk.khung.xuong.iter().position(|x| x.ten == o.vung).unwrap());
            let (kp1, kn) = (kiem(&o.chi_so, &nhan_mm(&p_moi(&o.tu_the, &v), s)), kiem(&o.chi_so, &nhan_mm(&nguong_o_voi(BoNen::V6, &o.tu_the, &v, CapCong::N), s)));
            let kp0 = kiem(&o.chi_so, &nhan_mm(&nguong_p_o(BangP::Moi, &o.tu_the, &v), s));
            assert_eq!(kp0.is_empty(), o.truot.is_empty(), "P hiện tính lại không khớp cổng {} {}", o.tu_the, v);
            (p0, p1, n0) = (p0 + kp0.is_empty() as u32, p1 + kp1.is_empty() as u32, n0 + kn.is_empty() as u32);
            if kp0.is_empty() && !kp1.is_empty() {
                moi.push(format!("{}/{v}", o.tu_the));
            }
            if la_soi(&o.tu_the, &v) && d.ma == "APP" {
                let _ = writeln!(diag, "- {}/{v}: P hiện trượt vì {:?}; P ngưỡng lồi/lõm hiện {:?}/{:?}; chỉ xét lồi/lõm với lớp (i): {:?}", o.tu_the, kp0, nguong_p_o(BangP::Moi, &o.tu_the, &v).loi_max_mm, nguong_p_o(BangP::Moi, &o.tu_the, &v).lom_min_mm, kp1);
            }
            if la_soi(&o.tu_the, &v) {
                let _ = writeln!(bang, "| {} | {}/{v} | {:.2} | {:.2} | {} | {} | {} |", d.ma, o.tu_the, o.chi_so.loi_mm, o.chi_so.lom_mm, kp0.is_empty(), kp1.is_empty(), kn.is_empty());
            }
        }
        let _ = writeln!(tong, "- {}: P /67 {p0} → {p1}; N /67 {n0}; ô đạt→trượt do lớp (i): {moi:?}", d.ma);
    }
    // độ nhạy k (cùng cổng) cho APP
    let mut k_md = String::from("\n## Độ nhạy lồi/lõm theo k (APP, cắt k xương/đỉnh): lồi/lõm 6 ô\n\n| k | hang_90 T | hang_90 P | ngoi_xom T | ngoi_xom P | vai_150 T | vai_150 P |\n|---|---|---|---|---|---|---|\n");
    for k in [0usize, 4, 6, 8] {
        let kq = cong(&app.nv, true, CapCong::P, k);
        let c: Vec<String> = SOI.iter().map(|(t, v)| {
            let nvk = cat_nhan_vat(&app.nv, k);
            let o = kq.o.iter().find(|o| o.tu_the == *t && nvk.khung.xuong.iter().position(|x| x.ten == o.vung).map(|i| vrm_ten(&nvk, i)).as_deref() == Some(*v)).expect("ô k");
            format!("{:.2}/{:.2}", o.chi_so.loi_mm, o.chi_so.lom_mm)
        }).collect();
        let _ = writeln!(k_md, "| {k} | {} |", c.join(" | "));
    }
    md + &bang + &diag + "\n### Tổng /67\n\n" + &tong + &k_md
}
