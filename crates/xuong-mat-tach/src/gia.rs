//! Dữ liệu giả: đầu giả của `xuong_mat::gia` (nhóm lưới Da + 2 Mat) đủ để tách thử; miệng giả (răng trên/dưới,
//! lưỡi, mống mắt) cho xương riêng; tấm lưới giả có đảo lạc cho luật lọc.

use crate::kieu::{KetQuaTach, LoaiBe, Manh, NhomTrongSo, Vec3};
pub use xuong_mat::gia::{dau_gia, DauGia, TAM_MAT_L, TAM_MAT_R};

/// Tâm khối răng trên / dưới / lưỡi của miệng giả.
pub const TAM_RANG_TREN: Vec3 = Vec3::new(0.0, 1.57, 0.07);
pub const TAM_RANG_DUOI: Vec3 = Vec3::new(0.0, 1.556, 0.068);
pub const TAM_LUOI: Vec3 = Vec3::new(0.0, 1.562, 0.05);

/// Hộp lưới điểm nx × ny × nz bước `b` quanh `tam`.
fn hop(tam: Vec3, n: [usize; 3], b: Vec3) -> Vec<Vec3> {
    let mut v = Vec::new();
    for i in 0..n[0] {
        for j in 0..n[1] {
            for k in 0..n[2] {
                let o = Vec3::new(i as f32 - (n[0] - 1) as f32 / 2.0, j as f32 - (n[1] - 1) as f32 / 2.0, k as f32 - (n[2] - 1) as f32 / 2.0);
                v.push(tam + o * b);
            }
        }
    }
    v
}

/// Đầu giả + mống mắt (đĩa trước mỗi cầu) + răng trên, răng dưới, lưỡi (hộp điểm). Kết quả tách dựng tay.
pub fn mieng_gia() -> (Vec<Vec3>, KetQuaTach) {
    let g = dau_gia();
    let mut dinh = g.nv.dinh.clone();
    let mut manh = vec![Manh { ten: "da".into(), loai: LoaiBe::Da, dinh_goc: g.khoang[0].clone().collect(), ..Default::default() }];
    for (k, ten) in [(1, "cau_mat_L"), (2, "cau_mat_R")] {
        manh.push(Manh { ten: ten.into(), loai: LoaiBe::Mat, dinh_goc: g.khoang[k].clone().collect(), ..Default::default() });
    }
    let mut them = |ten: &str, loai: LoaiBe, v: Vec<Vec3>| {
        let o = dinh.len() as u32;
        dinh.extend(v);
        manh.push(Manh { ten: ten.into(), loai, dinh_goc: (o..dinh.len() as u32).collect(), ..Default::default() });
    };
    for (ten, tam) in [("mong_mat_L", TAM_MAT_L), ("mong_mat_R", TAM_MAT_R)] {
        them(ten, LoaiBe::Mat, hop(tam + Vec3::Z * 0.0115, [4, 4, 1], Vec3::splat(0.002)));
    }
    them("rang_tren", LoaiBe::Rang, hop(TAM_RANG_TREN, [8, 2, 3], Vec3::new(0.005, 0.004, 0.004)));
    them("rang_duoi", LoaiBe::Rang, hop(TAM_RANG_DUOI, [8, 2, 3], Vec3::new(0.005, 0.004, 0.004)));
    them("luoi", LoaiBe::Luoi, hop(TAM_LUOI, [4, 2, 12], Vec3::new(0.006, 0.004, 0.004)));
    let n = dinh.len();
    (dinh, KetQuaTach { manh, so_dinh_goc: n, so_tam_goc: 0 })
}

/// Dải lưới `nx` × 4 (bước 1 cm, mặt z = 0) + một đảo 2×2 KHÔNG nối cạnh, đặt sau mép phải cách `dao_cach` (m).
/// Nhóm "a" (trọng số 1) = cột 0–3 + cột `cot_dao`, `cot_dao + 1` của dải (khoảng hở giữa là đỉnh ngoài nhóm,
/// vẫn nối cạnh) + đảo. Trả (đỉnh, tam giác, nhóm); đảo là 4 đỉnh cuối.
pub fn tam_gia(nx: usize, cot_dao: usize, dao_cach: f32) -> (Vec<Vec3>, Vec<[u32; 3]>, NhomTrongSo) {
    let ny = 4;
    let mut d = Vec::new();
    let mut t = Vec::new();
    let luoi = |ox: f32, nx: usize, ny: usize, d: &mut Vec<Vec3>, t: &mut Vec<[u32; 3]>| {
        let o = d.len() as u32;
        for j in 0..ny {
            for i in 0..nx {
                d.push(Vec3::new(ox + i as f32 * 0.01, j as f32 * 0.01, 0.0));
            }
        }
        for j in 0..ny as u32 - 1 {
            for i in 0..nx as u32 - 1 {
                let a = o + j * nx as u32 + i;
                t.push([a, a + 1, a + nx as u32 + 1]);
                t.push([a, a + nx as u32 + 1, a + nx as u32]);
            }
        }
    };
    luoi(0.0, nx, ny, &mut d, &mut t);
    luoi((nx - 1) as f32 * 0.01 + dao_cach, 2, 2, &mut d, &mut t);
    let mut nhom = NhomTrongSo::rong();
    let chon: Vec<u32> = (0..d.len() as u32)
        .filter(|&i| i as usize >= nx * ny || (i as usize % nx) < 4 || (cot_dao..cot_dao + 2).contains(&(i as usize % nx)))
        .collect();
    nhom.them("a", &chon, &vec![1.0; chon.len()]);
    (d, t, nhom)
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn co_3_nhom() {
        assert_eq!(dau_gia().nv.nhom.len(), 3);
    }
}
