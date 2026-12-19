//! Tiếp tuyến theo UV kiểu MikkTSpace, tự viết, thuần CPU (XEM-3.2).
//!
//! Thuật toán (gần MikkTSpace, bản "một tiếp tuyến mỗi đỉnh"):
//! 1. Mỗi tam giác: hướng ∂p/∂u và ∂p/∂v_lên giải từ hai cạnh + chênh lệch UV, nhân dấu diện tích UV
//!    (KHÔNG chia cho diện tích UV → tam giác UV rất nhỏ không làm nổ độ lớn).
//! 2. Mỗi góc tam giác: chiếu hai hướng đó lên mặt phẳng ⟂ pháp tuyến đỉnh, chuẩn hoá, cộng dồn với
//!    TRỌNG SỐ GÓC tại góc đó. Chọn trọng số góc (như MikkTSpace) vì nó không phụ thuộc cách chia tam giác:
//!    một mặt chia thành nhiều tam giác nhỏ quanh đỉnh vẫn đóng góp cùng tổng góc; trọng số diện tích thì
//!    để tam giác to dài lấn át và đổi theo cách tam giác hoá.
//! 3. Gram–Schmidt với pháp tuyến rồi chuẩn hoá; w theo tổng hướng bitangent.
//!
//! QUY ƯỚC DẤU (glTF TANGENT): UV glTF có gốc trên trái, v đi XUỐNG. Bitangent B = w · (N × T) là hướng
//! v tăng theo kiểu OpenGL/Blender (v_lên = −v_glTF), tức B ≈ −∂p/∂v_glTF. Đây đúng là kết quả của
//! MikkTSpace chạy trên (u, 1 − v) — trùng `calc_tangents()` của Blender sau khi xuất glTF, và hợp bản
//! đồ pháp tuyến kiểu OpenGL (+Y xanh lá hướng lên) mà glTF quy định. Tấm phẳng nhìn +z, u theo +x,
//! v_glTF theo −y → w = +1; lật gương u → w = −1.

use crate::kieu::{Vec2, Vec3};

const DU_PHONG_N: Vec3 = Vec3::Y;

/// Tiếp tuyến mỗi đỉnh: `[x, y, z, w]` với xyz đơn vị ⟂ pháp tuyến, hướng theo ∂p/∂u; `w` = ±1 là dấu tay
/// (bitangent = w · (phap × xyz)), như glTF TANGENT (xem quy ước dấu ở đầu module). Kết quả dài đúng
/// `vi_tri.len()`, luôn hữu hạn. Dữ liệu hỏng (chỉ số ngoài mảng, mảng lệch độ dài, NaN, tam giác/UV suy
/// biến) không gây panic: phần hỏng bị bỏ qua; đỉnh không đủ dữ liệu → vectơ bất kỳ ⟂ pháp tuyến, w = 1.
pub fn tiep_tuyen(vi_tri: &[Vec3], phap: &[Vec3], uv: &[Vec2], tam: &[[u32; 3]]) -> Vec<[f32; 4]> {
    let n = vi_tri.len();
    let phap_dinh = phap_hop_le(vi_tri, phap, tam);
    let mut tong_t = vec![Vec3::ZERO; n];
    let mut tong_b = vec![Vec3::ZERO; n];
    for t in tam {
        let [a, b, c] = t.map(|i| i as usize);
        if a >= n || b >= n || c >= n || a.max(b).max(c) >= uv.len() {
            continue;
        }
        cong_tam_giac([a, b, c], vi_tri, uv, &phap_dinh, &mut tong_t, &mut tong_b);
    }
    (0..n).map(|i| ket_thuc(phap_dinh[i], tong_t[i], tong_b[i])).collect()
}

/// Pháp tuyến dùng được cho từng đỉnh: lấy `phap[i]` nếu hữu hạn và khác 0; không thì pháp tuyến mặt
/// cộng dồn (trọng số góc) từ các tam giác hợp lệ; không nữa thì +y.
fn phap_hop_le(vi_tri: &[Vec3], phap: &[Vec3], tam: &[[u32; 3]]) -> Vec<Vec3> {
    let n = vi_tri.len();
    let mut kq: Vec<Option<Vec3>> = (0..n).map(|i| phap.get(i).and_then(|p| don_vi(*p))).collect();
    if kq.iter().all(|p| p.is_some()) {
        return kq.into_iter().map(|p| p.unwrap_or(DU_PHONG_N)).collect();
    }
    let mut cong = vec![Vec3::ZERO; n];
    for t in tam {
        let [a, b, c] = t.map(|i| i as usize);
        if a >= n || b >= n || c >= n {
            continue;
        }
        let p = [vi_tri[a], vi_tri[b], vi_tri[c]];
        if let Some(nm) = don_vi((p[1] - p[0]).cross(p[2] - p[0])) {
            for (k, &i) in [a, b, c].iter().enumerate() {
                cong[i] += nm * goc_tai(p, k);
            }
        }
    }
    for (i, p) in kq.iter_mut().enumerate() {
        if p.is_none() {
            *p = don_vi(cong[i]);
        }
    }
    kq.into_iter().map(|p| p.unwrap_or(DU_PHONG_N)).collect()
}

/// Cộng đóng góp của một tam giác (chỉ số đã kiểm) vào tổng tiếp tuyến/bitangent của 3 đỉnh.
fn cong_tam_giac(
    id: [usize; 3],
    vi_tri: &[Vec3],
    uv: &[Vec2],
    phap: &[Vec3],
    tong_t: &mut [Vec3],
    tong_b: &mut [Vec3],
) {
    let p = id.map(|i| vi_tri[i]);
    // v_lên = −v_glTF (xem quy ước dấu).
    let q = id.map(|i| Vec2::new(uv[i].x, -uv[i].y));
    let (e1, e2) = (p[1] - p[0], p[2] - p[0]);
    let (d1, d2) = (q[1] - q[0], q[2] - q[0]);
    let r = d1.x * d2.y - d2.x * d1.y;
    let thang = d1.length() * d2.length();
    // UV suy biến (diện tích UV ~ 0 so với độ dài cạnh UV, tức UV thẳng hàng/trùng) hoặc NaN → bỏ.
    if !r.is_finite() || !thang.is_finite() || r.abs() <= 1e-7 * thang.max(f32::MIN_POSITIVE) {
        return;
    }
    let s = r.signum();
    let huong_t = (e1 * d2.y - e2 * d1.y) * s;
    let huong_b = (e2 * d1.x - e1 * d2.x) * s;
    for k in 0..3 {
        let w = goc_tai(p, k);
        if w <= 0.0 {
            continue;
        }
        let nk = phap[id[k]];
        if let Some(t) = don_vi(huong_t - nk * nk.dot(huong_t)) {
            tong_t[id[k]] += t * w;
        }
        if let Some(b) = don_vi(huong_b - nk * nk.dot(huong_b)) {
            tong_b[id[k]] += b * w;
        }
    }
}

/// Góc (radian) tại đỉnh thứ `k` của tam giác; 0 nếu cạnh suy biến hoặc NaN.
fn goc_tai(p: [Vec3; 3], k: usize) -> f32 {
    let a = don_vi(p[(k + 1) % 3] - p[k]);
    let b = don_vi(p[(k + 2) % 3] - p[k]);
    match (a, b) {
        (Some(a), Some(b)) => a.dot(b).clamp(-1.0, 1.0).acos(),
        _ => 0.0,
    }
}

/// Gram–Schmidt + chuẩn hoá + dấu tay; dự phòng vectơ bất kỳ ⟂ pháp tuyến khi tổng suy biến.
fn ket_thuc(nm: Vec3, tong_t: Vec3, tong_b: Vec3) -> [f32; 4] {
    let t = don_vi(tong_t - nm * nm.dot(tong_t));
    match t {
        Some(t) => {
            // Chiếu lại lần nữa cho chắc ⟂ trong f32.
            let t = don_vi(t - nm * nm.dot(t)).unwrap_or(t);
            let w = if nm.cross(t).dot(tong_b) < 0.0 { -1.0 } else { 1.0 };
            [t.x, t.y, t.z, w]
        }
        None => {
            let t = vuong_goc_bat_ky(nm);
            [t.x, t.y, t.z, 1.0]
        }
    }
}

/// Vectơ đơn vị ⟂ `n` (n đơn vị): lấy trục ít song song nhất với n rồi trực giao hoá.
fn vuong_goc_bat_ky(n: Vec3) -> Vec3 {
    let a = n.abs();
    let truc = if a.x <= a.y && a.x <= a.z {
        Vec3::X
    } else if a.y <= a.z {
        Vec3::Y
    } else {
        Vec3::Z
    };
    don_vi(truc - n * n.dot(truc)).unwrap_or(Vec3::X)
}

/// Chuẩn hoá (không phụ thuộc cỡ lưới); None nếu độ dài 0, tràn/dưới tràn số hoặc không hữu hạn.
fn don_vi(v: Vec3) -> Option<Vec3> {
    let l = v.length();
    if !(l.is_finite() && l > 0.0) {
        return None;
    }
    let u = v / l;
    (u.is_finite() && (u.length() - 1.0).abs() < 1e-4).then_some(u)
}
