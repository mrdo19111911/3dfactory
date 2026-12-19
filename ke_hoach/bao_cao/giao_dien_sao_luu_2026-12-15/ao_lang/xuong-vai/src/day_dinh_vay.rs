//! Đẩy ĐỈNH váy (đã gắn da theo chuỗi lò xo) ra khỏi viên nang chân — VAI-3.4 vòng 3, đường sản phẩm mỗi
//! khung (cùng kiểu bước đẩy đỉnh tóc `xuong_toc::day_nhanh`).
//!
//! Vì sao: đo trên thân giả, squat/ngồi — hai chuỗi kề đều ở NGOÀI đùi nhưng tách nhau qua hai bên đùi (chuỗi
//! trên đỉnh đùi trượt ngang: cân bằng không bền); da nội suy 50/50 giữa chúng cắt gốc đùi 19–46 mm. Khớp chuỗi
//! không thấy chỗ đó, nên sửa ở mức đỉnh.
//!
//! Thuật toán (O(n·h) mỗi khung, h = số viên nang; tuần tự → lặp lại từng bit):
//! 1. Dựng (một lần): khoảng hở đích mỗi đỉnh h_i = clamp(kc lúc nghỉ tới viên nang − `HO_NGHI`, 0, `HO_MAX`);
//!    láng giềng theo cạnh lưới (CSR). Lúc nghỉ kc ≥ h_i → không đỉnh nào bị đẩy → váy nghỉ y nguyên.
//! 2. Mỗi khung: đẩy từng đỉnh ra khỏi từng viên nang (thứ tự cố định, `SO_LUOT` lượt) tới kc ≥ h_i
//!    (`day_khoi_hinh`), độ dời mỗi đỉnh chặn ≤ `BUOC_MAX`.
//! 3. Làm trơn độ dời `SO_LAM_TRON` lượt (Δ_i ← ½Δ_i + ½·TB Δ láng giềng, lấy max độ dài với Δ_i cũ theo
//!    hướng gộp → không gãy nếp), rồi đẩy lại một lượt để chắc chắn ra ngoài.

use crate::ke_tam::ds_canh;
use crate::kieu::{Manh, ThanMac, Vec3};
use xuong_kieu::kieu::{BoVaCham, Mat4};
use xuong_va_cham::kieu::TruongKc;
use xuong_va_cham::the_gioi::{day_khoi_hinh, ra_the_gioi};

/// Khoảng hở lúc nghỉ giữ lại (m): đích = kc nghỉ − giá trị này.
pub const HO_NGHI: f32 = 0.003;
/// Trần khoảng hở đích (m): đỉnh xa chân lúc nghỉ chỉ cần ra ngoài chân chừng này.
pub const HO_MAX: f32 = 0.004;
/// Trần độ dời một đỉnh mỗi khung (m).
pub const BUOC_MAX: f32 = 0.08;
/// Số lượt đẩy qua mọi viên nang; số lượt làm trơn độ dời.
pub const SO_LUOT: usize = 2;
pub const SO_LAM_TRON: usize = 2;

/// Dữ liệu dựng sẵn cho một mảnh váy.
#[derive(Clone, Debug)]
pub struct DayDinhVay {
    /// Collider chân (hệ xương) — CÙNG bộ chuỗi lò xo va chạm (`KetQuaToc::va_cham`).
    pub va_cham: BoVaCham,
    /// Khoảng hở đích mỗi đỉnh (m).
    pub ho: Vec<f32>,
    con_tro: Vec<u32>,
    ke: Vec<u32>,
}

impl DayDinhVay {
    /// Dựng từ mảnh váy `m` (tư thế nghỉ), collider `va_cham`, thân `than` (ma trận nghỉ của khung).
    pub fn moi(m: &Manh, va_cham: &BoVaCham, than: &ThanMac) -> DayDinhVay {
        let mt: Vec<Mat4> = than.khung.xuong.iter().map(|x| x.nghi).collect();
        let vc = ra_the_gioi(va_cham, &mt);
        let ho = m.dinh.iter().map(|&p| (vc.kc(p).0 - HO_NGHI).clamp(0.0, HO_MAX)).collect();
        let n = m.dinh.len();
        let canh = ds_canh(&m.tam);
        let mut con_tro = vec![0u32; n + 1];
        for &(a, b) in &canh {
            con_tro[a as usize + 1] += 1;
            con_tro[b as usize + 1] += 1;
        }
        for i in 0..n {
            con_tro[i + 1] += con_tro[i];
        }
        let mut ghi: Vec<u32> = con_tro.clone();
        let mut ke = vec![0u32; canh.len() * 2];
        for &(a, b) in &canh {
            ke[ghi[a as usize] as usize] = b;
            ghi[a as usize] += 1;
            ke[ghi[b as usize] as usize] = a;
            ghi[b as usize] += 1;
        }
        DayDinhVay { va_cham: va_cham.clone(), ho, con_tro, ke }
    }

    /// Đẩy `dinh` (đỉnh váy đã gắn da, cùng thứ tự với mảnh lúc dựng) với ma trận xương thế giới `mt`.
    /// Trả số đỉnh có dời.
    pub fn day(&self, dinh: &mut [Vec3], mt: &[Mat4]) -> u32 {
        assert_eq!(dinh.len(), self.ho.len(), "DayDinhVay: số đỉnh khác lúc dựng");
        let vc = ra_the_gioi(&self.va_cham, mt);
        let goc: Vec<Vec3> = dinh.to_vec();
        let mut dd: Vec<Vec3> = goc.iter().enumerate().map(|(i, &p)| self.day_mot(&vc.hinh, p, i) - p).collect();
        for _ in 0..SO_LAM_TRON {
            let cu = dd.clone();
            for (i, d) in dd.iter_mut().enumerate() {
                let ke = &self.ke[self.con_tro[i] as usize..self.con_tro[i + 1] as usize];
                if ke.is_empty() {
                    continue;
                }
                let tb = ke.iter().fold(Vec3::ZERO, |s, &j| s + cu[j as usize]) / ke.len() as f32;
                let tron = 0.5 * cu[i] + 0.5 * tb;
                // Giữ độ dài ≥ độ dời cũ (không kéo đỉnh đã đẩy về lại trong chân).
                let l = tron.length().max(cu[i].length());
                *d = if tron.length() > 1e-9 { tron * (l / tron.length()) } else { cu[i] };
            }
        }
        let mut so = 0;
        for (i, p) in dinh.iter_mut().enumerate() {
            let q = self.day_mot(&vc.hinh, goc[i] + dd[i], i);
            if q != goc[i] {
                so += 1;
            }
            *p = q;
        }
        so
    }

    /// Đẩy một điểm ra khỏi các hình tới kc ≥ `ho[i]`, độ dời chặn `BUOC_MAX` so với `p`.
    fn day_mot(&self, hinh: &[xuong_kieu::kieu::HinhVaCham], p: Vec3, i: usize) -> Vec3 {
        let mut q = p;
        for _ in 0..SO_LUOT {
            for h in hinh {
                q = day_khoi_hinh(q, self.ho[i], h);
            }
        }
        let d = q - p;
        if d.length() > BUOC_MAX { p + d * (BUOC_MAX / d.length()) } else { q }
    }
}
