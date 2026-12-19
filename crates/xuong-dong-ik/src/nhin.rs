//! Nhìn theo điểm: chia góc cho cổ / đầu (/ mắt), kẹp giới hạn khớp, làm mượt khi đích nhảy.
//! Hướng nhìn mỗi khung trả ra cho miền MAT (eyeLook* hoặc xương mắt).
//!
//! Hướng mặt = D_đầu · TRUOC (lúc nghỉ mặt nhìn TRUOC); tâm nhìn = đầu xương Head. Mỗi khung, lần lượt từng xương
//! trong `phan` (thứ tự cha → con) nhận phần (tỉ lệ / tổng tỉ lệ còn lại) của độ lệch hướng (lệch ngang quanh
//! LEN rồi ngẩng/cúi quanh trục ngang) TÍNH LẠI sau xương trước — xương cuối nhận hết, nên trong giới hạn thì mặt
//! nhìn đúng đích. Sau mỗi xương: kẹp độ lệch cục bộ theo bảng giới hạn (`thu_kep_xuong`); phần bị kẹp dồn cho
//! xương sau. Còn lệch thì thêm tối đa `SO_VONG_DON` vòng: lần lượt từng xương (cha → con) nhận TOÀN BỘ phần lệch còn
//! lại rồi kẹp — phần đầu bị kẹp dồn ngược về cổ còn dư địa. Hết dư địa thì đành lệch (0 khung vượt giới hạn).
//! Hướng đích gần thẳng đứng (|ngẩng| > ~78°): góc ngang không xác định nên phần quay ngang bị giảm dần về 0.
//! Clip ≥ 3 khung mà gia tốc góc của CHÍNH PHÉP XOAY THẾ GIỚI một xương nhìn (cổ, đầu…) sau kẹp > `NGUONG_LAM_MUOT`
//! (`gia_toc_goc_xoay`: ω_i = rotvec(q_{i+1}·q_i⁻¹)·fps, α = |Δω|·fps — gồm cả xoắn/nghiêng): giãn thời gian dọc
//! đường tư thế đã giải-kẹp (`lam_muot_xoay`) tới khi mọi xương ≤ `GIA_TOC_GOC_DAU`. Tư thế luôn nằm trên đường đã kẹp
//! nên không cắt góc ra ngoài giới hạn. Không cần người gọi làm mượt đích trước; clip vốn dưới ngưỡng giữ nguyên
//! (không trễ pha); clip có gai thì trễ pha (cả clip) đổi lấy gia tốc.

use crate::kieu::{BoKhung, ChuyenDong, LoiDong, TenVrm, LEN, M3, Q, TRUOC, V3};
use xuong_dong::gioi_han::thu_kep_xuong;
use xuong_dong::gioi_han_bang::tra_gioi_han;
use xuong_dong::huong::{q_sang_d, q_sang_f, q_truc};
use xuong_dong::xoay_tg::{dat_delta, delta, the_gioi_d};

/// Số vòng dồn phần bị kẹp ngược về xương trước.
pub const SO_VONG_DON: usize = 4;
/// Gia tốc góc lớn nhất (°/s²) cho phép trên quaternion thế giới mỗi xương nhìn sau làm mượt (< 3000).
pub const GIA_TOC_GOC_DAU: f64 = 2900.0;

/// Chỉ làm mượt khi gia tốc góc quaternion thế giới của một xương nhìn sau kẹp vượt mức này (°/s²) — chuyển động
/// trong giới hạn đã êm giữ nguyên (không trễ pha).
pub const NGUONG_LAM_MUOT: f64 = 2900.0;
/// Số bước chia đôi tìm gia tốc tiến độ lớn nhất vẫn đạt `GIA_TOC_GOC_DAU`.
const SO_CHIA_DOI: usize = 16;

/// rotvec ngắn nhất (rad) của quaternion.
fn rotvec(q: Q) -> V3 {
    if q.w < 0.0 { (-q).to_scaled_axis() } else { q.to_scaled_axis() }
}

/// Gia tốc góc lớn nhất (°/s²) của chuỗi phép xoay: ω_i = rotvec(q_{i+1}·q_i⁻¹)·fps, α = |ω_{i+1} − ω_i|·fps.
pub fn gia_toc_goc_xoay(q: &[Q], fps: f64) -> f64 {
    let w: Vec<V3> = q.windows(2).map(|p| rotvec(p[1] * p[0].inverse()) * fps).collect();
    w.windows(2).map(|p| (p[1] - p[0]).length() * fps).fold(0.0, f64::max).to_degrees()
}

/// Bộ bám 1 chiều tối ưu thời gian (gia tốc ≤ a, đơn vị/s²) theo chuỗi đích `muc`: vận tốc mong muốn = đường hãm
/// rời rạc (k bước hãm đi a·dt²·k(k+1)/2); nhìn trước đúng số khung cần hãm từ vận tốc hiện tại nên đích sắp dừng
/// → hãm sớm, không vọt lố. Kết quả kẹp trong [min, max] của `muc`.
fn bam_1d(muc: &[f64], dt: f64, a: f64) -> Vec<f64> {
    let (lo, hi) = muc.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), &x| (l.min(x), h.max(x)));
    let (mut x, mut v) = (muc[0], 0.0f64);
    let mut ra = Vec::with_capacity(muc.len());
    for i in 0..muc.len() {
        let m = (v.abs() / (a * dt)).ceil() as usize;
        let e = muc[(i + m).min(muc.len() - 1)] - x;
        let k_ham = ((1.0 + 8.0 * e.abs() / (a * dt * dt)).sqrt() - 1.0) / 2.0;
        v += (e.signum() * (k_ham * a * dt).min(e.abs() / dt) - v).clamp(-a * dt, a * dt);
        x = (x + v * dt).clamp(lo, hi);
        ra.push(x);
    }
    ra
}

/// Gia tốc góc lớn nhất (°/s²) của chuỗi hướng: ω_i = (h_i × h_{i+1})·fps, α = |ω_{i+1} − ω_i|·fps.
pub fn gia_toc_goc(h: &[V3], fps: f64) -> f64 {
    let w: Vec<V3> = h.windows(2).map(|p| p[0].normalize_or_zero().cross(p[1].normalize_or_zero()) * fps).collect();
    w.windows(2).map(|p| (p[1] - p[0]).length() * fps).fold(0.0, f64::max).to_degrees()
}

/// Chia góc mặc định: cổ 40 %, đầu 60 %.
pub const PHAN_NHIN_MAC_DINH: [(TenVrm, f64); 2] = [(TenVrm::Neck, 0.4), (TenVrm::Head, 0.6)];

/// (góc ngang quanh LEN, góc ngẩng) của hướng đơn vị `h` (rad).
fn goc(h: V3) -> (f64, f64) {
    (h.x.atan2(h.z), h.y.clamp(-1.0, 1.0).asin())
}

/// Phép quay THẾ GIỚI đưa hướng `tu` về phía `toi` một phần `ti`: ngang quanh LEN trước, rồi ngẩng quanh trục
/// ngang ⟂ hướng đã quay ngang (không sinh nghiêng đầu).
fn q_huong(tu: V3, toi: V3, ti: f64) -> Q {
    let ((y0, p0), (y1, p1)) = (goc(tu), goc(toi));
    let mut dy = y1 - y0;
    dy -= (dy / std::f64::consts::TAU).round() * std::f64::consts::TAU;
    // Gần thẳng đứng góc ngang không xác định: giảm phần quay ngang về 0 (cos ngẩng < 0,2 ⇔ |ngẩng| > 78,5°).
    let c = p0.cos().min(p1.cos());
    if c < 0.2 {
        dy *= (c.max(0.0) / 0.2).powi(2);
    }
    let qy = q_truc(LEN, ti * dy);
    let ngang = qy * V3::new(tu.x, 0.0, tu.z);
    let truc = ngang.cross(LEN);
    if truc.length() < 1e-9 {
        return qy;
    }
    q_truc(truc, ti * (p1 - p0)) * qy
}

/// Xương nhìn: (chỉ số, tên, tỉ lệ).
type DsNhin = Vec<(usize, TenVrm, f64)>;

/// Xoay xương thứ `j` của `ds` một phần `ti` độ lệch hướng mặt → `d` ở khung `f`, rồi kẹp giới hạn. Đích trùng tâm → false.
fn quay_mot(k: &BoKhung, cd: &mut ChuyenDong, f: usize, ds: &DsNhin, i_dau: usize, j: usize, ti: f64, d: V3) -> Result<bool, LoiDong> {
    let tam = the_gioi_d(k, cd, f)[i_dau].w_axis.truncate();
    let mat = delta(k, cd, f, i_dau) * TRUOC;
    let Some(toi) = (d - tam).try_normalize() else { return Ok(false) };
    let (i, t, _) = ds[j];
    let moi = M3::from_quat(q_huong(mat, toi, ti)) * delta(k, cd, f, i);
    dat_delta(k, cd, f, i, moi);
    if let Some(gh) = tra_gioi_han(t) {
        let o = cd.o(f, i);
        cd.xoay[o] = q_sang_f(thu_kep_xuong(k, &gh, i, q_sang_d(cd.xoay[o]))?);
    }
    Ok(true)
}

/// Lệch (rad) giữa hướng mặt và hướng tới `d` ở khung `f`.
fn lech(k: &BoKhung, cd: &ChuyenDong, f: usize, i_dau: usize, d: V3) -> f64 {
    let tam = the_gioi_d(k, cd, f)[i_dau].w_axis.truncate();
    (delta(k, cd, f, i_dau) * TRUOC).angle_between(d - tam)
}

/// Giải một khung: chia theo tỉ lệ, rồi tối đa `SO_VONG_DON` vòng dồn phần bị kẹp (xem doc đầu file).
fn giai_khung(k: &BoKhung, cd: &mut ChuyenDong, f: usize, ds: &DsNhin, i_dau: usize, d: V3) -> Result<(), LoiDong> {
    for j in 0..ds.len() {
        let con: f64 = ds[j..].iter().map(|x| x.2).sum();
        let ti = if j + 1 == ds.len() { 1.0 } else if con > 0.0 { ds[j].2 / con } else { 0.0 };
        if !quay_mot(k, cd, f, ds, i_dau, j, ti, d)? {
            return Ok(());
        }
    }
    for _ in 0..SO_VONG_DON {
        let e0 = lech(k, cd, f, i_dau, d);
        if !(e0 > 1e-7) {
            break;
        }
        for j in 0..ds.len() {
            quay_mot(k, cd, f, ds, i_dau, j, 1.0, d)?;
        }
        if lech(k, cd, f, i_dau, d) > e0 - 1e-9 {
            break;
        }
    }
    Ok(())
}

/// Xoay các xương trong `phan` (tỉ lệ góc) để mặt hướng về `dich[f]` mọi khung; xương thiếu → phần của nó
/// dồn cho xương còn lại; thiếu Head → `ThieuXuong`. Trả hướng nhìn thế giới (đơn vị) mỗi khung.
pub fn nhin_theo(k: &BoKhung, cd: &mut ChuyenDong, dich: &[V3], phan: &[(TenVrm, f64)]) -> Result<Vec<V3>, LoiDong> {
    let i_dau = k.vrm_xuong(TenVrm::Head).ok_or(LoiDong::ThieuXuong(vec![TenVrm::Head]))?;
    let n = cd.so_khung * cd.so_xuong;
    if cd.so_xuong != k.so_xuong() || cd.xoay.len() < n || cd.tinh_tien.len() < n || dich.len() != cd.so_khung {
        return Err(LoiDong::ThamSoSai(format!("nhin_theo: số đích / xương khác clip ({} khung)", cd.so_khung)));
    }
    if !dich.iter().all(|p| p.is_finite()) || !phan.iter().all(|(_, w)| w.is_finite() && *w >= 0.0) {
        return Err(LoiDong::ThamSoSai("nhin_theo: đích hoặc tỉ lệ có NaN/âm".into()));
    }
    // Xương có mặt, thứ tự trong `phan`; Head phải có trong danh sách (thiếu thì tự thêm phần 0).
    let mut ds: DsNhin = phan.iter().filter_map(|&(t, w)| k.vrm_xuong(t).map(|i| (i, t, w))).collect();
    if !ds.iter().any(|x| x.0 == i_dau) {
        ds.push((i_dau, TenVrm::Head, 0.0));
    }
    for (f, &d) in dich.iter().enumerate() {
        giai_khung(k, cd, f, &ds, i_dau, d)?;
    }
    let fps = cd.fps as f64;
    if cd.so_khung >= 3 && fps.is_finite() && fps > 0.0 {
        lam_muot_xoay(k, cd, &ds, i_dau, fps)?;
    }
    Ok((0..cd.so_khung).map(|f| (delta(k, cd, f, i_dau) * TRUOC).normalize()).collect())
}

/// Quaternion thế giới (độ lệch) xương `i` mọi khung.
fn chuoi_q(k: &BoKhung, cd: &ChuyenDong, i: usize) -> Vec<Q> {
    (0..cd.so_khung).map(|f| Q::from_mat3(&delta(k, cd, f, i)).normalize()).collect()
}

/// Gia tốc góc quaternion thế giới lớn nhất trong chuỗi xương `xs`.
fn gia_toc_chuoi(k: &BoKhung, cd: &ChuyenDong, xs: &[(usize, TenVrm)], fps: f64) -> f64 {
    xs.iter().map(|x| gia_toc_goc_xoay(&chuoi_q(k, cd, x.0), fps)).fold(0.0, f64::max)
}

/// Gia tốc góc quaternion thế giới của một xương nhìn (Head và tổ tiên có trong `ds`) > `NGUONG_LAM_MUOT` → GIÃN THỜI
/// GIAN đường tư thế đã giải: s = độ dài cung tích luỹ (max góc thế giới các xương giữa hai khung liền), tiến độ σ_f
/// = `bam_1d`(s, gia tốc a), tư thế khung f = slerp xoay cục bộ giữa hai khung giải kẹp σ_f — luôn nằm trên đường
/// đã kẹp (không cắt góc ra ngoài giới hạn). a lớn nhất (chia đôi) mà gia tốc góc thế giới mọi xương ≤ `GIA_TOC_GOC_DAU`.
fn lam_muot_xoay(k: &BoKhung, cd: &mut ChuyenDong, ds: &DsNhin, i_dau: usize, fps: f64) -> Result<(), LoiDong> {
    let la_to_tien = |mut j: usize, i: usize| loop {
        if j == i {
            break true;
        }
        match k.xuong[j].cha {
            Some(c) => j = c,
            None => break false,
        }
    };
    let mut xs: Vec<(usize, TenVrm)> = ds.iter().filter(|x| la_to_tien(i_dau, x.0)).map(|x| (x.0, x.1)).collect();
    xs.sort_by_key(|x| x.0);
    xs.dedup_by_key(|x| x.0);
    if gia_toc_chuoi(k, cd, &xs, fps) <= NGUONG_LAM_MUOT {
        return Ok(());
    }
    let n = cd.so_khung;
    let goc: Vec<Vec<Q>> = xs.iter().map(|x| (0..n).map(|f| q_sang_d(cd.xoay[cd.o(f, x.0)])).collect()).collect();
    let tg: Vec<Vec<Q>> = xs.iter().map(|x| chuoi_q(k, cd, x.0)).collect();
    let mut s = vec![0.0f64; n];
    for f in 1..n {
        let d = tg.iter().map(|c| c[f].angle_between(c[f - 1])).fold(0.0, f64::max);
        s[f] = s[f - 1] + d;
    }
    let dat = |cd: &mut ChuyenDong, a: f64| -> Result<(), LoiDong> {
        for (f, sig) in bam_1d(&s, 1.0 / fps, a.to_radians()).into_iter().enumerate() {
            let g = s.partition_point(|&x| x <= sig).clamp(1, n - 1);
            let u = if s[g] > s[g - 1] { ((sig - s[g - 1]) / (s[g] - s[g - 1])).clamp(0.0, 1.0) } else { 1.0 };
            for (x, l) in xs.iter().zip(&goc) {
                let o = cd.o(f, x.0);
                let q = l[g - 1].slerp(l[g], u).normalize();
                // slerp giữa hai tư thế trong giới hạn có thể lố chút ở biên không lồi → kẹp.
                cd.xoay[o] = q_sang_f(match tra_gioi_han(x.1) {
                    Some(gh) => thu_kep_xuong(k, &gh, x.0, q)?,
                    None => q,
                });
            }
        }
        Ok(())
    };
    let (mut lo, mut hi) = (0.0, GIA_TOC_GOC_DAU);
    dat(cd, hi)?;
    if gia_toc_chuoi(k, cd, &xs, fps) <= GIA_TOC_GOC_DAU {
        return Ok(());
    }
    for _ in 0..SO_CHIA_DOI {
        let a = 0.5 * (lo + hi);
        dat(cd, a)?;
        if gia_toc_chuoi(k, cd, &xs, fps) <= GIA_TOC_GOC_DAU { lo = a } else { hi = a }
    }
    dat(cd, lo.max(1e-3))
}

/// Làm mượt chuỗi đích (giới hạn gia tốc góc nhìn, °/s²) khi đích nhảy tức thì — góc đo quanh gốc toạ độ;
/// muốn tâm khác (vd đầu nhân vật) dùng `lam_muot_dich_quanh`.
pub fn lam_muot_dich(dich: &[V3], fps: f64, gia_toc_goc_max: f64) -> Vec<V3> {
    lam_muot_dich_quanh(dich, V3::ZERO, fps, gia_toc_goc_max)
}

/// Như `lam_muot_dich` nhưng góc (ngang, ngẩng) đo quanh `tam`. Bộ bám tối ưu thời gian rời rạc: vận tốc góc
/// mong muốn = đường hãm rời rạc (k bước hãm đi a·dt²·k(k+1)/2 — không vọt lố), gia tốc kẹp ≤ 0,8·A ⇒ gia tốc góc ≤ A. Khoảng cách tới tâm nội suy
/// tuyến tính theo cùng tiến độ. fps/A không dương hoặc đích không hữu hạn → trả nguyên.
pub fn lam_muot_dich_quanh(dich: &[V3], tam: V3, fps: f64, gia_toc_goc_max: f64) -> Vec<V3> {
    let ok = fps > 0.0 && gia_toc_goc_max > 0.0 && dich.iter().all(|p| p.is_finite()) && tam.is_finite();
    if !ok || dich.is_empty() {
        return dich.to_vec();
    }
    let (dt, a) = (1.0 / fps, 0.8 * gia_toc_goc_max.to_radians());
    let cau = |p: V3| {
        let v = p - tam;
        let (y, ng) = goc(v.try_normalize().unwrap_or(TRUOC));
        (glam::DVec2::new(y, ng), v.length())
    };
    let (mut x, mut r) = cau(dich[0]);
    let mut v = glam::DVec2::ZERO;
    let mut ra = Vec::with_capacity(dich.len());
    for &p in dich {
        let (mut muc, rm) = cau(p);
        muc.x = x.x + (muc.x - x.x + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
        let sai = muc - x;
        // Vận tốc lớn nhất vẫn hãm kịp trong lưới khung rời rạc: k bước hãm đi được a·dt²·k(k+1)/2.
        let k_ham = ((1.0 + 8.0 * sai.length() / (a * dt * dt)).sqrt() - 1.0) / 2.0;
        let v_muon = sai.normalize_or_zero() * (k_ham * a * dt).min(sai.length() / dt);
        let dv = (v_muon - v).clamp_length_max(a * dt);
        let tien = if sai.length() > 1e-12 { ((v + dv) * dt).length() / sai.length() } else { 1.0 };
        v += dv;
        x += v * dt;
        r += (rm - r) * tien.min(1.0);
        let h = V3::new(x.y.cos() * x.x.sin(), x.y.sin(), x.y.cos() * x.x.cos());
        ra.push(tam + h * r);
    }
    ra
}
