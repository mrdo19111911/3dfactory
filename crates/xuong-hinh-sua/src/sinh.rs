//! Sinh hình: độ dời Ở TƯ THẾ mẫu (đích − (LBS + phụ)) → độ dời HỆ NGHỈ, gom theo khớp lái, dựng RBF mỗi khớp.
//! LBS tuyến tính theo lưới nghỉ: LBS(x + δ) = LBS(x) + A_v·δ, A_v = Σ_b w_vb·R(S_b) (3×3) ⇒ δ = A_v⁻¹·d.
//! Mỗi khớp j: mẫu = mọi tư thế có |kích_j| ≥ KICH_NHO (kể cả tư thế không sửa ở j → mẫu "giữ nguyên"), nên tại
//! đúng tư thế mẫu RBF cho trọng số 1 ở hình của nó, 0 ở hình khác ⇒ áp lại trùng đích (sai số làm tròn).

use crate::kich::{do_lon, kich_mot, khop_lai};
use crate::kieu::*;
use std::collections::BTreeMap;
use xuong_kieu::kieu::Mat3;

/// Phần tuyến tính của LBS tại đỉnh `v`: A_v = Σ w·(3×3 của S_b).
pub fn ma_tran_tron(da: &Da, m: &[Mat4], v: usize) -> Mat3 {
    let (xs, ws) = da.hang(v);
    let mut a = Mat3::ZERO;
    for (x, w) in xs.iter().zip(ws) {
        a += Mat3::from_mat4(m[*x as usize]) * *w;
    }
    a
}

/// Độ dời tư thế → hệ nghỉ (gộp các phần cùng đỉnh); bỏ đỉnh có |d| < 1e-7 m hoặc A_v suy biến.
fn ve_nghi(da: &Da, m: &[Mat4], phan: &[(&[u32], &[Vec3])]) -> (Vec<u32>, Vec<Vec3>) {
    let mut gop: BTreeMap<u32, Vec3> = BTreeMap::new();
    for (cs, ds) in phan {
        for (v, d) in cs.iter().zip(ds.iter()) {
            *gop.entry(*v).or_insert(Vec3::ZERO) += *d;
        }
    }
    let (mut c, mut d) = (Vec::new(), Vec::new());
    for (v, x) in gop {
        let a = ma_tran_tron(da, m, v as usize);
        if x.length() < 1e-7 || a.determinant().abs() < 1e-6 {
            continue;
        }
        c.push(v);
        d.push(a.inverse() * x);
    }
    (c, d)
}

/// Một nhóm cho khớp `kh` từ các tư thế mẫu; `bo_qua` nhận tên mẫu có sửa ở khớp này mà kích ≈ 0 (không lái được).
fn nhom_cho(da: &Da, kh: &KhopLai, mau: &[MauSua], bo_qua: &mut Vec<String>) -> Result<NhomHinh, LoiHinhSua> {
    let mut ds: Vec<MauHinh> = Vec::new();
    for t in mau {
        let phan: Vec<(&[u32], &[Vec3])> =
            t.sua.iter().filter(|s| s.0 == kh.xuong).map(|s| (&s.1[..], &s.2[..])).collect();
        let x = kich_mot(&t.ma_tran_da, kh);
        if do_lon(&x) < KICH_NHO {
            if phan.iter().any(|p| !p.0.is_empty()) {
                bo_qua.push(format!("{}@{}", t.ten, kh.xuong));
            }
            continue;
        }
        let (chi_so, delta) = ve_nghi(da, &t.ma_tran_da, &phan);
        let moi = MauHinh { ten: t.ten.clone(), kich: x, chi_so, delta };
        let kc = |a: &[f64; 3]| do_lon(&[a[0] - x[0], a[1] - x[1], a[2] - x[2]]);
        match ds.iter_mut().find(|m| kc(&m.kich) < KICH_TRUNG) {
            Some(cu) if cu.co_hinh() && moi.co_hinh() => {
                return Err(LoiHinhSua::MauTrung { khop: kh.xuong, a: cu.ten.clone(), b: moi.ten });
            }
            Some(cu) if moi.co_hinh() => *cu = moi,
            Some(_) => {}
            None => ds.push(moi),
        }
    }
    let so = ds.iter().filter(|m| m.co_hinh()).count();
    if so > TOI_DA_HINH_MOI_KHOP {
        return Err(LoiHinhSua::QuaNhieuHinh { khop: kh.xuong, so });
    }
    let tam: Vec<[f64; 3]> = std::iter::once([0.0; 3]).chain(ds.iter().map(|m| m.kich)).collect();
    if tam.len() > TOI_DA_TAM {
        return Err(LoiHinhSua::QuaNhieuTam { khop: kh.xuong, so: tam.len() });
    }
    let rbf = Rbf::dung(tam, None).map_err(|e| match e {
        LoiHinhSua::QuaNhieuTam { so, .. } => LoiHinhSua::QuaNhieuTam { khop: kh.xuong, so },
        e => e,
    })?;
    Ok(NhomHinh { khop: kh.clone(), mau: ds, rbf })
}

/// Sinh bộ hình sửa cho `nv` (da + khung của chính nhân vật được gắn) từ các tư thế mẫu. Chỉ khớp có ít nhất một
/// độ dời mới thành nhóm. Trả (bộ hình, các mẫu bỏ qua vì khớp lái chỉ vặn).
pub fn sinh(nv: &NhanVat, mau: &[MauSua]) -> Result<(BoHinhSua, Vec<String>), LoiHinhSua> {
    let da = nv.da.as_ref().ok_or(LoiHinhSua::KhongCoDa)?;
    let nb = nv.khung.so_xuong();
    if let Some(t) = mau.iter().find(|t| t.ma_tran_da.len() != nb) {
        return Err(LoiHinhSua::KichThuoc(format!("mẫu {}: {} ma trận, khung {nb}", t.ten, t.ma_tran_da.len())));
    }
    let lai: Vec<usize> = {
        let mut v: Vec<usize> = mau.iter().flat_map(|t| t.sua.iter().filter(|s| !s.1.is_empty()).map(|s| s.0)).collect();
        v.sort_unstable();
        v.dedup();
        v
    };
    let mut bo = BoHinhSua { so_dinh: nv.dinh.len(), so_xuong: nb, nhom: Vec::new() };
    let mut bo_qua = Vec::new();
    for kh in khop_lai(&nv.khung).iter().filter(|k| lai.binary_search(&k.xuong).is_ok()) {
        let n = nhom_cho(da, kh, mau, &mut bo_qua)?;
        if n.mau.iter().any(|m| m.co_hinh()) {
            bo.nhom.push(n);
        }
    }
    Ok((bo, bo_qua))
}
