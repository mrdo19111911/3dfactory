//! Đẩy áo cho MỘT TẬP đỉnh (VAI-2.7, phục vụ `bam_om`): cùng phép tính từng đỉnh như `DayAoNhanh::day_voi` (pha 1 đi
//! bộ + đẩy theo mặt phẳng, pha 2 đẩy chính xác khi thân có tam giác nguy), nhưng chỉ trên các đỉnh trong `ds` — dùng
//! khi trong cùng một khung (thân không đổi) chỉ vài đỉnh vừa bị dời: đỉnh không dời vẫn đúng như lần đẩy trước.
//! Mỗi đỉnh độc lập, tuần tự theo thứ tự `ds` → tất định; kết quả từng đỉnh trùng bit với `day_voi` trên cùng đầu vào.

use crate::day_ao::di_bo;
use crate::kieu::{DayAoNhanh, Vec3};
use crate::nep_gap::day_chinh_xac;
use crate::than_khung::{khoang_nguy, ThanKhung};

/// Đẩy các đỉnh `ds` của `dinh_ao` ra khỏi thân khung `than` (đã `chuan_bi(than_dinh, than_tam, offset)`); dùng và
/// cập nhật tam giác đi bộ `d.tam_dinh` của chính các đỉnh đó. Trả số đỉnh đã dời.
pub fn day_tap(d: &mut DayAoNhanh, dinh_ao: &mut [Vec3], ds: &[u32], than: &ThanKhung, than_dinh: &[Vec3], than_tam: &[[u32; 3]]) -> u32 {
    let (offset, nguy) = (than.offset, than.co_nguy());
    let m = khoang_nguy(offset);
    let mut so = 0;
    for &i in ds {
        let (i, p0) = (i as usize, dinh_ao[i as usize]);
        if !p0.is_finite() {
            continue;
        }
        let t = &mut d.tam_dinh[i];
        let (mut q, kc, _) = di_bo(p0, t, &d.ke, &than.mat, than_dinh, than_tam, offset);
        if !q.is_finite() {
            continue;
        }
        if nguy && kc.is_finite() {
            let tam_xet = if kc <= 0.5 * m { kc } else { 2.0 * kc + m };
            if !than.o.an_toan(q, tam_xet) {
                let (r, _) = day_chinh_xac(q, kc, t, than, than_dinh, than_tam, offset);
                if r.is_finite() {
                    q = r;
                }
            }
        }
        so += (q != p0) as u32;
        dinh_ao[i] = q;
    }
    so
}
