//! Vị trí đỉnh dùng CHUNG giữa các luồng (gói song song VAI-1.9): mỗi đỉnh 3 × `AtomicU32` (bit f32),
//! đọc/ghi `Relaxed` (trên x86-64 là lệnh mov thường — không tốn thêm). Đồng bộ giữa các pha do rào chắn
//! (`nhom_luong`) lo; trong một pha song song mỗi đỉnh chỉ một luồng chạm (tô màu) → không đua dữ liệu,
//! không cần `unsafe`.

use crate::kieu::Vec3;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

/// Một đỉnh: bit f32 của x, y, z.
pub type O = [AtomicU32; 3];

#[inline(always)]
pub fn lay(x: &[O], i: usize) -> Vec3 {
    let o = &x[i];
    Vec3::new(f32::from_bits(o[0].load(Relaxed)), f32::from_bits(o[1].load(Relaxed)), f32::from_bits(o[2].load(Relaxed)))
}

#[inline(always)]
pub fn dat(x: &[O], i: usize, p: Vec3) {
    let o = &x[i];
    o[0].store(p.x.to_bits(), Relaxed);
    o[1].store(p.y.to_bits(), Relaxed);
    o[2].store(p.z.to_bits(), Relaxed);
}

/// Kho vị trí cho nhân giải: mảng thường (`[Vec3]`, luồng chính) hoặc mảng chung (`Chung`, nhiều luồng).
/// Nhân viết GENERIC theo `Kho` → cùng một mã, cùng phép tính, cùng bit ở cả hai kho.
pub trait Kho {
    fn lay(&self, i: usize) -> Vec3;
    fn dat(&mut self, i: usize, p: Vec3);
}

impl Kho for [Vec3] {
    #[inline(always)]
    fn lay(&self, i: usize) -> Vec3 {
        self[i]
    }
    #[inline(always)]
    fn dat(&mut self, i: usize, p: Vec3) {
        self[i] = p;
    }
}

/// Mảng chung nhìn như `Kho` (mỗi luồng giữ một bản sao tham chiếu).
#[derive(Clone, Copy)]
pub struct Chung<'a>(pub &'a [O]);

impl Kho for Chung<'_> {
    #[inline(always)]
    fn lay(&self, i: usize) -> Vec3 {
        lay(self.0, i)
    }
    #[inline(always)]
    fn dat(&mut self, i: usize, p: Vec3) {
        dat(self.0, i, p)
    }
}

/// `x` nhìn như mảng chung (không chép) trong lúc nhiều luồng cùng giải.
pub fn chung(x: &mut [Vec3]) -> Chung<'_> {
    const { assert!(size_of::<Vec3>() == size_of::<O>() && align_of::<Vec3>() == align_of::<O>()) };
    // SAFETY: `Vec3` là repr(C) ba f32, `O` là ba AtomicU32: cùng cỡ, cùng căn hàng, mọi dãy bit đều hợp lệ; `&mut` bảo đảm
    // không ai khác đọc/ghi `x` không qua atomic trong thời gian mượn.
    Chung(unsafe { std::slice::from_raw_parts(x.as_mut_ptr().cast::<O>(), x.len()) })
}

/// Đổi kích thước (giữ nội dung cũ ở phần chung).
pub fn doi_co(x: &mut Vec<O>, n: usize) {
    x.resize_with(n, || [AtomicU32::new(0), AtomicU32::new(0), AtomicU32::new(0)]);
}

/// Chép `nguon` vào `x` (cùng độ dài).
pub fn chep_vao(x: &[O], nguon: &[Vec3]) {
    nguon.iter().enumerate().for_each(|(i, &p)| dat(x, i, p));
}

/// Chép `x` ra `dich` (cùng độ dài).
pub fn chep_ra(x: &[O], dich: &mut [Vec3]) {
    dich.iter_mut().enumerate().for_each(|(i, p)| *p = lay(x, i));
}

/// Tạo từ mảng Vec3 (cho test và bản tham chiếu).
pub fn tu_vec(p: &[Vec3]) -> Vec<O> {
    let mut x = Vec::new();
    doi_co(&mut x, p.len());
    chep_vao(&x, p);
    x
}

/// Ra mảng Vec3.
pub fn ra_vec(x: &[O]) -> Vec<Vec3> {
    let mut p = vec![Vec3::ZERO; x.len()];
    chep_ra(x, &mut p);
    p
}
