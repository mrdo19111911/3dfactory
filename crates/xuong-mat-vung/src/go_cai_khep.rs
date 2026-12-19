//! Trường KHÉP khe sẵn có của hai môi ở w = 1 (MAT-5.6, dùng chung cho MouthClose và MouthPress — `HinhMoi::khep`),
//! bằng lõi `go_cai` ở chế độ khép: trên lưới nghỉ ĐÃ GỠ cài, mỗi đỉnh môi đối diện mặt môi kia (chiếu rơi trong tam
//! giác) cách xa hơn khe đích nhưng còn trong dải kéo thì tiến lại (mỗi môi nửa phần thừa); cặp cắt hay quá sát thì
//! đẩy ra; lan điều hoà, đối xứng, lặp tới khi khe trong dải về khe đích. Thay khép dọc theo cột + kiểm–bớt của
//! `moi_ep` (2026-12-11; đã chuyển vào `bo_sao_luu_2026-12-14\mat\`): lưới nghỉ hết cặp cắt sẵn nên khép dọc trượt qua mặt môi nghiêng ở khắp đường khép, vòng
//! kiểm–bớt phải hạ trần cả đường (Close còn 0,97 mm, Press 0,81 mm). Mọi độ dài tỉ lệ rộng miệng.

use crate::go_cai::{go_cai, ThamSoGoCai, VaoGoCai, DUOI, NGOAI, TREN};
use crate::kieu::Vec3;
use crate::moi_kieu::HinhMoi;

/// Khe đích sau khép, dải kéo (khe lớn hơn thì không khép — như `G_DU` cũ), bán kính lan, độ sâu xét "nằm sau mặt"
/// (phần rộng miệng).
const KHE_W: f32 = 0.004;
const KEO_W: f32 = 0.025;
const LAN_W: f32 = 0.07;
const SAU_DO_W: f32 = 0.018;
/// Số vòng dò–kéo tối đa: dải đạt hẹp (`go_cai_cap::KEO_TU`) cần nhiều vòng hơn gỡ cài để hội tụ ở mọi cỡ mặt.
const VONG: usize = 120;
/// Hộp vùng môi (như `moi_ep_cot` cũ, đã chuyển vào `bo_sao_luu_2026-12-14\mat\`): |s| < `HOP_DOC` × rộng, |u| < `HOP_NGANG`.
const HOP_DOC: f32 = 0.27;
const HOP_NGANG: f32 = 1.1;

/// Nhãn hai môi cho lõi `go_cai` từ hình môi (hộp vùng môi trong khung miệng, trên/dưới theo `h.tren`), `n` đỉnh.
pub fn nhan_hop(h: &HinhMoi, n: usize) -> Vec<u8> {
    let co = |v: &[f32], i: usize| v.get(i).copied().unwrap_or(f32::INFINITY);
    (0..n)
        .map(|i| {
            let trong = h.da.get(i).copied().unwrap_or(false) && co(&h.s, i).abs() < HOP_DOC * h.rong && co(&h.u, i).abs() < HOP_NGANG;
            if !trong { NGOAI } else if h.tren.get(i).copied().unwrap_or(false) { TREN } else { DUOI }
        })
        .collect()
}

/// Trường khép (delta ở w = 1, dài bằng số đỉnh) trên lưới nghỉ `dinh`, tam giác da `tam_da`. `h` cần `rong`, `truc`,
/// `u`, `s`, `tren`, `da`, `guong`. Lỗi bên trong (không xảy ra với tham số này) → trường 0.
pub fn khep_hinh(h: &HinhMoi, dinh: &[Vec3], tam_da: &[[u32; 3]]) -> Vec<Vec3> {
    let (n, r) = (dinh.len(), h.rong);
    let nhan = nhan_hop(h, n);
    let vao = VaoGoCai { dinh, tam: tam_da, nhan: &nhan, len: h.truc[1], guong: &h.guong, chan: &[] };
    let ts = ThamSoGoCai { khe: KHE_W * r, keo: KEO_W * r, ban_kinh_lan: LAN_W * r, sau_do: SAU_DO_W * r, dich_toi_da: f32::INFINITY, vong: VONG, ..Default::default() };
    go_cai(&vao, &ts).map(|g| g.delta).unwrap_or_else(|_| vec![Vec3::ZERO; n])
}
