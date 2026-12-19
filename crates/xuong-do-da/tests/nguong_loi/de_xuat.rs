//! Bảng đề xuất. Lớp (i): ngưỡng lồi/lõm mức P theo tư thế (mm, cỡ Antonia; cổng nhân theo cỡ người).
//! Lớp (ii): số đo "lệch pháp tuyến da phía thân" mức N (xem phap.rs).
use xuong_do_da::kieu::Nguong;
use xuong_do_da::nguong::{nguong_p_o, BangP};

/// (tư thế, lồi max mm, lõm min mm) cho ô UpperLeg (hang_90, ngoi_xom) / UpperArm (vai_150); None = chưa đề xuất.
pub const LOP_I: [(&str, Option<(f32, f32)>); 3] = [("hang_90", Some((1.0, -6.5))), ("ngoi_xom", Some((1.0, -8.5))), ("vai_150", Some((6.5, -6.5)))];

pub fn p_moi(tu_the: &str, vrm: &str) -> Nguong {
    let mut n = nguong_p_o(BangP::Moi, tu_the, vrm);
    if let Some((_, Some((loi, lom)))) = LOP_I.iter().find(|(t, _)| *t == tu_the && super::sv::o_can_soi(tu_the, vrm)) {
        n.loi_max_mm = Some(*loi);
        n.lom_min_mm = Some(*lom);
    }
    n
}
