//! Xương sửa ĐỐT NGÓN (DA-2.10) — TUỲ CHỌN, mặc định TẮT (Python `bo_xuong` không có; nền cổng N dựa trên bản
//! không có ngón). Tắt thì `Ngon::default()` / `them_vao(.., &CauHinhNgon::default())` trả y nguyên nhân vật.
//!
//! Luật chung (hình học khớp, không tên xương, không số riêng theo model):
//! 1. Nhận diện khớp ngón theo cấu trúc cây xương + độ dài (`nhan::khop_ngon_voi`): mỗi đốt = một bản lề (cha, đốt).
//! 2. Mỗi khớp là bản lề NHỎ, dùng lại đúng luật vòng × múi của khuỷu/gối (`ban_le::them_sua_khop_voi` →
//!    `them_vong` + bảng K đo trên da `can::can_bang`), khác ở hình học (vòng 2):
//!    - dải xoay ĐỦ HAI PHÍA quanh khớp (`chi_duoi = false`): vòng 1 chỉ nới đỉnh đã dính đốt dưới nên phép gập dồn
//!      vào vùng trộn LBS sẵn có (hẹp), bảng K đẩy da trên dải hẹp → giãn>2 nắm tay 123 → 373;
//!    - nửa dải THEO TỈ LỆ ĐỐT h = min(`rong`·r, `tran_dai` × đốt ngắn hơn), 0,6: rộng hơn nửa đốt một chút, dải hai
//!      khớp kề chồng nhẹ ở giữa đốt (0,5 → hở; 0,7–0,8 → giãn lại tăng);
//!    - mặc định BỎ khớp gốc (bàn → đốt 1, `goc = false`): "trên" là cả lòng bàn dùng chung 5 ngón; thêm vào làm
//!      da một đỉnh vượt 6 xương (cổng trượt cắt k toàn cục) và lật/giãn/lồi ở gốc ngón tăng mạnh.
//!    - Tuỳ chọn thử, mặc định không dùng, gom ở `ngon/thu.rs`: hình đẩy `hinh`, vành `vanh` (`vung_tron`), trần giãn
//!      cạnh `gian_k`; khớp gốc `goc`, dải một phía `chi_duoi`, phần họ `phan_ho` (`ngon/ho.rs`), cấu hình `VONG_1`.
//! 3. Tính / nướng: như bản lề (`ban_le_tinh::tinh_sua`).
//!
//! Vòng 3 (đo trên phụ mặc định #14, `ngon_cong::mac_dinh_14` / `chan_doan_lat_14`): nắm tay P 17/30 như V1, KHÔNG
//! cấu hình nào đã thử vượt 17. 12/13 ô thiếu có tam giác lật ở KẼ — da dính xương của HAI chuỗi (kẽ nhẫn–út dính
//! f_ring.01 + f_pinky.01; kẽ cái–trỏ dính bàn + thumb.02 bỏ qua thumb.01), trượt giữa hai phép xoay khác tâm; vòng ×
//! múi chỉ chia lại trong MỘT chuỗi (trên → dưới) nên không gỡ được; ô còn lại (pinky.02.R) lật ở nếp khớp gốc út
//! (khớp gốc bị bỏ). Tuỳ chọn thử `phan_ho` (`ngon/ho.rs`) — tệ hơn. Chi tiết: `SO_SANH_PHU.md` mục "Ngón".
//!
//! Vòng 5 (`GOC_GON`, `ngon/goc.rs` + `ngon/gioi_han.rs`): khớp gốc gọn 2 xương/khớp, mỗi đỉnh ≤ 1 xương mới mỗi
//! khớp gốc, trần 6 xương/đỉnh ngay khi gán (dồn trọng số sang xương còn trong hàng khi có; phần không dồn được mất ≤ ~0,10 rồi chuẩn hoá lại) → cắt k = 6 của cổng không phải bỏ gì thêm.
//! Thiếu 13 → 10 nhưng lật kẽ cái–trỏ tăng; chưa thay `KHUYEN_DUNG`.
//!
//! Vòng 6 (`GOC_KE`, `ngon/ke.rs` + `ngon/ke_gan.rs`): XƯƠNG KẼ — da dính hai chuỗi kề chuyển một phần sang một xương
//! con của bàn quay theo phép cứng TRỘN (slerp) của biến đổi tích luỹ hai chuỗi; ghi kẽ = ghi "ngon" có khoá
//! `ke::KHOA_KE` trong `bo_sung` (ghi không có khoá đi đường cũ, trùng từng bit). CHƯA ĐẠT: #14 thiếu vẫn 10, lật kẽ
//! chỉ dời giữa phía cái và phía trỏ (Σ lật 226 → 251); xem `SO_SANH_PHU.md` "Vòng 6".
//!
//! Đợt 13 (`CauHinhNgon2::GOC_KE2`, `ngon/ke2*.rs`, mặc định TẮT): sau khi gán xương ngón, tỉ lệ hai chuỗi ngón kề ở
//! da trộn đặt lại theo DỐC dọc đoạn nối hai gốc (chỉ đổi da, không thêm xương) — lật "chỉ 4 ngón" 7/9 → 0/1, nhưng
//! V gốc nhẫn tệ hơn > 5 % nên CHƯA thay mặc định.
//! Dùng `them_vao2`; `CauHinhNgon` giữ nguyên trường (test cũ dựng đủ trường). Số đo: `xuong-do-da/tests/ngon4_cong.rs`.
//!
//! Chi phí (Antonia, `KHUYEN_DUNG`): 20 khớp × 3 vòng × 4 múi = +240 xương (174 → 414); dựng ≈ 0,2 s; tính phụ
//! 0,045 → 0,115 ms/khung. Số đo cổng: `xuong-do-da/tests/ngon_cong.rs`.

pub mod gian_k;
mod gioi_han;
mod goc;
pub mod goc4;
mod ho;
pub mod ke;
pub mod ke2;
mod ke2_doc;
mod ke2_thu;
pub mod ke3;
mod ke_gan;
pub mod ke_gia;
mod nhan;
mod thu;

pub use ke_gan::them_ke_vao;
pub use nhan::{chuoi_ngon, khop_ngon, khop_ngon_voi};

use xuong_kieu::kieu::{BoKhung, NhanVat, TuThe};

use crate::ban_le::{them_sua_khop_voi, ThamSoVong};
use crate::kieu::{GhiPhu, LoiPhu, LuatPhu, XuongPhu};

/// Cấu hình xương sửa đốt ngón. `so_vong` = 0 → TẮT (mặc định).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CauHinhNgon {
    pub so_vong: usize,
    /// Nửa dải h = rong · r (r = bán kính ngón đo trên da).
    pub rong: f64,
    /// h ≤ tran_dai × đốt ngắn hơn của khớp.
    pub tran_dai: f64,
    /// Trần |K| của bảng K (bội r) — độ đẩy da bù thể tích.
    pub k_tran: f64,
    // ---- Tuỳ chọn thử (mặc định không dùng; áp ở `ngon/thu.rs`) ----
    /// Có thêm khớp GỐC ngón (bàn → đốt 1) không; false = chỉ khớp giữa hai đốt.
    pub goc: bool,
    /// Dải chỉ nới theo mức đỉnh đã dính đốt dưới (`ThamSoVong::chi_phia_duoi`); false = dải đủ hai phía.
    pub chi_duoi: bool,
    /// Vành trộn (`vung_tron`, chỉ cho khớp ngón) rộng `vanh`·r ngoài dải, kẹp ≤ `vung_tron::TRAN_DAI` × đốt; 0 = không.
    pub vanh: f64,
    /// Hình đẩy (α mỏm, β đều, γ phía nếp) của múi (`ban_le_tinh::HINH_DAY`); None = mặc định của bản lề.
    pub hinh: Option<[f64; 3]>,
    /// Trần giãn cạnh cho phần đẩy K (`gian_k::gioi_han_k`); 0 = không giới hạn.
    pub gian_k: f64,
    /// Mức gập e nhân phần họ của đỉnh (`ngon/ho.rs`); false = như bản lề.
    pub phan_ho: bool,
    // ---- Vòng 5 (`ngon/goc.rs`, `ngon/gioi_han.rs`) ----
    /// Khớp gốc (khi `goc`) GỌN: 1 vòng × 2 múi lòng/lưng, phần hai bên trả về trên/dưới.
    pub goc_gon: bool,
    /// Trần số xương mỗi đỉnh áp ngay khi gán (chỉ hàng có xương ngón mới; dồn múi bỏ sang múi cùng vòng / trên /
    /// dưới); 0 = không giới hạn. Chỉ dùng cùng `goc_gon`.
    pub k_dinh: usize,
    /// Trần |K| riêng của khớp gốc gọn (bội r); < 0 = dùng `k_tran`.
    pub goc_k: f64,
    /// Khớp gốc gọn: dải nới cả đỉnh chưa dính đốt 1 theo phần này (0 = chỉ đỉnh đã dính, 1 = đủ hai phía).
    pub goc_hai_phia: f64,
    /// Khớp gốc gọn: phần vòng bỏ ở da KẼ = `goc_ke` × (trọng số chuỗi khác / (chuỗi khác + đốt 1)); 0 = không bỏ.
    pub goc_ke: f64,
    // ---- Vòng 6 (`ngon/ke.rs`, `ngon/ke_gan.rs`) ----
    /// Số xương KẼ mỗi bàn (cặp chuỗi kề có khối da chung lớn nhất trước); 0 = TẮT.
    pub ke: usize,
    /// Phần da chung chuyển sang kẽ: m = `ke_tron` · min(phần chuỗi A, phần chuỗi B) mỗi bên; 1 = bên nhỏ rời hẳn.
    pub ke_tron: f64,
    /// Số xương (nút t) mỗi kẽ; ≤ 1 = một xương ở t = ½.
    pub ke_nut: usize,
}

impl CauHinhNgon {
    /// Cấu hình khuyên dùng (bật, vòng 2): dải đủ hai phía, nửa dải theo tỉ lệ đốt h = min(3r, 0,6 × đốt ngắn hơn).
    pub const KHUYEN_DUNG: CauHinhNgon = CauHinhNgon { so_vong: 3, rong: 3.0, tran_dai: 0.6, chi_duoi: false,
                                                       ..CauHinhNgon::VONG_1 };
    /// Cấu hình vòng 5 (ỨNG VIÊN, chưa thay `KHUYEN_DUNG`): như `KHUYEN_DUNG` + khớp gốc GỌN (1 vòng × 2 múi lòng/lưng,
    /// dải nới ½ phía lòng bàn, K ≤ 0,15) + trần 6 xương/đỉnh khi gán. #14: thiếu P nắm tay 13 → 10, `cat_k_w_max`
    /// không trượt; nhưng Σ lật nắm tay 166 → 226, lồi max 3,2 → 4,9 mm, N 43 → 39/67 (xem `SO_SANH_PHU.md` "Ngón").
    pub const GOC_GON: CauHinhNgon = CauHinhNgon { goc: true, goc_gon: true, k_dinh: 6, goc_k: 0.15, goc_hai_phia: 0.5,
                                                   ..CauHinhNgon::KHUYEN_DUNG };
    /// Cấu hình vòng 6 (ỨNG VIÊN, CHƯA ĐẠT): `GOC_GON` + 1 xương kẽ mỗi bàn (cặp kề góc lớn nhất = cái–trỏ), phần chung
    /// chuyển hẳn. #14: thiếu P nắm tay 10 (= `GOC_GON`), Σ lật 226 → 251 (xem `SO_SANH_PHU.md` "Vòng 6").
    pub const GOC_KE: CauHinhNgon = CauHinhNgon { ke: 1, ke_tron: 1.0, ke_nut: 1, ..CauHinhNgon::GOC_GON };
    /// Cấu hình vòng 1 (giữ để so): dải chỉ phía dưới, h = min(2r, 0,5 × đốt ngắn hơn).
    pub const VONG_1: CauHinhNgon = CauHinhNgon { so_vong: 3, rong: 2.0, tran_dai: 0.5, k_tran: crate::can::K_TRAN,
                                                  goc: false, chi_duoi: true, vanh: 0.0, hinh: None, gian_k: 0.0,
                                                  phan_ho: false, goc_gon: false, k_dinh: 0,
                                                  goc_k: -1.0, goc_hai_phia: 0.0, goc_ke: 0.0, ke: 0,
                                                  ke_tron: 0.0, ke_nut: 0 };

    pub fn tat(&self) -> bool {
        self.so_vong == 0
    }

    /// Tham số luật vòng × múi tương ứng.
    pub fn tham_so(&self) -> ThamSoVong {
        ThamSoVong { loai: "ngon", so_vong: self.so_vong, rong: self.rong, tran_dai: self.tran_dai,
                     chi_phia_duoi: self.chi_duoi, k_tran: self.k_tran }
    }
}

/// Loại xương sửa đốt ngón; `Default` = TẮT (`them` không thêm gì).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ngon {
    pub k_toi_da: Option<usize>,
    pub cau_hinh: CauHinhNgon,
}

impl Ngon {
    /// Bật với `CauHinhNgon::KHUYEN_DUNG`.
    pub fn bat() -> Self {
        Ngon { k_toi_da: None, cau_hinh: CauHinhNgon::KHUYEN_DUNG }
    }
}

/// Thêm xương sửa cho các khớp ngón trong `ds` theo `ch`. Tắt → bản sao + không ghi.
pub fn them_ngon(nv: &NhanVat, ds: &[LuatPhu], k_toi_da: Option<usize>, ch: &CauHinhNgon)
                 -> Result<(NhanVat, Vec<GhiPhu>), LoiPhu> {
    if ch.tat() || ds.is_empty() {
        return Ok((nv.clone(), Vec::new()));
    }
    let (ra, moi) = if ch.phan_ho { ho::them_phan_ho(nv, ds, k_toi_da, &ch.tham_so())? }
                    else if ch.goc_gon { them_goc_gon(nv, ds, k_toi_da, ch)? }
                    else { them_sua_khop_voi(nv, ds, k_toi_da, &ch.tham_so())? };
    let (ra, mut moi) = thu::ap_tuy_chon(ra, moi, ch)?;
    if ch.ke == 0 {
        return Ok((ra, moi));
    }
    let mut ghi = GhiPhu::doc_tu(nv)?;
    ghi.extend(moi.iter().cloned());
    let k_max = if ch.k_dinh > 0 { ch.k_dinh } else { usize::MAX };
    let (ra, moi_ke) = ke_gan::them_ke(&ra, &ghi, [ch.ke, ch.ke_nut], ch.ke_tron, k_max)?;
    moi.extend(moi_ke);
    Ok((ra, moi))
}

/// Khớp giữa hai đốt như bản lề (`them_sua_khop_voi`), rồi khớp gốc gọn (`goc::them_goc`) + trần `k_dinh` xương/đỉnh.
fn them_goc_gon(nv: &NhanVat, ds: &[LuatPhu], k_toi_da: Option<usize>, ch: &CauHinhNgon)
                -> Result<(NhanVat, Vec<GhiPhu>), LoiPhu> {
    let (goc, giua): (Vec<LuatPhu>, Vec<LuatPhu>) = ds.iter().cloned().partition(|l| goc::la_goc(&nv.khung, l));
    let (mut tam, mut moi) = them_sua_khop_voi(nv, &giua, k_toi_da, &ch.tham_so())?;
    let ghi_chu = tam.ghi_chu.clone();
    let mut ghi = GhiPhu::doc_tu(nv)?;
    ghi.extend(moi.iter().cloned());
    GhiPhu::ghi_vao(&ghi, &mut tam);
    let ts_goc = ThamSoVong { k_tran: if ch.goc_k >= 0.0 { ch.goc_k } else { ch.k_tran }, ..ch.tham_so() };
    let (mut ra, moi_goc) = goc::them_goc(&tam, &goc, &ts_goc, [ch.goc_hai_phia, ch.goc_ke, ch.k_dinh as f64], nv.khung.so_xuong())?;
    ra.ghi_chu = ghi_chu;
    moi.extend(moi_goc);
    Ok((ra, moi))
}

/// Thêm xương sửa đốt ngón vào nhân vật (thường ĐÃ có xương phụ từ `chuoi::them_chuoi`), luật = `khop_ngon_voi`;
/// ghi mới nối vào `ghi_chu`. Tắt hoặc không nhận ra ngón → bản sao y nguyên. Thêm lần hai → `DaCoXuongPhu`.
pub fn them_vao(nv: &NhanVat, ch: &CauHinhNgon) -> Result<NhanVat, LoiPhu> {
    let luat = khop_ngon_voi(&nv.khung, ch.goc);
    if ch.tat() || luat.is_empty() {
        return Ok(nv.clone());
    }
    let (mut ra, moi) = them_ngon(nv, &luat, None, ch)?;
    let mut ghi = GhiPhu::doc_tu(nv)?;
    ghi.extend(moi);
    GhiPhu::ghi_vao(&ghi, &mut ra);
    Ok(ra)
}

impl XuongPhu for Ngon {
    fn loai(&self) -> &'static str {
        "ngon"
    }
    fn luat_mac_dinh(&self, khung: &BoKhung) -> Vec<LuatPhu> {
        khop_ngon_voi(khung, self.cau_hinh.goc)
    }
    fn them(&self, nv: &NhanVat, luat: &[LuatPhu]) -> Result<(NhanVat, Vec<GhiPhu>), LoiPhu> {
        them_ngon(nv, luat, self.k_toi_da, &self.cau_hinh)
    }
    fn tinh(&self, ghi: &GhiPhu, khung: &BoKhung, tt: &mut TuThe) -> Result<(), LoiPhu> {
        if ke::la_ke(ghi) {
            return ke::tinh_ke(ghi, khung, tt);
        }
        crate::ban_le_tinh::tinh_sua(ghi, khung, tt, false)
    }
}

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
