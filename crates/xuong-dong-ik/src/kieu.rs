//! Cửa vào DUY NHẤT của `xuong-dong-ik`: `use xuong_dong_ik::kieu::*;` (gồm cả `xuong_dong::kieu::*`).
//! Mọi số f64; hệ glTF (mét, y lên, mặt +z, sàn y = 0).

pub use xuong_dong::kieu::*;

/// Tham số quỹ đạo bước (mặc định = mặc định của `quy_dao_buoc` Python; góc tính bằng ĐỘ như Python).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSoBuoc {
    pub ti_le_cham: f64,
    pub truoc: f64,
    pub phang: f64,
    pub dap_got: f64,
    pub nhac: f64,
    pub goc_nhon: f64,
    pub goc_ngua: f64,
    pub tha_ngon: f64,
}

impl Default for ThamSoBuoc {
    fn default() -> Self {
        ThamSoBuoc {
            ti_le_cham: 0.53,
            truoc: 0.33,
            phang: 0.30,
            dap_got: 0.09,
            nhac: 0.025,
            goc_nhon: 60.0,
            goc_ngua: 15.0,
            tha_ngon: 0.7,
        }
    }
}

/// Quỹ đạo MŨI bàn chân theo pha (mỗi Vec dài = số mẫu u): tiến (m, về TRƯỚC so với nghỉ), hở sàn (m),
/// góc chúc mũi (rad, dương = chúc xuống), bám ∈ [0, 1] (ngón nằm phẳng).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct QuyDaoBuoc {
    pub tien: Vec<f64>,
    pub ho: Vec<f64>,
    pub goc: Vec<f64>,
    pub bam: Vec<f64>,
}

/// Đích bàn chân theo khung (như bộ ba trả về của `ban_chan_tu_mui` Python): cổ chân thế giới, độ lệch thế
/// giới của bàn chân và ngón chân.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BanChan {
    pub co_chan: Vec<V3>,
    pub d_ban: Vec<M3>,
    pub d_ngon: Vec<M3>,
}

pub use crate::bam_san::{bam_san, do_khoang_cham};
pub use crate::buoc::{ban_chan_tu_mui, ban_chan_tu_mui_thuan, noi_muot, quy_dao_buoc, xoay_ngang};
pub use crate::chan::{dat_chan, dat_chan_goi, dat_chan_khung, DichChan};
pub use crate::hai_doan::{ik_hai_doan, DU};
pub use crate::nhin::{lam_muot_dich, lam_muot_dich_quanh, nhin_theo, PHAN_NHIN_MAC_DINH};
pub use crate::tay_dich::voi_tay;
