//! Áo đi theo DÁNG NGƯỜI (2026-12-16): bộ đã mặc vừa ở dáng gốc được dời theo thân khi thân đổi dáng.
//! Vì sao: tệp đồ chỉ cho biết CHIỀU CAO người mặc gốc, nên mặc thẳng lên thân đã đổi dáng chỉ co đều được cả bộ. Chân dài
//! ra 100 % thì cao người tăng 12 % còn mình, đầu, tay giữ nguyên cỡ → cả bộ phóng to 12 % rồi lệch khỏi người.
//! Luật: mỗi đỉnh áo dời một đoạn = trung bình độ dời của mọi đỉnh thân (cùng topology), trọng số 1/(d² + r²)³ với d =
//! khoảng cách lúc ở dáng gốc, r = `BAN_KINH`: đỉnh sát da đi theo đúng chỗ da đó, đỉnh xa (vạt váy) theo trung bình cả
//! vùng gần nó, không xé ở giữa hai chân. Chỉ phụ thuộc vị trí → đỉnh trùng chỗ vẫn trùng. Rồi đẩy đỉnh lún ra khỏi da.

use crate::day_ao::day_ao_dem;
use crate::kieu::{BoDo, TruongKc, Vec3, KHOANG_HO};
use crate::thoat_khe::thoat_khe;

/// Bán kính trộn độ dời (m): cỡ vài cạnh lưới thân.
const BAN_KINH: f32 = 0.02;

/// Dời `bo` (đã mặc ở thân `goc`) theo thân `moi` (cùng số đỉnh, cùng thứ tự); `kc` = trường khoảng cách của `moi`.
pub fn theo_dang(bo: &mut BoDo, goc: &[Vec3], moi: &[Vec3], kc: &dyn TruongKc) {
    let luong = std::thread::available_parallelism().map_or(1, |n| n.get());
    for m in &mut bo.manh {
        let co = m.dinh.len().div_ceil(luong).max(1);
        std::thread::scope(|s| {
            for khuc in m.dinh.chunks_mut(co) {
                s.spawn(move || khuc.iter_mut().for_each(|p| *p += do_doi(*p, goc, moi)));
            }
        });
        day_ao_dem(&mut m.dinh, kc, KHOANG_HO);
        thoat_khe(&mut m.dinh, kc, KHOANG_HO);
    }
}

/// Độ dời của thân (hoặc lớp áo trong) tại điểm `p` (toạ độ ở dáng gốc).
pub(crate) fn do_doi(p: Vec3, goc: &[Vec3], moi: &[Vec3]) -> Vec3 {
    let (mut tong, mut w) = (Vec3::ZERO, 0.0f32);
    for (g, n) in goc.iter().zip(moi) {
        let k = (p.distance_squared(*g) + BAN_KINH * BAN_KINH).powi(-3);
        tong += k * (*n - *g);
        w += k;
    }
    tong / w
}
