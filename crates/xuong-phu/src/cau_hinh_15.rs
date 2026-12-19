//! Ứng viên DA-5.2 đợt 11 (TUỲ CHỌN, mặc định TẮT): trần K RIÊNG cho bản lề (khuỷu/gối) và cho khớp cầu (vai/háng).
//! Nguyên nhân (đo ở `xuong-do-da/tests/khuyu_vai_cd.rs`): với trần chung 0,10 bảng K của khuỷu BÃO HOÀ ở +0,100 ở mọi
//! hàng φ ≥ 90° (phải phồng thêm nữa mới trả đủ thể tích khi gập 140° nhưng bị kẹp) nên V ô khuỷu 140° chỉ 0,864.
//! Luật chung theo LOẠI khớp (bản lề / khớp cầu), không theo tên xương/model. Ô bảng nào không chạm trần thì K không
//! đổi (nghiệm gần 0 nhất), nên nâng trần chỉ đổi các ô đang bị kẹp.
//! `CauHinhPhu15::tat(co_so)` (trần cả hai = `co_so.k_tran`) → `them_theo_15` = `them_theo(co_so)` từng bit.
//! Thay bởi `cau_hinh_18` (đợt 13): trần bản lề THEO GÓC (hàng φ mà nếp đã chạm hết dải giữ trần thấp) — khuỷu đạt mà
//! cẳng chân ngồi xổm không xuyên thêm.

use xuong_kieu::kieu::{BoKhung, NhanVat, TuThe};

use crate::ban_le::{them_sua_khop_voi, ThamSoVong};
use crate::cau_hinh::{noi_theo, them_theo, them_xoan, CauHinhPhu};
use crate::kieu::{GhiPhu, LoiPhu, LuatPhu, XuongPhu};

/// `co_so` + trần K riêng từng loại khớp.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CauHinhPhu15 {
    pub co_so: CauHinhPhu,
    /// Trần |K| cho bản lề (khuỷu, gối) và cho nới vùng trộn của chúng.
    pub k_tran_ban_le: f64,
    /// Trần |K| cho khớp cầu (vai, háng).
    pub k_tran_cau: f64,
    /// Hình dời (α mỏm ngoài, β đều, γ phía nếp) của bản lề; None = `HINH_DAY` (0, 1, 0). γ < 0 bớt đẩy phía nếp
    /// (nơi da hai đoạn chi ép vào nhau), dồn sang phía ngoài.
    pub hinh_ban_le: Option<[f64; 3]>,
}

impl CauHinhPhu15 {
    /// Tắt: đúng `co_so`.
    pub fn tat(co_so: CauHinhPhu) -> Self {
        CauHinhPhu15 { co_so, k_tran_ban_le: co_so.k_tran, k_tran_cau: co_so.k_tran, hinh_ban_le: None }
    }
    pub fn la_tat(&self) -> bool {
        self.k_tran_ban_le == self.co_so.k_tran && self.k_tran_cau == self.co_so.k_tran
            && self.hinh_ban_le.is_none()
    }
}

impl Default for CauHinhPhu15 {
    /// MẶC ĐỊNH = TẮT (= `CauHinhPhu::default()`).
    fn default() -> Self {
        Self::tat(CauHinhPhu::default())
    }
}

/// Ứng viên đợt 11: #14 + trần bản lề 0,30 (khớp cầu giữ 0,10). Kết quả đo: `SO_SANH_PHU.md` mục "Khuỷu/vai (đợt 11)".
pub const DE_XUAT_15: CauHinhPhu15 =
    CauHinhPhu15 { co_so: CauHinhPhu::DE_XUAT_14, k_tran_ban_le: 0.30, k_tran_cau: 0.10, hinh_ban_le: None };

struct BanLe15(CauHinhPhu15);
struct KhopCau15(CauHinhPhu15);

impl XuongPhu for BanLe15 {
    fn loai(&self) -> &'static str {
        "ban_le"
    }
    fn luat_mac_dinh(&self, khung: &BoKhung) -> Vec<LuatPhu> {
        crate::luat::luat_sua_mac_dinh(khung)
    }
    fn them(&self, nv: &NhanVat, luat: &[LuatPhu]) -> Result<(NhanVat, Vec<GhiPhu>), LoiPhu> {
        let c = &self.0.co_so;
        let ts = ThamSoVong { so_vong: c.so_vong, rong: c.rong_ban_le, k_tran: self.0.k_tran_ban_le,
                              ..ThamSoVong::default() };
        them_sua_khop_voi(nv, luat, None, &ts)
    }
    fn tinh(&self, ghi: &GhiPhu, khung: &BoKhung, tt: &mut TuThe) -> Result<(), LoiPhu> {
        crate::ban_le_tinh::tinh_sua(ghi, khung, tt, false)
    }
}

impl XuongPhu for KhopCau15 {
    fn loai(&self) -> &'static str {
        "khop_cau"
    }
    fn luat_mac_dinh(&self, khung: &BoKhung) -> Vec<LuatPhu> {
        crate::luat::luat_khop_mac_dinh(khung)
    }
    fn them(&self, nv: &NhanVat, luat: &[LuatPhu]) -> Result<(NhanVat, Vec<GhiPhu>), LoiPhu> {
        let c = &self.0.co_so;
        crate::khop_cau::them_khop_cau_voi(nv, luat, None, c.so_vong, c.rong_cau, self.0.k_tran_cau)
    }
    fn tinh(&self, ghi: &GhiPhu, khung: &BoKhung, tt: &mut TuThe) -> Result<(), LoiPhu> {
        crate::khop_cau_tinh::tinh_khop(ghi, khung, tt)
    }
}

/// Cả chuỗi xoắn → bản lề → khớp cầu → (nới) theo `ch`. Tắt → `them_theo(ch.co_so)` (cùng đường mã).
pub fn them_theo_15(nv: &NhanVat, ch: &CauHinhPhu15) -> Result<NhanVat, LoiPhu> {
    if ch.la_tat() {
        return them_theo(nv, &ch.co_so);
    }
    let ds: Vec<Box<dyn XuongPhu>> = vec![Box::new(BanLe15(*ch)), Box::new(KhopCau15(*ch))];
    let mut xong = crate::chuoi::them_chuoi(&them_xoan(nv)?, &ds)?;
    if let Some(h) = ch.hinh_ban_le {
        xong = do_lai_hinh(&xong, h, ch.k_tran_ban_le)?;
    }
    noi_theo(&xong, &CauHinhPhu { k_tran: ch.k_tran_ban_le, ..ch.co_so })
}

/// Gán `hinh` cho mọi ghi bản lề rồi đo LẠI bảng K của chúng (xương phụ đã có; chỉ ghi bản lề đổi).
fn do_lai_hinh(nv: &NhanVat, hinh: [f64; 3], k_tran: f64) -> Result<NhanVat, LoiPhu> {
    let mut ghi = GhiPhu::doc_tu(nv)?;
    let ds: Vec<String> = ghi.iter().filter(|g| g.loai == "ban_le").filter_map(|g| g.duoi.clone()).collect();
    ghi.iter_mut().filter(|g| g.loai == "ban_le").for_each(|g| g.hinh = Some(hinh));
    crate::can::can_bang(nv, &mut ghi, Some(&ds), k_tran)?;
    let mut ra = nv.clone();
    GhiPhu::ghi_vao(&ghi, &mut ra);
    Ok(ra)
}
