//! Phần dựng riêng tư của `gia.rs`: linspace kiểu numpy, ma trận nghỉ, khung 4 xương, da trộn mượt.

use crate::da::Da;
use crate::khung::{BoKhung, LopXuong, Xuong};
use crate::ten_vrm::TenVrm;
use glam::{DMat4, DVec3, DVec4, Mat4};

// Bản f64 đúng như hằng của Python (tránh lệch do làm tròn f32 → f64).
pub(super) const KHUYU_D: f64 = 0.30;
pub(super) const CO_TAY_D: f64 = 0.55;
pub(super) const CUOI_D: f64 = 0.65;
pub(super) const BAN_KINH_D: f64 = 0.04;
pub(super) const CAO_D: f64 = 1.2;

/// `np.linspace(dau, cuoi, n, endpoint)` đúng cách numpy tính (i·bước + đầu; điểm cuối gán đúng).
pub(super) fn linspace(dau: f64, cuoi: f64, n: usize, co_cuoi: bool) -> Vec<f64> {
    let chia = if co_cuoi { n.saturating_sub(1) } else { n };
    if chia == 0 {
        return vec![dau; n];
    }
    let buoc = (cuoi - dau) / chia as f64;
    let mut v: Vec<f64> = (0..n).map(|i| i as f64 * buoc + dau).collect();
    if co_cuoi && n > 1 {
        v[n - 1] = cuoi;
    }
    v
}

/// Ma trận nghỉ như `khung_xuong_tu_dau_duoi` Python sau đổi trục, `truc_phu` = +z glTF (f64 → f32).
/// Mọi xương của ống nằm dọc +x nên không cần nhánh trục dự phòng.
fn khung(dau: DVec3, duoi: DVec3) -> Mat4 {
    let y = (duoi - dau).normalize();
    let phu = DVec3::Z;
    let z = (phu - phu.dot(y) * y).normalize();
    DMat4::from_cols(y.cross(z).extend(0.0), y.extend(0.0), z.extend(0.0), DVec4::new(dau.x, dau.y, dau.z, 1.0))
        .as_mat4()
}

/// `np.clip((x − tam)/rong·0,5 + 0,5, 0, 1)` với rong = 0,06: 0 trước khớp → 1 sau khớp.
fn tron(x: f64, tam: f64) -> f64 {
    ((x - tam) / 0.06 * 0.5 + 0.5).clamp(0.0, 1.0)
}

/// Bộ khung 4 xương goc → canh_tay → cang_tay → ban_tay dọc +x ở độ cao CAO.
pub(super) fn khung_gia() -> BoKhung {
    let d = |x: f64| DVec3::new(x, CAO_D, 0.0);
    let diem = [d(-0.1), d(0.0), d(KHUYU_D), d(CO_TAY_D), d(CUOI_D)];
    let ten = ["goc", "canh_tay", "cang_tay", "ban_tay"];
    let dai = [0.1, KHUYU_D, CO_TAY_D - KHUYU_D, CUOI_D - CO_TAY_D];
    let xuong = (0..4)
        .map(|i| Xuong {
            ten: ten[i].into(),
            cha: i.checked_sub(1),
            nghi: khung(diem[i], diem[i + 1]),
            dai: dai[i] as f32,
            lop: LopXuong::Chinh,
        })
        .collect();
    let vrm = vec![(TenVrm::LeftUpperArm, 1), (TenVrm::LeftLowerArm, 2), (TenVrm::LeftHand, 3)];
    BoKhung::moi(xuong, vrm).expect("khung giả hợp lệ")
}

/// Da CSR: w2 = tron(khuỷu)·(1 − tron(cổ tay)), w3 = tron(cổ tay), w1 = 1 − w2 − w3 (w0 = 0);
/// ép f32, sắp giảm ỔN ĐỊNH, bỏ ô trọng số 0 — như `Da` Python rồi `_csr` của script sinh golden.
pub(super) fn da_gia(xs: &[f64]) -> Da {
    let mut da = Da { con_tro: vec![0], xuong: Vec::new(), trong_so: Vec::new() };
    for &x in xs {
        let (w2, w3) = (tron(x, KHUYU_D) * (1.0 - tron(x, CO_TAY_D)), tron(x, CO_TAY_D));
        let w = [0.0, 1.0 - w2 - w3, w2, w3].map(|v: f64| v as f32);
        let mut thu_tu = [0usize, 1, 2, 3];
        thu_tu.sort_by(|a, b| w[*b].total_cmp(&w[*a]));
        for b in thu_tu.into_iter().filter(|b| w[*b] > 0.0) {
            da.xuong.push(b as u32);
            da.trong_so.push(w[b]);
        }
        da.con_tro.push(da.xuong.len() as u32);
    }
    da
}
