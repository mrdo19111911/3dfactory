//! Hàn đỉnh theo VỊ TRÍ (gói sửa TOC-1.4): GLB tách đỉnh dọc đường may UV/pháp tuyến cứng → lưới "hở"
//! theo chỉ số dù kín về hình học; pseudo-normal tính theo chỉ số nên phải hàn trước khi dựng `KcLuoi`.
//! Lưới băm bằng mảng (ô, chỉ số) đã sắp xếp + tìm nhị phân 27 ô lân cận: xác định, không HashMap.

use crate::kieu::Vec3;

/// Ô lưới băm (cạnh `h`) chứa `p`; NaN/vô hạn bị bão hoà về biên i64 (không panic).
fn o_cua(p: Vec3, h: f32) -> [i64; 3] {
    let q = (p / h).floor();
    [q.x as i64, q.y as i64, q.z as i64]
}

/// Hàn đỉnh cách nhau ≤ `dung_sai` (m; ≤ 0 hoặc NaN → chỉ hàn đỉnh trùng hệt). Duyệt đỉnh theo chỉ số
/// tăng dần: đỉnh i nhập vào ĐẠI DIỆN có chỉ số nhỏ nhất (đã có trước i) trong dung sai, không có thì
/// thành đại diện mới (giữ nguyên vị trí của nó, không lấy trung bình). Trả
/// `(đỉnh mới, tam giác mới, ánh xạ đỉnh cũ → mới)`; tam giác có hai đỉnh trùng sau hàn bị bỏ, thứ tự
/// các tam giác còn lại giữ nguyên.
pub fn han_dinh(dinh: &[Vec3], tam: &[[u32; 3]], dung_sai: f32) -> (Vec<Vec3>, Vec<[u32; 3]>, Vec<u32>) {
    let ds = if dung_sai > 0.0 { dung_sai } else { 0.0 };
    let h = if ds.is_finite() { ds.max(1e-6) } else { f32::MAX };
    let ds2 = ds * ds;
    let mut theo_o: Vec<([i64; 3], u32)> = dinh.iter().enumerate().map(|(i, &p)| (o_cua(p, h), i as u32)).collect();
    theo_o.sort_unstable();
    let mut anh_xa = vec![u32::MAX; dinh.len()];
    let mut la_dai_dien = vec![false; dinh.len()];
    let mut moi: Vec<Vec3> = Vec::new();
    for (i, &p) in dinh.iter().enumerate() {
        let c = o_cua(p, h);
        let mut chon: Option<u32> = None;
        for dz in -1i64..=1 {
            for dy in -1i64..=1 {
                for dx in -1i64..=1 {
                    let k = [c[0].saturating_add(dx), c[1].saturating_add(dy), c[2].saturating_add(dz)];
                    let dau = theo_o.partition_point(|e| e.0 < k);
                    for &(kk, j) in &theo_o[dau..] {
                        if kk != k || j as usize >= i {
                            break;
                        }
                        let ju = j as usize;
                        if la_dai_dien[ju] && chon.map_or(true, |m| j < m) && (dinh[ju] - p).length_squared() <= ds2 {
                            chon = Some(j);
                        }
                    }
                }
            }
        }
        anh_xa[i] = match chon {
            Some(j) => anh_xa[j as usize],
            None => {
                la_dai_dien[i] = true;
                moi.push(p);
                (moi.len() - 1) as u32
            }
        };
    }
    let tam_moi = tam
        .iter()
        .map(|t| t.map(|i| anh_xa[i as usize]))
        .filter(|t| t[0] != t[1] && t[1] != t[2] && t[2] != t[0])
        .collect();
    (moi, tam_moi, anh_xa)
}
