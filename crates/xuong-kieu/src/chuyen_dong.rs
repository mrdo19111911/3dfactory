//! Chuyển động và tư thế.
//! - `ChuyenDong`: ĐỘ LỆCH so với tư thế nghỉ (như `bo_xuong/kieu.py`), dùng để viết/biến đổi động tác.
//! - `HoatAnh`: giá trị TUYỆT ĐỐI cục bộ kiểu glTF, dùng để đọc/xuất/phát. Đổi qua lại ở `doi_hoat`.
//! - `TuThe`: một thời điểm — TRS cục bộ mỗi xương + giá trị nút gạt.

use crate::khung::BoKhung;
use crate::loi::LoiKieu;
use crate::trs::Trs;
use glam::{Quat, Vec3};
use std::collections::BTreeMap;

/// F khung hình × B xương, mảng phẳng hàng theo khung (ô `o(f, b) = f·B + b`).
/// Xoay cục bộ = xoay_nghỉ_so_với_cha ∘ `xoay[o]` (q nhân SAU xoay nghỉ); tịnh tiến cục bộ =
/// tịnh_tiến_nghỉ + `tinh_tien[o]` (viết trong hệ CHA; xương gốc: hệ thế giới). Toàn đơn vị/0 = đứng nghỉ.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ChuyenDong {
    pub ten: String,
    /// Khung hình / giây (> 0).
    pub fps: f32,
    pub so_khung: usize,
    pub so_xuong: usize,
    /// F·B quaternion đơn vị (x, y, z, w).
    pub xoay: Vec<Quat>,
    /// F·B, mét.
    pub tinh_tien: Vec<Vec3>,
    /// (tên nút gạt, giá trị theo khung — dài F).
    pub hinh: Vec<(String, Vec<f32>)>,
    /// true = lặp kín: sau khung cuối nối về khung 0, dài F / fps giây.
    pub lap: bool,
    /// Meta tự do như `meta` của Python (giá trị là JSON), KIEN_TRUC §5 #33.
    pub meta: BTreeMap<String, String>,
}

impl ChuyenDong {
    /// Đứng yên ở tư thế nghỉ `so_khung` khung (như `chuyen_dong_nghi` của Python), lap = true.
    pub fn nghi(k: &BoKhung, so_khung: usize, fps: f32, ten: &str) -> Self {
        let n = so_khung * k.so_xuong();
        ChuyenDong {
            ten: ten.to_string(),
            fps,
            so_khung,
            so_xuong: k.so_xuong(),
            xoay: vec![Quat::IDENTITY; n],
            tinh_tien: vec![Vec3::ZERO; n],
            hinh: Vec::new(),
            lap: true,
            meta: BTreeMap::new(),
        }
    }

    /// Ô của khung `f`, xương `b` trong `xoay`/`tinh_tien`.
    pub fn o(&self, f: usize, b: usize) -> usize {
        f * self.so_xuong + b
    }

    /// Kiểm: so_xuong = số xương của `k`, độ dài xoay/tinh_tien = F·B, mỗi kênh hinh dài F, fps > 0,
    /// không NaN, quaternion gần đơn vị (|‖q‖ − 1| ≤ 1e-3).
    pub fn kiem(&self, k: &BoKhung) -> Result<(), LoiKieu> {
        let co_do_dai = |vat: &str, can: usize, co: usize| {
            if can == co {
                Ok(())
            } else {
                Err(LoiKieu::KichThuoc { vat: format!("chuyển động '{}': {vat}", self.ten), can, co })
            }
        };
        co_do_dai("so_xuong", k.so_xuong(), self.so_xuong)?;
        let n = self.so_khung * self.so_xuong;
        co_do_dai("xoay (F·B)", n, self.xoay.len())?;
        co_do_dai("tinh_tien (F·B)", n, self.tinh_tien.len())?;
        for (ten, v) in &self.hinh {
            co_do_dai(&format!("nút gạt '{ten}' (F)"), self.so_khung, v.len())?;
            if v.iter().any(|x| !x.is_finite()) {
                return Err(LoiKieu::KhongHuuHan(format!("chuyển động '{}': nút gạt '{ten}'", self.ten)));
            }
        }
        if !(self.fps.is_finite() && self.fps > 0.0) {
            return Err(LoiKieu::Khac(format!("chuyển động '{}': fps = {}, cần > 0", self.ten, self.fps)));
        }
        if self.xoay.iter().any(|q| !q.is_finite()) || self.tinh_tien.iter().any(|t| !t.is_finite()) {
            return Err(LoiKieu::KhongHuuHan(format!("chuyển động '{}': xoay/tinh_tien", self.ten)));
        }
        if let Some(o) = self.xoay.iter().position(|q| (q.length() - 1.0).abs() > 1e-3) {
            let (f, b) = (o / self.so_xuong.max(1), o % self.so_xuong.max(1));
            let l = self.xoay[o].length();
            return Err(LoiKieu::Khac(format!("chuyển động '{}': quaternion khung {f} xương {b} dài {l}, cần 1 ± 1e-3", self.ten)));
        }
        Ok(())
    }
}

/// Kênh của một xương trong hoạt ảnh; mỗi Vec (nếu có) dài đúng `so_khung`. Giá trị TUYỆT ĐỐI cục bộ (glTF).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KenhXuong {
    pub xuong: usize,
    pub t: Option<Vec<Vec3>>,
    pub r: Option<Vec<Quat>>,
    pub s: Option<Vec<Vec3>>,
}

/// Hoạt ảnh lấy mẫu ĐỀU: khung k ở thời điểm k / fps. Lặp kín: sau khung cuối nối về khung 0,
/// dài so_khung / fps giây. Xương không có kênh giữ TRS nghỉ.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HoatAnh {
    pub ten: String,
    pub fps: f32,
    pub so_khung: usize,
    pub kenh: Vec<KenhXuong>,
    /// (chỉ số nút gạt trong `NhanVat::hinh`, giá trị theo khung). Tên lấy từ `NhanVat::hinh[i].ten`.
    pub hinh: Vec<(usize, Vec<f32>)>,
}

impl HoatAnh {
    /// Độ dài (giây) = so_khung / fps; fps ≤ 0 → 0.
    pub fn dai_giay(&self) -> f32 {
        if self.fps > 0.0 {
            self.so_khung as f32 / self.fps
        } else {
            0.0
        }
    }
}

/// Tư thế tại một thời điểm: TRS cục bộ (so với cha) của từng xương + giá trị từng nút gạt
/// (cùng thứ tự `NhanVat::hinh`).
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TuThe {
    pub cuc_bo: Vec<Trs>,
    pub hinh: Vec<f32>,
}

#[cfg(test)]
#[path = "chuyen_dong_thu.rs"]
mod thu;
