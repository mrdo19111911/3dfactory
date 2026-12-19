//! Giới hạn khớp: tách swing–twist của độ lệch cục bộ theo trục SUY TỪ KHUNG (không dựa vào roll), kiểm và
//! kẹp một xương hoặc cả chuyển động theo bảng `GioiHanKhop` (độ).
//!
//! Định nghĩa góc (mọi trục tính ở tư thế NGHỈ, hệ thế giới):
//! - d = hướng xương thế giới lúc nghỉ (cột Y của `xoay_nghi`) — trục xoắn.
//! - Trục gập g = chuẩn hoá(d × f), f = hướng tham chiếu gập (`huong_tham_chieu`): xoay DƯƠNG quanh g đưa đầu xương
//!   về phía f. Nếu |d × f| < 0,3 thì dùng hướng dự phòng.
//! - Trục dạng a = ±(d × g) (⟂ d, ⟂ g), chọn dấu để xoay dương đưa đầu xương về phía hướng dạng l (g·l ≥ 0 → a = d × g).
//! - w = R0·q·R0ᵀ (độ lệch thế giới khi cha ở nghỉ; phần véc-tơ xoay bởi R0, giữ w), đưa về w.w ≥ 0, tách
//!   w = swing · twist (twist quanh d, áp trước). Xoắn τ = 2·atan2(w⃗·d, w.w) ∈ [−180°, 180°].
//!   Swing → véc-tơ xoay v (⟂ d, |v| ≤ 180°); **gập = v·g, dạng = v·a** — liên tục, và v = gập·g + dạng·a.
//! Đổi roll xương (xoay quanh d) không đổi d, g, a và không đổi w của cùng một chuyển động thế giới ⇒ góc bất biến.
//! Gương trái/phải (f, l là véc-tơ thật: TRAI đổi dấu) ⇒ gập, dạng giữ; xoắn đổi dấu (bảng bên phải đã gương).

#[path = "gioi_han_ban_le.rs"]
pub mod ban_le;
pub use ban_le::{CachDoBanLe, TrucDo, TuyChonDo};
use ban_le::{cong_bu, gh_tuong_doi, truc_do};
use crate::gioi_han_bang::{huong_tham_chieu, HuongTc};
use crate::huong::{q_sang_d, q_sang_f, q_tu_truc_goc_d, xoay_nghi, LEN, TRAI, TRUOC};
use crate::kieu::{Ben, BoKhung, ChuyenDong, GioiHanKhop, LoiDong, TenVrm, VuotGioiHan, M3, Q, V3};

/// Vượt dưới mức này (độ) coi như trong giới hạn (chống nhiễu làm tròn; kẹp lặp lại không đổi).
pub const DUNG_SAI_DO: f64 = 1e-10;

/// Ba trục thế giới (nghỉ) trực chuẩn của một khớp.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrucKhop {
    pub xoan: V3,
    pub gap: V3,
    pub dang: V3,
}

/// Hướng tham chiếu → véc-tơ thế giới; `d` = hướng xương, `b` = +1 trái/giữa, −1 phải.
fn huong_tg(h: HuongTc, d: V3, b: f64) -> V3 {
    let long_ban = d.cross(TRUOC).normalize_or_zero() * b;
    match h {
        HuongTc::Truoc => TRUOC,
        HuongTc::Sau => -TRUOC,
        HuongTc::Len => LEN,
        HuongTc::Xuong => -LEN,
        HuongTc::Ngoai => TRAI * b,
        HuongTc::NgoaiLen => TRAI * b + LEN,
        HuongTc::LongBan => long_ban,
        HuongTc::NgonCai => (long_ban - 0.6 * TRUOC).normalize_or_zero(),
    }
}

/// Thuần f64: trục khớp của xương tên `t` có hướng nghỉ thế giới `d` (đơn vị).
pub fn truc_khop_d(d: V3, t: TenVrm) -> TrucKhop {
    let b = if t.ben() == Some(Ben::Phai) { -1.0 } else { 1.0 };
    let (f, f2, l) = huong_tham_chieu(t);
    let mut g = d.cross(huong_tg(f, d, b));
    if g.length() < 0.3 {
        let g2 = d.cross(huong_tg(f2, d, b));
        if g2.length() > g.length() {
            g = g2;
        }
    }
    let g = g.try_normalize().unwrap_or_else(|| d.any_orthonormal_vector());
    let a = d.cross(g);
    let a = if g.dot(huong_tg(l, d, b)) >= 0.0 { a } else { -a };
    TrucKhop { xoan: d, gap: g, dang: a }
}

/// Trục khớp của xương `i` (thế giới, nghỉ) theo tên VRM `t`.
pub fn truc_khop(k: &BoKhung, i: usize, t: TenVrm) -> TrucKhop {
    truc_khop_d(xoay_nghi(k, i).y_axis.normalize(), t)
}

/// Trục xoắn (dọc xương, đơn vị) của xương `i` trong hệ cục bộ nghỉ của nó (= R0ᵀ·d ≈ +Y).
pub fn truc_xoan(k: &BoKhung, i: usize) -> V3 {
    let r0 = xoay_nghi(k, i);
    r0.transpose() * r0.y_axis.normalize()
}

/// Tách `q` = swing · twist với twist quanh `truc` (đơn vị). Trả (swing, góc twist rad trong (−π, π]).
/// `q` được đưa về w ≥ 0 trước; swing 180° đúng (w = 0, ⟂ trục) → twist = 0.
pub fn tach_swing_twist(q: Q, truc: V3) -> (Q, f64) {
    let q = if q.w < 0.0 { -q } else { q };
    let p = V3::new(q.x, q.y, q.z).dot(truc);
    let n = q.w.hypot(p);
    if n < 1e-15 {
        return (q, 0.0);
    }
    let tw = Q::from_xyzw(truc.x * p / n, truc.y * p / n, truc.z * p / n, q.w / n);
    let mut goc = 2.0 * p.atan2(q.w);
    if goc <= -std::f64::consts::PI {
        goc += std::f64::consts::TAU;
    }
    (q * tw.conjugate(), goc)
}

/// Véc-tơ xoay (trục·góc rad) của quaternion; w được đưa về ≥ 0 nên |v| ≤ π.
fn vec_xoay(q: Q) -> V3 {
    let q = if q.w < 0.0 { -q } else { q };
    let v = V3::new(q.x, q.y, q.z);
    let n = v.length();
    if n < 1e-300 {
        return V3::ZERO;
    }
    v * (2.0 * n.atan2(q.w) / n)
}

/// Độ lệch thế giới w = R0·q·R0ᵀ (nghịch đảo đúng của `q_the_gioi_thuan`), chuẩn hoá.
fn sang_the_gioi(r0: M3, q: Q) -> Q {
    let v = r0 * V3::new(q.x, q.y, q.z);
    Q::from_xyzw(v.x, v.y, v.z, q.w).normalize()
}

/// Thuần f64: (xoắn, gập, dạng) ĐỘ của độ lệch thế giới `w` theo trục `tr`.
pub fn goc_the_gioi(w: Q, tr: &TrucKhop) -> [f64; 3] {
    let (sw, tau) = tach_swing_twist(w, tr.xoan);
    let v = vec_xoay(sw);
    [tau.to_degrees(), v.dot(tr.gap).to_degrees(), v.dot(tr.dang).to_degrees()]
}

/// (xoắn, gập, dạng) ĐỘ của độ lệch cục bộ `q` của xương `i` (tên VRM lấy từ `gh.ten`).
pub fn goc_khop(k: &BoKhung, gh: &GioiHanKhop, i: usize, q: Q) -> [f64; 3] {
    goc_khop_voi(k, gh, i, q, TuyChonDo::default())
}

/// Như `goc_khop`, theo tuỳ chọn đo `tc` (bản lề: xem `gioi_han_ban_le`).
pub fn goc_khop_voi(k: &BoKhung, gh: &GioiHanKhop, i: usize, q: Q, tc: TuyChonDo) -> [f64; 3] {
    let td = truc_do(k, i, gh.ten, tc);
    cong_bu(goc_the_gioi(sang_the_gioi(xoay_nghi(k, i), q), &td.truc), &td)
}

/// Mức vượt (độ, ≥ 0) của từng thành phần (xoắn, gập, dạng).
pub fn vuot_thanh_phan(gh: &GioiHanKhop, goc: [f64; 3]) -> [f64; 3] {
    let lo = |x: f64, (a, b): (f64, f64)| (a - x).max(x - b).max(0.0);
    [lo(goc[0], gh.xoan), lo(goc[1], gh.gap), lo(goc[2], gh.dang)]
}

/// Chỉ số xương `i` phải < số xương của khung, không thì `LoiDong::NgoaiTam` (không panic).
fn kiem_chi_so(k: &BoKhung, i: usize, ham: &str) -> Result<(), LoiDong> {
    if i < k.so_xuong() {
        Ok(())
    } else {
        Err(LoiDong::NgoaiTam(format!("{ham}: chỉ số xương {i} ngoài phạm vi (khung có {} xương)", k.so_xuong())))
    }
}

/// Như `kiem_xuong` nhưng chỉ số xương ngoài phạm vi → `Err(LoiDong::NgoaiTam)`.
pub fn thu_kiem_xuong(k: &BoKhung, gh: &GioiHanKhop, i: usize, q: Q) -> Result<f64, LoiDong> {
    thu_kiem_xuong_voi(k, gh, i, q, TuyChonDo::default())
}

/// Như `thu_kiem_xuong`, theo tuỳ chọn đo `tc`.
pub fn thu_kiem_xuong_voi(k: &BoKhung, gh: &GioiHanKhop, i: usize, q: Q, tc: TuyChonDo) -> Result<f64, LoiDong> {
    kiem_chi_so(k, i, "kiem_xuong")?;
    // q hoặc góc không hữu hạn → báo vượt ∞ (f64::max nuốt NaN; nhất quán với `kiem_chuyen_dong`).
    if ![q.x, q.y, q.z, q.w].iter().all(|v| v.is_finite()) {
        return Ok(f64::INFINITY);
    }
    let goc = goc_khop_voi(k, gh, i, q, tc);
    if !goc.iter().all(|v| v.is_finite()) {
        return Ok(f64::INFINITY);
    }
    Ok(vuot_thanh_phan(gh, goc).into_iter().fold(0.0, f64::max))
}

/// Số độ vượt giới hạn (0 = trong giới hạn) của độ lệch cục bộ `q` của xương `i`: thành phần vượt nhiều nhất.
/// Chỉ số xương ngoài phạm vi → `f64::INFINITY` (báo vượt, không panic); muốn biết lỗi dùng `thu_kiem_xuong`.
pub fn kiem_xuong(k: &BoKhung, gh: &GioiHanKhop, i: usize, q: Q) -> f64 {
    thu_kiem_xuong(k, gh, i, q).unwrap_or(f64::INFINITY)
}

/// Thuần f64: kẹp độ lệch thế giới `w`; None = đã trong giới hạn (± `DUNG_SAI_DO`).
fn kep_the_gioi(w: Q, tr: &TrucKhop, gh: &GioiHanKhop) -> Option<Q> {
    let goc = goc_the_gioi(w, tr);
    if vuot_thanh_phan(gh, goc).iter().all(|v| *v <= DUNG_SAI_DO) {
        return None;
    }
    let kep = |x: f64, (a, b): (f64, f64)| kep_an_toan(x, a, b).to_radians();
    let tau = kep(goc[0], gh.xoan);
    let mut v = tr.gap * kep(goc[1], gh.gap) + tr.dang * kep(goc[2], gh.dang);
    // Hộp giới hạn chứa gốc ⇒ co v về |v| < π vẫn nằm trong hộp, và tách lại cho đúng v (kẹp lặp lại không đổi).
    let tran = std::f64::consts::PI * (1.0 - 1e-9);
    if v.length() > tran {
        v *= tran / v.length();
    }
    Some(q_tu_truc_goc_d(v) * Q::from_axis_angle(tr.xoan, tau))
}

/// `x.clamp(a, b)` khi a ≤ b; giới hạn hỏng (min > max hoặc NaN) → giữ `x` (thành phần đó không áp giới hạn),
/// không panic như `f64::clamp`.
fn kep_an_toan(x: f64, a: f64, b: f64) -> f64 {
    if a <= b { x.clamp(a, b) } else { x }
}

/// Như `kep_xuong` nhưng chỉ số xương ngoài phạm vi → `Err(LoiDong::NgoaiTam)`.
pub fn thu_kep_xuong(k: &BoKhung, gh: &GioiHanKhop, i: usize, q: Q) -> Result<Q, LoiDong> {
    thu_kep_xuong_voi(k, gh, i, q, TuyChonDo::default())
}

/// Như `thu_kep_xuong`, theo tuỳ chọn đo `tc` (kẹp cùng định nghĩa góc với `goc_khop_voi`).
pub fn thu_kep_xuong_voi(k: &BoKhung, gh: &GioiHanKhop, i: usize, q: Q, tc: TuyChonDo) -> Result<Q, LoiDong> {
    kiem_chi_so(k, i, "kep_xuong")?;
    let r0 = xoay_nghi(k, i);
    let td = truc_do(k, i, gh.ten, tc);
    Ok(kep_the_gioi(sang_the_gioi(r0, q), &td.truc, &gh_tuong_doi(gh, &td)).map_or(q, |w| sang_cuc_bo(r0, w)))
}

/// Kẹp `q` vào giới hạn (kẹp lặp lại không đổi). Trong giới hạn → trả nguyên `q`. Thành phần không vượt giữ nguyên.
/// Chỉ số xương ngoài phạm vi → quaternion NaN (không panic, không lặng lẽ thành số đẹp); muốn biết lỗi dùng
/// `thu_kep_xuong`.
pub fn kep_xuong(k: &BoKhung, gh: &GioiHanKhop, i: usize, q: Q) -> Q {
    thu_kep_xuong(k, gh, i, q).unwrap_or(Q::from_xyzw(f64::NAN, f64::NAN, f64::NAN, f64::NAN))
}

/// Cục bộ từ thế giới: R0ᵀ·w·R0 (như `q_the_gioi_thuan`).
fn sang_cuc_bo(r0: M3, w: Q) -> Q {
    let v = r0.transpose() * V3::new(w.x, w.y, w.z);
    Q::from_xyzw(v.x, v.y, v.z, w.w)
}

/// Các xương của `bang` có trong khung: (chỉ số, giới hạn, R0, trục đo theo `tc`).
fn xuong_co(k: &BoKhung, bang: &[GioiHanKhop], tc: TuyChonDo) -> Vec<(usize, GioiHanKhop, M3, TrucDo)> {
    bang.iter()
        .filter_map(|gh| {
            let i = k.vrm_xuong(gh.ten)?;
            Some((i, *gh, xoay_nghi(k, i), truc_do(k, i, gh.ten, tc)))
        })
        .collect()
}

/// Mọi (xương, khung) vượt giới hạn trong `cd` theo `bang` (xương không có trong bảng/khung bỏ qua), xếp (khung, xương).
/// Quaternion không hữu hạn → báo vượt với `do_vuot = ∞` (clip hỏng không lọt). Ô ngoài `cd.xoay` (clip ngắn hơn
/// F·B) → bỏ qua, không panic.
pub fn kiem_chuyen_dong(k: &BoKhung, cd: &ChuyenDong, bang: &[GioiHanKhop]) -> Vec<VuotGioiHan> {
    kiem_chuyen_dong_voi(k, cd, bang, TuyChonDo::default())
}

/// Như `kiem_chuyen_dong`, theo tuỳ chọn đo `tc`.
pub fn kiem_chuyen_dong_voi(k: &BoKhung, cd: &ChuyenDong, bang: &[GioiHanKhop], tc: TuyChonDo) -> Vec<VuotGioiHan> {
    let ds = xuong_co(k, bang, tc);
    let mut ra = Vec::new();
    for f in 0..cd.so_khung {
        for (i, gh, r0, td) in &ds {
            let Some(&q) = cd.xoay.get(cd.o(f, *i)) else { continue };
            let goc = cong_bu(goc_the_gioi(sang_the_gioi(*r0, q_sang_d(q)), &td.truc), td);
            let v = if goc.iter().all(|x| x.is_finite()) {
                vuot_thanh_phan(gh, goc).into_iter().fold(0.0, f64::max)
            } else {
                f64::INFINITY
            };
            if v > DUNG_SAI_DO {
                ra.push(VuotGioiHan { xuong: *i, khung: f, do_vuot: v });
            }
        }
    }
    ra.sort_by_key(|v| (v.khung, v.xuong));
    ra
}

/// Kẹp tại chỗ mọi xương có trong `bang`, mọi khung (ghi lại f32).
pub fn kep_chuyen_dong(k: &BoKhung, cd: &mut ChuyenDong, bang: &[GioiHanKhop]) {
    kep_chuyen_dong_voi(k, cd, bang, TuyChonDo::default())
}

/// Như `kep_chuyen_dong`, theo tuỳ chọn đo `tc`.
pub fn kep_chuyen_dong_voi(k: &BoKhung, cd: &mut ChuyenDong, bang: &[GioiHanKhop], tc: TuyChonDo) {
    for (i, gh, r0, td) in xuong_co(k, bang, tc) {
        let gh = gh_tuong_doi(&gh, &td);
        for f in 0..cd.so_khung {
            let o = cd.o(f, i);
            let Some(&q) = cd.xoay.get(o) else { break };
            if let Some(w) = kep_the_gioi(sang_the_gioi(r0, q_sang_d(q)), &td.truc, &gh) {
                cd.xoay[o] = q_sang_f(sang_cuc_bo(r0, w));
            }
        }
    }
}
