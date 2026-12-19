//! Nội suy ChuyenDong: slerp/nlerp chọn bán cầu, lấy mẫu tại giây, đổi fps. Tính nội bộ f64, ép f32 ở đầu ra
//! (KIEN_TRUC #6); bản f32 của slerp dùng thẳng `xuong_kieu::toan::slerp_ngan` (KIEN_TRUC #14).
//!
//! QUY ƯỚC THỜI GIAN (chốt ở DONG-5.1):
//! - Khung k nằm ở thời điểm k / fps. "Vị trí khung" u = giây · fps.
//! - Clip lặp (`lap`): dài F / fps; sau khung F−1 nối về khung 0 (u lấy modulo F) → mối nối liền mạch.
//! - Clip không lặp: dài (F − 1) / fps; u kẹp vào [0, F − 1] (trước đầu = khung 0, sau cuối = khung cuối).
//! - u cách số nguyên ≤ `NGUONG_KHUNG` (1e-9 khung) được coi là khung nguyên và trả Y NGUYÊN dữ liệu f32
//!   (bằng từng bit) — nhờ đó khứ hồi 30→60→30 khôi phục đúng từng bit.

use crate::kieu::{ChuyenDong, TuThe, Q};
use glam::{DVec3, Quat};
use xuong_kieu::kieu::Trs;

/// Sai lệch tối đa (đơn vị khung) để coi vị trí là khung nguyên.
pub const NGUONG_KHUNG: f64 = 1e-9;

/// Độ dài clip (giây): lặp kín F / fps, không lặp (F − 1) / fps; fps ≤ 0, F = 0 → 0.
pub fn thoi_luong(cd: &ChuyenDong) -> f64 {
    let fps = cd.fps as f64;
    if !(fps.is_finite() && fps > 0.0) || cd.so_khung == 0 {
        return 0.0;
    }
    let khoang = if cd.lap { cd.so_khung } else { cd.so_khung - 1 };
    khoang as f64 / fps
}

/// Slerp đường ngắn (đổi dấu b nếu a·b < 0), f64. t ≤ 0 → a; t ≥ 1 → b (đã chọn dấu cùng bán cầu với a).
/// Góc tính bằng 2·atan2(|a−b|, |a+b|) (ổn định gần 0); góc rất nhỏ → nlerp. Kết quả đã chuẩn hoá.
pub fn slerp_ban_cau(a: Q, b: Q, t: f64) -> Q {
    let b = if a.dot(b) < 0.0 { -b } else { b };
    if t <= 0.0 {
        return a;
    }
    if t >= 1.0 {
        return b;
    }
    let goc = 2.0 * (a - b).length().atan2((a + b).length());
    let s = goc.sin();
    if s < 1e-12 {
        return nlerp_ban_cau(a, b, t);
    }
    let (w0, w1) = (((1.0 - t) * goc).sin() / s, (t * goc).sin() / s);
    (a * w0 + b * w1).normalize()
}

/// Nlerp chọn bán cầu (chuẩn hoá), f64 — rẻ hơn slerp cho trộn nhiều clip. Tổng bằng 0 (không xảy ra sau khi
/// chọn bán cầu với q đơn vị) → trả a.
pub fn nlerp_ban_cau(a: Q, b: Q, t: f64) -> Q {
    let b = if a.dot(b) < 0.0 { -b } else { b };
    let q = a * (1.0 - t) + b * t;
    let n = q.length();
    if n > 1e-300 && n.is_finite() {
        q * (1.0 / n)
    } else {
        a
    }
}

/// Bản f32 cho nơi gọi đang ở f32: đúng `toan::slerp_ngan` của lõi (không lặp thuật toán, KIEN_TRUC #14).
pub fn slerp_ban_cau_f32(a: Quat, b: Quat, t: f32) -> Quat {
    xuong_kieu::toan::slerp_ngan(a, b, t)
}

/// Mẫu tại thời điểm `giay` (lặp kín: modulo thời lượng; không lặp: kẹp). LƯU Ý: `TuThe.cuc_bo[b]` chứa ĐỘ LỆCH
/// của ChuyenDong (r = xoay[f,b], t = tinh_tien[f,b], s = 1), KHÔNG phải TRS tuyệt đối; `hinh` theo thứ tự `cd.hinh`.
/// fps ≤ 0 hoặc giây không hữu hạn → coi như giây 0. F = 0 → mọi xương đơn vị, nút gạt 0.
pub fn lay_mau(cd: &ChuyenDong, giay: f64) -> TuThe {
    let fps = cd.fps as f64;
    let u = if fps.is_finite() && fps > 0.0 && giay.is_finite() { giay * fps } else { 0.0 };
    mau_tai_vi_tri(cd, u)
}

/// Hai khung kề và phần lẻ tại vị trí u (đã quấn/kẹp). Phần lẻ = 0 nghĩa là đúng khung `i`.
fn hai_khung(cd: &ChuyenDong, u: f64) -> (usize, usize, f64) {
    let f = cd.so_khung;
    let fm = f as f64;
    let mut u = if cd.lap { u.rem_euclid(fm) } else { u.clamp(0.0, fm - 1.0) };
    let tron = u.round();
    if (u - tron).abs() <= NGUONG_KHUNG {
        u = tron;
    }
    let mut i = u.floor() as usize;
    let mut a = u - i as f64;
    if i >= f {
        // u quấn đúng bằng F (làm tròn) → khung 0 của vòng sau.
        i = if cd.lap { 0 } else { f - 1 };
        a = 0.0;
    }
    let j = if cd.lap { (i + 1) % f } else { (i + 1).min(f - 1) };
    // Hai khung trùng nhau (clip 1 khung lặp) → trả y nguyên khung, không nội suy.
    (i, j, if i == j { 0.0 } else { a })
}

/// Lấy mẫu tại vị trí khung u (u = giây · fps).
fn mau_tai_vi_tri(cd: &ChuyenDong, u: f64) -> TuThe {
    let nb = cd.so_xuong;
    if cd.so_khung == 0 {
        return TuThe { cuc_bo: vec![Trs::DON_VI; nb], hinh: vec![0.0; cd.hinh.len()] };
    }
    let (i, j, a) = hai_khung(cd, u);
    let cuc_bo = (0..nb)
        .map(|b| {
            let mut tr = Trs::DON_VI;
            let (oi, oj) = (cd.o(i, b), cd.o(j, b));
            if a == 0.0 {
                tr.r = cd.xoay[oi];
                tr.t = cd.tinh_tien[oi];
            } else {
                let q = slerp_ban_cau(cd.xoay[oi].as_dquat(), cd.xoay[oj].as_dquat(), a);
                tr.r = q.as_quat();
                let (ti, tj): (DVec3, DVec3) = (cd.tinh_tien[oi].as_dvec3(), cd.tinh_tien[oj].as_dvec3());
                tr.t = ti.lerp(tj, a).as_vec3();
            }
            tr
        })
        .collect();
    let hinh = cd
        .hinh
        .iter()
        .map(|(_, v)| if a == 0.0 { v[i] } else { (v[i] as f64 * (1.0 - a) + v[j] as f64 * a) as f32 })
        .collect();
    TuThe { cuc_bo, hinh }
}

/// Lấy mẫu lại ở `fps` mới. Giữ `ten`, `lap`, `meta`, tên/thứ tự kênh `hinh`.
/// - Lặp: F' = max(1, round(F · fps'/fps)); khung k' lấy ở u = k'·F/F' → vòng lặp vẫn kín, độ dài mới F'/fps'
///   (lệch ≤ ½ khung mới khi F·fps'/fps không nguyên — tốc độ co giãn rất nhẹ thay vì hở mối nối).
/// - Không lặp: F' = round((F−1)·fps'/fps) + 1; khung k' ở u = k'·(F−1)/(F'−1) → giữ đúng khung đầu và cuối.
/// - fps' ≤ 0/không hữu hạn hoặc F = 0 → trả bản sao (F = 0: chỉ đổi fps).
///
/// GHI CHÚ: meta là chuỗi JSON tự do; khoá nào tính theo SỐ KHUNG (vd mốc chạm chân theo khung) KHÔNG được
/// tự quy đổi — nơi ghi meta nên dùng giây, hoặc tự đổi sau khi gọi hàm này.
pub fn doi_fps(cd: &ChuyenDong, fps: f64) -> ChuyenDong {
    let cu = cd.fps as f64;
    if !(fps.is_finite() && fps > 0.0 && cu.is_finite() && cu > 0.0) {
        return cd.clone();
    }
    let mut ra = ChuyenDong { fps: fps as f32, xoay: Vec::new(), tinh_tien: Vec::new(), ..cd.clone() };
    let f = cd.so_khung;
    if f == 0 {
        return ra;
    }
    let (f_moi, buoc) = if cd.lap {
        let n = ((f as f64 * fps / cu).round() as usize).max(1);
        (n, f as f64 / n as f64)
    } else {
        let n = ((f - 1) as f64 * fps / cu).round() as usize + 1;
        (n, if n > 1 { (f - 1) as f64 / (n - 1) as f64 } else { 0.0 })
    };
    ra.so_khung = f_moi;
    ra.xoay.reserve(f_moi * cd.so_xuong);
    ra.tinh_tien.reserve(f_moi * cd.so_xuong);
    for (_, v) in ra.hinh.iter_mut() {
        v.clear();
    }
    for k in 0..f_moi {
        let m = mau_tai_vi_tri(cd, k as f64 * buoc);
        for tr in &m.cuc_bo {
            ra.xoay.push(tr.r);
            ra.tinh_tien.push(tr.t);
        }
        for ((_, v), x) in ra.hinh.iter_mut().zip(m.hinh) {
            v.push(x);
        }
    }
    ra
}
