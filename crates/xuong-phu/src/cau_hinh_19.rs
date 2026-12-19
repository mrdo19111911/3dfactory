//! Ứng viên DA-5.2 đợt 13 "da quanh xương đòn ở vai 150°" (TUỲ CHỌN, mặc định TẮT): `CauHinhPhu19` = `CauHinhPhu18` +
//! các cờ cho KHỚP ĐAI (luật chung theo cấu trúc khung, không tên xương/model — `cau_hinh_19/dai.rs`):
//! - Tiêu chí cấu trúc: trong một luật khớp cầu (tren = cha trực tiếp của gốc chi, `luat_khop_mac_dinh`), `tren` là
//!   XƯƠNG ĐAI nếu nó CÓ CHA (nối vào thân) và CHỈ CÓ MỘT con lớp Chính (= gốc chi) — tức một đoạn riêng nối thân với
//!   chi. Antonia: `shoulder.L/R` (cha `spine.003`, một con `upper_arm`); háng KHÔNG (cha của đùi là xương hông: gốc
//!   khung, nhiều con). Khớp (cha(đai), đai) = "khớp gốc đai" (ức–đòn).
//! - `rong_dai = Some(x)`: nửa dải gập h = x·r RIÊNG cho khớp cầu có `tren` là đai (vai); khớp cầu khác (háng) giữ
//!   `rong_cau`. (Đợt 13 #17: dải rộng là cần gạt duy nhất đổi được bẹp/cạnh vai 150°, nhưng dải CHUNG làm háng trượt N.)
//! - `vong_dai = Some(n)`: số vòng riêng của khớp cầu ở đai (thử nghiệm; None = `so_vong`).
//! - `goc_dai = true`: thêm xương phụ khớp cầu ở khớp gốc đai (vòng × múi như mọi khớp cầu, cha = thân, `duoi` = đai)
//!   để góc nâng đòn rải dần qua da gốc cổ thay vì gãy giữa trọng số đòn ↔ thân; nửa dải kẹp ≤ ½·dài đai (không chạm
//!   dải khớp vai). Đặt SAU cả chuỗi #18; nếu có cờ #16 thì đo lại bảng K đoạn chi của khớp cầu chi (trọng số múi vai
//!   trong dải gốc đai vừa đổi).
//! Chẩn đoán + số đo: `xuong-do-da/tests/uc_don_cd.rs`, `uc_don_cong.rs`; `SO_SANH_PHU.md` mục cuối.
//! `CauHinhPhu19::tat(co_so)` → `them_theo_19` = `them_theo_18(co_so)` từng bit.

mod dai;

pub use dai::{la_dai, luat_goc_dai, tach_dai, KhopCauDai};

use xuong_kieu::kieu::NhanVat;

use crate::cau_hinh::{noi_theo, them_xoan, CauHinhPhu};
use crate::cau_hinh_18::{do_lai_ban_le_goc, them_theo_18, CauHinhPhu18, DE_XUAT_18};
use crate::kieu::{GhiPhu, LoiPhu, XuongPhu};

/// `co_so` (#18, kèm cờ #16) + dải/số vòng riêng khớp cầu ở đai + xương phụ khớp gốc đai.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CauHinhPhu19 {
    pub co_so: CauHinhPhu18,
    /// Nửa dải gập (bội r) của khớp cầu có `tren` là xương đai; None = như `co_so.co_so.rong_cau`.
    pub rong_dai: Option<f64>,
    /// Số vòng của khớp cầu ở đai; None = như `co_so.co_so.so_vong`.
    pub vong_dai: Option<usize>,
    /// Xương phụ khớp gốc đai (thân ↔ đai).
    pub goc_dai: bool,
}

impl CauHinhPhu19 {
    /// Tắt: đúng `co_so`.
    pub fn tat(co_so: CauHinhPhu18) -> Self {
        CauHinhPhu19 { co_so, rong_dai: None, vong_dai: None, goc_dai: false }
    }
    pub fn la_tat(&self) -> bool {
        self.rong_dai.is_none() && self.vong_dai.is_none() && !self.goc_dai
    }
}

impl Default for CauHinhPhu19 {
    /// MẶC ĐỊNH = TẮT (= `CauHinhPhu18::default()` = `CauHinhPhu::default()`).
    fn default() -> Self {
        Self::tat(CauHinhPhu18::default())
    }
}

/// Ứng viên đợt 13 (đo ở `uc_don_cong.rs`, xem `SO_SANH_PHU.md`): #18 + #16 + dải khớp vai 3,0. Xương phụ gốc đai TẮT
/// (ở mức nhịp đề xuất 13,5° da đòn–ức không lật/xuyên; chỉ có ích khi nhịp đòn ≥ ~25°).
pub const DE_XUAT_19: CauHinhPhu19 = CauHinhPhu19 {
    co_so: CauHinhPhu18 { k_doan_chi: true, ..DE_XUAT_18 },
    rong_dai: Some(3.0),
    vong_dai: None,
    goc_dai: false,
};

/// Cả chuỗi. Tắt → `them_theo_18`. `rong_dai`/`vong_dai` → dựng lại chuỗi #18 với khớp cầu tách đai/khác; `goc_dai`
/// → thêm sau.
pub fn them_theo_19(nv: &NhanVat, ch: &CauHinhPhu19) -> Result<NhanVat, LoiPhu> {
    if ch.la_tat() {
        return them_theo_18(nv, &ch.co_so);
    }
    let c = ch.co_so.co_so;
    let mut xong = if ch.rong_dai.is_none() && ch.vong_dai.is_none() {
        them_theo_18(nv, &ch.co_so)?
    } else {
        let kc = KhopCauDai { c, rong_dai: ch.rong_dai.unwrap_or(c.rong_cau), vong_dai: ch.vong_dai.unwrap_or(c.so_vong) };
        chuoi_dai(nv, &ch.co_so, kc)?
    };
    if ch.goc_dai {
        xong = them_goc_dai(&xong, &c)?;
        if ch.co_so.k_doan_chi {
            xong = do_lai_cau_chi(&xong, c.k_tran)?;
        }
    }
    Ok(xong)
}

/// Chuỗi #18 (xoắn → bản lề → khớp cầu → nới → #16 → trần bản lề theo góc) với khớp cầu ở đai theo `kc`.
fn chuoi_dai(nv: &NhanVat, c18: &CauHinhPhu18, kc: KhopCauDai) -> Result<NhanVat, LoiPhu> {
    let c = c18.co_so;
    let ds: Vec<Box<dyn XuongPhu>> = vec![Box::new(dai::BanLe19(c)), Box::new(kc)];
    let mut xong = noi_theo(&crate::chuoi::them_chuoi(&them_xoan(nv)?, &ds)?, &c)?;
    if c18.k_doan_chi {
        xong = crate::cau_hinh_16::do_lai_cau_doan(&xong, c.k_tran)?;
    }
    if c18.k_tran_cao != c.k_tran {
        xong = do_lai_ban_le_goc(&xong, c18)?;
    }
    Ok(xong)
}

/// Phần dải gốc đai tối đa so với dài xương đai (không chạm dải khớp vai ở đầu kia).
pub const TRAN_DAI_GOC: f64 = 0.5;

/// Thêm xương phụ khớp cầu ở mọi khớp gốc đai (`luat_goc_dai`), nửa dải min(`rong_cau`·r, ½·dài đai); ghi nối thêm.
/// Không có đai → bản sao y nguyên.
pub fn them_goc_dai(nv: &NhanVat, c: &CauHinhPhu) -> Result<NhanVat, LoiPhu> {
    let luat = luat_goc_dai(&nv.khung);
    if luat.is_empty() {
        return Ok(nv.clone());
    }
    let them = |rong: f64| crate::khop_cau::them_khop_cau_voi(nv, &luat, None, c.so_vong, rong, c.k_tran);
    let (mut ra, mut moi) = them(c.rong_cau)?;
    // kẹp dải: rong ≤ TRAN_DAI_GOC · dài đai / r (r đo lúc thêm; lấy min mọi luật để hai bên như nhau)
    let kep = moi.iter().filter(|g| g.ban_kinh > 0.0).filter_map(|g| {
        let i = nv.khung.vi_tri(g.duoi.as_deref()?)?;
        Some(TRAN_DAI_GOC * nv.khung.xuong[i].dai as f64 / g.ban_kinh as f64)
    }).fold(c.rong_cau, f64::min);
    if kep < c.rong_cau {
        (ra, moi) = them(kep)?;
    }
    GhiPhu::them_vao(&moi, &mut ra)?;
    Ok(ra)
}

/// Đo lại bảng K đoạn chi của các khớp cầu CHI (không phải khớp gốc đai) — trọng số múi vai trong dải gốc đai đã đổi.
fn do_lai_cau_chi(nv: &NhanVat, k_tran: f64) -> Result<NhanVat, LoiPhu> {
    let goc: Vec<String> = luat_goc_dai(&nv.khung).into_iter().filter_map(|l| l.duoi).collect();
    let mut ghi = GhiPhu::doc_tu(nv)?;
    let ds: Vec<String> = ghi.iter().filter(|g| g.loai == "khop_cau").filter_map(|g| g.duoi.clone())
        .filter(|d| !goc.contains(d)).collect();
    crate::can::can_bang_voi(nv, &mut ghi, Some(&ds), k_tran, crate::can::CachCan::DoanChi)?;
    let mut ra = nv.clone();
    GhiPhu::ghi_vao(&ghi, &mut ra);
    Ok(ra)
}
