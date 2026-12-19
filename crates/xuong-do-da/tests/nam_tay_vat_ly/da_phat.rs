//! Chi phí da vùng ngón cái theo ĐÚNG thước cổng (`do_mot_o`, ngưỡng P nền V5 không đổi): các ô có xương gốc ô thuộc
//! chuỗi ngón cái của tay `s`. Dùng để chọn, trong các nghiệm khả thi, nghiệm ít làm xấu da ngón cái nhất.
use crate::ctx::Ca;
use xuong_do_da::cong::do_mot_o;
use xuong_do_da::kieu::CapCong;
use xuong_do_da::nen_o::{nguong_o_voi, BoNen};
use xuong_do_da::nguong::{kiem, nhan_mm};
use xuong_do_da::tu_the_chuan::TuTheChuan;

/// (chi phí, mô tả từng ô cái). Mỗi ô trượt +1000; cộng liên tục: lật, gian2, xuyên, nếp, bẹp, |V−1|, |r−1|, lồi.
pub fn chi_phi(ca: &Ca, t: &TuTheChuan, s: usize) -> (f64, String) {
    chi_phi_hai(ca, t).swap_remove(s)
}

/// Chi phí của cả hai tay (một lần gắn da): [trái, phải].
pub fn chi_phi_hai(ca: &Ca, t: &TuTheChuan) -> Vec<(f64, String)> {
    let d = ca.dang(t);
    (0..2).map(|s| chi_phi_d(ca, &d, s)).collect()
}

fn chi_phi_d(ca: &Ca, d: &crate::ctx::Dang, s: usize) -> (f64, String) {
    let sc = xuong_do_da::cong::ban_kinh_vung::ti_le_co(&ca.nv.dinh);
    let (mut c, mut m) = (0.0, String::new());
    for (ten, b, vd) in ca.o.iter().filter(|o| o.1 as usize == s && ca.chuoi[o.2.vung.xuong] == 1) {
        let _ = b;
        let cs = do_mot_o(&ca.nv, vd, &d.mtd, &d.tg, &d.dinh);
        let vrm = ca.nv.khung.vrm_cua(vd.vung.xuong).map(|x| x.ten()).unwrap_or("");
        let truot = kiem(&cs, &nhan_mm(&nguong_o_voi(BoNen::V5, "nam_tay", vrm, CapCong::P), sc));
        c += 1000.0 * (!truot.is_empty()) as usize as f64
            + (cs.lat as f64 + cs.gian2 as f64 + cs.xuyen_them as f64 + cs.nep_moi as f64 + cs.bep05 as f64)
            + 50.0 * (cs.v_v0 as f64 - 1.0).abs() + 20.0 * (cs.r_r0 as f64 - 1.0).abs() + 0.5 * (cs.loi_mm as f64).abs();
        m += &format!(" {ten}[{} V {:.3} lồi {:.2} lat {} gian2 {}]", if truot.is_empty() { "đạt" } else { "TRƯỢT" }, cs.v_v0, cs.loi_mm, cs.lat, cs.gian2);
    }
    (c, m)
}
