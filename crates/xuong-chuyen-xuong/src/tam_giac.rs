//! Điểm gần nhất trên một tam giác kèm toạ độ trọng tâm (Ericson, "Real-Time Collision Detection" §5.1.5).

use glam::Vec3;

/// Điểm của tam giác (a, b, c) gần `p` nhất: trả (bình phương khoảng cách, [u, v, w]) với điểm = u·a + v·b + w·c,
/// u + v + w = 1, mọi hệ số ≥ 0. Tam giác suy biến vẫn cho kết quả hữu hạn (rơi về cạnh/đỉnh).
pub fn gan_nhat(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> (f32, [f32; 3]) {
    let ab = b - a;
    let ac = c - a;
    let ap = p - a;
    let d1 = ab.dot(ap);
    let d2 = ac.dot(ap);
    let bc = |u: f32, v: f32, w: f32| ((u * a + v * b + w * c - p).length_squared(), [u, v, w]);
    if d1 <= 0.0 && d2 <= 0.0 {
        return bc(1.0, 0.0, 0.0);
    }
    let bp = p - b;
    let d3 = ab.dot(bp);
    let d4 = ac.dot(bp);
    if d3 >= 0.0 && d4 <= d3 {
        return bc(0.0, 1.0, 0.0);
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = d1 / (d1 - d3);
        return bc(1.0 - v, v, 0.0);
    }
    let cp = p - c;
    let d5 = ab.dot(cp);
    let d6 = ac.dot(cp);
    if d6 >= 0.0 && d5 <= d6 {
        return bc(0.0, 0.0, 1.0);
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let w = d2 / (d2 - d6);
        return bc(1.0 - w, 0.0, w);
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return bc(0.0, 1.0 - w, w);
    }
    let mau = va + vb + vc;
    if mau.abs() <= f32::MIN_POSITIVE {
        // Suy biến số học (không nên tới vì tam giác suy biến đã rơi vào nhánh cạnh/đỉnh ở trên).
        return bc(1.0, 0.0, 0.0);
    }
    let v = vb / mau;
    let w = vc / mau;
    bc(1.0 - v - w, v, w)
}
