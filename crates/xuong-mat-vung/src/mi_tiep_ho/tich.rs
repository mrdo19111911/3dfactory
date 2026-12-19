//! Bước 2 của hình sửa tiếp xúc: tích TENSOR dốc mí × dốc nhìn — tách từ `mi_tiep_ho`.

use super::doc::{he_doc, to_hop};
use super::{hai_ben, khac_0, w_cua, MUC};
use crate::kieu::{NutArkit, RaVung, TrongNut, Vec3};
use crate::go_cai_sua::MOC_HAM;
use crate::mi_tiep::{Bai, Giai};
use NutArkit::*;

/// Mốc mí của lưới tích (bước 2): nhắm (khép kín ở blink = 1 làm phần sửa đổi nhanh ở cuối) dày hơn ở nửa trên;
/// nheo / mở to hai mốc (ít sửa, giữ số hình).
pub(super) fn moc_mi(mi: NutArkit) -> &'static [f32] {
    if mi == EyeBlinkLeft { &MOC_HAM } else { &[0.5, 1.0] }
}

/// Các mốc `ws` của MỘT họ (ghép chung qua mốc) thành bài một dáng; cờ chống giãn chung cho cả họ.
pub(super) fn ho_bai(g: &Giai, ra: &RaVung, ws: Vec<TrongNut>) -> Vec<Bai> {
    let mem = g.can_chong(ra, &ws);
    ws.into_iter().map(|w| (vec![w], mem)).collect()
}

/// Bước 2 cho một nhóm họ ĐỘC LẬP (mí, hướng nhìn): giải mọi điểm lưới cùng lúc (song song), rồi ghép từng họ.
pub(super) fn nhom_tich(g: &Giai, ra: &mut RaVung, ho: &[(NutArkit, &[NutArkit])], trai: &[bool]) {
    let bai: Vec<Bai> = ho
        .iter()
        .flat_map(|&(mi, huong)| ho_bai(g, ra, MUC.iter().flat_map(|&k| moc_mi(mi).iter().map(move |&a| w_cua(&[vec![(mi, a)], huong.iter().map(|&h| (h, k)).collect()].concat()))).collect()))
        .collect();
    let mut phang = g.giai_nhieu(ra, &bai).into_iter();
    for &(mi, huong) in ho {
        // r[j][i]: mức nhìn j, mốc mí i.
        let r: Vec<Vec<Vec<Vec3>>> = MUC.iter().map(|_| phang.by_ref().take(moc_mi(mi).len()).collect()).collect();
        tich(ra, mi, huong, &r, trai);
    }
}

/// Bước 2: tích TENSOR dốc (mí: tuyến tính từng đoạn qua `moc_mi`) × (nhìn: dốc^h qua mức `MUC`, h = số núm nhìn
/// cùng mức) cho núm mí `mi` × hướng nhìn `huong`, từ delta ở lưới `r` — song tuyến tính trên mỗi ô lưới (tổ hợp lồi
/// bốn góc), đúng ở mọi điểm lưới.
fn tich(ra: &mut RaVung, mi: NutArkit, huong: &[NutArkit], r: &[Vec<Vec<Vec3>>], trai: &[bool]) {
    if !r.iter().flatten().any(|d| khac_0(d)) {
        return;
    }
    let moc = moc_mi(mi);
    let ha = he_doc(moc, 1);
    let hb = he_doc(&MUC, huong.len() as i32);
    // p[j][a]: hệ số mí a ở mức nhìn j.
    let p: Vec<Vec<Vec<Vec3>>> = r.iter().map(|rj| ha.iter().map(|he| to_hop(he, rj)).collect()).collect();
    let ten = huong.iter().map(|k| k.ten()).collect::<Vec<_>>().join("_");
    for a in 0..moc.len() {
        let pa: Vec<Vec<Vec3>> = p.iter().map(|pj| pj[a].clone()).collect();
        for (b, he) in hb.iter().enumerate() {
            let kich: Vec<(NutArkit, f32)> = std::iter::once((mi, moc[a])).chain(huong.iter().map(|&k| (k, MUC[b]))).collect();
            ra.sua.extend(hai_ben(&format!("mi.tiep.{}.{ten}.{}{}", mi.ten(), a + 1, b + 1), &kich, &to_hop(he, &pa), trai));
        }
    }
}
