//! Các bước con của `dung::tu_newcharmorph` (con của `dung.rs`): kiểm chỉ số một lần, sinh lưới từ tham số,
//! hạ tay, sắp xương cha trước con. Hệ Python, f64. Không tự tính lại những gì module khác đã có.

use crate::kieu::{BoXuongNguon, LoiNguon, MayHinh, NcmNhanVat, ThamSo};
use crate::{khung_luat, ten_vrm, thanh, tu_the_ncm};
use glam::DVec3;
use std::collections::BTreeMap;
use std::sync::Arc;
use xuong_kieu::kieu::TenVrm;

/// Kiểm MỘT LẦN mọi chỉ số của bộ xương nguồn (vì `khung_luat::dau_duoi` coi chỉ số ngoài phạm vi là "không có
/// khớp", `tu_the_ncm::lbs` bỏ qua ô trỏ xương ngoài): độ dài cha/khop_dau/khop_duoi = B; cha ∈ −1..B;
/// khop_dau/khop_duoi ∈ −1..J (J = k_con_tro − 1); da đủ `n_dinh` hàng, xương da < B; CSR khớp/da: con_tro không
/// giảm và ≤ số ô, k_chi_so < N, k_lech đủ J (để không chạm `debug_assert` của `khop_tu_luoi` / `tu_the_ncm::lbs`).
pub(super) fn kiem_chi_so(x: &BoXuongNguon, n_dinh: usize) -> Result<(), LoiNguon> {
    kiem_csr("k", &x.k_con_tro, x.k_chi_so.len().min(x.k_trong_so.len()))?;
    kiem_csr("d", &x.d_con_tro, x.d_xuong.len().min(x.d_trong_so.len()))?;
    if let Some((o, &i)) = x.k_chi_so.iter().enumerate().find(|(_, &i)| i as usize >= n_dinh) {
        return Err(LoiNguon::KhongHoTro(format!("bộ xương: k_chi_so[{o}] = {i} ngoài 0..{n_dinh}")));
    }
    let so_khop = x.k_con_tro.len().saturating_sub(1);
    if x.k_lech.len() < so_khop {
        return Err(LoiNguon::SaiCo { vat: "bộ xương: k_lech (J)".into(), can: so_khop, co: x.k_lech.len() });
    }
    let b = x.so_xuong();
    for (vat, n) in [("bộ xương: cha", x.cha.len()), ("bộ xương: khop_dau", x.khop_dau.len()), ("bộ xương: khop_duoi", x.khop_duoi.len())] {
        if n != b {
            return Err(LoiNguon::SaiCo { vat: vat.into(), can: b, co: n });
        }
    }
    let j = x.k_con_tro.len().saturating_sub(1);
    ngoai_pham_vi("cha", &x.cha, b)?;
    ngoai_pham_vi("khop_dau", &x.khop_dau, j)?;
    ngoai_pham_vi("khop_duoi", &x.khop_duoi, j)?;
    if x.n_dinh() != n_dinh {
        return Err(LoiNguon::SaiCo { vat: "da bộ xương (số hàng = số đỉnh)".into(), can: n_dinh, co: x.n_dinh() });
    }
    if let Some((o, &xb)) = x.d_xuong.iter().enumerate().find(|(_, &v)| v as usize >= b) {
        return Err(LoiNguon::KhongHoTro(format!("bộ xương: d_xuong[{o}] = {xb} ngoài 0..{b}")));
    }
    Ok(())
}

/// CSR `<ten>_con_tro`: không giảm, phần tử cuối ≤ `so_o` (số ô thật có).
fn kiem_csr(ten: &str, ct: &[usize], so_o: usize) -> Result<(), LoiNguon> {
    if let Some(i) = ct.windows(2).position(|c| c[1] < c[0]) {
        return Err(LoiNguon::KhongHoTro(format!("bộ xương: {ten}_con_tro giảm ở hàng {i}")));
    }
    match ct.last() {
        Some(&e) if e > so_o => Err(LoiNguon::SaiCo { vat: format!("bộ xương: số ô {ten}_con_tro"), can: e, co: so_o }),
        _ => Ok(()),
    }
}

fn ngoai_pham_vi(ten: &str, ds: &[i32], gioi_han: usize) -> Result<(), LoiNguon> {
    match ds.iter().enumerate().find(|(_, &c)| c < -1 || (c >= 0 && c as usize >= gioi_han)) {
        Some((i, c)) => Err(LoiNguon::KhongHoTro(format!("bộ xương: {ten}[{i}] = {c} ngoài −1..{gioi_han}"))),
        None => Ok(()),
    }
}

/// Số đỉnh có hàng da rỗng hoặc tổng trọng số 0 / không hữu hạn (da_csr trả hàng rỗng → đỉnh đứng yên).
pub fn dem_hang_da_rong(x: &BoXuongNguon) -> usize {
    x.d_con_tro
        .windows(2)
        .filter(|c| {
            let tong: f64 = x.d_trong_so.get(c[0]..c[1]).map_or(0.0, |w| w.iter().sum());
            tong == 0.0 || !tong.is_finite()
        })
        .count()
}

/// Bước 1 (`_sinh_luoi`): lưới nghỉ từ `p.gia_tri` (CHỈ gia_tri; thanh khác = mặc định) + {tên: giá trị đã kẹp}.
pub(super) fn sinh_luoi(nv: &NcmNhanVat, p: &ThamSo) -> Result<(Vec<DVec3>, BTreeMap<String, f64>), LoiNguon> {
    let mut may = MayHinh::moi(Arc::new(nv.clone()));
    if !p.gia_tri.is_empty() {
        may.dat_tham_so(&ThamSo { gia_tri: p.gia_tri.clone(), ..ThamSo::default() })?;
    }
    let b = &nv.thanh;
    let vi_tri: BTreeMap<&str, usize> = b.ten.iter().enumerate().map(|(k, t)| (t.as_str(), k)).collect();
    let mut da_ap = BTreeMap::new();
    for (t, &x) in &p.gia_tri {
        let k = *vi_tri.get(t.as_str()).ok_or_else(|| LoiNguon::TenLa { loai: "thanh", ten: t.clone() })?;
        let lo = b.nho_nhat.get(k).copied().unwrap_or(f64::NEG_INFINITY);
        let hi = b.lon_nhat.get(k).copied().unwrap_or(f64::INFINITY);
        da_ap.insert(t.clone(), thanh::kep_np(x, lo, hi));
    }
    Ok((may.luoi_nghi_py(), da_ap))
}

/// Bước 2 (`_ha_tay`): hạ hai cánh tay `do_` độ quanh trục y thế giới bằng LBS nguồn (chữ T → chữ A).
pub(super) fn ha_tay(x: &BoXuongNguon, dinh: &[DVec3], do_: f64) -> Result<Vec<DVec3>, LoiNguon> {
    let vrm = ten_vrm::anh_xa(&x.ten);
    let tim = |t: TenVrm| vrm.iter().find(|(a, _)| *a == t).map(|&(_, i)| i);
    let (trai, phai) = (tim(TenVrm::LeftUpperArm), tim(TenVrm::RightUpperArm));
    let (Some(trai), Some(phai)) = (trai, phai) else {
        let thieu: Vec<&str> = [("leftUpperArm", trai), ("rightUpperArm", phai)]
            .iter()
            .filter(|(_, i)| i.is_none())
            .map(|(t, _)| *t)
            .collect();
        return Err(LoiNguon::KhongHoTro(format!("không hạ tay được: bộ xương thiếu {thieu:?}")));
    };
    let g = do_.to_radians();
    let mut goc = vec![DVec3::ZERO; x.so_xuong()];
    goc[trai] = DVec3::new(0.0, g, 0.0);
    goc[phai] = DVec3::new(0.0, -g, 0.0);
    tu_the_ncm::dat_tu_the(x, dinh, &goc)
}

/// Bộ xương đã sắp cha trước con (bước 3).
pub(super) struct SapLai {
    /// moi[cũ] = mới.
    pub moi: Vec<usize>,
    pub cha: Vec<Option<usize>>,
    pub ten: Vec<String>,
    pub khop_dau: Vec<i32>,
    pub khop_duoi: Vec<i32>,
}

/// Bước 3: `thu_tu_cha_truoc` → thứ tự mới, cha mới, tên/khớp theo thứ tự mới. Cần `kiem_chi_so` trước.
pub(super) fn sap_lai(x: &BoXuongNguon) -> Result<SapLai, LoiNguon> {
    let tt = khung_luat::thu_tu_cha_truoc(&x.cha)?;
    let mut moi = vec![0usize; tt.len()];
    for (i, &cu) in tt.iter().enumerate() {
        moi[cu] = i;
    }
    let cha = tt.iter().map(|&cu| usize::try_from(x.cha[cu]).ok().map(|c| moi[c])).collect();
    Ok(SapLai {
        cha,
        ten: tt.iter().map(|&cu| x.ten[cu].clone()).collect(),
        khop_dau: tt.iter().map(|&cu| x.khop_dau[cu]).collect(),
        khop_duoi: tt.iter().map(|&cu| x.khop_duoi[cu]).collect(),
        moi,
    })
}
