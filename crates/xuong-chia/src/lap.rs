//! `lap_bang`: hàn đỉnh rồi chạy tối đa `so_luot` lượt.
use crate::han::han_dinh;
use crate::kieu::{BangChia, ThamSo};
use crate::luot::{mot_luot, Luoi};
use glam::Vec3;

/// Lập bảng từ hình hiện tại. `vi_tri`, `tam` là lưới gốc (đỉnh tách ở đường may UV được hàn theo vị trí).
/// Lượt sau tính e trên lưới đã đặt đỉnh cong của lượt trước. Tam giác có chỉ số ngoài phạm vi hoặc hai đỉnh
/// trùng sau khi hàn được giữ nguyên, không chia.
pub fn lap_bang(vi_tri: &[Vec3], tam: &[[u32; 3]], ts: &ThamSo) -> BangChia {
    let mut l = Luoi {
        b: BangChia {
            so_dinh_goc: vi_tri.len() as u32,
            tam: tam.to_vec(),
            goc: (0..tam.len() as u32).collect(),
            tam_goc: tam.to_vec(),
            han: han_dinh(vi_tri),
            ds_dau: vec![0],
            ..BangChia::default()
        },
        pos: vi_tri.to_vec(),
        xanh: vec![false; tam.len()],
    };
    if !tam.is_empty() {
        for _ in 0..ts.so_luot {
            if !mot_luot(&mut l, ts) {
                break;
            }
        }
    }
    l.b
}
