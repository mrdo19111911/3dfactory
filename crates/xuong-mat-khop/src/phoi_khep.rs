//! Khép theo dáng thiết kế của vùng (MAT-6.3, combo có núm khép như jawOpen × mouthClose). Vùng có thể dựng hình
//! khép trên một trường khác với mặt ghép (vd vùng môi dựng Close trên trường hàm tạm, mặt ghép dùng hàm thật):
//! ghép thẳng thì hai môi không gặp nhau. Cách chuyển giống MAT-6.2 `sua_theo_dang`: cặp khép tự tìm từ chính dáng
//! thiết kế (`cap_khep_tu_hinh`: hai đỉnh từ dáng "mở" của vùng lại gần nhau nhiều lần trong dáng "khép"), lệch cặp
//! ghi trong khung đỉnh; trên dáng combo của mặt ghép kéo từng cặp về đúng lệch đó (`khep_giu_lech`, tịnh tiến, mỗi
//! bờ một nửa, lan điều hoà trong bán kính = `TY_LE_LAN` × độ mở trung vị). Không tên, không chỉ số đỉnh.

use crate::cap_khep::{cap_khep_tu_hinh, TY_LE_GAN};
use crate::khep_lech::{khep_giu_lech, CauHinhLech};
use crate::kieu::{CapLech, Hinh, KhungDinh, LoiMat, Vec3};
use crate::sua_dang::TY_LE_LAN;
use xuong_mat_hinh::kieu::Ke;

/// Đầu vào khép của một combo: cặp khép (`cap_tu_dang`), tam giác + kề da (khung đỉnh, lan).
#[derive(Clone, Copy, Debug)]
pub struct KhepVao<'a> {
    pub cap: &'a CapLech,
    pub tam: &'a [[u32; 3]],
    pub ke: &'a Ke,
}

/// Phần quãng thiếu do bờ trên đi (hai môi đi như nhau).
const TREN: f32 = 0.5;
/// Số vòng lan điều hoà (như `sua_theo_dang`).
const SO_VONG_LAN: usize = 400;

/// Cặp khép từ dáng vùng: `mo` = dáng combo của vùng chưa khép (vd jawOpen), `khep` = dáng thiết kế đã khép (vd
/// jawOpen + mouthClose), `chon` = đỉnh được xét (da), `khung_mo` = khung đỉnh của `mo`.
pub fn cap_tu_dang(mo: &[Vec3], khep: &[Vec3], chon: &[bool], khung_mo: &[KhungDinh]) -> Result<CapLech, LoiMat> {
    if khep.len() != mo.len() {
        return Err(LoiMat::KichThuoc { vat: "dáng khép".into(), can: mo.len(), co: khep.len() });
    }
    let mut h = Hinh { ten: "khep".into(), chi_so: Vec::new(), delta: Vec::new() };
    for (i, (a, b)) in mo.iter().zip(khep).enumerate() {
        if a != b {
            h.chi_so.push(i as u32);
            h.delta.push(*b - *a);
        }
    }
    cap_khep_tu_hinh(mo, &h, chon, khung_mo, TY_LE_GAN)
}

/// Kéo dáng `p` (khung đỉnh `khung_p`, kề da `ke`) về đúng lệch các cặp `cap`; trả dáng mới. Không cặp → giữ nguyên.
pub fn khep_dang(p: &[Vec3], cap: &CapLech, khung_p: &[KhungDinh], ke: &Ke) -> Result<Vec<Vec3>, LoiMat> {
    if cap.tren.is_empty() {
        return Ok(p.to_vec());
    }
    if khung_p.len() != p.len() || cap.duoi.iter().any(|&i| i as usize >= p.len()) {
        return Err(LoiMat::KichThuoc { vat: "khung / cặp".into(), can: p.len(), co: khung_p.len() });
    }
    let lech: Vec<Vec3> = cap.duoi.iter().zip(&cap.lech_khung).map(|(&b, l)| khung_p[b as usize].vao_the_gioi(*l)).collect();
    let mut mo: Vec<f32> = cap.tren.iter().zip(&cap.duoi).map(|(&a, &b)| p[a as usize].distance(p[b as usize])).collect();
    mo.sort_by(f32::total_cmp);
    let ch = CauHinhLech { ty_le_tren: TREN, ban_kinh_lan: TY_LE_LAN * mo[mo.len() / 2], tam_xoay: None, so_vong: SO_VONG_LAN };
    khep_giu_lech(p, ke, &cap.tren, &cap.duoi, &lech, &ch)
}

#[cfg(test)]
mod thu {
    use super::*;
    use xuong_mat_hinh::khung_dinh::khung_dinh;

    /// Hai dải song song (trên y = 1 mm, dưới y = 0); dáng "mở": dải dưới xuống 5 mm; dáng thiết kế đưa dải dưới lên 0,9 mm (khe 0,1).
    /// Dáng combo khác (dải dưới xuống 8 mm, lệch ngang) phải được kéo về đúng lệch 0,1 mm.
    #[test]
    fn chuyen_khep_sang_dang_khac() {
        let nx = 6u32;
        let mut nen: Vec<Vec3> = Vec::new();
        for j in 0..4 {
            let y = [-2e-3, 0.0, 1e-3, 3e-3][j];
            nen.extend((0..nx).map(|i| Vec3::new(i as f32 * 1e-3, y, 0.0)));
        }
        let id = |i: u32, j: u32| j * nx + i;
        let mut tam = Vec::new();
        for j in [0u32, 2] {
            for i in 0..nx - 1 {
                tam.push([id(i, j), id(i + 1, j), id(i + 1, j + 1)]);
                tam.push([id(i, j), id(i + 1, j + 1), id(i, j + 1)]);
            }
        }
        let n = nen.len();
        let duoi = |p: &mut Vec<Vec3>, dy: f32, dx: f32| p[..2 * nx as usize].iter_mut().for_each(|q| { q.y += dy; q.x += dx; });
        let mut mo = nen.clone();
        duoi(&mut mo, -5e-3, 0.0);
        let mut khep = nen.clone();
        duoi(&mut khep, 0.9e-3, 0.0);
        let ke = Ke::tu_tam(&tam, n);
        let cap = cap_tu_dang(&mo, &khep, &vec![true; n], &khung_dinh(&mo, &tam, &ke)).unwrap();
        assert!(!cap.tren.is_empty());
        let mut p = nen.clone();
        duoi(&mut p, -8e-3, 0.3e-3);
        let q = khep_dang(&p, &cap, &khung_dinh(&p, &tam, &ke), &ke).unwrap();
        let khe = (0..nx).map(|i| q[id(i, 2) as usize].y - q[id(i, 1) as usize].y).fold(0.0f32, f32::max);
        assert!((khe - 0.1e-3).abs() < 2e-5, "khe sau khép {khe}");
    }
}
