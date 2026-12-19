//! Trọng số hàm quanh KHOÉ MIỆNG (MAT-5.7 × MAT-6.3): lưới nguồn nối môi trên (w ≈ 0) với môi dưới (w ≈ 1) ở khoé và
//! dọc nếp lòng khoé bằng cạnh ngắn (≈ 1 mm), nên LBS dồn cả độ mở vào một vòng cạnh → giãn tới 13–20×. Luật chung:
//! "đường nối" = đỉnh của cạnh da có |Δw| > `NOI` (w đổi gắt qua một cạnh); trong dải trắc địa bán kính `BAN_KINH` ×
//! rộng miệng quanh đường nối, thay w bằng nghiệm ĐIỀU HOÀ (Laplace, trọng số đều) với biên = w gốc ở mép dải — độ mở
//! dồn đều qua nhiều vòng cạnh. Không sửa lưới. Rộng miệng = khoảng hai khoé (mốc rigify).

use crate::kieu::VaoVung;
use crate::vung_chung::NenVung;
use xuong_mat_hinh::kieu::Ke;
use xuong_mat_hinh::trac_dia::khoang_cach;

/// Bán kính dải quanh đường nối (phần rộng miệng) và mức đổi w qua một cạnh coi là đường nối.
pub const BAN_KINH: f32 = 0.35;
pub const NOI: f32 = 0.15;
/// Quá giãn SOR, số vòng tối đa, ngưỡng dừng (thay đổi lớn nhất một vòng).
const OMEGA: f32 = 1.85;
const SO_VONG: usize = 5000;
const DUNG: f32 = 1e-6;

/// Làm trơn `w` (theo đỉnh) trong dải quanh đường nối. Không tìm được mốc khoé → giữ nguyên.
pub fn lam_tron_khoe(vao: &VaoVung, nen: &NenVung, w: &mut [f32]) {
    let ten = [["joint_lip.T.L.001_tail", "joint_lips.L_head"], ["joint_lip.T.R.001_tail", "joint_lips.R_head"]];
    let Ok(k) = ten.iter().map(|t| nen.moc(vao.khop, t)).collect::<Result<Vec<u32>, _>>() else { return };
    let n = nen.dinh.len().min(w.len());
    let r = BAN_KINH * nen.dinh[k[0] as usize].distance(nen.dinh[k[1] as usize]);
    if r <= 0.0 {
        return;
    }
    let ke = Ke::tu_tam(&nen.tam, nen.dinh.len());
    let noi: Vec<u32> = (0..n).filter(|&i| nen.la_da[i] && ke.hang(i).iter().any(|&j| (w[j as usize] - w[i]).abs() > NOI)).map(|i| i as u32).collect();
    if noi.is_empty() {
        return;
    }
    let d = khoang_cach(&nen.dinh, &ke, &noi, r);
    let tu_do: Vec<usize> = (0..n).filter(|&i| nen.la_da[i] && d[i] < r && !ke.hang(i).is_empty()).collect();
    for _ in 0..SO_VONG {
        let mut doi = 0f32;
        for &i in &tu_do {
            // Trọng số 1/độ dài cạnh: w đổi theo KHOẢNG CÁCH chứ không theo số vòng cạnh — cạnh ngắn (≈ 0,4 mm ở môi
            // trên/lòng khoé) không phải gánh cùng Δw như cạnh dài (giãn ∝ Δw / độ dài).
            let (mut tong, mut ts) = (0.0f32, 0.0f32);
            for &j in ke.hang(i) {
                let k = 1.0 / nen.dinh[i].distance(nen.dinh[j as usize]).max(1e-6);
                tong += w[j as usize] * k;
                ts += k;
            }
            let tb = tong / ts;
            let moi = w[i] + (tb - w[i]) * OMEGA;
            doi = doi.max((moi - w[i]).abs());
            w[i] = moi;
        }
        if doi <= DUNG {
            break;
        }
    }
    tu_do.iter().for_each(|&i| w[i] = w[i].clamp(0.0, 1.0));
}
