//! Bảng ngưỡng cổng P (02_da.md bảng A cột "Cổng P") + đề xuất P chưa chốt.

use super::bang_nen::X;
use crate::kieu::Nguong;

/// Ô cổng P viết gọn: (V min, V max, lật, xuyên, nếp, giãn>2, bẹp, lồi, lõm) — số âm/NaN = không xét.
fn p(v: f32, dem: [i32; 5], loi: f32, lom: f32) -> Nguong {
    let u = |x: i32| (x >= 0).then_some(x as u32);
    let f = |x: f32| (!x.is_nan()).then_some(x);
    Nguong {
        v_min: f(v).map(|v| 1.0 - v),
        v_max: f(v).map(|v| 1.0 + v),
        lat_max: u(dem[0]),
        xuyen_max: u(dem[1]),
        nep_max: u(dem[2]),
        gian2_max: u(dem[3]),
        bep05_max: u(dem[4]),
        loi_max_mm: f(loi),
        lom_min_mm: f(lom),
        ..Default::default()
    }
}

/// Ngưỡng P đã chốt (bảng A cột "Cổng P"). Dòng "tạm: như dòng gần nhất" cũng ở đây (ghi rõ bên cạnh).
pub(super) fn nguong_p(tu_the: &str) -> Option<Nguong> {
    Some(match tu_the {
        "khuyu_45" => p(0.03, [0, 0, 0, -1, -1], 1.0, X),
        "khuyu_70" => p(0.03, [0, 0, 1, -1, -1], 2.0, X),
        "khuyu_90" => p(0.05, [0, 5, 5, -1, -1], 4.0, -3.0),
        "khuyu_120" => p(0.05, [5, 10, 10, -1, -1], 8.0, X),
        "khuyu_140" => Nguong { r_min: Some(0.95), ..p(0.05, [10, 20, -1, -1, -1], 10.0, X) },
        "goi_120" => p(0.05, [5, -1, -1, 15, 40], X, X),
        "hang_90" => p(0.05, [20, 30, -1, -1, 60], X, X),
        "vai_90" => p(0.03, [-1, -1, -1, 10, -1], X, X),
        "vai_150" => Nguong { canh_min_min: Some(0.43), canh_max_max: Some(3.0), ..p(0.05, [-1, -1, -1, -1, 37], X, X) },
        "co_cui_40" | "co_ngua_40" | "co_xoay_40" => p(0.03, [0, 0, -1, -1, 12], X, X),
        // tạm (bảng A): như dòng gần nhất — cổ nghiêng ~ cổ; vặn thân ~ cổ xoay; ngồi xổm ~ háng 90° (nới nhất).
        "co_nghieng_40" | "van_than_45" => p(0.03, [0, 0, -1, -1, 12], X, X),
        "ngoi_xom" => p(0.05, [20, 30, -1, -1, 60], X, X),
        "van_cang_tay_90" => Nguong { r_min: Some(0.95), ..Default::default() },
        // nắm tay: mỗi đốt V∈[0,93;1,05], lồi ≤ 2 mm, lật 0.
        "nam_tay" => Nguong { v_min: Some(0.93), v_max: Some(1.05), lat_max: Some(0), loi_max_mm: Some(2.0), ..Default::default() },
        _ => return None,
    })
}

/// Tư thế có ngưỡng P CHƯA đặt (bảng A "chưa đặt (DA-3.14)") — xem `nguong_p_de_xuat`.
pub const P_CHUA_DAT: [&str; 3] = ["goi_60", "goi_140", "hang_45"];

/// ĐỀ XUẤT, CHỜ NGƯỜI DÙNG QUYẾT (không dùng trong cổng): ngưỡng P cho gối 60°/140°, háng 45°. Luật: góc nhỏ
/// (≤ 70°) dùng V ±3 % như khuỷu 45/70; số đếm nội suy tuyến tính theo góc từ ô P đã chốt cùng khớp (gối 120°,
/// háng 90°), góc lớn hơn ô chốt nhân như khuỷu 120° → 140° (×2) và lấy xuyên của khuỷu 140°.
pub fn nguong_p_de_xuat(tu_the: &str) -> Option<Nguong> {
    Some(match tu_the {
        "goi_60" => p(0.03, [2, 0, -1, 7, 20], X, X),
        "goi_140" => p(0.05, [10, 20, -1, 30, 80], X, X),
        "hang_45" => p(0.03, [10, 15, -1, -1, 30], X, X),
        _ => return None,
    })
}
