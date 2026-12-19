//! Khớp rigify mặt (từ `nv.xuong`, antonia_e) và 48 mốc mặt (+ 8 mốc ước lượng) từ `thu_vien_net/…/mau.npz`.
//! Con của `doc_mat`.
//!
//! `meta.moc_uoc_luong` là BẮT BUỘC (thiếu → `ThieuKhoa`; giá trị không phải số nguyên → `KhongHoTro`): golden và
//! `DuLieuMat.moc_uoc` luôn có 8 mốc này, để rỗng im lặng sẽ che lỗi tệp mẫu.

use super::{goc_ten, GOC_KHOP_THEM, GOC_MAT};
use crate::doi_truc;
use crate::kieu::{BoXuongNguon, KhopRigify, LoiNguon, MocCoTen, NcmNhanVat};
use std::path::Path;
use xuong_kieu::kieu::{KhopDinh, LoiKieu, Vec3};
use xuong_npz::npz::Npz;

/// Tên xương của khớp `joint_<x>_head|_tail` (None nếu tên không theo mẫu).
fn xuong_cua_khop(t: &str) -> Option<&str> {
    t.strip_prefix("joint_")?.strip_suffix("_head").or_else(|| t.strip_prefix("joint_")?.strip_suffix("_tail"))
}

/// Kiểm độ dài bảng khớp của `bx`: k_con_tro = J+1, không giảm, cuối = |k_chi_so| = |k_trong_so|; k_lech = J.
fn kiem_bang_khop(bx: &BoXuongNguon) -> Result<(), LoiNguon> {
    let j = bx.khop_ten.len();
    let sai = |vat: &str, can: usize, co: usize| Err(LoiNguon::SaiCo { vat: format!("nv.xuong.{vat}"), can, co });
    if bx.k_con_tro.len() != j + 1 {
        return sai("k_con_tro", j + 1, bx.k_con_tro.len());
    }
    if bx.k_lech.len() != j {
        return sai("k_lech", j, bx.k_lech.len());
    }
    let cuoi = bx.k_con_tro[j];
    if bx.k_con_tro[0] != 0 || bx.k_con_tro.windows(2).any(|w| w[1] < w[0]) || bx.k_chi_so.len() != cuoi {
        return sai("k_chi_so (theo k_con_tro)", cuoi, bx.k_chi_so.len());
    }
    if bx.k_trong_so.len() != cuoi {
        return sai("k_trong_so", cuoi, bx.k_trong_so.len());
    }
    Ok(())
}

/// Khớp mặt: gốc tên xương ∈ GOC_MAT ∪ GOC_KHOP_THEM, thứ tự tệp; trọng số f32, lech đổi trục.
pub(super) fn khop_mat(nv: &NcmNhanVat) -> Result<KhopRigify, LoiNguon> {
    let bx = nv.xuong.as_ref().ok_or_else(|| LoiNguon::KhongCoXuong(nv.ten.clone()))?;
    kiem_bang_khop(bx)?;
    let mut ra = KhopRigify::default();
    for (j, t) in bx.khop_ten.iter().enumerate() {
        let Some(x) = xuong_cua_khop(t) else { continue };
        let g = goc_ten(x);
        if !GOC_MAT.contains(&g) && !GOC_KHOP_THEM.contains(&g) {
            continue;
        }
        let (a, b) = (bx.k_con_tro[j], bx.k_con_tro[j + 1]);
        let k = KhopDinh {
            chi_so: bx.k_chi_so[a..b].to_vec(),
            trong_so: bx.k_trong_so[a..b].iter().map(|&w| w as f32).collect(),
            lech: doi_truc::diem_d(bx.k_lech[j]).as_vec3(),
        };
        ra.them(t, k);
    }
    Ok(ra)
}

/// Mốc 1 đỉnh (w = 1, lech 0).
fn moc_dinh(ten: &str, d: u32) -> MocCoTen {
    MocCoTen { ten: ten.to_string(), khop: KhopDinh { chi_so: vec![d], trong_so: vec![1.0], lech: Vec3::ZERO } }
}

/// (48 mốc, 8 mốc ước lượng sắp theo tên). Đỉnh Antonia = `dinh_goc[chỉ số mẫu]`.
pub(super) fn doc_moc(p: &Path, n: usize) -> Result<(Vec<MocCoTen>, Vec<MocCoTen>), LoiNguon> {
    doc_moc_npz(&mut Npz::mo(p)?, &p.display().to_string(), n)
}

/// Như `doc_moc` trên npz đã mở (`noi` chỉ để báo lỗi).
pub(super) fn doc_moc_npz(z: &mut Npz, noi: &str, n: usize) -> Result<(Vec<MocCoTen>, Vec<MocCoTen>), LoiNguon> {
    let ten = z.doc("moc_ten")?.chuoi()?.to_vec();
    let mcs = z.doc("moc_chi_so")?.i64()?;
    let dg = z.doc("meta.dinh_goc")?.i64()?;
    let meta = z.doc("meta")?.mot_chuoi()?;
    let doi = |i: i64, vat: &str| -> Result<u32, LoiNguon> {
        let d = usize::try_from(i).ok().and_then(|i| dg.get(i)).copied().unwrap_or(-1);
        if d < 0 || d as usize >= n {
            return Err(LoiKieu::ChiSoNgoai { vat: format!("{noi}: {vat}"), chi_so: i.max(0) as usize, gioi_han: n }.into());
        }
        Ok(d as u32)
    };
    if mcs.len() != ten.len() {
        return Err(LoiNguon::SaiCo { vat: format!("{noi}: moc_chi_so"), can: ten.len(), co: mcs.len() });
    }
    let moc = ten.iter().zip(&mcs).map(|(t, &i)| Ok(moc_dinh(t, doi(i, t)?))).collect::<Result<Vec<_>, LoiNguon>>()?;
    let j: serde_json::Value = serde_json::from_str(&meta).map_err(|e| LoiNguon::Json(noi.to_string(), e.to_string()))?;
    let o = j["moc_uoc_luong"]
        .as_object()
        .ok_or_else(|| LoiNguon::ThieuKhoa { tep: noi.to_string(), khoa: "meta.moc_uoc_luong".into() })?;
    let mut uoc = Vec::with_capacity(o.len());
    for (k, v) in o {
        let i = v.as_i64().ok_or_else(|| LoiNguon::KhongHoTro(format!("{noi}: moc_uoc_luong.{k} không phải số nguyên")))?;
        uoc.push((k.clone(), i));
    }
    uoc.sort();
    let moc_uoc = uoc.iter().map(|(t, i)| Ok(moc_dinh(t, doi(*i, t)?))).collect::<Result<Vec<_>, LoiNguon>>()?;
    Ok((moc, moc_uoc))
}
