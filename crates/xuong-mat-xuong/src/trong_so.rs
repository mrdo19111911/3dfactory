//! Trọng số da mặt từng phần (MAT-4.4): lớp Gauss theo khoảng cách trắc địa (đã đối xứng hoá L/R, `doi_xung`)
//! tới đầu xương mặt, hàng trọng số rigify từ nhóm đỉnh. Ghép toàn thân + mặt nạ + cắt: `trong_so_mat`.

use crate::doi_xung::{doi_xung_kc, guong_dinh, guong_xuong, DUNG_SAI_DINH, DUNG_SAI_XUONG};
use crate::kieu::{Da, Ke, LoiMat, NhomTrongSo, Vec3, XuongMat};
use crate::rigify::ten_xuong_tu_nhom;
use xuong_mat_hinh::trac_dia::khoang_cach;

/// Một hàng trọng số chưa ràng buộc (chỉ số xương, trọng số).
pub type Hang = Vec<(u32, f32)>;

/// Lớp Gauss tại một đỉnh: hàng đã chuẩn hoá tổng 1 (rỗng nếu không xương nào với tới) + độ phủ c ∈ [0, 1].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PhuLop {
    pub hang: Hang,
    pub phu: f32,
}

/// Hàng → Da: mỗi hàng chuẩn hoá tổng 1 (hàng tổng 0 bỏ trống), xếp giảm dần ổn định.
pub fn da_tu_hang(hang: Vec<Hang>) -> Da {
    let mut da = Da { con_tro: vec![0], ..Default::default() };
    for mut h in hang {
        let tong: f64 = h.iter().map(|x| x.1 as f64).sum();
        h.sort_by(|a, b| b.1.total_cmp(&a.1));
        if tong > 0.0 {
            for (b, w) in h.into_iter().filter(|x| x.1 > 0.0) {
                da.xuong.push(b);
                da.trong_so.push((w as f64 / tong) as f32);
            }
        }
        da.con_tro.push(da.xuong.len() as u32);
    }
    da
}

/// Lớp Gauss của các xương `xuong` (chỉ số ra = `goc + vị trí`): nguồn trắc địa là các đỉnh khớp ĐẦU xương
/// (trọng số > 0). Khoảng cách được đối xứng hoá L/R (`doi_xung::doi_xung_kc`) trước khi dùng. Hàng:
/// g_b = exp(−(d_b² − d_min²)/2σ²), bỏ g_b < 1e-3, chuẩn hoá; phủ = exp(−d_min²/2σ_phu²), lan tới 3·σ_phu.
/// Đỉnh ngoài tầm mọi xương: hàng rỗng, phủ 0. Chỉ số khớp ngoài `dinh` bị bỏ qua (không panic).
pub fn gauss_lop(dinh: &[Vec3], ke: &Ke, xuong: &[XuongMat], goc: u32, sigma: f32, sigma_phu: f32) -> Vec<PhuLop> {
    let gioi_han = 3.0 * sigma_phu.max(sigma);
    let mut kc_xuong: Vec<Vec<(u32, f32)>> = vec![Vec::new(); dinh.len()];
    for (b, x) in xuong.iter().enumerate() {
        let nguon: Vec<u32> =
            x.dau.chi_so.iter().zip(&x.dau.trong_so).filter(|(&i, &w)| w > 0.0 && (i as usize) < dinh.len()).map(|(&i, _)| i).collect();
        if nguon.is_empty() {
            continue;
        }
        let kc = khoang_cach(dinh, ke, &nguon, gioi_han);
        for (i, &d) in kc.iter().enumerate().filter(|(_, d)| d.is_finite()) {
            kc_xuong[i].push((b as u32, d));
        }
    }
    let kc_xuong = doi_xung_kc(&kc_xuong, &guong_dinh(dinh, DUNG_SAI_DINH), &guong_xuong(xuong, dinh, DUNG_SAI_XUONG));
    let nguong = 2.0 * sigma * sigma * 1000f32.ln();
    kc_xuong
        .into_iter()
        .map(|ds| {
            let Some(dmin) = ds.iter().map(|x| x.1).min_by(f32::total_cmp) else { return PhuLop::default() };
            let mut hang: Hang = ds
                .iter()
                .filter(|x| x.1 * x.1 - dmin * dmin <= nguong)
                .map(|&(b, d)| (goc + b, (-(d * d - dmin * dmin) / (2.0 * sigma * sigma)).exp()))
                .collect();
            let tong: f32 = hang.iter().map(|x| x.1).sum();
            hang.iter_mut().for_each(|x| x.1 /= tong);
            hang.sort_by(|a, b| b.1.total_cmp(&a.1));
            PhuLop { hang, phu: (-dmin * dmin / (2.0 * sigma_phu * sigma_phu)).exp() }
        })
        .collect()
}

/// Hàng trọng số rigify THÔ (chưa chuẩn hoá): nhóm `DEF-/MCH-/ORG-<xương>` → chỉ số xương có tên đó trong
/// `xuong` (vd 83 rigify). Nhóm không ứng xương nào (tai, thân) bị bỏ; ô trọng số ≤ 0 (hoặc NaN) và đỉnh ngoài
/// `so_dinh` bị bỏ. `nhom` hỏng cấu trúc (con trỏ sai số lượng, giảm, vượt mảng) → `Err`.
pub fn hang_rigify(nhom: &NhomTrongSo, xuong: &[XuongMat], so_dinh: usize) -> Result<Vec<Hang>, LoiMat> {
    kiem_nhom(nhom)?;
    let mut hang: Vec<Hang> = vec![Vec::new(); so_dinh];
    for (g, ten) in nhom.ten.iter().enumerate() {
        let Some(b) = ten_xuong_tu_nhom(ten).and_then(|t| xuong.iter().position(|x| x.ten == t)) else { continue };
        let (a, z) = (nhom.con_tro[g] as usize, nhom.con_tro[g + 1] as usize);
        for (&i, &w) in nhom.dinh[a..z].iter().zip(&nhom.trong_so[a..z]) {
            if w > 0.0 && (i as usize) < so_dinh {
                match hang[i as usize].iter_mut().find(|x| x.0 == b as u32) {
                    Some(o) => o.1 += w,
                    None => hang[i as usize].push((b as u32, w)),
                }
            }
        }
    }
    Ok(hang)
}

/// Gốc tên xương TRONG MIỆNG (rigify `teeth.*`, `tongue*`): chỉ để lái lưới răng/lợi/lưỡi, không lái da.
pub const GOC_TRONG_MIENG: [&str; 2] = ["teeth", "tongue"];

/// Xương `ten` thuộc trong miệng (gốc tên trước dấu chấm nằm trong `GOC_TRONG_MIENG`).
pub fn la_trong_mieng(ten: &str) -> bool {
    ten.split('.').next().is_some_and(|g| GOC_TRONG_MIENG.contains(&g))
}

/// Luật "xương trong miệng không lái DA": ở đỉnh da (`la_da[i]`, thuộc mảnh da — `rang_cung::phan_manh`) mà hàng rigify có CẢ xương trong miệng
/// (`trong_mieng[b]`) lẫn xương da (môi, cằm, má, hàm…), phần trọng số xương trong miệng chia lại cho các xương da
/// của hàng theo tỉ lệ (tổng hàng giữ nguyên). Lý do: bảng lái da chỉ dời xương da; phần nằm ở răng là neo cứng làm
/// da môi dưới–khoé không tới đích (MAT-6.1). Đỉnh KHÔNG phải da giữ nguyên ở đây (lưới răng được ép cứng riêng ở
/// `rang_cung`; lưỡi mềm giữ hàng cũ). Hàng chỉ có xương trong
/// miệng giữ nguyên. Hàng gương nhau cho kết quả gương nhau (chỉ co giãn theo tỉ lệ).
pub fn bo_trong_mieng(hang: &mut [Hang], trong_mieng: &[bool], la_da: &[bool]) {
    let la = |b: u32| trong_mieng.get(b as usize).copied().unwrap_or(false);
    for (h, _) in hang.iter_mut().zip(la_da).filter(|(_, &d)| d) {
        let (trong, ngoai) = h.iter().fold((0.0f32, 0.0f32), |(t, n), &(b, w)| if la(b) { (t + w, n) } else { (t, n + w) });
        if trong > 0.0 && ngoai > 0.0 {
            let he_so = (trong + ngoai) / ngoai;
            h.retain(|&(b, _)| !la(b));
            h.iter_mut().for_each(|x| x.1 *= he_so);
        }
    }
}

/// Kiểm cấu trúc CSR của nhóm (rỗng hoàn toàn = 0 nhóm, hợp lệ): `con_tro` dài số nhóm + 1, không giảm, không vượt `dinh`/`trong_so`.
fn kiem_nhom(nhom: &NhomTrongSo) -> Result<(), LoiMat> {
    let ct = &nhom.con_tro;
    if ct.is_empty() && nhom.ten.is_empty() {
        return Ok(());
    }
    if ct.len() != nhom.ten.len() + 1 {
        return Err(LoiMat::KichThuoc { vat: "NhomTrongSo.con_tro (số nhóm + 1)".into(), can: nhom.ten.len() + 1, co: ct.len() });
    }
    let cuoi = ct.last().copied().unwrap_or(0) as usize;
    if ct.windows(2).any(|c| c[1] < c[0]) || cuoi > nhom.dinh.len().min(nhom.trong_so.len()) {
        return Err(LoiMat::Khac(format!("NhomTrongSo hỏng: con_tro giảm hoặc vượt mảng (cuối {cuoi}, đỉnh {}, trọng số {})", nhom.dinh.len(), nhom.trong_so.len())));
    }
    Ok(())
}

#[cfg(test)]
#[path = "trong_so_thu.rs"]
mod thu;
