//! Pháp tuyến đỉnh để ghi NORMAL (Python: `_glb_luoi.phap_tuyen`).
//!
//! Lưu ý độ chính xác: lưới có tam giác rất nhỏ (người thật: diện tích ~1e-8 m²) thì riêng việc làm tròn đỉnh
//! f64 → f32 đã làm pháp tuyến lệch tới ~6e-4 (Python chạy trên đỉnh f32 cũng ra đúng lệch đó). Vì vậy có thêm
//! `tinh_f64` cho đầu vào f64; `tinh` (đầu vào f32 của `NhanVat.dinh`) chỉ là vỏ bọc của nó.

use glam::DVec3;
use xuong_kieu::kieu::Vec3;

/// Ngưỡng độ dài coi là đỉnh lẻ/suy biến (giống Python).
const NGUONG_LE: f64 = 1e-20;

/// XUAT-2.5 — pháp tuyến đỉnh = tổng pháp tuyến mặt (nặng theo diện tích, tính f64) rồi chuẩn hoá; đỉnh lẻ
/// (độ dài < 1e-20) → (0, 1, 0) (= (0,0,1) Python sau đổi trục). Trả đúng `dinh.len()` phần tử.
/// Tam giác có chỉ số ngoài phạm vi bị bỏ qua (không panic).
/// Pass: lệch golden ≤ 1e-6 (trừ sàn làm tròn f32 của đầu vào, xem đầu file); ‖n‖ = 1 ± 1e-5.
pub fn tinh(dinh: &[Vec3], tam: &[[u32; 3]]) -> Vec<Vec3> {
    cong_mat(dinh.len(), tam, |i| dinh[i].as_dvec3()).into_iter().map(|v| chuan(v).as_vec3()).collect()
}

/// Như `tinh` nhưng đầu vào/ra f64 (khớp Python tới sai số cộng dồn ~1e-15).
pub fn tinh_f64(dinh: &[DVec3], tam: &[[u32; 3]]) -> Vec<DVec3> {
    let mut tong = cong_mat(dinh.len(), tam, |i| dinh[i]);
    tong.iter_mut().for_each(|v| *v = chuan(*v));
    tong
}

/// Tổng pháp tuyến mặt CHƯA chuẩn hoá tại mỗi đỉnh (f64). `dinh(i)` = toạ độ f64 đỉnh i (đổi f32 → f64 tại chỗ,
/// không dựng mảng f64 trung gian; phép đổi chính xác nên kết quả như dựng mảng trước).
fn cong_mat(n: usize, tam: &[[u32; 3]], dinh: impl Fn(usize) -> DVec3) -> Vec<DVec3> {
    let mut tong = vec![DVec3::ZERO; n];
    for t in tam {
        let [a, b, c] = t.map(|i| i as usize);
        if a >= n || b >= n || c >= n {
            continue;
        }
        let pa = dinh(a);
        // Tích có hướng CHƯA chuẩn hoá: độ dài = 2 × diện tích → trọng số theo diện tích.
        let mat = (dinh(b) - pa).cross(dinh(c) - pa);
        tong[a] += mat;
        tong[b] += mat;
        tong[c] += mat;
    }
    tong
}

/// Chuẩn hoá; đỉnh lẻ (độ dài < 1e-20 hoặc không hữu hạn) → (0, 1, 0).
fn chuan(v: DVec3) -> DVec3 {
    let dai = v.length();
    if dai < NGUONG_LE || !dai.is_finite() {
        DVec3::Y
    } else {
        v / dai
    }
}
