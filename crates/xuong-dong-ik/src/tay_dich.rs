//! Tay với điểm đích: vai → cổ tay. Khuỷu đặt bằng `q_gap` (ĐƯỜNG CHÍNH của `xuong-dong::khop`, góc tuyệt đối
//! đúng, đoạn dưới gập về TRUOC) với góc khuỷu α giải từ tam giác vai–khuỷu–cổ tay và KẸP trong giới hạn khuỷu
//! của bảng (`gioi_han_bang`, gập so với nghỉ ∈ [−5°, 150°], chừa 1°). Sau đó xoay cả cánh tay: R1 đưa
//! vai→cổ tay (đã gập, hệ nghỉ) trùng hướng vai→đích, R2 xoắn quanh trục đó để khuỷu chìa về phía `huong_khuyu`.
//! Mọi phép quay viết theo hướng THẾ GIỚI rồi `dat_delta` đổi về cục bộ (không dựa vào roll xương).

use crate::kieu::{Ben, BoKhung, ChuyenDong, LoiDong, TenVrm, LEN, M3, Q, TRUOC, V3};
use xuong_dong::huong::{dau_nghi, q_truc};
use xuong_dong::khop::{goc_gap_diem, q_gap_diem};
use xuong_dong::tra_xuong::theo_ben;
use xuong_dong::xoay_tg::{dat_delta, the_gioi_d};

/// Chừa khỏi biên giới hạn khuỷu (rad) để làm tròn f32 không đẩy ra ngoài.
const CHUA: f64 = 1.0 * std::f64::consts::PI / 180.0;
/// Góc khuỷu tuyệt đối lớn nhất cho phép (rad) — giữ xa trần π − |λ| của `q_gap`.
const GOC_TRAN: f64 = 170.0 * std::f64::consts::PI / 180.0;

/// Số đo nghỉ của một cánh tay.
struct Tay {
    i_ua: usize,
    i_la: usize,
    i_h: usize,
    vai0: V3,
    khuyu0: V3,
    co0: V3,
    a: f64,
    b: f64,
    /// Góc khuỷu tuyệt đối cho phép [nhỏ, lớn] (rad).
    goc: (f64, f64),
}

fn chuan_bi(k: &BoKhung, ben: Ben) -> Result<Tay, LoiDong> {
    let ds = [TenVrm::LeftUpperArm, TenVrm::LeftLowerArm, TenVrm::LeftHand].map(|t| theo_ben(ben, t));
    let thieu: Vec<TenVrm> = ds.iter().copied().filter(|t| k.vrm_xuong(*t).is_none()).collect();
    let [Some(i_ua), Some(i_la), Some(i_h)] = ds.map(|t| k.vrm_xuong(t)) else { return Err(LoiDong::ThieuXuong(thieu)) };
    let (vai0, khuyu0, co0) = (dau_nghi(k, i_ua), dau_nghi(k, i_la), dau_nghi(k, i_h));
    let (a, b) = ((khuyu0 - vai0).length(), (co0 - khuyu0).length());
    if !(a > 1e-9 && b > 1e-9) {
        return Err(LoiDong::NgoaiTam(format!("voi_tay: cánh tay {ben:?} dài 0")));
    }
    let g0 = goc_gap_diem(vai0, khuyu0, co0);
    let gh = xuong_dong::gioi_han_bang::tra_gioi_han(theo_ben(ben, TenVrm::LeftLowerArm))
        .map_or((-5.0, 150.0), |g| g.gap);
    let nho = (g0 + gh.0.to_radians() + CHUA).max(0.0);
    let lon = (g0 + gh.1.to_radians() - CHUA).min(GOC_TRAN).max(nho);
    Ok(Tay { i_ua, i_la, i_h, vai0, khuyu0, co0, a, b, goc: (nho, lon) })
}

/// Khoảng vai → cổ tay khi góc khuỷu tuyệt đối = α.
fn tam_voi(t: &Tay, alpha: f64) -> f64 {
    (t.a * t.a + t.b * t.b + 2.0 * t.a * t.b * alpha.cos()).max(0.0).sqrt()
}

/// Quaternion thế giới của khuỷu (cha coi như nghỉ) cho góc tuyệt đối α; gập về TRUOC (dự phòng LEN).
fn q_khuyu(t: &Tay, alpha: f64) -> Result<Q, LoiDong> {
    q_gap_diem(t.vai0, t.khuyu0, t.co0, TRUOC, alpha, 1.0).or_else(|_| q_gap_diem(t.vai0, t.khuyu0, t.co0, LEN, alpha, 1.0))
}

/// Đặt một khung; trả khoảng thiếu (m).
fn dat_mot(k: &BoKhung, cd: &mut ChuyenDong, t: &Tay, f: usize, dich: V3, pole: V3, tay: Option<M3>) -> Result<f64, LoiDong> {
    let vai = the_gioi_d(k, cd, f)[t.i_ua].w_axis.truncate();
    let v = dich - vai;
    let d_tho = v.length();
    let d = d_tho.clamp(tam_voi(t, t.goc.1), tam_voi(t, t.goc.0));
    let alpha = ((d * d - t.a * t.a - t.b * t.b) / (2.0 * t.a * t.b)).clamp(-1.0, 1.0).acos().clamp(t.goc.0, t.goc.1);
    let q = q_khuyu(t, alpha)?;
    let co_gap = t.khuyu0 + q * (t.co0 - t.khuyu0);
    let c0 = (co_gap - t.vai0).normalize();
    let huong = if d_tho > 1e-9 { v / d_tho } else { c0 };
    let r1 = Q::from_rotation_arc(c0, huong);
    let e1 = r1 * (t.khuyu0 - t.vai0);
    let (pe, pp) = (e1 - e1.dot(huong) * huong, pole - pole.dot(huong) * huong);
    let r2 = if pe.length() > 1e-9 && pp.length() > 1e-9 {
        q_truc(huong, pe.cross(pp).dot(huong).atan2(pe.dot(pp)))
    } else {
        Q::IDENTITY
    };
    let d_ua = M3::from_quat((r2 * r1).normalize());
    dat_delta(k, cd, f, t.i_ua, d_ua);
    dat_delta(k, cd, f, t.i_la, d_ua * M3::from_quat(q.normalize()));
    if let Some(m) = tay {
        dat_delta(k, cd, f, t.i_h, m);
    }
    Ok((d_tho - d).abs())
}

/// Đặt tay bên `ben` để cổ tay tới `dich[f]` mọi khung. `huong_tay`: độ lệch thế giới bàn tay theo khung
/// (None = bàn tay theo cẳng tay). Trả khoảng thiếu (m) mỗi khung (0 khi trong tầm; ngoài tầm/kẹt giới hạn khuỷu
/// = khoảng cổ tay còn cách đích). Thiếu xương tay → `ThieuXuong`; độ dài sai / NaN → `ThamSoSai`.
pub fn voi_tay(
    k: &BoKhung,
    cd: &mut ChuyenDong,
    ben: Ben,
    dich: &[V3],
    huong_khuyu: V3,
    huong_tay: Option<&[M3]>,
) -> Result<Vec<f64>, LoiDong> {
    let t = chuan_bi(k, ben)?;
    let n = cd.so_khung * cd.so_xuong;
    if cd.so_xuong != k.so_xuong() || cd.xoay.len() < n || cd.tinh_tien.len() < n {
        return Err(LoiDong::ThamSoSai("voi_tay: chuyển động khác số xương khung".into()));
    }
    if dich.len() != cd.so_khung || huong_tay.is_some_and(|h| h.len() != cd.so_khung) {
        return Err(LoiDong::ThamSoSai(format!("voi_tay: số đích khác số khung {}", cd.so_khung)));
    }
    let hu = huong_tay.is_none_or(|h| h.iter().all(|m| m.is_finite()));
    if !dich.iter().all(|p| p.is_finite()) || !huong_khuyu.is_finite() || !hu {
        return Err(LoiDong::ThamSoSai("voi_tay: đầu vào có NaN/vô cực".into()));
    }
    (0..cd.so_khung).map(|f| dat_mot(k, cd, &t, f, dich[f], huong_khuyu, huong_tay.map(|h| h[f]))).collect()
}
