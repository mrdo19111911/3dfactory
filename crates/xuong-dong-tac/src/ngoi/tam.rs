//! Trọng tâm de Leva 1996 (nữ) — CHÉP lõi `xuong_dong_do::trong_tam` (crate này không được phụ thuộc `xuong-dong-do`,
//! mà ngồi phải đặt trọng tâm đúng theo thước chấm; bản xấp xỉ `dung_nghi::trong_tam_xap_xi` lệch tới ~20 mm ở khung
//! thật). Bảng khối, mốc gần/xa và cách dự phòng giữ NGUYÊN như bản gốc; bảng gốc đổi thì đổi theo.

use crate::kieu::{tuy, BoKhung, TenVrm, M4, V3};

// (khối đoạn thô, vị trí khối tâm từ mốc gần theo cây VRM) — như `xuong_dong_do::trong_tam::TI_LE_KHOI`.
const BANG: [(TenVrm, f64, f64); 16] = {
    use TenVrm::*;
    let (dau, tt, tg, td) = ((0.0668, 1.0 - 0.5894), (0.1545, 1.0 - 0.2077), (0.1465, 1.0 - 0.4512), (0.1247, 1.0 - 0.4920));
    let (ct, cg, bt) = ((0.0255, 0.5754), (0.0138, 0.4559), (0.0056, 0.7474));
    let (dui, cc, bc) = ((0.1478, 0.3612), (0.0481, 0.4416), (0.0129, 0.4014));
    [
        (Head, dau.0, dau.1), (Chest, tt.0, tt.1), (Spine, tg.0, tg.1), (Hips, td.0, td.1),
        (LeftUpperArm, ct.0, ct.1), (LeftLowerArm, cg.0, cg.1), (LeftHand, bt.0, bt.1),
        (LeftUpperLeg, dui.0, dui.1), (LeftLowerLeg, cc.0, cc.1), (LeftFoot, bc.0, bc.1),
        (RightUpperArm, ct.0, ct.1), (RightLowerArm, cg.0, cg.1), (RightHand, bt.0, bt.1),
        (RightUpperLeg, dui.0, dui.1), (RightLowerLeg, cc.0, cc.1), (RightFoot, bc.0, bc.1),
    ]
};

#[derive(Clone, Copy)]
enum Moc {
    Dau(TenVrm),
    Duoi(TenVrm),
    GiuaHong,
}

/// Mốc (gần, xa) của đoạn — bản trái/giữa, mỗi danh sách lấy mốc ĐẦU TIÊN có mặt (như gốc).
fn moc_doan(goc: TenVrm) -> (&'static [Moc], &'static [Moc]) {
    use Moc::*;
    use TenVrm::*;
    match goc {
        Head => (&[Dau(Neck), Duoi(UpperChest), Dau(Head)], &[Duoi(Head)]),
        Chest => (&[Dau(Chest), Dau(UpperChest), Duoi(Spine)], &[Dau(Neck), Duoi(UpperChest), Dau(Head)]),
        Spine => (&[Dau(Spine)], &[Dau(Chest), Dau(UpperChest), Duoi(Spine)]),
        Hips => (&[GiuaHong], &[Dau(Spine)]),
        LeftUpperArm => (&[Dau(LeftUpperArm)], &[Dau(LeftLowerArm)]),
        LeftLowerArm => (&[Dau(LeftLowerArm)], &[Dau(LeftHand)]),
        LeftHand => (&[Dau(LeftHand)], &[Dau(LeftMiddleProximal), Duoi(LeftHand)]),
        LeftUpperLeg => (&[Dau(LeftUpperLeg)], &[Dau(LeftLowerLeg)]),
        LeftLowerLeg => (&[Dau(LeftLowerLeg)], &[Dau(LeftFoot)]),
        LeftFoot => (&[Dau(LeftFoot)], &[Duoi(LeftToes), Duoi(LeftFoot)]),
        _ => (&[], &[]),
    }
}

fn toa_do(k: &BoKhung, w: &[M4], m: Moc, phai: bool) -> Option<V3> {
    let lat = |t: TenVrm| if phai { t.doi_ben() } else { t };
    let dau = |t: TenVrm| tuy(k, lat(t)).map(|i| (i, w[i].w_axis.truncate()));
    match m {
        Moc::Dau(t) => dau(t).map(|x| x.1),
        Moc::Duoi(t) => dau(t).map(|(i, p)| p + w[i].y_axis.truncate() * k.xuong[i].dai as f64),
        Moc::GiuaHong => Some(0.5 * (dau(TenVrm::LeftUpperLeg)?.1 + dau(TenVrm::RightUpperLeg)?.1)),
    }
}

/// Trọng tâm thế giới từ ma trận xương → thế giới `w` (như `xuong_dong_do::trong_tam::trong_tam_the_gioi`).
pub fn trong_tam_de_leva(k: &BoKhung, w: &[M4]) -> V3 {
    let (mut s, mut m) = (V3::ZERO, 0.0);
    for &(goc, khoi, vt) in &BANG {
        let phai = goc.ben() == Some(crate::kieu::Ben::Phai);
        let (gan, xa) = moc_doan(if phai { goc.doi_ben() } else { goc });
        let tim = |ds: &[Moc]| ds.iter().find_map(|x| toa_do(k, w, *x, phai));
        if let (Some(g), Some(x)) = (tim(gan), tim(xa)) {
            s += khoi * (g + (x - g) * vt);
            m += khoi;
        }
    }
    if m > 0.0 { s / m } else { V3::ZERO }
}
