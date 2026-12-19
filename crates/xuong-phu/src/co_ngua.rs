//! DA đợt 14 "cổ ngửa": thêm xương sửa KHỚP CẦU cho chuỗi cột sống cổ (xương cổ và xương đầu). Mặc định của app không có
//! xương phụ ở cổ (khớp cầu chỉ ở vai/háng): khi ngửa, da GÁY (phía nén) bị LBS bóp, V ô `co_ngua_40` neck 0,960 < 0,97.
//! Luật (chung, theo cấu trúc chuỗi cổ, không theo tên model): mỗi xương của chuỗi cổ–đầu (tên VRM `neck`, `head`) có cha trực
//! tiếp → một khớp cầu (cha, xương) dựng bằng `khop_cau::them_khop_cau_voi` (cùng luật vòng × múi + bảng K đo trên chính
//! da như vai/háng); mỗi khớp thêm lần lượt (khớp sau thấy xương phụ của khớp trước). Bảng K kẹp ±`k_tran` (tự nén phía gáy).
//! `CauHinhCo::default()` TẮT: `them_theo_co(nv, &default)` = `them_mac_dinh(nv)` từng bit; `them_vao(nv_phu, &default)` = `nv_phu`.

mod dung;

use xuong_kieu::kieu::{BoKhung, NhanVat};

use crate::cau_hinh_18::{them_theo_18, CauHinhPhu18, MAC_DINH};
use crate::kieu::{GhiPhu, LoiPhu, LuatPhu};

/// Tên VRM các xương của chuỗi cổ (khớp cầu ở đầu mỗi xương, cha trực tiếp làm "trên").
pub const CO_VRM: [&str; 2] = ["neck", "head"];

/// Bit chọn khớp: 1 = khớp cổ (cha → neck), 2 = khớp đầu (neck → head).
pub const KHOP_CO: u8 = 1;
pub const KHOP_DAU: u8 = 2;

/// Cấu hình cổ ngửa. `bat` = 0 → TẮT.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CauHinhCo {
    /// Bộ xương phụ nền (mặc định của app).
    pub co_so: CauHinhPhu18,
    /// Tập khớp thêm (bit `KHOP_CO`, `KHOP_DAU`); 0 = tắt.
    pub bat: u8,
    /// Số vòng mỗi khớp cổ (như `CauHinhPhu::so_vong`).
    pub so_vong: usize,
    /// Nửa dải trộn h = rong · r (bội bán kính chi).
    pub rong: f64,
    /// Trần |K| của bảng K (bội r).
    pub k_tran: f64,
}

impl CauHinhCo {
    pub fn tat(co_so: CauHinhPhu18) -> Self {
        CauHinhCo { co_so, bat: 0, so_vong: 3, rong: 2.0, k_tran: 0.10 }
    }
    pub fn la_tat(&self) -> bool {
        self.bat == 0
    }
}

impl Default for CauHinhCo {
    /// TẮT, nền = mặc định của app.
    fn default() -> Self {
        Self::tat(MAC_DINH)
    }
}

/// Ứng viên đợt 14: CHỈ khớp cổ (cha → neck), 1 vòng, dải 0,75 r, trần K 0,05 (quét ở `co_ngua_cong`: bản 3 vòng/R 2/K 0,1 hoặc
/// thêm khớp đầu làm lật ở `co_xoay_40` hoặc lệch vai 150°). Mặc định của app vẫn TẮT.
pub const DE_XUAT_CO: CauHinhCo = CauHinhCo { co_so: MAC_DINH, bat: KHOP_CO, so_vong: 1, rong: 0.75, k_tran: 0.05 };

/// Luật khớp cầu chuỗi cổ theo `bat`: mỗi xương VRM của `CO_VRM` có cha → (cha, xương). Thứ tự gốc → ngọn.
pub fn luat_co(khung: &BoKhung, bat: u8) -> Vec<LuatPhu> {
    let mut ra = Vec::new();
    for (k, vrm) in CO_VRM.iter().enumerate() {
        let Some(i) = khung.vrm(vrm).filter(|_| bat >> k & 1 == 1) else { continue };
        if let Some(c) = khung.xuong[i].cha {
            ra.push(LuatPhu { loai: "khop_cau".into(), tren: khung.xuong[c].ten.clone(), duoi: Some(khung.xuong[i].ten.clone()) });
        }
    }
    ra
}

/// Thêm khớp cầu chuỗi cổ vào `nv_phu` (đã có xương phụ nền). Tắt → bản sao y nguyên.
pub fn them_vao(nv_phu: &NhanVat, ch: &CauHinhCo) -> Result<NhanVat, LoiPhu> {
    if ch.la_tat() {
        return Ok(nv_phu.clone());
    }
    let mut cur = nv_phu.clone();
    for l in luat_co(&nv_phu.khung, ch.bat) {
        let (mut moi, ghi) = dung::them_mot_khop(&cur, &l, ch.so_vong, ch.rong, ch.k_tran)?;
        let mut tat_ca = GhiPhu::doc_tu(&cur)?;
        tat_ca.extend(ghi);
        GhiPhu::ghi_vao(&tat_ca, &mut moi);
        cur = moi;
    }
    Ok(cur)
}

/// Cả chuỗi từ nhân vật gốc: `them_theo_18(co_so)` rồi `them_vao`. Tắt → `them_theo_18(co_so)` (= `them_mac_dinh` khi nền mặc định).
pub fn them_theo_co(nv: &NhanVat, ch: &CauHinhCo) -> Result<NhanVat, LoiPhu> {
    them_vao(&them_theo_18(nv, &ch.co_so)?, ch)
}
