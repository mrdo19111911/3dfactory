//! Interface công khai của nếp nhăn: 8 vùng nếp, độ đậm mỗi vùng ∈ [0, 1].

pub use xuong_mat::kieu::{NutArkit, TrongNut, Vec3};

/// Số vùng nếp.
pub const SO_VUNG_NEP: usize = 8;

/// 8 vùng nếp (L = trái nhân vật, +x).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum VungNep { TranNgang, GiuaMay, DuoiMatL, DuoiMatR, SongMui, RanhMuiMaL, RanhMuiMaR, Cam }

impl VungNep {
    pub const TAT_CA: [VungNep; SO_VUNG_NEP] = [
        VungNep::TranNgang, VungNep::GiuaMay, VungNep::DuoiMatL, VungNep::DuoiMatR, VungNep::SongMui,
        VungNep::RanhMuiMaL, VungNep::RanhMuiMaR, VungNep::Cam,
    ];
    /// Tên ngắn (không dấu).
    pub fn ten(self) -> &'static str {
        ["tran_ngang", "giua_may", "duoi_mat.L", "duoi_mat.R", "song_mui", "ranh_mui_ma.L", "ranh_mui_ma.R", "cam"]
            [self as usize]
    }
}

/// Độ đậm 8 vùng theo thứ tự `VungNep::TAT_CA`.
pub type DoDamNep = [f32; SO_VUNG_NEP];

/// Hình của mặt nạ thủ tục trên UV.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HinhMatNa { ChuNhat, Elip }

/// Mặt nạ mềm trên UV (glTF, v hướng xuống): tâm, bán trục (u, v), hình, độ mềm ∈ (0, 1]
/// (phần mép tính theo khoảng cách chuẩn hoá: 1 ở trong 1 − mem, giảm trơn về 0 ở biên).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MatNa { pub tam: [f32; 2], pub ban_truc: [f32; 2], pub hinh: HinhMatNa, pub mem: f32 }

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn tam_vung() {
        assert_eq!(VungNep::TAT_CA.len(), 8);
        assert_eq!(VungNep::Cam.ten(), "cam");
    }
}
