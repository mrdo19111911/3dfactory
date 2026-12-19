//! Hợp các phần khép K của vùng môi (module con của `moi`): Press trái/phải (`khep_ben`), Funnel ngoài lỗ phễu
//! (`khep_pheu`) và Close (K × đường em theo jawOpen) đều khép CÙNG một khe sẵn có. Cộng tuyến tính thì khép hai, ba
//! lần và đẩy hai môi qua nhau (Funnel × Close xuyên 1,4 mm, Press × Funnel 0,93 mm — kiểm đợt 18). Luật: phần khép ở
//! mỗi đỉnh là phép HỢP 1 − Π(1 − aₖ) (aₖ = hệ số khép của nguồn k tại đỉnh) — khai triển bao hàm–loại trừ thành
//! hình sửa kích tích núm: −p·c, −f·c, −p·f, +p·f·c (p = Press, f = Funnel, c = Close × em(jaw)), nên tổng ≤ K.
//! Press trái + phải chia đỉnh theo `ben_khep` (tổng 1) nên coi là một nguồn p = Σ P_bên·ben_bên.

use super::hinh_sua;
use crate::kieu::{NutArkit, Vec3};
use crate::moi_khep::khep_ben;
use crate::moi_kieu::HinhMoi;
use crate::moi_nut::khep_pheu;
use xuong_mat::kieu::HinhSua;

/// Đường kích TRƠN C1 của phần khép theo jawOpen: em(r) = 3r² − 2r³, r = min(j / `m`, 1) (đạo hàm 0 ở hai đầu; đường
/// thẳng min(j/m, 1) cũ gãy C1 ở j = m). `tron::kich_hoat` là tích nên rⁿ = núm lặp n lần: trả (hệ số, kích).
pub(super) fn kich_em(m: f32, them: &[(NutArkit, f32)]) -> [(f32, Vec<(NutArkit, f32)>); 2] {
    let kich = |n: usize| [vec![(NutArkit::JawOpen, m); n], them.to_vec()].concat();
    [(3.0, kich(2)), (-2.0, kich(3))]
}

fn ten_kich(kich: &[(NutArkit, f32)]) -> String {
    kich.iter().map(|(n, m)| format!("{}@{m:.4}", n.ten())).collect::<Vec<_>>().join("_")
}

/// Hình sửa bao hàm–loại trừ của các phần khép (xem đầu file). `khep`: các số hạng (mốc, hệ số) của đường kích phần
/// khép của Close (Σ hệ số·em(j / mốc)); thiếu Close (`khep` rỗng) thì chỉ còn −p·f.
pub(super) fn sua_khep_hop(h: &HinhMoi, khep: &[(f32, f32)]) -> Vec<HinhSua> {
    use NutArkit::*;
    let ben = [(MouthPressLeft, khep_ben(h, 1.0)), (MouthPressRight, khep_ben(h, -1.0))];
    let kp = khep_pheu(h);
    let nhan = |a: &[Vec3], b: &[Vec3]| -> Vec<Vec3> {
        // Tích hai hệ số khép theo đỉnh: K·α·β = (K·α)·(|K·β| / |K|) — β = |K·β| / |K| (K = `h.khep`).
        a.iter().zip(b).zip(&h.khep).map(|((x, y), k)| if k.length_squared() > 1e-24 { *x * (y.length() / k.length()) } else { Vec3::ZERO }).collect()
    };
    let mut ra = Vec::new();
    let mut day = |kich: Vec<(NutArkit, f32)>, d: &[Vec3], he: f32| {
        let dk: Vec<Vec3> = d.iter().map(|v| *v * he).collect();
        if dk.iter().all(|v| v.length_squared() <= 1e-18) {
            return; // nguồn không có phần khép (vd khe nghỉ hở, không cặp khép): không thêm hình rỗng
        }
        ra.push(hinh_sua(format!("moi.khep_hop.{}", ten_kich(&kich)), kich, &dk));
    };
    for (n, d) in ben.iter().chain(std::iter::once(&(MouthFunnel, kp.clone()))) {
        for &(m, k) in khep {
            for (he, kich) in kich_em(m, &[(*n, 1.0), (MouthClose, 1.0)]) {
                day(kich, d, -k * he);
            }
        }
    }
    for (n, d) in &ben {
        let pf = nhan(d, &kp);
        day(vec![(*n, 1.0), (MouthFunnel, 1.0)], &pf, -1.0);
        for &(m, k) in khep {
            for (he, kich) in kich_em(m, &[(*n, 1.0), (MouthFunnel, 1.0), (MouthClose, 1.0)]) {
                day(kich, &pf, k * he);
            }
        }
    }
    ra
}
