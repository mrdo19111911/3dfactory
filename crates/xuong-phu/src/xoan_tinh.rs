//! Tính xương xoắn theo tư thế — chuyển từ `bo_xuong/_phu_nuong.py` (goc_van + phần xoắn của `nuong`), DA-2.4:
//! tách xoay (độ lệch so nghỉ) của xương nguồn q = lắc ∘ vặn (vặn quanh Y của chính nó, góc θ); xương xoắn hệ số h
//! xoay θ·h quanh Y của nó, không tịnh tiến. Nguồn = `duoi` nếu có, không thì `tren`.

use glam::{DQuat, Mat3};
use xuong_kieu::kieu::{ma_tran_thanh_q, BoKhung, ChuyenDong, Quat, TuThe, Trs};

use crate::kieu::{GhiPhu, LoiPhu};

const HAI_PI: f64 = 2.0 * std::f64::consts::PI;

/// Góc vặn f64 của q (không lật dấu): 2·atan2(y, w); lắc đúng 180° (|(y, w)| < 1e-9) → 0.
fn goc_tho(q: Quat) -> f64 {
    let (y, w) = (q.y as f64, q.w as f64);
    if y.hypot(w) < 1e-9 { 0.0 } else { 2.0 * y.atan2(w) }
}

/// Góc vặn (rad) quanh trục Y của xương từ quaternion cục bộ (độ lệch so nghỉ) — một khung (`goc_van`, F = 1).
pub fn goc_van(q: Quat) -> f32 {
    goc_tho(if q.w < 0.0 { -q } else { q }) as f32
}

/// Góc vặn theo khung, đã nối liền (unwrap chu kỳ 2π) như `goc_van` của Python với F > 1
/// (chỉ khung 0 được lật về w ≥ 0; `np.unwrap(period=2π)`).
pub fn goc_van_chuoi(q: &[Quat]) -> Vec<f32> {
    goc_van_chuoi_f64(q).into_iter().map(|g| g as f32).collect()
}

/// Như `goc_van_chuoi`, giữ f64.
pub fn goc_van_chuoi_f64(q: &[Quat]) -> Vec<f64> {
    let mut g: Vec<f64> = q.iter().enumerate().map(|(f, &q)| goc_tho(if f == 0 && q.w < 0.0 { -q } else { q })).collect();
    if g.len() > 1 {
        let mut bu = 0.0;
        let mut truoc = g[0];
        for x in g.iter_mut().skip(1) {
            let d = *x - truoc;
            truoc = *x;
            let mut dd = (d + std::f64::consts::PI).rem_euclid(HAI_PI) - std::f64::consts::PI;
            if dd == -std::f64::consts::PI && d > 0.0 {
                dd = std::f64::consts::PI;
            }
            if d.abs() >= std::f64::consts::PI {
                bu += dd - d;
            }
            *x += bu;
        }
    }
    g
}

/// Quaternion vặn góc `goc·h` quanh Y (tính f64).
pub fn q_van(goc: f64, h: f64) -> Quat {
    let a = goc * h / 2.0;
    DQuat::from_xyzw(0.0, a.sin(), 0.0, a.cos()).as_quat()
}

/// TRS nghỉ so với cha của xương `b` (như `dong_hoc::nghi_cuc_bo`, f64 rồi ép f32).
pub fn nghi_mot(k: &BoKhung, b: usize) -> Trs {
    let x = &k.xuong[b];
    let l = match x.cha {
        Some(c) => k.xuong[c].nghi.as_dmat4().inverse() * x.nghi.as_dmat4(),
        None => x.nghi.as_dmat4(),
    }
    .as_mat4();
    Trs { t: l.w_axis.truncate(), r: ma_tran_thanh_q(Mat3::from_mat4(l)), s: glam::Vec3::ONE }
}

fn vi_tri(k: &BoKhung, ten: &str) -> Result<usize, LoiPhu> {
    k.vi_tri(ten).ok_or_else(|| LoiPhu::KhongCoXuong(ten.to_string()))
}

/// Ghi xoay các xương xoắn của `ghi` vào `tt` (1 khung, bộ xương đã có xương phụ).
/// Lỗi: thiếu xương `ghi.ten` / nguồn trong `khung`, `he_so` khác độ dài `ten`, `tt` thiếu xương (mọi lỗi trả
/// `LoiPhu`, không panic). Một khung KHÔNG nối liền góc (không có khung trước): vặn quá ±180° sẽ nhảy 2π — như Python
/// `goc_van` với F = 1; cần liên tục qua nhiều vòng thì nướng cả đoạn (`nuong_xoan`, biên bản DA-2.4).
pub fn tinh_xoan(ghi: &GhiPhu, khung: &BoKhung, tt: &mut TuThe) -> Result<(), LoiPhu> {
    if ghi.he_so.len() != ghi.ten.len() {
        return Err(LoiPhu::GhiHong(format!("xoắn '{}': {} tên, {} hệ số", ghi.tren, ghi.ten.len(), ghi.he_so.len())));
    }
    if tt.cuc_bo.len() < khung.so_xuong() {
        return Err(LoiPhu::GhiHong(format!("tư thế có {} xương, khung có {}", tt.cuc_bo.len(), khung.so_xuong())));
    }
    let nguon = vi_tri(khung, ghi.duoi.as_deref().unwrap_or(&ghi.tren))?;
    let r0 = nghi_mot(khung, nguon).r;
    let goc = goc_van(r0.inverse() * tt.cuc_bo[nguon].r) as f64;
    for (ten, &h) in ghi.ten.iter().zip(&ghi.he_so) {
        let j = vi_tri(khung, ten)?;
        let n = nghi_mot(khung, j);
        tt.cuc_bo[j] = Trs { t: n.t, r: (n.r * q_van(goc, h as f64)).normalize(), s: n.s };
    }
    Ok(())
}

/// Nướng các xương xoắn của `ghi` vào `ra` (chuyển động của bộ xương có phụ `kp`) từ `cd_goc` (bộ xương gốc `kg`).
/// Xương thiếu trong `kg`/`kp` thì bỏ qua (nuong không trả lỗi).
pub fn nuong_xoan(ghi: &GhiPhu, kg: &BoKhung, kp: &BoKhung, cd_goc: &ChuyenDong, ra: &mut ChuyenDong) {
    let Some(nguon) = kg.vi_tri(ghi.duoi.as_deref().unwrap_or(&ghi.tren)) else { return };
    let q: Vec<Quat> = (0..cd_goc.so_khung).map(|f| cd_goc.xoay[cd_goc.o(f, nguon)]).collect();
    let goc = goc_van_chuoi_f64(&q);
    for (ten, &h) in ghi.ten.iter().zip(&ghi.he_so) {
        let Some(j) = kp.vi_tri(ten) else { continue };
        for (f, &g) in goc.iter().enumerate() {
            let o = ra.o(f, j);
            ra.xoay[o] = q_van(g, h as f64);
        }
    }
}
