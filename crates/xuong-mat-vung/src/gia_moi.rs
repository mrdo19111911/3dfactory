//! Môi GIẢ cho test MAT-5.6: lưới ô vuông 1 mm (80 × 60 mm) cong như mặt, hai gờ môi nổi, khe miệng KHÉP dài
//! 50 mm (hàng đỉnh y = 0 nhân đôi: bản trên/dưới cách nhau 0,05 mm, chỉ nối ở hai khoé). Đối xứng gương qua x = 0.

use crate::kieu::Vec3;
use crate::moi_kieu::{em, MocMoi};

/// Số ô mỗi chiều và vị trí khoé (theo cột).
const NX: usize = 80;
const NY: usize = 60;
const BUOC: f32 = 0.001;
const NUA_MIENG: usize = 25;
const KHE: f32 = 5.0e-5;

/// Môi giả: đỉnh, tam giác da (pháp tuyến +z), mốc.
#[derive(Clone, Debug)]
pub struct MoiGia {
    pub dinh: Vec<Vec3>,
    pub tam: Vec<[u32; 3]>,
    pub moc: MocMoi,
}

/// Độ nổi z tại (x, y): mặt cong + hai gờ môi.
pub fn do_noi(x: f32, y: f32) -> f32 {
    let c = em((0.027 - x.abs()) / 0.008);
    let tren = 0.004 * (-((y - 0.006) / 0.004).powi(2)).exp();
    let duoi = 0.0045 * (-((y + 0.006) / 0.0045).powi(2)).exp();
    0.08 - (x * x + 0.5 * y * y) / 0.16 + c * (tren + duoi)
}

fn diem(x: f32, y: f32) -> Vec3 {
    Vec3::new(x, y, do_noi(x, y))
}

/// Dựng môi giả (tất định).
pub fn moi_gia() -> MoiGia {
    let cot = |i: usize| (i as f32 - (NX / 2) as f32) * BUOC;
    let hang = |j: usize| (j as f32 - (NY / 2) as f32) * BUOC;
    let id = |i: usize, j: usize| (j * (NX + 1) + i) as u32;
    let trong_khe = |i: usize| i.abs_diff(NX / 2) < NUA_MIENG;
    let mut dinh: Vec<Vec3> = (0..=NY).flat_map(|j| (0..=NX).map(move |i| (i, j))).map(|(i, j)| diem(cot(i), hang(j))).collect();
    // Hàng khe: bản trên giữ chỉ số gốc (dời lên KHE/2), bản dưới thêm cuối mảng.
    let mut duoi = vec![u32::MAX; NX + 1];
    for i in (0..=NX).filter(|&i| trong_khe(i)) {
        dinh[id(i, NY / 2) as usize] = diem(cot(i), 0.5 * KHE);
        duoi[i] = dinh.len() as u32;
        dinh.push(diem(cot(i), -0.5 * KHE));
    }
    let dinh_o = |i: usize, j: usize, phia_duoi: bool| {
        if j == NY / 2 && phia_duoi && trong_khe(i) { duoi[i] } else { id(i, j) }
    };
    let mut tam = Vec::new();
    for j in 0..NY {
        let phia_duoi = j < NY / 2;
        for i in 0..NX {
            let (a, b) = (dinh_o(i, j, phia_duoi), dinh_o(i + 1, j, phia_duoi));
            let (c, d) = (dinh_o(i + 1, j + 1, phia_duoi), dinh_o(i, j + 1, phia_duoi));
            // Đường chéo đổi hướng ở hai nửa để tam giác cũng đối xứng gương (trắc địa gương nhau).
            if i < NX / 2 {
                tam.extend([[a, b, c], [a, c, d]]);
            } else {
                tam.extend([[a, b, d], [b, c, d]]);
            }
        }
    }
    let k = NUA_MIENG as f32 * BUOC;
    let moc = MocMoi {
        khoe: [diem(k, 0.0), diem(-k, 0.0)],
        giua_tren: diem(0.0, 0.006),
        giua_duoi: diem(0.0, -0.006),
        nua_tren: [diem(0.012, 0.006), diem(-0.012, 0.006)],
        nua_duoi: [diem(0.012, -0.006), diem(-0.012, -0.006)],
    };
    MoiGia { dinh, tam, moc }
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn luoi_dung_va_khe_khep() {
        let g = moi_gia();
        assert_eq!(g.dinh.len(), (NX + 1) * (NY + 1) + 2 * NUA_MIENG - 1);
        assert_eq!(g.tam.len(), 2 * NX * NY);
        assert!(g.tam.iter().flatten().all(|&i| (i as usize) < g.dinh.len()));
        // Pháp tuyến hướng +z.
        let [a, b, c] = g.tam[0].map(|i| g.dinh[i as usize]);
        assert!((b - a).cross(c - a).z > 0.0);
        // Đối xứng gương: mỗi đỉnh có đỉnh gương.
        assert!(g.dinh.iter().all(|p| g.dinh.iter().any(|q| q.distance(Vec3::new(-p.x, p.y, p.z)) < 1e-7)));
        assert!(g.moc.giua_tren.z > g.moc.khoe[0].z);
    }
}
