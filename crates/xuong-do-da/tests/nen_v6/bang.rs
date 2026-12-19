//! Bảng markdown trước/sau cho `nen_v6.rs` (mặc định cũ → mới; nền v5 → v6).
use crate::chung_cong::{so_o_dat, vrm_cua_ten};
use crate::doi_nen;
use std::fmt::Write as _;
use xuong_do_da::kieu::*;
use xuong_do_da::nen_o::{nen_o_voi, BoNen};
use xuong_do_da::nguong::{kiem, nguong_n, Nen};
use xuong_kieu::kieu::BoKhung;

pub struct Ket<'a> {
    pub p_cu: &'a KetQuaCong,
    pub n_cu: &'a KetQuaCong,
    pub p_moi: &'a KetQuaCong,
    pub n_moi: &'a KetQuaCong,
    /// (nền v6, trượt N v6) từng ô của `n_moi`.
    pub n6: &'a [(Nen, Vec<String>)],
    pub khung: &'a BoKhung,
}

/// Tóm tắt một lần chạy cổng P (+ N nếu có).
pub struct Cot { p: usize, nam_tay: usize, n: Option<usize>, lech: f32, vthan: f32, w: f32 }

impl Cot {
    pub fn tu(p: &KetQuaCong, n: Option<&KetQuaCong>) -> Cot {
        let w = p.chung.cat_k.as_ref().map_or(f32::NAN, |c| c.w_cat_max);
        Cot { p: so_o_dat(p, None), nam_tay: so_o_dat(p, Some("nam_tay")), n: n.map(|n| so_o_dat(n, None)), lech: p.chung.lech_trai_phai_mm,
              vthan: p.chung.the_tich_than, w }
    }
}

impl Cot {
    /// Như `tu`, N đếm bằng nền v6 `nen` (thứ tự ô = cổng) trên chính số đo cấp P.
    pub fn tu_n6(p: &KetQuaCong, nen: &[Nen]) -> Cot {
        let n = p.o.iter().zip(nen).filter(|(o, x)| kiem(&o.chi_so, &nguong_n(x)).is_empty()).count();
        Cot { n: Some(n), ..Cot::tu(p, None) }
    }
}

/// Ô nắm tay với ngón `GOC_GON`: ô mất (đạt → trượt) và ô còn trượt (chỉ số nào), cũ → mới.
pub fn nam_tay_goc_gon(cu: &KetQuaCong, moi: &KetQuaCong, k: &BoKhung) -> String {
    let mut s = String::from("\n### Nắm tay + ngón `GOC_GON` (cũ → mới)\n\n");
    for (a, b) in cu.o.iter().zip(&moi.o).filter(|(a, _)| a.tu_the == "nam_tay") {
        let vr = vrm_cua_ten(k, &b.vung);
        if a.truot.is_empty() && !b.truot.is_empty() {
            let _ = writeln!(s, "- **MẤT** {vr}: trượt {:?} ({})", b.truot, chi_tiet(&a.chi_so, &b.chi_so));
        } else if !b.truot.is_empty() {
            let _ = writeln!(s, "- còn trượt {vr}: {:?} (cũ {:?})", b.truot, a.truot);
        } else if !a.truot.is_empty() {
            let _ = writeln!(s, "- ĐẠT MỚI {vr} (cũ trượt {:?})", a.truot);
        }
    }
    s
}

fn chi_tiet(a: &ChiSo, b: &ChiSo) -> String {
    let (x, y) = (cs(a), cs(b));
    (0..11).filter(|&j| (x[j].1 - y[j].1).abs() > 1e-6).map(|j| format!("{} {:.3}→{:.3}", x[j].0, x[j].1, y[j].1)).collect::<Vec<_>>().join(", ")
}

/// Mọi chỉ số của các ô tư thế `tt`: `a` → `b` (+ trạng thái P).
pub fn o_truoc_sau(tt: &str, tieu_de: &str, a: &KetQuaCong, b: &KetQuaCong, k: &BoKhung) -> String {
    let mut s = format!("\n### Ô `{tt}` — {tieu_de} (cấp P)\n\n| ô | chỉ số | trước | sau |\n|---|---|---|---|\n");
    for (x, y) in a.o.iter().zip(&b.o).filter(|(x, _)| x.tu_the == tt) {
        let vr = vrm_cua_ten(k, &y.vung);
        let (p, q) = (cs(&x.chi_so), cs(&y.chi_so));
        for j in 0..11 {
            let _ = writeln!(s, "| {vr} | {} | {:.4} | {:.4} |", p[j].0, p[j].1, q[j].1);
        }
        let _ = writeln!(s, "| {vr} | **P** | {} {:?} | {} {:?} |", dn(x), x.truot, dn(y), y.truot);
    }
    s
}

pub fn dong_to_hop(ten: &str, a: &Cot, b: &Cot) -> String {
    let n = |x: Option<usize>| x.map_or("–".into(), |v| v.to_string());
    format!("| {ten} | {} → **{}** | {} → {} | {} → **{}** | {:.3} → {:.3} | {:.5} → {:.5} | {:.4} → {:.4} |\n", a.p, b.p, n(a.n), n(b.n),
            a.nam_tay, b.nam_tay, a.lech, b.lech, a.vthan, b.vthan, a.w, b.w)
}

pub fn tom_tat(k: &Ket) -> String {
    let n6 = k.n6.iter().filter(|x| x.1.is_empty()).count();
    let mut s = String::from("# Nền cổng N v6 — bảng trước/sau (đợt 13, đổi cổng da)\n\n");
    s += "Cũ = xương phụ #14 (`them_theo(DE_XUAT_14)`) + tư thế `nam_tay` cũ, nền v5. Mới = `them_mac_dinh` (#14 + #18 + #16) + `nam_tay` mới ";
    s += "(ngón cái theo trục bảng giới hạn). LBS, k = 6, Antonia. Sinh bằng `tests/nen_v6.rs` (máy in, không sửa tay).\n\n";
    let _ = writeln!(s, "- N mới: nền v5 **{}/67** → nền v6 **{n6}/67** (cũ trên nền v5: {}/67). Toàn cục N mới (nền toàn cục v6 = v5): trượt {:?}.",
                     so_o_dat(k.n_moi, None), so_o_dat(k.n_cu, None), k.n_moi.chung.truot);
    s += "\n| tổ hợp | P /67 | N /67 (v5 → v6) | nắm tay P /30 | lệch T/P mm | \\|V thân − 1\\| | cắt k w |\n|---|---|---|---|---|---|---|\n";
    let mut moi = Cot::tu(k.p_moi, Some(k.n_moi));
    moi.n = Some(n6);
    s += &dong_to_hop("mặc định", &Cot::tu(k.p_cu, Some(k.n_cu)), &moi);
    s
}

/// (tên, giá trị) 11 chỉ số.
fn cs(c: &ChiSo) -> [(&'static str, f64); 11] {
    [("V", c.v_v0 as f64), ("r", c.r_r0 as f64), ("lat", c.lat as f64), ("xuyen", c.xuyen_them as f64), ("nep", c.nep_moi as f64),
     ("gian2", c.gian2 as f64), ("bep05", c.bep05 as f64), ("cmax", c.canh_max as f64), ("cmin", c.canh_min as f64),
     ("loi", c.loi_mm as f64), ("lom", c.lom_mm as f64)]
}

fn dn(o: &KetQuaTuThe) -> &'static str {
    if o.truot.is_empty() { "đạt" } else { "TRƯỢT" }
}

fn nen_chu(n: &Nen) -> String {
    let f = |x: Option<f32>| x.map_or("–".into(), |v| format!("{v:.3}"));
    let d = |x: Option<u32>| x.map_or("–".into(), |v| v.to_string());
    format!("V {} · lật {} · xuyên {} · nếp {} · giãn2 {} · bẹp {} · cmax {} · lồi {} · lõm {}", f(n.v), d(n.lat), d(n.xuyen), d(n.nep), d(n.gian2),
            d(n.bep05), f(n.canh_max), f(n.loi), f(n.lom))
}

/// Bảng 67 ô: trạng thái P/N cũ → mới + mọi chỉ số đổi > 1 %; rồi nền v5 → v6 của ô đổi nền.
pub fn bang_67(k: &Ket) -> String {
    let mut s = String::from("\n## 67 ô: trạng thái và chỉ số đổi (> 1 %, cũ → mới)\n\n");
    s += "| # | tư thế / vùng | đổi nền | P cũ → mới | N cũ (v5) | N mới (v5) | N mới (v6) | chỉ số đổi |\n|---|---|---|---|---|---|---|---|\n";
    let mut nen = String::from("\n## Nền ô đổi (v5 → v6)\n\n| tư thế / vùng | v5 | v6 |\n|---|---|---|\n");
    for (i, (((pc, pm), (nc, nm)), (n6, t6))) in k.p_cu.o.iter().zip(&k.p_moi.o).zip(k.n_cu.o.iter().zip(&k.n_moi.o)).zip(k.n6).enumerate() {
        assert_eq!((&pc.tu_the, &pc.vung), (&pm.tu_the, &pm.vung), "thứ tự ô");
        let vr = vrm_cua_ten(k.khung, &pm.vung);
        let (a, b) = (cs(&pc.chi_so), cs(&pm.chi_so));
        let doi: Vec<String> = (0..11).filter(|&j| (b[j].1 - a[j].1).abs() > 0.01 * a[j].1.abs().max(b[j].1.abs()).max(1e-9) && (b[j].1 - a[j].1).abs() > 1e-6)
            .map(|j| format!("{} {:.3}→{:.3}", a[j].0, a[j].1, b[j].1)).collect();
        let d = doi_nen(&pm.tu_the, &vr);
        let n6c = if t6.is_empty() { "đạt".to_string() } else { format!("TRƯỢT {t6:?}") };
        let _ = writeln!(s, "| {} | {}/{vr} | {} | {} → {} | {} | {} | {n6c} | {} |", i + 1, pm.tu_the, if d { "**có**" } else { "" }, dn(pc), dn(pm), dn(nc), dn(nm), doi.join(", "));
        if d {
            let v5 = nen_o_voi(BoNen::V5, &pm.tu_the, &vr).expect("ô v5");
            let _ = writeln!(nen, "| {}/{vr} | {} | {} |", pm.tu_the, nen_chu(&v5), nen_chu(n6));
        }
    }
    s + &nen
}

/// |V thân − 1| từng tư thế (17 dòng) cũ (#14 + tư thế cũ, thước cũ) → mới (mặc định mới), như cổng (LBS, k = 6).
pub fn v_than_17(cu: &xuong_kieu::kieu::NhanVat, moi: &xuong_kieu::kieu::NhanVat, nen_moi: f32) -> String {
    use xuong_do_da::cong::{cat::cat_nhan_vat, gan_tu_the};
    use xuong_do_da::the_tich::the_tich_kin;
    use xuong_do_da::the_tich_than::{tam_than_chinh, TI_LE_BO_MAC_DINH};
    let do_ = |nv: &xuong_kieu::kieu::NhanVat, la_cu: bool| -> Vec<(String, f64)> {
        let nvk = cat_nhan_vat(nv, 6);
        let g = crate::chung_cong::lbs(&nvk);
        let tam = tam_than_chinh(&nvk, TI_LE_BO_MAC_DINH);
        let v0 = the_tich_kin(&nvk.dinh, &tam);
        let bo = if la_cu { xuong_do_da::tu_the_chuan::voi_tu_the_cu(|| xuong_do_da::tu_the_chuan::bo_17(&nvk)) } else { xuong_do_da::tu_the_chuan::bo_17(&nvk) };
        bo.unwrap().iter().map(|t| {
            let (p, _, _) = gan_tu_the(&nvk, g.as_ref(), &xuong_phu::chuoi::mac_dinh(), t).unwrap();
            (t.ten.clone(), (the_tich_kin(&p, &tam) / v0 - 1.0).abs())
        }).collect()
    };
    let (a, b) = (do_(cu, true), do_(moi, false));
    let mut s = format!("\n### Nền toàn cục |V thân − 1| (đo lại riêng, lượt 3)\n\nv5 = 0,004634 (ngưỡng N ×1,05 = 0,004866); số mới đo được **{nen_moi:.6}** \
                         → {}. Ngưỡng P 2 % giữ. Từng tư thế (cũ = #14 + tư thế cũ; mới = mặc định mới):\n\n| tư thế | cũ | mới |\n|---|---|---|\n",
                        if nen_moi < 0.01 { "GHI vào v6 (< 1,0 %)" } else { "≥ 1,0 % → KHÔNG ghi (nền toàn cục v6 giữ v5), DỪNG và báo" });
    for ((t, x), (_, y)) in a.iter().zip(&b) {
        let _ = writeln!(s, "| {t} | {x:.5} | {y:.5} |");
    }
    s
}
