//! Đẩy mảnh Cứng ra khỏi thân ở dáng nghỉ (cuối `mac_nghi`). Chọn (a) tịnh tiến cả mảnh theo pháp tuyến trung bình của
//! các đỉnh đang xuyên, lặp vài vòng: giữ nguyên hình mảnh (mũ, giày không méo) và chỉ cần `TruongKc`; (b) co giãn đều
//! đổi kích thước mảnh và cần chọn tâm. Mỗi vòng dời (xuyên sâu nhất + `KHOANG_HO`); tổng dời ≤ `NGUONG_XA_THAN`
//! (quá xa thì `loc_manh_hong` đã loại mảnh).
//! DỰ PHÒNG (b): mảnh ôm quanh thân (mũ) thì tịnh tiến không giải được → nở đều quanh TÂM HỘP BAO (không lệch theo mật độ
//! đỉnh như trọng tâm), hệ số tăng từng `BUOC_NO`, nhận hệ số nhỏ nhất hết xuyên (+ `KHOANG_HO` ở đỉnh xa tâm nhất); trần
//! hệ số sao cho không đỉnh nào dời quá `NGUONG_XA_THAN`; chỉ nhận nếu số đỉnh xuyên giảm ≥ một nửa (giảm lẻ tẻ mà nở cả mảnh thì hại hơn lợi: đo mũ váy 32 → 30 đỉnh nhưng p50 áo–thân 34,8 → 42,3 mm). Không bước nào giảm được số đỉnh xuyên (mảnh ôm khít thân) → không dời, chỉ báo (`sau` = `truoc`), không panic.

use crate::kiem_dau_vao::NGUONG_XA_THAN;
use crate::kieu::{BoDo, LoaiManh, TruongKc, Vec3, KHOANG_HO};

const VONG_MAX: usize = 8;
const BUOC_NO: f32 = 0.002;

/// Kết quả một mảnh bị đẩy: tên, tổng dời (m), số đỉnh xuyên trước → sau.
#[derive(Clone, Debug, PartialEq)]
pub struct BaoDay {
    pub ten: String,
    pub doi: Vec3,
    pub truoc: usize,
    pub sau: usize,
    /// Hệ số nở đều đã áp (1 = không nở).
    pub he_no: f32,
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

/// Tịnh tiến (a): trả (tổng dời, số đo xuyên còn lại).
fn tinh_tien(dinh: &[Vec3], kc: &dyn TruongKc) -> (Vec3, (usize, Vec3, f32)) {
    let (mut cur, mut tong) = (do_xuyen(dinh, Vec3::ZERO, kc), Vec3::ZERO);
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
            let r = do_xuyen(dinh, t, kc);
            (r.0 < cur.0).then_some((t, r))
        }).min_by_key(|(_, r)| r.0);
        match tot {
            Some((t, r)) => (tong, cur) = (t, r),
            None => break,
        }
    }
    (tong, cur)
}

/// Nở đều (b) quanh tâm hộp bao của `dinh` (đã dời): trả (hệ số, tâm, số xuyên) nếu giảm được số đỉnh xuyên dưới `n0`.
fn no_deu(dinh: &[Vec3], kc: &dyn TruongKc, n0: usize) -> Option<(f32, Vec3, usize)> {
    let (lo, hi) = dinh.iter().filter(|p| p.is_finite()).fold((Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)), |a, p| (a.0.min(*p), a.1.max(*p)));
    let tam = (lo + hi) * 0.5;
    let r = dinh.iter().filter(|p| p.is_finite()).map(|p| (*p - tam).length()).fold(0.0f32, f32::max);
    if !(r > 1e-6) {
        return None;
    }
    let tran = (NGUONG_XA_THAN / r / BUOC_NO) as usize;
    let dem = |he: f32| {
        let q: Vec<Vec3> = dinh.iter().map(|p| tam + (*p - tam) * he).collect();
        do_xuyen(&q, Vec3::ZERO, kc).0
    };
    let mut tot: Option<(f32, usize)> = None;
    for i in 1..=tran {
        let he = 1.0 + BUOC_NO * i as f32;
        let n = dem(he);
        if n * 2 <= n0 && tot.map_or(true, |(_, nt)| n < nt) {
            tot = Some((he, n));
        }
        if n == 0 {
            break;
        }
    }
    let (he, n) = tot?;
    let he = if n == 0 { (he + KHOANG_HO / r).min(1.0 + NGUONG_XA_THAN / r) } else { he };
    Some((he, tam, if n == 0 { dem(he) } else { n }))
}

/// Với mỗi mảnh Cứng còn đỉnh xuyên thân: dời cứng, không đủ thì nở đều. Trả báo cáo các mảnh bị đổi (hoặc không giải được).
pub fn day_cung_nghi(bo: &mut BoDo, kc: &dyn TruongKc) -> Vec<BaoDay> {
    let mut ra = Vec::new();
    for m in bo.manh.iter_mut().filter(|m| m.loai == LoaiManh::Cung) {
        let truoc = do_xuyen(&m.dinh, Vec3::ZERO, kc).0;
        if truoc == 0 {
            continue;
        }
        let (mut tong, cur) = tinh_tien(&m.dinh, kc);
        let (mut sau, mut he_no) = (cur.0, 1.0);
        if sau == 0 {
            m.dinh.iter_mut().for_each(|p| *p += tong);
        } else {
            // Nở từ vị trí gốc (không tịnh tiến) vì tịnh tiến không đủ; nếu tịnh tiến đã giảm đỉnh xuyên thì nở từ đó.
            let dich = if cur.0 < truoc { tong } else { Vec3::ZERO };
            let d: Vec<Vec3> = m.dinh.iter().map(|p| *p + dich).collect();
            let n0 = if cur.0 < truoc { cur.0 } else { truoc };
            if let Some((he, t, n)) = no_deu(&d, kc, n0) {
                (he_no, sau, tong) = (he, n, dich);
                m.dinh.iter_mut().for_each(|p| *p = t + (*p + dich - t) * he);
            } else if cur.0 < truoc {
                m.dinh.iter_mut().for_each(|p| *p += tong);
            } else {
                tong = Vec3::ZERO;
            }
        }
        ra.push(BaoDay { ten: m.ten.clone(), doi: tong, truoc, sau, he_no });
    }
    ra
}
