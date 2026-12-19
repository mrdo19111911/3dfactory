//! Nút gạt hình dáng (morph) cho đỉnh mới của lưới đã chia nhỏ (dùng khi xuất). Hợp đồng: `ke_hoach/bao_cao/dot_1812d/GIAO_DIEN_XUAT.md`
//! (X-3, "cách B"): delta đỉnh mới = `dat_dinh(nghỉ + delta) − dat_dinh(nghỉ)`, chỉ giữ |Δ| ≥ 1e-7 m (thưa).
use xuong_chia::BangChia;
use xuong_kieu::kieu::{Hinh, Vec3};

/// Bình phương ngưỡng bỏ delta (1e-7 m), như `xuat_mat::them_hinh`.
const NGUONG2: f32 = 1e-14;

/// Bộ nhớ tạm dùng lại giữa các nút gạt (không cấp phát lại mỗi lần).
#[derive(Default)]
pub(crate) struct BoNho {
    vao: Vec<Vec3>,
    ra: Vec<Vec3>,
    phap: Vec<Vec3>,
}

/// Vị trí mọi đỉnh (gốc + mới) của lưới đã chia ở hình nghỉ.
pub(crate) fn dat_nghi(bang: &BangChia, dinh_nghi: &[Vec3]) -> Vec<Vec3> {
    let (mut ra, mut phap) = (Vec::new(), Vec::new());
    bang.dat_dinh(dinh_nghi, &[], &mut ra, &mut phap);
    ra
}

/// Delta của các ĐỈNH MỚI cho nút gạt có (chỉ số cục bộ < so_dinh_goc, delta) = `(chi_so, delta)`:
/// trả (k = thứ tự đỉnh mới, delta), k tăng ngặt. `nghi_chia` = `dat_nghi(bang, dinh_nghi)`.
/// Vị trí `dat_dinh` không phụ thuộc pháp tuyến nên truyền pháp tuyến rỗng.
pub(crate) fn delta_dinh_moi(
    bang: &BangChia,
    dinh_nghi: &[Vec3],
    nghi_chia: &[Vec3],
    chi_so: &[u32],
    delta: &[Vec3],
    bo: &mut BoNho,
) -> (Vec<u32>, Vec<Vec3>) {
    let n = bang.so_dinh_goc as usize;
    let (mut k_ra, mut d_ra) = (Vec::new(), Vec::new());
    if bang.khong_chia() || chi_so.is_empty() {
        return (k_ra, d_ra);
    }
    bo.vao.clear();
    bo.vao.extend_from_slice(&dinh_nghi[..dinh_nghi.len().min(n)]);
    bo.vao.resize(n, Vec3::ZERO);
    for (&i, d) in chi_so.iter().zip(delta) {
        if let Some(p) = bo.vao.get_mut(i as usize) {
            *p += *d;
        }
    }
    bang.dat_dinh(&bo.vao, &[], &mut bo.ra, &mut bo.phap);
    for (k, (p, q)) in bo.ra[n..].iter().zip(&nghi_chia[n..]).enumerate() {
        let d = *p - *q;
        if d.length_squared() > NGUONG2 {
            k_ra.push(k as u32);
            d_ra.push(d);
        }
    }
    (k_ra, d_ra)
}

/// Nút gạt của lưới đã chia: phần đỉnh gốc (chỉ số < so_dinh_goc) chép nguyên, thêm đỉnh mới (chỉ số so_dinh_goc + k)
/// theo cách B; chỉ số vẫn tăng ngặt. Nút gạt không chạm đỉnh nào → rỗng cùng tên.
pub fn noi_suy_hinh(bang: &BangChia, dinh_nghi: &[Vec3], h: &Hinh) -> Hinh {
    let n = bang.so_dinh_goc;
    let het = h.chi_so.partition_point(|&i| i < n).min(h.delta.len());
    let mut ra = Hinh { ten: h.ten.clone(), chi_so: h.chi_so[..het].to_vec(), delta: h.delta[..het].to_vec() };
    if het == 0 || bang.khong_chia() {
        return ra;
    }
    let nghi = dat_nghi(bang, dinh_nghi);
    let (k, d) = delta_dinh_moi(bang, dinh_nghi, &nghi, &ra.chi_so, &ra.delta, &mut BoNho::default());
    ra.chi_so.extend(k.iter().map(|&k| n + k));
    ra.delta.extend(d);
    ra
}
