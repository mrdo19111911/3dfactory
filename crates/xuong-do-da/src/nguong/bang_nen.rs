//! Bảng A CŨ theo tư thế (nền N): dữ liệu tra cứu/đối chiếu, KHÔNG dùng trong cổng (cổng dùng `nen_o.rs`).

/// Số nền một tư thế: V · r · lật · xuyên · nếp · giãn>2 · bẹp<0,5 · cạnh max · lồi · lõm. `None` = chưa có.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nen {
    pub v: Option<f32>,
    pub r: Option<f32>,
    pub lat: Option<u32>,
    pub xuyen: Option<u32>,
    pub nep: Option<u32>,
    pub gian2: Option<u32>,
    pub bep05: Option<u32>,
    pub canh_max: Option<f32>,
    pub loi: Option<f32>,
    pub lom: Option<f32>,
}

/// Viết gọn một dòng nền (số đếm âm = "–").
const fn n(v: f32, r: f32, d: [i32; 5], canh: f32, loi: f32, lom: f32) -> Nen {
    const fn u(x: i32) -> Option<u32> {
        if x < 0 { None } else { Some(x as u32) }
    }
    const fn f(x: f32) -> Option<f32> {
        if x.is_nan() { None } else { Some(x) }
    }
    Nen { v: f(v), r: f(r), lat: u(d[0]), xuyen: u(d[1]), nep: u(d[2]), gian2: u(d[3]), bep05: u(d[4]), canh_max: f(canh), loi: f(loi), lom: f(lom) }
}

/// Ô trống ("–") trong bảng.
pub(super) const X: f32 = f32::NAN;

/// Nền bảng A (02_da.md mục 5; cạnh max từ `da_kiem_phu_python.md` mục 4 cột MỚI). Cổ "(cũ)": giãn ≤ 3, bẹp ≤ 12
/// lấy làm nền. Gối 60°/140°, háng 45° chỉ có nền (không thuộc 17 tư thế chuẩn).
pub fn nen(tu_the: &str) -> Option<Nen> {
    Some(match tu_the {
        "khuyu_45" => n(1.001, X, [0, 0, 0, 0, 0], 1.09, 1.1, 0.0),
        "khuyu_70" => n(0.966, X, [0, 0, 1, -1, -1], X, 1.7, -0.6),
        "khuyu_90" => n(0.986, X, [0, 0, 0, 0, 0], 1.45, 4.9, -0.2),
        "khuyu_120" => n(0.928, X, [0, 0, 0, 1, 22], 1.66, 5.2, -0.6),
        "khuyu_140" => n(0.885, 0.95, [0, 27, 5, 6, 50], 1.81, 5.2, -1.0),
        "goi_120" => n(0.966, X, [0, 0, 6, 36, 87], 2.80, 8.4, -2.0),
        "hang_90" => n(1.004, X, [51, 89, 43, 95, 96], 5.51, 0.0, -5.3),
        "vai_90" => n(0.954, X, [0, 0, 0, 10, 0], 2.60, 3.0, 0.0),
        "vai_150" => n(0.870, X, [0, 0, 0, 60, 112], 4.79, 6.2, -0.9),
        "co_cui_40" => n(1.02, X, [0, 0, -1, 3, 12], X, X, X),
        "co_ngua_40" => n(0.96, X, [0, 0, -1, 3, 12], X, X, X),
        "co_xoay_40" => n(0.98, X, [0, 0, -1, 3, 12], X, X, X),
        "goi_60" => n(1.013, X, [0, 0, 0, 1, 0], 1.76, 5.0, -0.1),
        "goi_140" => n(0.939, X, [2, 62, 12, 44, 113], 3.04, 8.4, -2.8),
        "hang_45" => n(1.004, X, [2, 1, 9, 17, 35], 2.93, 0.0, -2.5),
        _ => return None,
    })
}

/// Tư thế thuộc 17 chuẩn nhưng CHƯA có nền (DA-3.14 phải đo; cổng N không xét ô nào của chúng).
pub const CHUA_CO_NEN: [&str; 5] = ["co_nghieng_40", "ngoi_xom", "van_than_45", "van_cang_tay_90", "nam_tay"];
