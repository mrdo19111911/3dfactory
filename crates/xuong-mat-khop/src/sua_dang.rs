//! Đưa hình sửa sang dáng khác (thanh L2, MAT-6.2 "ở Eyes big +1 vẫn khép mí"). Bước 1: delta trong khung đỉnh
//! giữ nguyên, đọc ra bằng khung của dáng mới (`ap_hinh_sua`). Chỉ vậy thì mắt to hơn còn hở (đo Antonia: xương
//! dáng mới + sửa theo khung hở 2,7 mm) vì độ lớn chuyển động giữ như mặt gốc. Bước 2 (ý của MAT-2.5
//! `chuyen_dang_khep`): các cặp khép vào nhau trong hình đích ở mặt gốc (`cap_khep`) được kéo về đúng độ lệch
//! đích (đọc bằng khung đỉnh dáng mới) bằng `khep_lech` — cặp gần một nhãn cầu quay quanh tâm nhãn cầu (mí trượt
//! trên mặt cầu, mí trên đi 0,8), cặp khác tịnh tiến (hai bờ đi như nhau); bán kính lan = `TY_LE_LAN` × độ mở
//! trung vị của cặp ở dáng mới — rồi gộp phần bù vào hình sửa của dáng mới. Ở mặt gốc cặp đã đúng lệch nên hình
//! sửa giữ nguyên.

use crate::khep_lech::{khep_giu_lech, CauHinhLech};
use crate::kieu::{CapLech, HinhKhung, HinhSua, KhungDinh, LoiMat, Vec3};
use crate::sua::ap_hinh_sua;
use xuong_mat_hinh::kieu::Ke;

/// Bán kính lan = tỉ lệ này × độ mở trung vị của các cặp (ở dáng mới, chưa áp hình).
pub const TY_LE_LAN: f32 = 0.8;
/// Cặp thuộc nhãn cầu khi trung điểm cách tâm ≤ hệ số này × bán kính nhãn cầu.
pub const HE_SO_GAN_MAT: f32 = 1.5;
/// Phần quãng thiếu do bờ trên đi: mí (quay quanh nhãn cầu) / cặp khác.
const TREN_MI: f32 = 0.8;
const TREN_KHAC: f32 = 0.5;

/// Nhãn cầu ở dáng mới (tâm quay của mí + bán kính).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NhanCau {
    pub tam: Vec3,
    pub ban_kinh: f32,
}

/// Chỉ số các cặp theo nhãn cầu gần nhất (trong `HE_SO_GAN_MAT` × bán kính) — nhóm `None` là cặp tịnh tiến.
fn chia_nhom(cap: &CapLech, moi: &[Vec3], mat: &[NhanCau]) -> Vec<(Option<Vec3>, Vec<usize>)> {
    let mut nhom: Vec<(Option<Vec3>, Vec<usize>)> = mat.iter().map(|m| (Some(m.tam), Vec::new())).collect();
    nhom.push((None, Vec::new()));
    for (k, (&a, &b)) in cap.tren.iter().zip(&cap.duoi).enumerate() {
        let g = (moi[a as usize] + moi[b as usize]) * 0.5;
        let m = mat.iter().enumerate().filter(|(_, m)| g.distance(m.tam) <= HE_SO_GAN_MAT * m.ban_kinh)
            .min_by(|x, y| g.distance(x.1.tam).total_cmp(&g.distance(y.1.tam))).map_or(mat.len(), |x| x.0);
        nhom[m].1.push(k);
    }
    nhom.retain(|g| !g.1.is_empty());
    nhom
}

/// Hình sửa `sua` (khung đỉnh) ở dáng mới `moi`: `dat_moi` = lưới sau xương ở dáng mới, `khung_moi` = khung đỉnh
/// của `moi`, `ke` = kề đỉnh của lưới lan (da), `cap` = cặp khép của hình (rỗng = chỉ bước 1), `mat` = nhãn cầu ở
/// dáng mới. Trả hình sửa mới (cùng tên, kích hoạt) để áp bằng `ap_hinh_sua(…, khung_moi, …)` lên `dat_moi`.
pub fn sua_theo_dang(sua: &HinhSua, cap: &CapLech, moi: &[Vec3], dat_moi: &[Vec3], ke: &Ke, khung_moi: &[KhungDinh], mat: &[NhanCau]) -> Result<HinhSua, LoiMat> {
    let n = moi.len();
    for (vat, co) in [("dat_moi", dat_moi.len()), ("khung_moi", khung_moi.len()), ("ke", ke.so_dinh())] {
        if co != n {
            return Err(LoiMat::KichThuoc { vat: vat.into(), can: n, co });
        }
    }
    if cap.duoi.len() != cap.tren.len() || cap.lech_khung.len() != cap.tren.len() {
        return Err(LoiMat::KichThuoc { vat: "cap.duoi / cap.lech_khung".into(), can: cap.tren.len(), co: cap.duoi.len().min(cap.lech_khung.len()) });
    }
    if let Some(&i) = sua.hinh.chi_so.iter().chain(&cap.tren).chain(&cap.duoi).find(|&&i| i as usize >= n) {
        return Err(LoiMat::KichThuoc { vat: "chỉ số hình sửa / cặp".into(), can: n, co: i as usize + 1 });
    }
    if cap.tren.is_empty() {
        return Ok(sua.clone());
    }
    let mut dong = dat_moi.to_vec();
    ap_hinh_sua(sua, 1.0, khung_moi, &mut dong);
    let mut co = vec![false; n];
    sua.hinh.chi_so.iter().for_each(|&i| co[i as usize] = true);
    for (tam_xoay, ds) in chia_nhom(cap, moi, mat) {
        let (tren, duoi): (Vec<u32>, Vec<u32>) = ds.iter().map(|&k| (cap.tren[k], cap.duoi[k])).unzip();
        let lech: Vec<Vec3> = ds.iter().map(|&k| khung_moi[cap.duoi[k] as usize].vao_the_gioi(cap.lech_khung[k])).collect();
        let mut mo: Vec<f32> = tren.iter().zip(&duoi).map(|(&a, &b)| moi[a as usize].distance(moi[b as usize])).collect();
        mo.sort_by(f32::total_cmp);
        let ty_le_tren = if tam_xoay.is_some() { TREN_MI } else { TREN_KHAC };
        let ch = CauHinhLech { ty_le_tren, ban_kinh_lan: TY_LE_LAN * mo[mo.len() / 2], tam_xoay, so_vong: 400 };
        let out = khep_giu_lech(&dong, ke, &tren, &duoi, &lech, &ch)?;
        out.iter().zip(&dong).enumerate().filter(|(_, (a, b))| a != b).for_each(|(i, _)| co[i] = true);
        dong = out;
    }
    let mut h = HinhKhung::default();
    for i in (0..n).filter(|&i| co[i]) {
        h.chi_so.push(i as u32);
        h.delta_khung.push(khung_moi[i].ra_khung(dong[i] - dat_moi[i]));
    }
    Ok(HinhSua { ten: sua.ten.clone(), kich: sua.kich.clone(), hinh: h })
}

#[cfg(test)]
#[path = "sua_dang_thu.rs"]
mod thu;
