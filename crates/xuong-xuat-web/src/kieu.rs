//! Interface công khai của `xuong-xuat-web` (XUAT-5.1). Dùng lại `GoiXuat`, `BoXuat`, `TuyChonXuat`,
//! `KetQuaXuat`, `LoiXuat`, `HoatAnhXuat` của `xuong_xuat::kieu` — crate này KHÔNG định nghĩa lại chúng.

use xuong_kieu::kieu::{Quat, Vec3};
pub use xuong_xuat::kieu::{BoXuat, GoiXuat, HoatAnhXuat, KetQuaXuat, LoiXuat, TuyChonXuat};

/// Tuỳ chọn riêng của bộ "web". `Default` = K 4, bỏ |Δ| < 1e-5 m, rút khoá trong 0,1° và 0,1 mm, ảnh ≤ 2048.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TuyChonWeb {
    /// Số xương mỗi đỉnh sau khi cắt: 4 (`xem_song.html`) hoặc 8 (`xem_song_b.html`).
    pub k: u8,
    /// Đỉnh có |Δ| nhỏ hơn ngưỡng này (mét) bị bỏ khỏi nút gạt nướng.
    pub nguong_delta_m: f32,
    /// Sai số góc (độ) khi rút khoá xoay.
    pub sai_so_goc_do: f32,
    /// Sai số (mi-li-mét) khi rút khoá tịnh tiến.
    pub sai_so_mm: f32,
    /// Cạnh ảnh lớn nhất (điểm ảnh).
    pub anh_canh_toi_da: u32,
}

impl Default for TuyChonWeb {
    fn default() -> Self {
        TuyChonWeb { k: 4, nguong_delta_m: 1e-5, sai_so_goc_do: 0.1, sai_so_mm: 0.1, anh_canh_toi_da: 2048 }
    }
}

impl TuyChonWeb {
    /// Kiểm: k ∈ {4, 8}; ngưỡng/sai số hữu hạn ≥ 0; cạnh ảnh ≥ 1.
    pub fn kiem(&self) -> Result<(), LoiXuat> {
        if self.k != 4 && self.k != 8 {
            return Err(LoiXuat::DauVaoSai(format!("k = {}, cần 4 hoặc 8", self.k)));
        }
        let so = [self.nguong_delta_m, self.sai_so_goc_do, self.sai_so_mm];
        if so.iter().any(|v| !v.is_finite() || *v < 0.0) {
            return Err(LoiXuat::DauVaoSai("ngưỡng/sai số phải hữu hạn và ≥ 0".into()));
        }
        if self.anh_canh_toi_da == 0 {
            return Err(LoiXuat::DauVaoSai("anh_canh_toi_da = 0".into()));
        }
        Ok(())
    }
}

/// Thống kê riêng của một lần xuất web (bổ sung cho `ThongKeXuat`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ThongKeWeb {
    /// K đã dùng (4 | 8).
    pub k: u8,
    /// Số xương mặt đã gỡ.
    pub so_xuong_go: u32,
    /// Số nút gạt nướng từ biểu cảm xương mặt.
    pub so_hinh_nuong: u32,
    /// Phần trọng số bị cắt lớn nhất trên một đỉnh khi cắt K (0..1).
    pub phan_cat: f32,
    /// Số đỉnh có trọng số bị cắt (> 0).
    pub so_dinh_bi_cat: u32,
    /// Tổng số khoá (mọi kênh, mọi hoạt ảnh) trước / sau khi rút.
    pub so_khoa_truoc: u64,
    pub so_khoa_sau: u64,
    /// Số ảnh bị thu nhỏ.
    pub so_anh_thu: u32,
    /// Lệch lưới lớn nhất (mm) đo trên mẫu đỉnh sau rút khoá, mọi hoạt ảnh, mọi khung gốc (0 = không đo).
    pub rut_luoi_lech_mm: f32,
    /// Ngưỡng kênh cuối cùng đã dùng (nhỏ nhất qua các hoạt ảnh): độ, mm. 0 = giữ khoá gốc.
    pub rut_nguong_goc_do: f32,
    pub rut_nguong_mm: f32,
}

/// Một kênh sau khi rút khoá: trục thời gian RIÊNG (giây, tăng ngặt) + giá trị cùng độ dài.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KenhRut<T> {
    /// Chỉ số nút (= chỉ số xương).
    pub nut: u32,
    pub thoi_gian: Vec<f32>,
    pub gia_tri: Vec<T>,
}

/// Kênh weights sau khi rút: khoá chung cho mọi nút gạt; `gia_tri` = khoá × H (phẳng theo khoá).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KenhHinhRut {
    pub thoi_gian: Vec<f32>,
    pub gia_tri: Vec<f32>,
}

/// Hoạt ảnh sau khi rút khoá (mỗi kênh một trục thời gian, nội suy LINEAR; xoay dùng slerp).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HoatAnhRut {
    pub ten: String,
    pub xoay: Vec<KenhRut<Quat>>,
    pub tinh_tien: Vec<KenhRut<Vec3>>,
    pub hinh: Option<KenhHinhRut>,
    /// Số khoá trước / sau (cộng mọi kênh).
    pub so_khoa_truoc: u64,
    pub so_khoa_sau: u64,
}
