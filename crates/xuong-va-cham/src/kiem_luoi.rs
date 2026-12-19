//! Kiểm lưới trước khi dựng `KcLuoi` (gói sửa TOC-1.4): cạnh biên (hở), cạnh đa tạp (> 2 tam giác),
//! tam giác suy biến theo chỉ số, hướng nhất quán giữa hai mặt chung cạnh, thể tích có dấu (lật ngược).
//! Gom cạnh bằng sắp xếp (không HashMap) → kết quả xác định.

use crate::kieu::Vec3;
use crate::tam_giac::khoa_canh;

/// Báo cáo kiểm lưới. Lưới KÍN, ĐA TẠP, HƯỚNG NHẤT QUÁN ⇔ `so_canh_bien = so_canh_da_tap = 0` và
/// `huong_nhat_quan`. Cạnh đa tạp không xét hướng.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BaoCaoLuoi {
    /// Cạnh chỉ thuộc 1 tam giác (lỗ hở / đường may UV chưa hàn).
    pub so_canh_bien: usize,
    /// Cạnh thuộc > 2 tam giác.
    pub so_canh_da_tap: usize,
    /// Tam giác có hai chỉ số đỉnh trùng nhau (bị bỏ qua khi đếm cạnh).
    pub so_tam_suy_bien: usize,
    /// Không có cạnh 2 mặt nào bị hai mặt đi CÙNG chiều.
    pub huong_nhat_quan: bool,
    /// Số cạnh 2 mặt bị hai mặt đi cùng chiều (hướng lệch).
    pub so_canh_lech_huong: usize,
}

impl BaoCaoLuoi {
    /// Kín, đa tạp và hướng nhất quán.
    pub fn kin(&self) -> bool {
        self.so_canh_bien == 0 && self.so_canh_da_tap == 0 && self.huong_nhat_quan
    }
}

/// Lỗi dựng `KcLuoi::moi_kiem`, kèm số liệu.
#[derive(Clone, Debug, PartialEq)]
pub enum LoiLuoi {
    /// Lưới hở: còn cạnh biên sau khi hàn.
    Ho(BaoCaoLuoi),
    /// Có cạnh thuộc > 2 tam giác.
    DaTap(BaoCaoLuoi),
    /// Hai mặt chung cạnh ngược hướng nhau.
    HuongLech(BaoCaoLuoi),
    /// Kín, nhất quán nhưng thể tích có dấu ≤ 0 (mặt quay vào trong).
    LatNguoc { the_tich: f64 },
}

impl std::fmt::Display for LoiLuoi {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoiLuoi::Ho(b) => write!(f, "lưới hở: {} cạnh biên ({b:?})", b.so_canh_bien),
            LoiLuoi::DaTap(b) => write!(f, "lưới không đa tạp: {} cạnh > 2 tam giác ({b:?})", b.so_canh_da_tap),
            LoiLuoi::HuongLech(b) => write!(f, "hướng không nhất quán: {} cạnh lệch ({b:?})", b.so_canh_lech_huong),
            LoiLuoi::LatNguoc { the_tich } => write!(f, "lưới lật ngược: thể tích có dấu {the_tich:e} ≤ 0"),
        }
    }
}

impl std::error::Error for LoiLuoi {}

/// Kiểm cạnh của lưới tam giác (chỉ dùng chỉ số: đỉnh trùng vị trí nhưng khác chỉ số coi là khác).
pub fn kiem_kin(tam: &[[u32; 3]]) -> BaoCaoLuoi {
    let mut bc = BaoCaoLuoi::default();
    // (khoá cạnh, chiều: true nếu đi từ chỉ số nhỏ sang lớn).
    let mut canh: Vec<(u64, bool)> = Vec::with_capacity(tam.len() * 3);
    for t in tam {
        if t[0] == t[1] || t[1] == t[2] || t[2] == t[0] {
            bc.so_tam_suy_bien += 1;
            continue;
        }
        for k in 0..3 {
            let (i, j) = (t[k], t[(k + 1) % 3]);
            canh.push((khoa_canh(i, j), i < j));
        }
    }
    canh.sort_unstable();
    let mut i = 0;
    while i < canh.len() {
        let mut j = i;
        while j < canh.len() && canh[j].0 == canh[i].0 {
            j += 1;
        }
        match j - i {
            1 => bc.so_canh_bien += 1,
            2 if canh[i].1 == canh[i + 1].1 => bc.so_canh_lech_huong += 1,
            2 => {}
            _ => bc.so_canh_da_tap += 1,
        }
        i = j;
    }
    bc.huong_nhat_quan = bc.so_canh_lech_huong == 0;
    bc
}

/// Thể tích có dấu (f64) của lưới kín: > 0 khi tam giác ngược chiều kim đồng hồ nhìn từ ngoài.
pub fn the_tich_co_dau(dinh: &[Vec3], tam: &[[u32; 3]]) -> f64 {
    let mut v = 0.0f64;
    for t in tam {
        let [a, b, c] = t.map(|i| dinh[i as usize].as_dvec3());
        v += a.dot(b.cross(c));
    }
    v / 6.0
}
