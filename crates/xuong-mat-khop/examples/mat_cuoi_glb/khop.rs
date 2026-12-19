//! Ánh xạ đỉnh rig mặt → đỉnh GLB theo luật chung (khớp vị trí nghỉ) và pháp tuyến cục bộ.

use std::collections::HashMap;
use xuong_kieu::kieu::Vec3;

/// Dung sai khớp vị trí nghỉ (m).
pub const DUNG_SAI: f32 = 1e-5;
const O: f32 = 1e-4;

pub struct AnhXa {
    /// Cặp (đỉnh rig, đỉnh GLB): một đỉnh rig có thể ứng nhiều đỉnh GLB (đường may tách đỉnh).
    pub cap: Vec<(usize, usize)>,
    /// "đồng nhất" (cùng chỉ số) hoặc "theo vị trí".
    pub cach: &'static str,
    /// Lệch vị trí nghỉ lớn nhất trên các cặp (m).
    pub lech_max: f32,
}

fn o(p: Vec3) -> (i64, i64, i64) {
    ((p.x / O).floor() as i64, (p.y / O).floor() as i64, (p.z / O).floor() as i64)
}

/// Ánh xạ các đỉnh `can` của rig (vị trí nghỉ `rig`) sang đỉnh GLB (`glb`). Thử chỉ số đồng nhất trước; không khớp
/// thì tìm theo vị trí (lưới băm ô 0,1 mm, nhận mọi đỉnh GLB trong `DUNG_SAI`). Đỉnh rig nào không có cặp → lỗi.
pub fn anh_xa(rig: &[Vec3], glb: &[Vec3], can: &[usize]) -> Result<AnhXa, String> {
    if rig.len() == glb.len() {
        let lech = can.iter().map(|&i| rig[i].distance(glb[i])).fold(0.0f32, f32::max);
        if lech <= DUNG_SAI {
            return Ok(AnhXa { cap: can.iter().map(|&i| (i, i)).collect(), cach: "đồng nhất", lech_max: lech });
        }
    }
    let mut bang: HashMap<(i64, i64, i64), Vec<usize>> = HashMap::new();
    glb.iter().enumerate().for_each(|(j, p)| bang.entry(o(*p)).or_default().push(j));
    let (mut cap, mut lech_max, mut thieu) = (Vec::new(), 0.0f32, Vec::new());
    for &i in can {
        let (a, b, c) = o(rig[i]);
        let mut co = false;
        let ke = (a - 1..=a + 1).flat_map(|x| (b - 1..=b + 1).flat_map(move |y| (c - 1..=c + 1).map(move |z| (x, y, z))));
        for k in ke {
            for &j in bang.get(&k).map_or(&[][..], |v| v.as_slice()) {
                let d = rig[i].distance(glb[j]);
                if d <= DUNG_SAI {
                    cap.push((i, j));
                    lech_max = lech_max.max(d);
                    co = true;
                }
            }
        }
        if !co {
            thieu.push(i);
        }
    }
    if !thieu.is_empty() {
        return Err(format!("{} / {} đỉnh mặt cần dời không tìm được đỉnh GLB trong {} mm (vd đỉnh rig {:?}) — lưới GLB không cùng nguồn với rig mặt; DỪNG", thieu.len(), can.len(), DUNG_SAI * 1e3, &thieu[..thieu.len().min(5)]));
    }
    Ok(AnhXa { cap, cach: "theo vị trí", lech_max })
}

/// Pháp tuyến theo diện tích (cùng cách bộ xuất GLB, XUAT-2.5) — `xuong_kieu::lbs::phap_tuyen`.
pub fn phap(dinh: &[Vec3], tam: &[[u32; 3]]) -> Vec<Vec3> {
    let mut ra = Vec::new();
    xuong_kieu::lbs::phap_tuyen(dinh, tam, &mut ra);
    ra
}

/// Đỉnh GLB có ít nhất một tam giác kề chứa đỉnh đã dời (pháp tuyến cần tính lại).
pub fn dinh_doi_phap(tam: &[[u32; 3]], doi: &[bool]) -> Vec<bool> {
    let mut ra = vec![false; doi.len()];
    for t in tam.iter().filter(|t| t.iter().any(|&i| doi[i as usize])) {
        t.iter().for_each(|&i| ra[i as usize] = true);
    }
    ra
}
