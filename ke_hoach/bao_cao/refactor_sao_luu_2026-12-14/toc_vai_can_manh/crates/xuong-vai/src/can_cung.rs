//! Căn cứng CẢ BỘ trước khi phân loại (2026-12-15, `ke_hoach/bao_cao/chan_doan_lech_ao_2026-12-15.md` bước A).
//! Co đều theo chiều cao quanh gốc toạ độ, rồi MỘT phép tịnh tiến cả bộ bằng `lech_cung::uoc_doi_cung` trên mọi đỉnh
//! (ICP chỉ tịnh tiến, trung vị bền). Bộ chạm sàn (đáy sau co cách sàn thân < `SAN_CHAM`) thì KHOÁ trục đứng: chỉ dời
//! x, z — dời tự do để mảnh đặt lệch trong tệp kéo cả bộ lên khỏi sàn (đo: đồ chiến +10 cm, ủng nhấc khỏi đất).
//! Vì sao trước phân loại: mảnh lệch cả khối bị xếp Rong/Cung, mà vừa dáng chỉ nở/đẩy Rong/Cung ra, không kéo vào.
//! Người gọi phải BÁO độ dời (không dời im lặng). Tất định, tuần tự.

use crate::kieu::{BoDo, TruongKc, Vec3};
use crate::lech_cung::uoc_doi_cung;

/// Đáy bộ (sau co) cách sàn thân dưới mức này (m) → coi là chạm sàn, khoá trục y.
pub const SAN_CHAM: f32 = 0.03;

/// Kết quả căn: tỉ lệ co đã áp, độ dời cứng đã áp (m), có khoá y không.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KetQuaCan {
    pub ti_le: f32,
    pub doi: Vec3,
    pub khoa_y: bool,
}

/// Co mọi đỉnh của `bo` theo `ti_le` rồi dời cứng cả bộ về thân (`kc`); `san_y` = đáy thân (sàn).
/// Không đo được đỉnh nào → chỉ co, dời 0.
pub fn can_ca_bo(bo: &mut BoDo, ti_le: f32, san_y: f32, kc: &dyn TruongKc) -> KetQuaCan {
    bo.manh.iter_mut().flat_map(|m| m.dinh.iter_mut()).for_each(|p| *p *= ti_le);
    let tat_ca: Vec<Vec3> = bo.manh.iter().flat_map(|m| m.dinh.iter().copied()).filter(|p| p.is_finite()).collect();
    let day = tat_ca.iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
    let khoa_y = day - san_y < SAN_CHAM;
    let mut doi = uoc_doi_cung(&tat_ca, 1.0, kc).map_or(Vec3::ZERO, |d| d.doi);
    if khoa_y {
        doi.y = 0.0;
    }
    bo.manh.iter_mut().flat_map(|m| m.dinh.iter_mut()).for_each(|p| *p += doi);
    KetQuaCan { ti_le, doi, khoa_y }
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::kieu::Manh;

    /// Thân giả: mặt phẳng qua gốc, pháp tuyến đơn vị `n` (kc = p·n).
    struct Phang(Vec3);
    impl TruongKc for Phang {
        fn kc(&self, p: Vec3) -> (f32, Vec3) {
            (p.dot(self.0), self.0)
        }
    }

    /// Tấm áo phẳng z = `z`, x ∈ [-0,2; 0,2], y ∈ [`y0`; `y1`].
    fn tam(z: f32, y0: f32, y1: f32) -> BoDo {
        let dinh = (0..=20).flat_map(|i| (0..=20).map(move |j| Vec3::new(-0.2 + 0.02 * i as f32, y0 + (y1 - y0) * j as f32 / 20.0, z))).collect();
        BoDo { manh: vec![Manh { ten: "ao".into(), dinh, ..Default::default() }], ..Default::default() }
    }

    #[test]
    fn bo_lech_15cm_theo_z_duoc_doi_ve_than() {
        let mut bo = tam(0.15, 0.6, 1.4);
        let r = can_ca_bo(&mut bo, 1.0, 0.0, &Phang(Vec3::Z));
        assert!(!r.khoa_y && (r.doi - Vec3::new(0.0, 0.0, -0.15)).length() < 0.005, "{r:?}");
        assert!(bo.manh[0].dinh.iter().all(|p| p.z.abs() < 0.005 && p.y >= 0.6 - 1e-6), "về sát thân, không trượt");
    }

    #[test]
    fn bo_cham_san_khoa_truc_dung() {
        // Thân nghiêng (pháp tuyến có thành phần y): dời tự do sẽ đổi y; bộ chạm sàn → y giữ nguyên sau co.
        let n = Vec3::new(0.0, 0.6, 0.8);
        let mut tu_do = tam(0.30, 0.10, 1.5);
        assert!(can_ca_bo(&mut tu_do, 0.5, 0.0, &Phang(n)).doi.y.abs() > 0.01, "đáy 5 cm: không khoá, có dời y");
        let mut bo = tam(0.30, 0.0, 1.5);
        let y_sau_co: Vec<f32> = bo.manh[0].dinh.iter().map(|p| p.y * 0.5).collect();
        let r = can_ca_bo(&mut bo, 0.5, 0.0, &Phang(n));
        assert!(r.khoa_y && r.doi.y == 0.0 && r.doi.z < -0.01, "{r:?}");
        assert!(bo.manh[0].dinh.iter().zip(&y_sau_co).all(|(p, y)| p.y == *y), "co 0,5 rồi giữ nguyên y");
    }
}
