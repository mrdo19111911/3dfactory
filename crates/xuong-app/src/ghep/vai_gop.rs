//! Gộp các mảnh của một bộ đã mặc thành MỘT lưới + MỘT da (cho `vai_that.rs`).
use crate::kieu::LuoiVe;
use xuong_kieu::kieu::{phap_tuyen, Da};
use xuong_vai::kieu::BoDo;

/// Gộp da (CSR) các mảnh theo đúng thứ tự `gop`. Mảnh nào thiếu da / sai số đỉnh → `None` (app tự chuyển cả lưới).
pub(super) fn gop_da(bo: &BoDo) -> Option<Da> {
    let mut d = Da { con_tro: vec![0], ..Default::default() };
    for m in &bo.manh {
        let md = m.da.as_ref().filter(|x| x.con_tro.len() == m.dinh.len() + 1)?;
        let (a, b) = (md.con_tro[0], md.con_tro[m.dinh.len()]);
        let dau = d.xuong.len() as u32;
        d.con_tro.extend(md.con_tro[1..].iter().map(|c| c - a + dau));
        d.xuong.extend_from_slice(&md.xuong[a as usize..b as usize]);
        d.trong_so.extend_from_slice(&md.trong_so[a as usize..b as usize]);
    }
    Some(d)
}

/// Gộp các mảnh thành một lưới; pháp tuyến dựng lại; UV chỉ giữ khi mọi mảnh đủ UV.
pub(super) fn gop(bo: &BoDo) -> Result<LuoiVe, String> {
    let du_uv = bo.manh.iter().all(|m| m.uv.len() == m.dinh.len());
    let mut l = LuoiVe { uv: du_uv.then(Vec::new), ..Default::default() };
    for m in &bo.manh {
        let n = m.dinh.len() as u32;
        if m.tam.iter().flatten().any(|&i| i >= n) {
            return Err(format!("mảnh {}: chỉ số tam giác vượt số đỉnh", m.ten));
        }
        let dau = l.vi_tri.len() as u32;
        l.vi_tri.extend_from_slice(&m.dinh);
        l.tam.extend(m.tam.iter().map(|t| t.map(|i| i + dau)));
        if let Some(uv) = l.uv.as_mut() {
            uv.extend_from_slice(&m.uv);
        }
    }
    phap_tuyen(&l.vi_tri, &l.tam, &mut l.phap);
    Ok(l)
}
