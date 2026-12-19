//! Nút gạt hình dáng (morph target): thưa (sparse, mặc định) | đặc (như Python) | bỏ.
//! Tên ghi vào `mesh.extras.targetNames`, `mesh.weights` = 0.
//!
//! Thưa: chỉ giữ đỉnh có delta khác 0 (|delta|∞ > `NGUONG_BO_DINH`), ghi bằng `BoDem::them_thua` → cỡ BIN
//! ≈ số đỉnh giữ × 16 B (12 B giá trị + ≤ 4 B chỉ số). Nút gạt toàn 0 vẫn giữ (để thứ tự/tên morph target trùng
//! Python) dưới dạng MỘT phần tử (đỉnh 0, delta 0) vì glTF cấm `sparse.count = 0`.

use crate::kieu::{CachGhiHinh, DuLieuHinh, HinhXuat, LoiXuat};
use serde_json::{json, Value};
use std::collections::HashSet;
use xuong_glb::kieu::{BoDem, Dich, KieuPhan};
use xuong_kieu::kieu::{Hinh, Vec3};

/// Đỉnh có |delta|∞ ≤ ngưỡng này (mét) bị bỏ khỏi accessor thưa. 0 = chỉ bỏ delta đúng bằng 0 (không làm lệch
/// lưới dựng lại chút nào).
pub const NGUONG_BO_DINH: f32 = 0.0;

/// Kiểm bất biến của `Hinh`: cùng độ dài, chỉ số tăng ngặt, < so_dinh, delta hữu hạn.
fn kiem(h: &Hinh, so_dinh: usize) -> Result<(), LoiXuat> {
    let sai = |m: String| Err(LoiXuat::DauVaoSai(format!("nút gạt '{}': {m}", h.ten)));
    if h.chi_so.len() != h.delta.len() {
        return sai(format!("{} chỉ số nhưng {} delta", h.chi_so.len(), h.delta.len()));
    }
    if let Some(k) = h.chi_so.windows(2).position(|w| w[1] <= w[0]) {
        return sai(format!("chỉ số không tăng ngặt ở vị trí {}", k + 1));
    }
    if let Some(&c) = h.chi_so.last().filter(|&&c| c as usize >= so_dinh) {
        return sai(format!("chỉ số {c} ≥ số đỉnh {so_dinh}"));
    }
    if let Some(k) = h.delta.iter().position(|d| !d.is_finite()) {
        return sai(format!("delta thứ {k} không hữu hạn"));
    }
    Ok(())
}

/// Phần thưa sau khi bỏ đỉnh delta ≈ 0; rỗng → một phần tử (0, 0).
fn thua(h: &Hinh) -> DuLieuHinh {
    let giu = h.delta.iter().filter(|d| d.abs().max_element() > NGUONG_BO_DINH).count();
    let mut chi_so = Vec::with_capacity(giu.max(1));
    let mut delta = Vec::with_capacity(giu.max(1));
    for (&c, &d) in h.chi_so.iter().zip(&h.delta) {
        if d.abs().max_element() > NGUONG_BO_DINH {
            chi_so.push(c);
            delta.push(d);
        }
    }
    if chi_so.is_empty() {
        chi_so.push(0);
        delta.push(Vec3::ZERO);
    }
    DuLieuHinh::Thua { chi_so, delta }
}

/// Mảng đặc như `np.add.at(dac, chi_so, delta)` (chỉ số đã kiểm tăng ngặt nên là gán).
fn dac(h: &Hinh, so_dinh: usize) -> DuLieuHinh {
    let mut v = vec![Vec3::ZERO; so_dinh];
    for (&c, &d) in h.chi_so.iter().zip(&h.delta) {
        v[c as usize] += d;
    }
    DuLieuHinh::Dac(v)
}

/// XUAT-2.7 — chuẩn bị các morph target theo `cach` (Bo → rỗng). Thua: giữ `chi_so`/`delta` (bỏ delta = 0);
/// Dac: cộng dồn vào mảng `so_dinh` phần tử như `np.add.at` của Python. Chỉ số ≥ so_dinh / không tăng → `DauVaoSai`.
/// Pass: dựng đặc lại lệch golden ≤ 1e-7 m; cỡ phần nút gạt ≤ 1,1 × Σ(đỉnh khác 0) × 16 B; chế độ Dac khớp Python.
/// Tên trùng nhau → `DauVaoSai` (Python dùng dict nên tên là duy nhất).
pub fn dung(hinh: &[Hinh], so_dinh: usize, cach: CachGhiHinh) -> Result<Vec<HinhXuat>, LoiXuat> {
    if cach == CachGhiHinh::Bo {
        return Ok(Vec::new());
    }
    let mut da_co = HashSet::with_capacity(hinh.len());
    let mut ra = Vec::with_capacity(hinh.len());
    for h in hinh {
        if !da_co.insert(h.ten.as_str()) {
            return Err(LoiXuat::DauVaoSai(format!("nút gạt '{}' trùng tên", h.ten)));
        }
        kiem(h, so_dinh)?;
        let du_lieu = if cach == CachGhiHinh::Dac { dac(h, so_dinh) } else { thua(h) };
        ra.push(HinhXuat { ten: h.ten.clone(), du_lieu });
    }
    Ok(ra)
}

/// XUAT-2.7 — tên morph target theo thứ tự ghi (để `hoat_anh` ánh xạ kênh weights).
pub fn ten(hinh: &[HinhXuat]) -> Vec<String> {
    hinh.iter().map(|h| h.ten.clone()).collect()
}

/// XUAT-2.7 — JSON `extras` của mesh: {"targetNames": [...]}. Pass: trùng golden ở chế độ Dac.
/// Tên trùng → `DauVaoSai`.
pub fn extras(ten: &[String]) -> Result<Value, LoiXuat> {
    let mut da_co = HashSet::with_capacity(ten.len());
    if let Some(t) = ten.iter().find(|t| !da_co.insert(t.as_str())) {
        return Err(LoiXuat::DauVaoSai(format!("tên nút gạt '{t}' trùng")));
    }
    Ok(json!({ "targetNames": ten }))
}

/// XUAT-2.7 (thêm) — ghi các morph target vào `dem`, trả mảng `targets` của primitive: [{"POSITION": acc}, …].
/// Thưa → `BoDem::them_thua` (min/max trên mảng đặc tương đương); Dac → `them_f32` VEC3, đích đỉnh, min/max
/// (như Python). Mảng đặc dài khác `so_dinh` → `DauVaoSai`; lỗi tầng GLB → `LoiXuat::Glb`.
pub fn ghi(dem: &mut BoDem, hinh: &[HinhXuat], so_dinh: usize) -> Result<Vec<Value>, LoiXuat> {
    let n = u32::try_from(so_dinh).map_err(|_| LoiXuat::QuaGioiHan(format!("{so_dinh} đỉnh")))?;
    let mut targets = Vec::with_capacity(hinh.len());
    let mut phang: Vec<f32> = Vec::new();
    for h in hinh {
        let acc = match &h.du_lieu {
            DuLieuHinh::Thua { chi_so, delta } => dem.them_thua(n, chi_so, delta, true),
            DuLieuHinh::Dac(v) => {
                if v.len() != so_dinh {
                    return Err(LoiXuat::DauVaoSai(format!("nút gạt '{}': {} đỉnh ≠ {so_dinh}", h.ten, v.len())));
                }
                phang.clear();
                phang.extend(v.iter().flat_map(|d| d.to_array()));
                dem.them_f32(&phang, KieuPhan::Vec3, Some(Dich::Dinh), true)
            }
        }
        .map_err(|e| LoiXuat::Glb(format!("nút gạt '{}': {e}", h.ten)))?;
        targets.push(json!({ "POSITION": acc }));
    }
    Ok(targets)
}
