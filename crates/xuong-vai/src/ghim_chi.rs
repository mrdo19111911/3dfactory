//! Loại ghim ở da CHI (đùi/tay) cho mảnh rộng (VAI-3.6, đo 2026-12-12 `tests/chan_doan_rong.rs`).
//!
//! GỐC LỖI: `ghim_lui` chọn mọi đỉnh có |kc| ≤ ngưỡng (≥ 1 cm). Váy thật có phần sát đáy chậu / mặt trong đùi →
//! 70–90 ghim bám da thigh.L, 70–90 ghim bám thigh.R (váy `vay_xanh_mu`, váy `bo_cong_so`). Khi ngồi xổm hai đùi
//! xoay ra, ghim cứng hai bên kéo vải giữa chúng: cạnh 10,6 mm → 118 mm (giãn 1017 %), cạnh 3,7 → 36 mm (870 %);
//! tăng vòng lặp 1 → 8 không đổi (xung đột ràng buộc, không phải hội tụ). Vải rộng chỉ được treo vào phần THÂN
//! (hông/eo/ngực/vai); chân tay để vải tự rơi và va chạm.
//!
//! Luật chung: trọng số chi của đỉnh thân = Σ trọng số da trên các xương thuộc cây con của xương VRM
//! LeftUpperLeg/RightUpperLeg/LeftUpperArm/RightUpperArm (khung theo thứ tự cha trước con → một lượt). Đỉnh mảnh
//! lấy trọng số chi nội suy (toạ độ trọng tâm) tại điểm gần nhất trên thân. Khung không có tên VRM chi → 0.
//! ĐÃ THỬ vòng 4 (bỏ): không ghim đỉnh trên KHE thân (dò 2 cm dọc pháp tuyến còn sát thân) — vải khe mông mất ghim
//! bị hai mông xé hai phía: squat `bo_cong_so` 1863 → 12495 %, `vay_xanh_mu` 579 → 3099 % (`do_chien` 203 → 165 %).

use crate::kieu::{ThanMac, Vec3};
use xuong_kieu::kieu::TenVrm;
use xuong_va_cham::kc_luoi::{diem_gan_tam_giac, KcLuoi};

/// Đỉnh mảnh có trọng số chi (tại điểm thân gần nhất) lớn hơn mức này thì không được ghim.
pub const CHI_TOI_DA: f32 = 0.25;

/// Gốc các cây con "chi" (phần chuyển động riêng so với thân). Gồm cả ĐẦU (vòng 2): cổ áo váy `vay_xanh_mu` sát
/// cằm có 24 ghim bám da xương head → quay đầu 70° xoắn cổ áo; vải rộng treo ở cổ/vai, không theo đầu.
/// Vòng 3: gốc tay lùi lên XƯƠNG VAI (shoulder) và đầu lùi xuống CỔ: da vai/cổ biến dạng khi hạ/giơ tay, quay
/// đầu → cạnh nối hai ghim ở vai giãn 17,6 % ngay ở dáng A (`do_chien`), không vòng lặp nào sửa được.
/// (Giữ cả UpperArm/Head phòng khung thiếu tên VRM vai/cổ.)
const GOC_CHI: [TenVrm; 8] = [
    TenVrm::LeftUpperLeg, TenVrm::RightUpperLeg, TenVrm::LeftShoulder, TenVrm::RightShoulder, TenVrm::Neck,
    TenVrm::LeftUpperArm, TenVrm::RightUpperArm, TenVrm::Head,
];

/// Cờ "thuộc chi" của từng xương.
pub fn xuong_chi(than: &ThanMac) -> Vec<bool> {
    let x = &than.khung.xuong;
    let mut chi = vec![false; x.len()];
    GOC_CHI.iter().filter_map(|&v| than.khung.vrm_xuong(v)).for_each(|b| chi[b] = true);
    for i in 0..x.len() {
        if let Some(c) = x[i].cha {
            chi[i] |= c < i && chi[c];
        }
    }
    chi
}

/// Trọng số chi tại điểm thân gần nhất của mỗi đỉnh `dinh` (∈ [0, 1]).
pub fn trong_so_chi(than: &ThanMac, dinh: &[Vec3]) -> Vec<f32> {
    let chi = xuong_chi(than);
    if !chi.iter().any(|&c| c) {
        return vec![0.0; dinh.len()];
    }
    let w: Vec<f32> = (0..than.dinh.len())
        .map(|v| {
            let (xs, ws) = than.da.hang(v);
            xs.iter().zip(ws).filter(|(b, _)| chi.get(**b as usize).copied().unwrap_or(false)).map(|(_, w)| *w).sum()
        })
        .collect();
    let kc = KcLuoi::moi(than.dinh, than.tam);
    dinh.iter()
        .map(|&p| {
            let (_, ti) = kc.diem_gan(p);
            let Some(t) = than.tam.get(ti as usize) else { return 0.0 };
            let x = t.map(|i| than.dinh[i as usize]);
            let b = diem_gan_tam_giac(p, x[0], x[1], x[2]).1;
            b.x * w[t[0] as usize] + b.y * w[t[1] as usize] + b.z * w[t[2] as usize]
        })
        .collect()
}
