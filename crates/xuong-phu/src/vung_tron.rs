//! Nới vùng trộn của múi (DA-2.8, đề xuất `bo_xuong/_thu/SOI_DA.md` mục 1) — TUỲ CHỌN, mặc định TẮT (Python
//! `bo_xuong` không có bước này; nền cổng N dựa trên bản không nới).
//!
//! Luật chung (hình học khớp, không tên xương, không số riêng theo model), cho mỗi khớp BẢN LỀ đã ghi, r = bán kính
//! chi đo trên da, h = nửa dải vòng × múi (`rong`), mọi nửa dải kẹp ≤ `TRAN_DAI` × xương ngắn hơn của khớp:
//! 1. Dải xoay (`gap`): h → h₁ = h + `dai`·r — chia lại vòng × múi bằng chính `ban_le::them_vong`.
//! 2. Vành đẩy (`vanh`): thêm vành f = 0 và f = 1 (4 múi mỗi vành) nhận phần trọng số của họ trên/dưới: đủ trong
//!    |x| ≤ h₁, giảm cos² tới 0 ở h₂ = h₁ + `vanh`·r. Phép xoay không đổi; vùng bị đẩy theo bảng K rộng ra nên cùng
//!    trần K bù được nhiều thể tích hơn, độ lồi (≈ K·r) không tăng.
//! 3. Đo lại bảng K (`can::can_bang`) cho các khớp đã nới.
//!
//! Khớp cầu không nới (phía trên là cả thân, chia tranh nhau ở đáy chậu — `khop_cau.rs`).
//! Chi phí: O(số ô trọng số) mỗi khớp + một lần đo bảng K mỗi khớp nới.

mod gap;
mod vanh;

pub use vanh::phan_vanh;

use xuong_kieu::kieu::{BoKhung, LopXuong, NhanVat};

use crate::ban_le::ten_sua;
use crate::kieu::{GhiPhu, LoiPhu};
use crate::trong_so::{self as ts, SO_MUI};

/// Hệ số nới khuyên dùng (bội bán kính chi) cho `noi_tat_ca`. 0 = tắt.
pub const HE_SO_NOI: f32 = 1.0;
/// Nửa dải nới không vượt phần này của độ dài xương ngắn hơn (trên/dưới) của khớp.
pub const TRAN_DAI: f64 = 0.5;
/// Khoá `bo_sung` ghi "h₁,h₂" (m) — cũng là dấu "đã nới" (nới lại → lỗi `DaCoXuongPhu`).
pub const KHOA_NOI: &str = "noi_vung";

/// Cấu hình nới (bội r, mỗi phía): `dai` = nới dải xoay, `vanh` = bề rộng vành đẩy ngoài dải. Cả hai 0 = tắt.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CauHinhNoi {
    pub dai: f64,
    pub vanh: f64,
}

impl CauHinhNoi {
    /// Cấu hình một tham số của `noi_tat_ca` (≤ 0 → tắt).
    pub fn tu_he_so(he_so: f32) -> Self {
        let h = (he_so as f64).max(0.0);
        CauHinhNoi { dai: h, vanh: h }
    }
    pub fn tat(&self) -> bool {
        self.dai <= 0.0 && self.vanh <= 0.0
    }
}

/// Ghi có được nới không: luật bản lề (khuỷu/gối, đốt ngón).
pub fn duoc_noi(g: &GhiPhu) -> bool {
    matches!(g.loai.as_str(), "ban_le" | "ngon")
}

/// Giá trị mặt nạ `Khop::phia`.
const PHIA_KHAC: u8 = 0;
const PHIA_TREN: u8 = 1;
const PHIA_DUOI: u8 = 2;

/// Dữ liệu một khớp bản lề đã ghi: xương trên/dưới, họ (xương + xoắn con), cột múi đầu tiên, phần f từng múi,
/// nửa dải cũ, bán kính chi, trần nửa dải.
pub(crate) struct Khop {
    pub it: usize,
    pub idu: usize,
    pub ho_t: Vec<u32>,
    pub ho_d: Vec<u32>,
    pub dau: usize,
    pub phan: Vec<f64>,
    pub h0: f64,
    pub r: f64,
    pub tran: f64,
}

impl Khop {
    fn moi(kh: &BoKhung, g: &GhiPhu) -> Result<Self, LoiPhu> {
        let tim = |t: &str| kh.vi_tri(t).ok_or_else(|| LoiPhu::KhongCoXuong(t.into()));
        let it = tim(&g.tren)?;
        let idu = tim(g.duoi.as_deref().ok_or_else(|| LoiPhu::GhiHong(format!("ghi '{}' thiếu duoi", g.tren)))?)?;
        let dau = tim(g.ten.first().ok_or_else(|| LoiPhu::GhiHong(format!("ghi '{}' không có múi", g.tren)))?)?;
        if !g.ten.len().is_multiple_of(SO_MUI) || g.he_so.len() != g.ten.len()
            || g.ten.iter().enumerate().any(|(i, t)| kh.vi_tri(t) != Some(dau + i)) {
            return Err(LoiPhu::GhiHong(format!("{}: múi phải liền nhau, bội {SO_MUI}, đủ he_so", g.tren)));
        }
        let ho = |i: usize| -> Vec<u32> {
            std::iter::once(i).chain(ts::xuong_phu_con(kh, i, LopXuong::Xoan)).map(|j| j as u32).collect()
        };
        Ok(Khop { it, idu, ho_t: ho(it), ho_d: ho(idu), dau, phan: g.he_so.iter().map(|&f| f as f64).collect(),
                  h0: g.rong as f64, r: g.ban_kinh as f64,
                  tran: TRAN_DAI * kh.xuong[it].dai.min(kh.xuong[idu].dai) as f64 })
    }

    /// Mặt nạ phía theo cột xương (dùng chung cho `gap` và `vanh`): `PHIA_KHAC`, `PHIA_TREN` (họ trên), `PHIA_DUOI`
    /// (họ dưới — ghi sau nên thắng nếu một cột thuộc cả hai họ).
    fn phia(&self, so_xuong: usize) -> Vec<u8> {
        let mut m = vec![PHIA_KHAC; so_xuong];
        self.ho_t.iter().for_each(|&c| m[c as usize] = PHIA_TREN);
        self.ho_d.iter().for_each(|&c| m[c as usize] = PHIA_DUOI);
        m
    }

    /// (h₁ dải xoay, h₂ mép vành) theo `ch`, kẹp ≤ trần, không nhỏ hơn h cũ.
    fn nua_dai(&self, ch: &CauHinhNoi) -> (f64, f64) {
        let h1 = (self.h0 + ch.dai.max(0.0) * self.r).min(self.tran).max(self.h0);
        (h1, (h1 + ch.vanh.max(0.0) * self.r).min(self.tran).max(h1))
    }
}

/// (h₁, h₂) của khớp ghi `g` trên khung `kh` theo `ch` (để kiểm/hiển thị).
pub fn nua_dai(kh: &BoKhung, g: &GhiPhu, ch: &CauHinhNoi) -> Result<(f64, f64), LoiPhu> {
    Ok(Khop::moi(kh, g)?.nua_dai(ch))
}

/// `noi_tat_ca_voi` với `CauHinhNoi::tu_he_so(he_so)`.
pub fn noi_tat_ca(nv: &NhanVat, he_so: f32) -> Result<NhanVat, LoiPhu> {
    noi_tat_ca_voi(nv, &CauHinhNoi::tu_he_so(he_so))
}

/// Nới mọi khớp bản lề đã ghi trong `nv.ghi_chu`. Tắt hoặc không có khớp bản lề → bản sao y nguyên. Trả nhân vật
/// mới: da chia lại; nếu có vành: +8 xương sửa mỗi khớp (nối cuối khung), ghi thêm 8 múi (`he_so` 0 ×4, 1 ×4);
/// `rong` = h₁, `bo_sung[KHOA_NOI]`, `bang_k` đo lại.
pub fn noi_tat_ca_voi(nv: &NhanVat, ch: &CauHinhNoi) -> Result<NhanVat, LoiPhu> {
    noi_tat_ca_tran(nv, ch, crate::can::K_TRAN)
}

/// `noi_tat_ca_voi` với trần K `k_tran` khi đo lại bảng K (điểm móc dò hệ số DA-2.9; `K_TRAN` = trùng từng bit).
pub fn noi_tat_ca_tran(nv: &NhanVat, ch: &CauHinhNoi, k_tran: f64) -> Result<NhanVat, LoiPhu> {
    let mut ghi = GhiPhu::doc_tu(nv)?;
    if ch.tat() || !ghi.iter().any(duoc_noi) {
        return Ok(nv.clone());
    }
    let kh = &nv.khung;
    let mut bb = ts::da_bo_ba(nv.da.as_ref().ok_or(LoiPhu::ThieuDa)?);
    let (mut ten, mut cha, mut nghi, mut dai, mut doi) = (vec![], vec![], vec![], vec![], vec![]);
    for g in ghi.iter_mut().filter(|g| duoc_noi(g)) {
        let duoi = g.duoi.clone().unwrap_or_default();
        if g.bo_sung.contains_key(KHOA_NOI) {
            return Err(LoiPhu::DaCoXuongPhu(duoi));
        }
        let k = Khop::moi(kh, g)?;
        let (h1, h2) = k.nua_dai(ch);
        if h1 > k.h0 {
            bb = gap::noi_dai(nv, &bb, &k, h1);
        }
        if ch.vanh > 0.0 {
            let ten_moi: Vec<String> = ten_sua(&duoi, g.ten.len() + 2 * SO_MUI).split_off(g.ten.len());
            if let Some(t) = ten_moi.iter().find(|t| kh.vi_tri(t).is_some()) {
                return Err(LoiPhu::DaCoXuongPhu(t.clone()));
            }
            let (moi, ng) = vanh::them_vanh(nv, &bb, &k, h1, h2, kh.so_xuong() + ten.len());
            bb = moi;
            g.ten.extend(ten_moi.iter().cloned());
            g.he_so.extend([0.0; SO_MUI].into_iter().chain([1.0; SO_MUI]));
            ten.extend(ten_moi);
            cha.extend(std::iter::repeat_n(k.it, 2 * SO_MUI));
            dai.extend(std::iter::repeat_n(g.ban_kinh, 2 * SO_MUI));
            nghi.extend(ng);
        }
        g.rong = h1 as f32;
        g.bo_sung.insert(KHOA_NOI.into(), format!("{},{}", h1 as f32, h2 as f32));
        doi.push(duoi);
    }
    let khung = ts::noi_xuong(kh, &ten, &cha, &nghi, &dai, LopXuong::Sua)?;
    let mut ra = NhanVat { khung, da: Some(ts::bo_ba_thanh_da(&bb, nv.dinh.len(), None)), ..nv.clone() };
    crate::can::can_bang(&ra, &mut ghi, Some(&doi), k_tran)?;
    GhiPhu::ghi_vao(&ghi, &mut ra);
    Ok(ra)
}
