//! Cấu hình ngón mở rộng (đợt 13) và vòng 2: `CauHinhNgon2`/`CauHinhNgon3` + `them_vao2`/`them_vao3`
//! (dời nguyên văn từ `ngon.rs`; đường dẫn công khai `ngon::X` giữ nguyên qua `pub use`).

use xuong_kieu::kieu::NhanVat;

use super::{chuoi_ngon, ke, ke2, ke3, them_vao, CauHinhNgon};
use crate::kieu::{GhiPhu, LoiPhu};

/// Cấu hình ngón mở rộng (đợt 13): `CauHinhNgon` + luật kẽ về bàn (`ke2`). `Default` = TẮT cả hai.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CauHinhNgon2 {
    pub ngon: CauHinhNgon,
    pub ke2: ke2::CauHinhKe2,
}

impl CauHinhNgon2 {
    /// ỨNG VIÊN đợt 13 (chưa thay mặc định): `GOC_GON` + dốc tỉ lệ hai chuỗi kề dọc đoạn nối hai gốc (β = 4, γ = 1, chỉ
    /// cặp đốt 1 lệch ≤ 0,3 rad, khuếch tán 2 vòng). Số: `SO_SANH_PHU.md` "Đợt 13".
    pub const GOC_KE2: CauHinhNgon2 = CauHinhNgon2 { ngon: CauHinhNgon::GOC_GON,
                                                     ke2: ke2::CauHinhKe2 { kappa: 0.0, k_max: 6, mu: 0.0, muot: 0, chi_goc: false,
                                                                            ram: 4.0, ram_goc: 0.3, ram_mu: 1.0, ram_tran: 0.0, ram_muot: 2, ram_lech: 0.0,
                                                                            can_lai: false } };
}

/// Như `them_vao` rồi áp luật kẽ về bàn (`ke2::tron_ke`) lên da. Tắt cả hai → bản sao y nguyên.
pub fn them_vao2(nv: &NhanVat, ch: &CauHinhNgon2) -> Result<NhanVat, LoiPhu> {
    let ra = them_vao(nv, &ch.ngon)?;
    if ch.ke2.tat() {
        return Ok(ra);
    }
    let ghi = GhiPhu::doc_tu(&ra)?;
    let mut ra = ke2::tron_ke(&ra, &ghi, &ch.ke2)?;
    if ch.ke2.can_lai {
        can_lai(&mut ra, &ch.ngon)?;
    }
    Ok(ra)
}

/// Đo lại bảng K của mọi ghi "ngon" (không phải kẽ) trên da hiện tại: khớp gốc theo `goc_k` (nếu ≥ 0), khớp giữa
/// theo `k_tran` — như lúc gán (`them_goc_gon`).
fn can_lai(nv: &mut NhanVat, ch: &CauHinhNgon) -> Result<(), LoiPhu> {
    let mut ghi = GhiPhu::doc_tu(nv)?;
    let la_goc = |g: &GhiPhu| nv.khung.vi_tri(&g.tren).is_some_and(|b| !chuoi_ngon(&nv.khung, b).is_empty());
    let duoi = |goc: bool| -> Vec<String> {
        ghi.iter().filter(|g| g.loai == "ngon" && !ke::la_ke(g) && la_goc(g) == goc).filter_map(|g| g.duoi.clone()).collect()
    };
    let (d_goc, d_giua) = (duoi(true), duoi(false));
    let k_goc = if ch.goc_k >= 0.0 { ch.goc_k } else { ch.k_tran };
    crate::can::can_bang(nv, &mut ghi, Some(&d_giua), ch.k_tran)?;
    crate::can::can_bang(nv, &mut ghi, Some(&d_goc), k_goc)?;
    GhiPhu::ghi_vao(&ghi, nv);
    Ok(())
}

/// Cấu hình ngón vòng 2 (đợt 13): `CauHinhNgon2` + bảng K khớp gốc (`ke3`, công cụ đo — KHÔNG có điểm nào có lợi,
/// nên không có hằng ứng viên; xem `SO_SANH_PHU.md` "vòng 2"). `Default` = TẮT.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CauHinhNgon3 {
    pub ngon2: CauHinhNgon2,
    pub ke3: ke3::CauHinhKe3,
}

/// `them_vao2` rồi đo lại bảng K khớp gốc theo `ke3`. Tắt → `them_vao2` (từng bit).
pub fn them_vao3(nv: &NhanVat, ch: &CauHinhNgon3) -> Result<NhanVat, LoiPhu> {
    let mut ra = them_vao2(nv, &ch.ngon2)?;
    let k_goc = if ch.ngon2.ngon.goc_k >= 0.0 { ch.ngon2.ngon.goc_k } else { ch.ngon2.ngon.k_tran };
    ke3::ap(&mut ra, k_goc, &ch.ke3)?;
    Ok(ra)
}
