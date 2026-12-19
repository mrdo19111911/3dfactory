//! Bán kính chồng bắt buộc của hai phần cứng và phép uốn góc giữ bán kính (xem đầu `nep.rs`).

use super::{CauHinhNep, KhopNep, PhiaThan};
use crate::kieu::{NhanVat, Vec3};
use glam::{Mat3, Quat};
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, PI};
use xuong_do_da::cong::ban_kinh_vung::{ban_kinh, ti_le_co};

/// Bên của đỉnh so với tâm khớp (luật bên của thước ô): 1 nếu cùng bên hoặc tâm ở mặt giữa.
fn ben(c0: Vec3) -> f32 {
    if c0.x.abs() > 1e-3 { c0.x.signum() } else { 0.0 }
}

/// Cạnh trung bình (m) của lưới nghỉ.
fn canh_tb(nv: &NhanVat) -> f32 {
    let tong: f64 = nv.tam.iter().map(|t| (0..3).map(|k| nv.dinh[t[k] as usize].distance(nv.dinh[t[(k + 1) % 3] as usize]) as f64).sum::<f64>()).sum();
    (tong / (3 * nv.tam.len()).max(1) as f64) as f32
}

/// r lớn nhất (m) của ô (x, r) cỡ max(1 cm·cỡ người, cạnh trung bình) phía TRONG khúc gập mà phần theo con (≥ 1/2 góc) quay cứng +θ chồng lên
/// phần thân (< 1/2) cùng ô; xét đỉnh cùng bên trong bán kính vùng R của thước. 0 = không chồng.
pub fn ban_kinh_chong(nv: &NhanVat, kh: &KhopNep, xoay: &[Mat3]) -> f32 {
    let s = ti_le_co(&nv.dinh);
    let (r_vung, o) = (ban_kinh(&nv.khung, kh.xuong, s).0, (0.01 * s).max(canh_tb(nv)));
    let b = ben(kh.c0);
    let mut tmax: HashMap<(i32, i32), f32> = HashMap::new();
    let mut bmin: HashMap<(i32, i32), f32> = HashMap::new();
    for (v, &p) in nv.dinh.iter().enumerate() {
        if p.distance(kh.c0) >= r_vung || (b != 0.0 && p.x * b <= 0.0) {
            continue;
        }
        let (xa, r, psi) = kh.tru(p);
        if !(psi > 0.0 && psi < PI) {
            continue;
        }
        let key = ((xa / o).floor() as i32, (r / o).floor() as i32);
        if super::ti_le_theo(&xoay[v], kh) >= 0.5 {
            let e = tmax.entry(key).or_insert(f32::MIN);
            *e = e.max(psi + kh.theta);
        } else {
            let e = bmin.entry(key).or_insert(f32::MAX);
            *e = e.min(psi);
        }
    }
    tmax.iter().filter(|(k, &t)| bmin.get(k).is_some_and(|&b| t > b)).map(|(k, _)| (k.1 + 1) as f32 * o).fold(0.0, f32::max)
}

/// g(ψ): phần góc gập điểm mặt trong ở góc ψ ∈ [0, π] nhận (giảm tuyến tính 1 → 0 trên dải W quanh π/2).
fn g(psi: f32, w: f32) -> f32 {
    ((FRAC_PI_2 + 0.5 * w - psi) / w).clamp(0.0, 1.0)
}

/// Uốn khớp `kh` (bán kính chồng `rc`, độ mạnh `manh`) trên lưới LBS `x`, hệ số bán kính k = (phía con, phía thân)
/// chọn theo `phia[v]` (true = con), lõm LBS `lom`, chỉ đỉnh `lien[v]` (None = mọi đỉnh ứng viên): trả (đỉnh, vị trí mới, λ) các
/// đỉnh có λ > 0. Vị trí mới = c1 + hướng(lerp(x − c1, uốn − c1, λ))·r_mới, r_mới = |x − c1| + k_r·λ·(đích − |x − c1|),
/// đích = max(r0, |x − c1|) nếu k_r ≥ 0 (trả phần LBS kéo vào, không vượt nghỉ), min(r0 − `lom`, |x − c1|) nếu k_r < 0
/// (kéo vào, không sâu hơn lõm sẵn có `lom` ≥ 0 của LBS; ngoài bán kính mỏm: `keo_xa`·lom). Cộng `phong`·λ (thử).
pub fn uon(nv: &NhanVat, kh: &KhopNep, (rc, manh): (f32, f32), ch: &CauHinhNep, x: &[Vec3], (k, lom): ((f32, f32), f32), phia: &[bool], lien: Option<&[bool]>) -> Vec<(u32, Vec3, f32)> {
    let w = (ch.be_rong * kh.theta).min(PI).max(kh.theta);
    let b = ben(kh.c0);
    let r_het = rc * (1.0 + ch.mo_r.max(0.0));
    let c1 = kh.m_cha.transform_point3(kh.c0);
    let r_mom = ban_kinh(&nv.khung, kh.xuong, ti_le_co(&nv.dinh)).1;
    let mut n = Vec::new();
    match ch.phia_than {
        PhiaThan::TiepTuyen => xuong_kieu::kieu::phap_tuyen(&nv.dinh, &nv.tam, &mut n), // pháp tuyến NGHỈ (LBS ở nếp bị rối)
        PhiaThan::KepLun(_) => xuong_kieu::kieu::phap_tuyen(x, &nv.tam, &mut n),
        _ => {}
    }
    let mut ra = Vec::new();
    for (v, &p) in nv.dinh.iter().enumerate().take(x.len()) {
        if lien.is_some_and(|m| !m[v]) || (b != 0.0 && p.x * b <= 0.0) {
            continue; // nửa người bên kia (luật bên của thước ô)
        }
        let (_, r, psi) = kh.tru(p);
        if psi >= PI {
            continue; // mặt ngoài: giữ LBS
        }
        let h = if r <= rc { 1.0 } else if r_het > rc { (1.0 - (r - rc) / (r_het - rc)).max(0.0) } else { 0.0 };
        // tắt dần về hai hướng xương (ψ = 0, π) để nối liền với mặt ngoài (LBS)
        let l = h * psi.sin() * manh;
        if l <= 0.0 {
            continue;
        }
        let q = Quat::from_axis_angle(kh.truc, kh.theta * g(psi, w));
        let u = kh.m_cha.transform_point3(kh.c0 + q * (p - kh.c0));
        let (dx, du) = (x[v] - c1, u - c1);
        let (rx, r0) = (dx.length(), p.distance(kh.c0));
        let huong = (dx + (du - dx) * l).try_normalize().unwrap_or(dx);
        let k_r = if phia.get(v).copied().unwrap_or(false) { k.0 } else { k.1 };
        let sau = if r0 >= r_mom { lom * ch.keo_xa } else { lom };
        let dich = if k_r >= 0.0 { r0.max(rx) } else { (r0 - sau).min(rx) };
        let mut q = c1 + huong * (rx + k_r.abs() * l * (dich - rx) + ch.phong * l);
        if !phia.get(v).copied().unwrap_or(false) {
            match ch.phia_than {
                PhiaThan::Cau => {}
                PhiaThan::Bo => continue,
                PhiaThan::TiepTuyen => q = tiep_tuyen(x[v], q, kh.m_cha.transform_vector3(n[v]).normalize_or_zero(), c1),
                PhiaThan::KepLun(m) => q += n[v] * ((q - x[v]).dot(n[v]) + m).min(0.0) * -1.0,
            }
        }
        ra.push((v as u32, q, l));
    }
    ra
}

/// Đỉnh phía thân: đặt lên MẶT PHẲNG TIẾP XÚC tại `x` (pháp tuyến `n`, không lún vào trong), cùng bán kính tới tâm khớp
/// `c1` như đích trên mặt cầu `q` (không lồi/lõm thêm so với cách cũ): giao của mặt phẳng với mặt cầu |p − c1| = |q − c1|
/// là đường tròn tâm f (chân của c1 trên mặt phẳng); lấy điểm của đường tròn theo hướng hình chiếu của q.
fn tiep_tuyen(x: Vec3, q: Vec3, n: Vec3, c1: Vec3) -> Vec3 {
    let f = x - n * (x - c1).dot(n);
    let r2 = (q - c1).length_squared() - (f - c1).length_squared();
    let pq = q - n * (q - x).dot(n);
    match (pq - f).try_normalize() {
        Some(w) if r2 > 0.0 => f + w * r2.sqrt(),
        _ => x,
    }
}
