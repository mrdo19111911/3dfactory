//! Tư thế ngón cái biến thể cho chẩn đoán (chỉ đo; tư thế cổng không đổi): 4 ngón dài giữ như `nam_tay` của cổng, 3 khớp
//! cái (CMC, MCP, IP) đặt lại theo góc (xoắn, gập, dạng) độ của bảng giới hạn (`nam_tay_cai::q_tu_truc_bang`), phải = gương.
use crate::ctx::{Ca, Dang};
use xuong_do_da::cong::do_mot_o;
use xuong_do_da::cong::ban_kinh_vung::ti_le_co;
use xuong_do_da::kieu::{CapCong, ChiSo};
use xuong_do_da::nen_o::{nguong_o_voi, BoNen};
use xuong_do_da::nguong::{kiem, nhan_mm};
use xuong_do_da::tu_the_chuan::nam_tay_cai::{q_tu_truc_bang, truc_bang_cai, GOC_CAI_TRAI};
use xuong_do_da::tu_the_chuan::TuTheChuan;
use xuong_kieu::kieu::*;

pub type Goc = [[f64; 3]; 3];

/// Góc nắm tay cổng (tay trái).
pub const NAM: Goc = GOC_CAI_TRAI;

/// Tư thế `nam_tay` của `ca` với ngón cái đặt theo `goc` (tay trái; phải = đổi dấu xoắn).
pub fn dat_cai(ca: &Ca, goc: &Goc) -> TuTheChuan {
    let k = &ca.nv.khung;
    let nghi = nghi_cuc_bo(k);
    let mut t = ca.tt_nam.clone();
    for s in 0..2 {
        let phai = s == 1;
        for (j, &b) in ca.dai[s][1].iter().enumerate() {
            let g = goc[j];
            let g = if phai { [-g[0], g[1], g[2]] } else { g };
            let (q, _, _) = q_tu_truc_bang(&truc_bang_cai(&k.xuong[b].nghi, phai), g);
            t.xoay[b] = q;
            let n = nghi[b];
            t.tu_the.cuc_bo[b] = Trs { r: (n.r * q).normalize(), ..n };
        }
    }
    t
}

/// Lệch lớn nhất (1 − |q·q'|) giữa `dat_cai(NAM)` và tư thế cổng — phải ≈ 0.
pub fn lech_tai_tao(ca: &Ca) -> f32 {
    let t = dat_cai(ca, &NAM);
    t.tu_the.cuc_bo.iter().zip(&ca.tt_nam.tu_the.cuc_bo).map(|(a, b)| 1.0 - a.r.dot(b.r).abs()).fold(0.0, f32::max)
}

/// Các ô ngón cái (theo chuỗi của xương ô) của tư thế `d`: (tên, chỉ số, trượt) — thước + ngưỡng P của cổng.
pub fn do_cai(ca: &Ca, d: &Dang) -> Vec<(String, ChiSo, Vec<String>)> {
    do_loc(ca, d, true)
}

/// 30 ô nắm tay (`chi_cai` = chỉ ô ngón cái).
pub fn do_loc(ca: &Ca, d: &Dang, chi_cai: bool) -> Vec<(String, ChiSo, Vec<String>)> {
    let s = ti_le_co(&ca.nv.dinh);
    ca.o.iter().filter(|(_, _, vd)| !chi_cai || ca.chuoi[vd.vung.xuong] == 1).map(|(ten, _, vd)| {
        let cs = do_mot_o(&ca.nv, vd, &d.mtd, &d.tg, &d.dinh);
        let vrm = ca.nv.khung.vrm_cua(vd.vung.xuong).map(|t| t.ten()).unwrap_or("");
        let tr = kiem(&cs, &nhan_mm(&nguong_o_voi(BoNen::V6, "nam_tay", vrm, CapCong::P), s));
        (ten.clone(), cs, tr)
    }).collect()
}

/// Một dòng: số ô đạt và các ô trượt (V, lật, lồi, chỉ số trượt).
pub fn tom(o: &[(String, ChiSo, Vec<String>)]) -> String {
    let dat = o.iter().filter(|x| x.2.is_empty()).count();
    let tr: Vec<String> = o.iter().filter(|x| !x.2.is_empty())
        .map(|(t, c, tr)| format!("{t}[V{:.3} l{} lồi{:.2} {:?}]", c.v_v0, c.lat, c.loi_mm, tr)).collect();
    format!("đạt {dat}/{} · trượt: {}", o.len(), tr.join(" "))
}

/// In `DO` mỗi dòng một số cho các ô ngón cái: V, lồi, giãn2, cạnh max, lật.
pub fn in_cai(nhan: &str, o: &[(String, ChiSo, Vec<String>)]) {
    for (ten, c, tr) in o {
        let k = format!("{nhan}_{ten}");
        println!("DO {k}_V={:.4}", c.v_v0);
        println!("DO {k}_loi={:.2}", c.loi_mm);
        println!("DO {k}_gian2={}", c.gian2);
        println!("DO {k}_canh_max={:.3}", c.canh_max);
        println!("DO {k}_lat={}", c.lat);
        if !tr.is_empty() {
            println!("   {k} trượt {tr:?}");
        }
    }
}
