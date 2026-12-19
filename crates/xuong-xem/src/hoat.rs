//! Lấy mẫu hoạt ảnh đã lấy mẫu đều: lặp kín, nội suy giữa hai khung kề.
//! Thuật toán là của lõi (`xuong_kieu::doi_hoat::lay_mau_nghi`, KIEN_TRUC §5 #14); ở đây chỉ thêm lớp
//! chịu lỗi để dữ liệu hỏng (kênh ngắn hơn `so_khung`) không làm panic như hàm lõi.

use crate::kieu::{HoatAnh, NhanVat, Trs, TuThe};
use std::borrow::Cow;
use std::cell::RefCell;
use xuong_kieu::doi_hoat::lay_mau_nghi;

thread_local! {
    /// TRS nghỉ của từng xương, dùng lại giữa các khung để `lay_mau` không cấp phát.
    static NGHI: RefCell<Vec<Trs>> = const { RefCell::new(Vec::new()) };
}

/// Vị trí trong hoạt ảnh: (khung trước, khung sau, tỉ lệ 0..1 giữa hai khung). None = không lấy mẫu được.
/// Giữ cho API cũ; `lay_mau` dùng cách tính của lõi (bắt đúng khung khi sát ≤ 1e-4 khung).
pub fn vi_tri_khung(ha: &HoatAnh, giay: f32) -> Option<(usize, usize, f32)> {
    let n = ha.so_khung;
    if n == 0 || !(ha.fps > 0.0) || !giay.is_finite() {
        return None;
    }
    let f = (giay * ha.fps).rem_euclid(n as f32);
    let k0 = f.floor() as usize;
    if k0 >= n {
        // rem_euclid có thể làm tròn lên đúng n khi f âm rất nhỏ
        return Some((0, 1 % n, 0.0));
    }
    Some((k0, (k0 + 1) % n, f - k0 as f32))
}

/// Mọi kênh (t/r/s, nút gạt) đủ `so_khung` giá trị — điều kiện để hàm lõi không panic.
fn du_khung(ha: &HoatAnh) -> bool {
    fn du<T>(v: &Option<Vec<T>>, n: usize) -> bool {
        v.as_ref().map_or(true, |v| v.len() >= n)
    }
    let n = ha.so_khung;
    ha.kenh.iter().all(|k| du(&k.t, n) && du(&k.r, n) && du(&k.s, n)) && ha.hinh.iter().all(|(_, v)| v.len() >= n)
}

/// Bản đã bỏ kênh thiếu khung (chỉ dựng khi dữ liệu hỏng): kênh đó coi như không có → giữ giá trị nghỉ.
fn bo_kenh_thieu(ha: &HoatAnh) -> HoatAnh {
    let n = ha.so_khung;
    let mut ra = ha.clone();
    for k in &mut ra.kenh {
        k.t = k.t.take().filter(|v| v.len() >= n);
        k.r = k.r.take().filter(|v| v.len() >= n);
        k.s = k.s.take().filter(|v| v.len() >= n);
    }
    ra.hinh.retain(|(_, v)| v.len() >= n);
    ra
}

/// Tư thế tại `giay` (lặp kín, nội suy giữa hai khung kề; xoay theo đường ngắn). Xương/nút gạt không có
/// kênh giữ giá trị nghỉ. `ra` được dùng lại: không cấp phát khi sức chứa đã đủ.
pub fn lay_mau(nv: &NhanVat, ha: &HoatAnh, giay: f32, ra: &mut TuThe) {
    let ha: Cow<HoatAnh> = if du_khung(ha) { Cow::Borrowed(ha) } else { Cow::Owned(bo_kenh_thieu(ha)) };
    NGHI.with(|o| {
        let mut nghi = o.borrow_mut();
        nghi.clear();
        nghi.extend(nv.xuong.iter().map(|x| x.nghi));
        lay_mau_nghi(&nghi, nv.hinh.len(), &ha, giay, ra);
    });
}
