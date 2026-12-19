//! Đẩy mảnh Cứng ra khỏi thân ở dáng nghỉ (cuối `mac_nghi`). Chọn (a) tịnh tiến cả mảnh theo pháp tuyến trung bình của
//! các đỉnh đang xuyên, lặp vài vòng: giữ nguyên hình mảnh (mũ, giày không méo) và chỉ cần `TruongKc`; (b) co giãn đều
//! đổi kích thước mảnh và cần chọn tâm. Mỗi vòng dời (xuyên sâu nhất + `KHOANG_HO`); tổng dời ≤ `NGUONG_XA_THAN`
//! (quá xa thì `loc_manh_hong` đã loại mảnh). Không bước nào giảm được số đỉnh xuyên (mảnh ôm khít thân) → không dời, chỉ báo (`sau` = `truoc`), không panic.

use crate::kiem_dau_vao::NGUONG_XA_THAN;
use crate::kieu::{BoDo, LoaiManh, TruongKc, Vec3, KHOANG_HO};

const VONG_MAX: usize = 8;

/// Kết quả một mảnh bị đẩy: tên, tổng dời (m), số đỉnh xuyên trước → sau.
#[derive(Clone, Debug, PartialEq)]
pub struct BaoDay {
    pub ten: String,
    pub doi: Vec3,
    pub truoc: usize,
    pub sau: usize,
}

/// (số đỉnh xuyên, pháp tuyến cộng dồn, xuyên sâu nhất) của `dinh` dời thêm `t`.
fn do_xuyen(dinh: &[Vec3], t: Vec3, kc: &dyn TruongKc) -> (usize, Vec3, f32) {
    let (mut n, mut tong, mut sau) = (0, Vec3::ZERO, 0.0f32);
    for p in dinh.iter().filter(|p| p.is_finite()) {
        let (d, h) = kc.kc(*p + t);
        if d < 0.0 {
            n += 1;
            tong += h;
            sau = sau.max(-d);
        }
    }
    (n, tong, sau)
}

/// Với mỗi mảnh Cứng còn đỉnh xuyên thân: dời cứng cả mảnh. Trả báo cáo các mảnh đã bị dời (tất định, theo thứ tự mảnh).
pub fn day_cung_nghi(bo: &mut BoDo, kc: &dyn TruongKc) -> Vec<BaoDay> {
    let mut ra = Vec::new();
    for m in bo.manh.iter_mut().filter(|m| m.loai == LoaiManh::Cung) {
        let mut cur = do_xuyen(&m.dinh, Vec3::ZERO, kc);
        let (truoc, mut tong) = (cur.0, Vec3::ZERO);
        for _ in 0..VONG_MAX {
            if cur.0 == 0 {
                break;
            }
            let h = if cur.1.length() > 1e-9 { cur.1.normalize() } else { Vec3::Y };
            // Thử bước đầy đủ rồi chia đôi (dời cứng có thể đẩy đỉnh khác vào thân); chỉ nhận bước làm GIẢM số đỉnh xuyên.
            let tot = [1.0f32, 0.5, 0.25, 0.125].iter().filter_map(|k| {
                let mut t = tong + h * ((cur.2 + KHOANG_HO) * k);
                if t.length() > NGUONG_XA_THAN {
                    t = t.normalize() * NGUONG_XA_THAN;
                }
                let r = do_xuyen(&m.dinh, t, kc);
                (r.0 < cur.0).then_some((t, r))
            }).min_by_key(|(_, r)| r.0);
            match tot {
                Some((t, r)) => (tong, cur) = (t, r),
                None => break,
            }
        }
        let sau_nhat = cur.0;
        let tot = tong;
        if truoc == 0 {
            continue;
        }
        if tot == Vec3::ZERO {
            ra.push(BaoDay { ten: m.ten.clone(), doi: Vec3::ZERO, truoc, sau: truoc }); // dời cứng không giúp được: chỉ báo
            continue;
        }
        m.dinh.iter_mut().for_each(|p| *p += tot);
        ra.push(BaoDay { ten: m.ten.clone(), doi: tot, truoc, sau: sau_nhat });
    }
    ra
}
