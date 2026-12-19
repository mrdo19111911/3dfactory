//! Đoạn thẳng vẽ bộ xương đè lên cảnh (hàm thuần, không đụng egui).
use crate::kieu::{Doan, NhanVat};
use glam::{Mat4, Vec3};

/// Màu xương thường (xám xanh) và màu xương đang chọn (cam).
pub const MAU_XUONG: [f32; 3] = [0.45, 0.60, 0.70];
pub const MAU_CHON: [f32; 3] = [1.0, 0.55, 0.10];
/// Độ dài mỗi trục vẽ tại xương đang chọn (mét).
pub const DAI_TRUC: f32 = 0.03;

/// Mỗi xương có cha: một đoạn từ gốc cha tới gốc con. Xương đang chọn và các đoạn tới con của nó màu cam,
/// kèm 3 trục x/y/z (đỏ/lục/lam) tại gốc xương đang chọn. `the_gioi[i]` là ma trận thế giới của xương i;
/// xương nào nằm ngoài `the_gioi` thì bỏ qua.
pub fn doan_xuong(nv: &NhanVat, the_gioi: &[Mat4], chon: Option<usize>) -> Vec<Doan> {
    let goc = |i: usize| the_gioi.get(i).map(|m| m.w_axis.truncate());
    let mut ra = Vec::with_capacity(nv.xuong.len() + 3);
    for (i, x) in nv.xuong.iter().enumerate() {
        let Some(cha) = x.cha else { continue };
        let (Some(a), Some(b)) = (goc(cha), goc(i)) else { continue };
        let cam = chon == Some(i) || chon == Some(cha);
        ra.push((a, b, if cam { MAU_CHON } else { MAU_XUONG }));
    }
    if let Some(m) = chon.filter(|&i| i < nv.xuong.len()).and_then(|i| the_gioi.get(i)) {
        let o = m.w_axis.truncate();
        for (truc, mau) in [(Vec3::X, [1.0, 0.2, 0.2]), (Vec3::Y, [0.2, 0.9, 0.2]), (Vec3::Z, [0.3, 0.5, 1.0])] {
            // chuẩn hoá để xương bị co giãn vẫn có trục dài đúng 3 cm
            let huong = m.transform_vector3(truc).normalize_or_zero();
            ra.push((o, o + huong * DAI_TRUC, mau));
        }
    }
    ra
}
