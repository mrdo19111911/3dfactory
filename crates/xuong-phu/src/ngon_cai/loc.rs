//! Tuỳ chọn `bo_lech`: dựng xương ngón như `ngon::them_vao2` nhưng BỎ xương sửa ở `bo_lech` khớp đầu (tính từ khớp gốc bàn →
//! đốt 1) của chuỗi LỆCH (đốt 1 lệch ≥ `goc_lech` rad với đốt 1 chuỗi kề gần nhất — `ro::goc_ke`; nhận theo cấu trúc,
//! không tên). Lý do (đo `xuong-do-da/tests/ngon_cai_cd.rs`): ở chuỗi lệch (ngón cái) khớp gốc quay lớn theo hướng dạng,
//! múi lòng/lưng của khớp gốc gọn (đặt ⟂ hướng tới chuỗi kề) không đỡ phía kẽ ⇒ V ô khớp gốc 0,939 → 0,900; bảng K của
//! khớp thứ hai đẩy da quá tay (chỉ gập MCP 31°: V 0,868 → 1,106).

use xuong_kieu::kieu::NhanVat;

use super::ro::{goc_ke, ma_chuoi};
use crate::kieu::{GhiPhu, LoiPhu, LuatPhu};
use crate::ngon::{self, khop_ngon_voi, CauHinhNgon2};

/// Độ sâu khớp của luật (0 = khớp gốc bàn → đốt 1) và chuỗi lệch hay không; None = không thuộc chuỗi ngón.
fn sau_lech(nv: &NhanVat, l: &LuatPhu, goc_lech: f64) -> Option<(usize, bool)> {
    let kh = &nv.khung;
    let (chu, goc) = ma_chuoi(kh);
    let mut d = kh.vi_tri(l.duoi.as_deref()?)?;
    let i = chu[d]?;
    let mut sau = 0;
    while d != goc[i].1 {
        d = kh.xuong[d].cha?;
        sau += 1;
    }
    Some((sau, goc_ke(kh, &goc, i) >= goc_lech))
}

/// Như `ngon::them_vao2(nv, co_so)` nhưng bỏ luật ở `bo_lech` khớp đầu của chuỗi lệch. `bo_lech` = 0 → đúng `them_vao2`.
pub fn them_loc(nv: &NhanVat, co_so: &CauHinhNgon2, bo_lech: usize, goc_lech: f64) -> Result<NhanVat, LoiPhu> {
    let ch = &co_so.ngon;
    if bo_lech == 0 || ch.tat() {
        return ngon::them_vao2(nv, co_so);
    }
    if co_so.ke2.can_lai {
        return Err(LoiPhu::Khac("ngon_cai: bo_lech chưa hỗ trợ ke2.can_lai".into()));
    }
    let luat: Vec<LuatPhu> = khop_ngon_voi(&nv.khung, ch.goc).into_iter()
        .filter(|l| !sau_lech(nv, l, goc_lech).is_some_and(|(s, lech)| lech && s < bo_lech)).collect();
    if luat.is_empty() {
        return Ok(nv.clone());
    }
    let (mut ra, moi) = ngon::them_ngon(nv, &luat, None, ch)?;
    let mut ghi = GhiPhu::doc_tu(nv)?;
    ghi.extend(moi);
    GhiPhu::ghi_vao(&ghi, &mut ra);
    if co_so.ke2.tat() {
        return Ok(ra);
    }
    let ghi = GhiPhu::doc_tu(&ra)?;
    ngon::ke2::tron_ke(&ra, &ghi, &co_so.ke2)
}
