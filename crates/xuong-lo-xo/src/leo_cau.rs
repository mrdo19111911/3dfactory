//! Hai bước phụ của `tim_ngoai` trên mặt cầu S: chia đôi cung về gần biên (ca khả thi) và leo dốc dạng
//! tìm mẫu tới điểm lấn ít nhất (ca bất khả). Mọi vòng lặp có trần cố định, tất định.

use crate::tim_ngoai::{BaiToan, DUNG_SAI_D};
use xuong_kieu::kieu::DVec3;

const BUOC_CHIA_DOI: usize = 48;
const LUOT_LEO: usize = 32;
/// cos/sin của k·45°, k = 0..8 (hướng thử khi leo).
const HUONG_8: [(f64, f64); 8] = {
    const H: f64 = std::f64::consts::FRAC_1_SQRT_2;
    [(1.0, 0.0), (H, H), (0.0, 1.0), (-H, H), (-1.0, 0.0), (-H, -H), (0.0, -1.0), (H, -H)]
};

impl BaiToan<'_> {
    /// Chia đôi cung từ `trong` (lấn) tới `ngoai` (ngoài), giữ đầu ngoài. Trả hướng ngoài gần biên.
    pub(crate) fn chia_doi(&self, mut trong: DVec3, mut ngoai: DVec3) -> DVec3 {
        if trong.dot(ngoai) < 0.0 {
            // Gần đối đỉnh: qua một điểm giữa để hai đầu cách nhau < 90°, tránh tổng suy biến.
            let giua = (trong + ngoai).try_normalize().unwrap_or_else(|| trong.any_orthonormal_vector());
            if self.ho(giua).0 >= -DUNG_SAI_D {
                ngoai = giua;
            } else {
                trong = giua;
            }
        }
        for _ in 0..BUOC_CHIA_DOI {
            let giua = (trong + ngoai).normalize();
            if self.ho(giua).0 >= -DUNG_SAI_D {
                ngoai = giua;
            } else {
                trong = giua;
            }
        }
        ngoai
    }

    /// Bất khả: leo dốc dạng tìm mẫu trên S (8 hướng tiếp tuyến, bước góc giảm nửa) từ `tot` để lấn ít nhất.
    pub(crate) fn leo(&self, tot: &mut (DVec3, f64)) {
        let mut s = 0.25f64;
        for lan in 0..LUOT_LEO {
            if s < 1e-7 || tot.1 >= -DUNG_SAI_D {
                return;
            }
            // Khung tiếp tuyến xoay lệch pha mỗi lượt (góc vàng) để đi được dọc sống (hai collider bằng nhau).
            let (a1, a2) = tot.0.any_orthonormal_pair();
            let (sl, cl) = (2.4 * lan as f64).sin_cos();
            let (e1, e2) = (a1 * cl + a2 * sl, a2 * cl - a1 * sl);
            let (ss, cs) = s.sin_cos();
            let tien = HUONG_8.iter().any(|&(ck, sk)| {
                let u = (tot.0 * cs + (e1 * ck + e2 * sk) * ss).normalize();
                let g = self.ho(u).0;
                let hon = g > tot.1;
                if hon {
                    *tot = (u, g);
                }
                hon
            });
            if !tien {
                s *= 0.5;
            }
        }
    }

}
