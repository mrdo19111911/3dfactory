//! Nướng dòng thời gian ra một ChuyenDong ở fps cho trước.
//!
//! Khung k ở giây k/fps, k = 0..=N, N = round(thời lượng · fps) ⇒ clip KHÔNG lặp dài N/fps (đúng quy ước
//! `noi_suy::thoi_luong`). Mỗi khung bắt đầu từ tư thế nghỉ (xoay đơn vị, tịnh tiến 0), rồi lần lượt từng ray:
//! - mỗi đoạn phủ giây t ([đầu, cuối); điểm cuối chỉ khi không có đoạn nối tiếp — `phu`) lấy mẫu clip nguồn tại `giay_nguon` (`noi_suy::lay_mau`), trọng số
//!   w = `trong_so` (trộn vào/ra) × mặt nạ xương (rỗng = 1; thiếu/NaN = 0; kẹp [0, 1]);
//! - ray ĐÈ: tư thế ← slerp(tư thế, mẫu, w) (tịnh tiến, nút gạt: lerp) — hai đoạn chồng nhau trên cùng ray thì
//!   đoạn sau trộn đè đoạn trước (trộn chéo);
//! - ray CỘNG: tư thế ← tư thế ∘ lũy_thừa(mẫu, w), tịnh tiến + w·mẫu, nút gạt + w·mẫu (như `cong_lop`).
//! Số xương = của clip đầu tiên; clip khác số xương → chỉ dùng min xương. Nút gạt = hợp các tên kênh của mọi
//! clip, theo thứ tự gặp. fps ≤ 0 / không hữu hạn hoặc kho rỗng → ChuyenDong rỗng (0 khung).

use super::ray::{giay_nguon, hop_le, ket_thuc, trong_so};
use crate::kieu::{ChuyenDong, DoanClip, DongThoiGian, LoiDong, Q};
use crate::lop::luy_thua;
use crate::noi_suy::{lay_mau, slerp_ban_cau};
use glam::DVec3;

/// Tư thế đang tích luỹ của một khung (f64).
struct TuTheD {
    xoay: Vec<Q>,
    tt: Vec<DVec3>,
    hinh: Vec<f64>,
}

fn he_so(mat_na: &[f64], b: usize) -> f64 {
    if mat_na.is_empty() {
        return 1.0;
    }
    let x = mat_na.get(b).copied().unwrap_or(0.0);
    if x.is_nan() { 0.0 } else { x.clamp(0.0, 1.0) }
}

/// Bảng kênh nút gạt: tên hợp nhất + vị trí kênh của mỗi clip.
fn kenh_hinh(clip: &[ChuyenDong]) -> (Vec<String>, Vec<Vec<Option<usize>>>) {
    let mut ten: Vec<String> = Vec::new();
    for c in clip {
        for (t, _) in &c.hinh {
            if !ten.contains(t) {
                ten.push(t.clone());
            }
        }
    }
    let vi = clip.iter().map(|c| ten.iter().map(|t| c.hinh.iter().position(|(x, _)| x == t)).collect()).collect();
    (ten, vi)
}

#[allow(clippy::too_many_arguments)]
/// Áp một đoạn lên tư thế ở giây `t`.
fn ap_doan(dtg: &DongThoiGian, d: &DoanClip, w0: f64, t: f64, mat_na: &[f64], cong: bool, vi: &[Option<usize>], tu: &mut TuTheD) {
    let Some(c) = dtg.clip.get(d.nguon) else { return };
    if w0 <= 0.0 || c.so_khung == 0 {
        return;
    }
    let m = lay_mau(c, giay_nguon(d, t));
    for b in 0..tu.xoay.len().min(m.cuc_bo.len()) {
        let w = w0 * he_so(mat_na, b);
        let tr = &m.cuc_bo[b];
        if w <= 0.0 || !tr.r.is_finite() || !tr.t.is_finite() {
            continue;
        }
        let (q, v) = (tr.r.as_dquat(), tr.t.as_dvec3());
        if cong {
            tu.xoay[b] = (tu.xoay[b] * if w == 1.0 { q } else { luy_thua(q, w) }).normalize();
            tu.tt[b] += v * w;
        } else {
            tu.xoay[b] = if w == 1.0 { q } else { slerp_ban_cau(tu.xoay[b], q, w) };
            tu.tt[b] = tu.tt[b].lerp(v, w);
        }
    }
    for (k, h) in vi.iter().enumerate() {
        let Some(x) = h.and_then(|h| m.hinh.get(h)).map(|x| *x as f64) else { continue };
        tu.hinh[k] = if cong { tu.hinh[k] + w0 * x } else { tu.hinh[k] + (x - tu.hinh[k]) * w0 };
    }
}

/// Trần số khung một lần nướng, và trần số khung × số xương (≈ 20 triệu × 28 byte ≈ 560 MB).
pub const TOI_DA_KHUNG: f64 = 1_000_000.0;
pub const TOI_DA_KHUNG_XUONG: f64 = 20_000_000.0;

/// Sai số thời gian (giây) coi như trùng.
const TRUNG: f64 = 1e-9;

/// Đoạn `d` phủ giây `t`: [bat_dau, kết thúc), riêng điểm kết thúc chỉ tính khi không có đoạn nào của ray bắt đầu
/// ngay đó (tránh hai đoạn liền nhau cùng áp một khung — với ray CỘNG sẽ cộng hai lần).
fn phu(ds: &[DoanClip], d: &DoanClip, t: f64) -> bool {
    let cuoi = ket_thuc(d);
    if !hop_le(d) || t < d.bat_dau - TRUNG || t > cuoi + TRUNG {
        return false;
    }
    t < cuoi - TRUNG || !ds.iter().any(|o| hop_le(o) && (o.bat_dau - cuoi).abs() <= TRUNG && ket_thuc(o) > cuoi + TRUNG)
}

impl DongThoiGian {
    /// Như `thu_nuong` nhưng quá trần → ChuyenDong rỗng (0 khung), giống fps xấu.
    pub fn nuong(&self, fps: f64) -> ChuyenDong {
        self.thu_nuong(fps).unwrap_or_else(|_| ChuyenDong { ten: "dong_thoi_gian".into(), fps: fps as f32, lap: false, ..ChuyenDong::default() })
    }

    /// Lấy mẫu mọi ray ở `fps`, đè/cộng theo thứ tự ray và mặt nạ, trộn vào/ra → ChuyenDong (lap = false).
    /// Số khung vượt `TOI_DA_KHUNG` (hoặc khung × xương vượt `TOI_DA_KHUNG_XUONG`; vd tốc độ rất nhỏ, lặp rất
    /// nhiều, fps rất lớn) → `ThamSoSai`, không xin bộ nhớ.
    pub fn thu_nuong(&self, fps: f64) -> Result<ChuyenDong, LoiDong> {
        let mut ra = ChuyenDong { ten: "dong_thoi_gian".into(), fps: fps as f32, lap: false, ..ChuyenDong::default() };
        let Some(dau) = self.clip.first() else { return Ok(ra) };
        if !(fps.is_finite() && fps > 0.0) {
            return Ok(ra);
        }
        let nb = dau.so_xuong;
        let nf = (self.thoi_luong() * fps).round() + 1.0;
        if !(nf <= TOI_DA_KHUNG && nf * nb.max(1) as f64 <= TOI_DA_KHUNG_XUONG) {
            return Err(LoiDong::ThamSoSai(format!("nuong: {nf:e} khung × {nb} xương vượt trần ({TOI_DA_KHUNG:e} khung, {TOI_DA_KHUNG_XUONG:e} khung×xương)")));
        }
        let n = nf as usize;
        let (ten, vi) = kenh_hinh(&self.clip);
        ra.so_xuong = nb;
        ra.so_khung = n;
        ra.xoay.reserve(n * nb);
        ra.tinh_tien.reserve(n * nb);
        ra.hinh = ten.into_iter().map(|t| (t, Vec::with_capacity(n))).collect();
        for k in 0..n {
            let t = k as f64 / fps;
            let mut tu = TuTheD { xoay: vec![Q::IDENTITY; nb], tt: vec![DVec3::ZERO; nb], hinh: vec![0.0; ra.hinh.len()] };
            for r in &self.ray {
                for (i, d) in r.doan.iter().enumerate().filter(|(_, d)| phu(&r.doan, d, t)) {
                    let khong = Vec::new();
                    let v = vi.get(d.nguon).unwrap_or(&khong);
                    ap_doan(self, d, trong_so(&r.doan, i, t), t, &r.mat_na, r.cong, v, &mut tu);
                }
            }
            ra.xoay.extend(tu.xoay.iter().map(|q| q.as_quat()));
            ra.tinh_tien.extend(tu.tt.iter().map(|v| v.as_vec3()));
            for (c, x) in ra.hinh.iter_mut().zip(&tu.hinh) {
                c.1.push(*x as f32);
            }
        }
        Ok(ra)
    }
}
