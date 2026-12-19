//! Ràng buộc khép có lan (MAT-2.4): kéo cặp bờ (mí/môi trên ↔ dưới) về khe `khe`, rồi lan chuyển động ra
//! vùng quanh bờ bằng nội suy điều hoà (Gauss–Seidel trên kề đỉnh; bờ cố định = giá trị cặp, ngoài bán kính
//! lan = 0). Vì giá trị lan giảm dần đơn điệu từ bờ ra ngoài, đỉnh trong mí đi ít hơn đỉnh bờ nên không vượt
//! qua bờ đối diện. Có `tam_xoay` (tâm nhãn cầu): trường lan là véc-tơ quay quanh tâm → mí trượt trên mặt cầu,
//! khoảng cách tới tâm giữ nguyên (không xuyên nhãn cầu). Không có: trường là véc-tơ tịnh tiến (môi).

use crate::khep_cap::{gia_tri_cap, gia_tri_cap_dau, quang_doi};
use crate::kieu::{CapKhep, Ke, LoiHinh, Quat, Vec3};
use crate::trac_dia::khoang_cach;

/// Tham số khép.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CauHinhKhep {
    /// Khe đích giữa hai đỉnh của cặp (mét).
    pub khe: f32,
    /// Phần quãng đường đỉnh trên đi ∈ [0, 1] (mí ~0,8).
    pub ty_le_tren: f32,
    /// Bán kính trắc địa vùng lan quanh bờ (mét).
    pub ban_kinh_lan: f32,
    /// Some(tâm nhãn cầu): khép bằng quay quanh tâm; None: tịnh tiến.
    pub tam_xoay: Option<Vec3>,
    /// Số vòng Gauss–Seidel tối đa.
    pub so_vong: usize,
}

impl Default for CauHinhKhep {
    fn default() -> Self {
        CauHinhKhep { khe: 0.0001, ty_le_tren: 0.8, ban_kinh_lan: 0.008, tam_xoay: None, so_vong: 400 }
    }
}

/// Kết quả: khe lớn nhất sau khép (mét), số đỉnh đã dời, và cảnh báo dời bờ so với bán kính lan.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KetQuaKhep {
    pub khe_lon_nhat: f32,
    pub so_dinh_dong: usize,
    /// Tỉ lệ quãng dời bờ lớn nhất / `ban_kinh_lan` (0 khi bán kính ≤ 0 hoặc +∞ — không lan / lan vô hạn).
    pub ty_le_doi_lan: f32,
    /// Cảnh báo (không phải lỗi): `ty_le_doi_lan` ≥ `DOI_TOI_DA_THEO_LAN`.
    pub doi_vuot_lan: bool,
}

/// Ngưỡng CẢNH BÁO tỉ lệ dời bờ / bán kính lan (MAT-2.4). Chỉ bật cờ `doi_vuot_lan`, không chặn: người kiểm
/// MAT-2.5 đo 6000 ca thấy 95 % ca bị chặn theo tỉ lệ này là chặn nhầm (không xuyên); xuyên thật do mí thấp
/// so với bán kính lan chứ không do tỉ lệ dời/lan.
pub const DOI_TOI_DA_THEO_LAN: f32 = 0.9;

/// Khép `dinh` (dáng hiện tại) theo `cap`; `out[i] += delta_i`. Lỗi khi cặp lệch độ dài / chỉ số sai / rỗng;
/// `KhongHuuHan` khi `khe`, `ty_le_tren`, `tam_xoay`, `ban_kinh_lan` hoặc đỉnh của cặp là NaN/vô hạn
/// (`ban_kinh_lan` = +∞ được phép). Lỗi thì `out` giữ nguyên. Dời bờ ≥ `DOI_TOI_DA_THEO_LAN · ban_kinh_lan`
/// KHÔNG còn là lỗi: vẫn khép, trả Ok với cờ `doi_vuot_lan` (xem `KetQuaKhep`).
/// Hợp đồng `cap`: `tren[k]` và `duoi[k]` là hai đỉnh đối ứng cùng cột, hai bờ cùng chiều; ghép lệch cột/đảo
/// chiều vẫn khép về `khe` nhưng gây xuyên (người kiểm đo 0,17–3 mm) — hàm không kiểm được điều này.
/// Cặp đã vượt qua nhau (đè) chỉ bị kéo sát lại, vẫn đè — dùng `khep_lan_co_huong` nếu có thể đè.
pub fn khep_lan(dinh: &[Vec3], ke: &Ke, cap: &CapKhep, ch: &CauHinhKhep, out: &mut [Vec3]) -> Result<KetQuaKhep, LoiHinh> {
    khep_chung(dinh, ke, cap, ch, None, out)
}

/// Như `khep_lan` nhưng có dấu: chiều "trên" của mỗi cặp lấy từ dáng mở `mo` (cùng chỉ số với `dinh`), nên
/// cặp đã đè (bờ trên nằm dưới bờ dưới) được kéo xuyên trở lại về khe dương (MAT-2.5: chuyển L3 sang mắt nhỏ).
pub fn khep_lan_co_huong(
    dinh: &[Vec3],
    ke: &Ke,
    cap: &CapKhep,
    ch: &CauHinhKhep,
    mo: &[Vec3],
    out: &mut [Vec3],
) -> Result<KetQuaKhep, LoiHinh> {
    let n = dinh.len().min(ke.so_dinh());
    if mo.len() < n {
        return Err(LoiHinh::KichThuoc { vat: "mo".into(), can: n, co: mo.len() });
    }
    khep_chung(dinh, ke, cap, ch, Some(mo), out)
}

fn khep_chung(dinh: &[Vec3], ke: &Ke, cap: &CapKhep, ch: &CauHinhKhep, mo: Option<&[Vec3]>, out: &mut [Vec3]) -> Result<KetQuaKhep, LoiHinh> {
    let n = dinh.len().min(ke.so_dinh());
    kiem(cap, n, out.len())?;
    kiem_tham_so(dinh, cap, ch)?;
    if let Some(mo) = mo {
        kiem_tham_so(mo, cap, ch)?;
    }
    let (mut gt, mut dem) = (vec![Vec3::ZERO; n], vec![0u32; n]);
    let mut doi_lon = 0f32;
    for (&a, &b) in cap.tren.iter().zip(&cap.duoi) {
        let (pa, pb) = (dinh[a as usize], dinh[b as usize]);
        let (va, vb) = match mo {
            Some(mo) => gia_tri_cap_dau(pa, pb, mo[a as usize], mo[b as usize], ch),
            None => gia_tri_cap(pa, pb, ch),
        };
        doi_lon = doi_lon.max(quang_doi(pa, pb, va, vb, ch));
        gt[a as usize] += va;
        gt[b as usize] += vb;
        dem[a as usize] += 1;
        dem[b as usize] += 1;
    }
    for (g, &c) in gt.iter_mut().zip(&dem) {
        if c > 1 {
            *g /= c as f32;
        }
    }
    let nguon: Vec<u32> = cap.tren.iter().chain(&cap.duoi).copied().collect();
    let kc = khoang_cach(dinh, ke, &nguon, ch.ban_kinh_lan);
    let tu_do: Vec<usize> = (0..n).filter(|&i| dem[i] == 0 && kc[i] < ch.ban_kinh_lan).collect();
    lan(ke, &tu_do, &mut gt, ch.so_vong);
    let moi = |i: usize| match ch.tam_xoay {
        Some(c) => c + Quat::from_scaled_axis(gt[i]) * (dinh[i] - c),
        None => dinh[i] + gt[i],
    };
    let mut so_dinh_dong = 0;
    for (i, o) in out.iter_mut().enumerate().take(n) {
        if gt[i] != Vec3::ZERO {
            *o += moi(i) - dinh[i];
            so_dinh_dong += 1;
        }
    }
    let khe_lon_nhat =
        cap.tren.iter().zip(&cap.duoi).map(|(&a, &b)| moi(a as usize).distance(moi(b as usize))).fold(0.0, f32::max);
    let ty_le_doi_lan = ty_le_doi(doi_lon, ch);
    Ok(KetQuaKhep { khe_lon_nhat, so_dinh_dong, ty_le_doi_lan, doi_vuot_lan: ty_le_doi_lan >= DOI_TOI_DA_THEO_LAN })
}

/// Nội suy điều hoà: đỉnh tự do = trung bình láng giềng; đỉnh khác giữ nguyên (bờ = giá trị cặp, ngoài = 0).
fn lan(ke: &Ke, tu_do: &[usize], gt: &mut [Vec3], so_vong: usize) {
    let thang = gt.iter().map(|v| v.length()).fold(0.0, f32::max);
    for _ in 0..so_vong {
        let mut doi = 0f32;
        for &i in tu_do {
            let (mut tong, mut so) = (Vec3::ZERO, 0u32);
            for &j in ke.hang(i) {
                if let Some(&v) = gt.get(j as usize) {
                    tong += v;
                    so += 1;
                }
            }
            if so > 0 {
                let moi = tong / so as f32;
                doi = doi.max(moi.distance(gt[i]));
                gt[i] = moi;
            }
        }
        if doi <= thang * 1e-7 {
            break;
        }
    }
}

/// Tham số và đỉnh của cặp phải hữu hạn (NaN trước đây cho Ok với `khe_lon_nhat` = 0 sai hoặc `out` NaN).
fn kiem_tham_so(dinh: &[Vec3], cap: &CapKhep, ch: &CauHinhKhep) -> Result<(), LoiHinh> {
    let loi = |v: &str| Err(LoiHinh::KhongHuuHan(v.into()));
    if !ch.khe.is_finite() {
        return loi("khe");
    }
    if !ch.ty_le_tren.is_finite() {
        return loi("ty_le_tren");
    }
    if ch.ban_kinh_lan.is_nan() || ch.ban_kinh_lan == f32::NEG_INFINITY {
        return loi("ban_kinh_lan");
    }
    if ch.tam_xoay.is_some_and(|c| !c.is_finite()) {
        return loi("tam_xoay");
    }
    if cap.tren.iter().chain(&cap.duoi).any(|&v| !dinh[v as usize].is_finite()) {
        return loi("dinh của cặp");
    }
    Ok(())
}

/// Tỉ lệ quãng dời bờ lớn nhất (mét) / `ban_kinh_lan`; 0 khi bán kính ≤ 0 (không lan) hoặc không hữu hạn.
fn ty_le_doi(doi: f32, ch: &CauHinhKhep) -> f32 {
    if ch.ban_kinh_lan <= 0.0 || !ch.ban_kinh_lan.is_finite() {
        return 0.0;
    }
    doi / ch.ban_kinh_lan
}

/// Kiểm cặp: cùng độ dài, không rỗng, chỉ số trong phạm vi lưới và `out`.
fn kiem(cap: &CapKhep, n: usize, so_out: usize) -> Result<(), LoiHinh> {
    if cap.tren.len() != cap.duoi.len() {
        return Err(LoiHinh::KichThuoc { vat: "cap.duoi".into(), can: cap.tren.len(), co: cap.duoi.len() });
    }
    if cap.tren.is_empty() {
        return Err(LoiHinh::Rong("cap".into()));
    }
    let lon = cap.tren.iter().chain(&cap.duoi).map(|&v| v as usize).max().unwrap_or(0);
    if lon >= n.min(so_out) {
        return Err(LoiHinh::KichThuoc { vat: "dinh".into(), can: lon + 1, co: n.min(so_out) });
    }
    Ok(())
}

#[cfg(test)]
#[path = "khep_lan_thu.rs"]
mod thu;
