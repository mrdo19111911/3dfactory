//! Cấu hình chuỗi xương phụ (DA-2.9, chốt ở DA-5.2): trần kẹp K, dải (`rong_ban_le`, `rong_cau`), số vòng và nới vùng
//! trộn (DA-2.8) gom vào `CauHinhPhu`.
//! - **CƠ SỞ (DA-5.2, người dùng chốt 2026-12-10) = `CauHinhPhu::DE_XUAT_14` = `CauHinhPhu::default()`**: K 0,10 · R 2 ·
//!   V 3 · nới mức 1 (Antonia 206 xương). Nền cổng N v5 (`xuong-do-da/src/nen_o_k6_v5.rs`, golden Python
//!   `nen_antonia_phu14_k6_v5`) đo trên `them_theo(nv, &DE_XUAT_14)`.
//! - **MẶC ĐỊNH CỦA APP/CỔNG từ đợt 13** = `them_mac_dinh(nv)` = #14 + #18 + #16 (`cau_hinh_18::MAC_DINH`): cùng xương
//!   và trọng số với #14, chỉ bảng K khác. Nền cổng N v6 (`nen_o_k6_v6.rs`) đo trên đó.
//! - **`CauHinhPhu::V1`** = các hằng cũ `can::K_TRAN`, `ban_le::{RONG_BAN_LE, RONG_CAU, SO_VONG}`, nới tắt (= Python
//!   `bo_xuong` vòng 1, 174 xương; nền v4). `them_theo(nv, &V1)` trùng từng bit `chuoi::them_chuoi(nv, &ba_loai())`;
//!   `chuoi::them_chuoi` / `mac_dinh()` / `ba_loai()` GIỮ nghĩa V1 (để so đáp án Python vòng 1).
//! Tính xương phụ theo tư thế không phụ thuộc cấu hình (đọc từ ghi) nên mọi cấu hình đều dùng `chuoi::mac_dinh()`.

use xuong_kieu::kieu::{BoKhung, NhanVat, TuThe};

use crate::ban_le::{them_sua_khop_voi, ThamSoVong, RONG_BAN_LE, RONG_CAU, SO_VONG};
use crate::can::K_TRAN;
use crate::kieu::{GhiPhu, LoiPhu, LuatPhu, XuongPhu};
use crate::vung_tron::{noi_tat_ca_tran, CauHinhNoi};
use crate::xoan::Xoan;

/// Tham số dò được của chuỗi xoắn → bản lề → khớp cầu (+ nới vùng trộn). Mọi số là bội bán kính chi hoặc số đếm
/// (không thứ nguyên, dùng chung mọi model).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CauHinhPhu {
    /// Trần |K| của bảng K (bội r), cho cả bản lề, khớp cầu và đo lại sau nới.
    pub k_tran: f64,
    /// Nửa dải gập h = rong · r của bản lề / khớp cầu.
    pub rong_ban_le: f64,
    pub rong_cau: f64,
    /// Số vòng mỗi khớp (bản lề và khớp cầu).
    pub so_vong: usize,
    /// Nới vùng trộn (DA-2.8); mặc định (#14) bật mức 1, V1 tắt.
    pub noi: CauHinhNoi,
}

impl Default for CauHinhPhu {
    /// Mặc định = `DE_XUAT_14` (DA-5.2).
    fn default() -> Self {
        CauHinhPhu::DE_XUAT_14
    }
}

impl CauHinhPhu {
    /// Cấu hình vòng 1 (= Python `bo_xuong` đã chốt; nền cổng N v4 dựa trên đó): K 0,15 · R 2,0 · V 3 · nới tắt.
    /// Giữ để tái lập số cũ khi mặc định đổi (DA-5.2).
    pub const V1: CauHinhPhu = CauHinhPhu { k_tran: K_TRAN, rong_ban_le: RONG_BAN_LE, rong_cau: RONG_CAU,
                                            so_vong: SO_VONG, noi: CauHinhNoi { dai: 0.0, vanh: 0.0 } };
    /// Cấu hình #14 của DA-2.9 (đạt cả 3 dáng): K 0,10 · R 2,0 · V 3 · nới vùng trộn mức 1 (`CauHinhNoi::tu_he_so(1.0)`).
    pub const DE_XUAT_14: CauHinhPhu = CauHinhPhu { k_tran: 0.10, rong_ban_le: 2.0, rong_cau: 2.0, so_vong: 3,
                                                    noi: CauHinhNoi { dai: 1.0, vanh: 1.0 } };

    fn vong_ban_le(&self) -> ThamSoVong {
        ThamSoVong { so_vong: self.so_vong, rong: self.rong_ban_le, k_tran: self.k_tran, ..ThamSoVong::default() }
    }
}

/// Bản lề theo cấu hình (không cắt k — chuỗi mặc định không cắt).
struct BanLeCH(CauHinhPhu);
/// Khớp cầu theo cấu hình.
struct KhopCauCH(CauHinhPhu);

impl XuongPhu for BanLeCH {
    fn loai(&self) -> &'static str {
        "ban_le"
    }
    fn luat_mac_dinh(&self, khung: &BoKhung) -> Vec<LuatPhu> {
        crate::luat::luat_sua_mac_dinh(khung)
    }
    fn them(&self, nv: &NhanVat, luat: &[LuatPhu]) -> Result<(NhanVat, Vec<GhiPhu>), LoiPhu> {
        them_sua_khop_voi(nv, luat, None, &self.0.vong_ban_le())
    }
    fn tinh(&self, ghi: &GhiPhu, khung: &BoKhung, tt: &mut TuThe) -> Result<(), LoiPhu> {
        crate::ban_le_tinh::tinh_sua(ghi, khung, tt, false)
    }
}

impl XuongPhu for KhopCauCH {
    fn loai(&self) -> &'static str {
        "khop_cau"
    }
    fn luat_mac_dinh(&self, khung: &BoKhung) -> Vec<LuatPhu> {
        crate::luat::luat_khop_mac_dinh(khung)
    }
    fn them(&self, nv: &NhanVat, luat: &[LuatPhu]) -> Result<(NhanVat, Vec<GhiPhu>), LoiPhu> {
        let c = &self.0;
        crate::khop_cau::them_khop_cau_voi(nv, luat, None, c.so_vong, c.rong_cau, c.k_tran)
    }
    fn tinh(&self, ghi: &GhiPhu, khung: &BoKhung, tt: &mut TuThe) -> Result<(), LoiPhu> {
        crate::khop_cau_tinh::tinh_khop(ghi, khung, tt)
    }
}

/// Phần KHÔNG đổi theo cấu hình: chỉ xương xoắn (dựng một lần rồi dùng cho mọi cấu hình qua `them_sau_xoan`).
pub fn them_xoan(nv: &NhanVat) -> Result<NhanVat, LoiPhu> {
    crate::chuoi::them_chuoi(nv, &[Box::new(Xoan::default()) as Box<dyn XuongPhu>])
}

/// Bản lề → khớp cầu theo `ch` trên nhân vật ĐÃ có xương xoắn (`them_xoan`); chưa nới.
pub fn them_sau_xoan(nv_xoan: &NhanVat, ch: &CauHinhPhu) -> Result<NhanVat, LoiPhu> {
    let ds: Vec<Box<dyn XuongPhu>> = vec![Box::new(BanLeCH(*ch)), Box::new(KhopCauCH(*ch))];
    crate::chuoi::them_chuoi(nv_xoan, &ds)
}

/// Nới vùng trộn theo `ch.noi` (tắt → bản sao y nguyên), trần K `ch.k_tran`.
pub fn noi_theo(nv_phu: &NhanVat, ch: &CauHinhPhu) -> Result<NhanVat, LoiPhu> {
    if ch.noi.tat() {
        return Ok(nv_phu.clone());
    }
    noi_tat_ca_tran(nv_phu, &ch.noi, ch.k_tran)
}

/// Cả chuỗi theo `ch`: xoắn → bản lề → khớp cầu → (nới). `V1` = `them_chuoi(nv, &ba_loai())` từng bit.
pub fn them_theo(nv: &NhanVat, ch: &CauHinhPhu) -> Result<NhanVat, LoiPhu> {
    noi_theo(&them_sau_xoan(&them_xoan(nv)?, ch)?, ch)
}

/// Xương phụ MẶC ĐỊNH của app và cổng (đợt 13, đổi cổng da) = `cau_hinh_18::them_theo_18(nv, &cau_hinh_18::MAC_DINH)`:
/// #14 (`CauHinhPhu::default()`) rồi đo lại bảng K khớp cầu theo đoạn chi (#16) và bảng K bản lề với trần theo góc (#18).
/// Xương phụ và trọng số = #14 từng bit (chỉ bảng K trong ghi chú đổi). Ngón tắt, cân lặp tắt. Đường #14 cũ:
/// `them_theo(nv, &CauHinhPhu::DE_XUAT_14)` (nền cổng N v5 đo trên đó).
pub fn them_mac_dinh(nv: &NhanVat) -> Result<NhanVat, LoiPhu> {
    crate::cau_hinh_18::them_theo_18(nv, &crate::cau_hinh_18::MAC_DINH)
}

/// TUỲ CHỌN cân bằng lặp trên tư thế khó (`can_lap`, thử nghiệm sau DA-5.1): `them_theo` rồi cân lại bảng K ở góc
/// gập lớn theo `lap`. `CauHinhLap::default()` TẮT → đúng `them_theo(nv, ch)` từng bit.
pub fn them_theo_lap(nv: &NhanVat, ch: &CauHinhPhu, lap: &crate::can_lap::CauHinhLap) -> Result<NhanVat, LoiPhu> {
    crate::can_lap::can_lap_nv(&them_theo(nv, ch)?, lap, ch.k_tran)
}
