//! Viseme → TrongNut, và chuỗi âm vị có thời gian → TrongNut theo khung (MAT-8.3).
//!
//! Quy ước: 15 viseme bộ OVR LipSync (sil, PP, FF, TH, DD, kk, CH, SS, nn, RR, aa, E, ih, oh, ou); mỗi viseme là MỘT
//! tổ hợp núm ARKit, ĐÃ CHỨA jawOpen của nó. Đường âm vị → viseme → núm chỉ ra `TrongNut` (không có kênh xoay hàm
//! riêng), nên hàm không thể bị cộng lần hai ở sau (lỗi m4 cũ của bản Python: 178 mặt lật).
//! Hệ số chỉnh theo đo trên mặt phim thật (test `tests/viseme_that.rs`), theo luật chung, không chỉ số đỉnh.

use crate::am_vi::sang_viseme;
use crate::kieu::{AmVi, NutArkit, TrongNut, Viseme};

/// Bảng núm của một viseme (tên núm theo quy ước ARKit → OVR thường dùng; hệ số chỉnh theo đo).
/// - PP (P/B/M): hàm ĐÓNG (jawOpen 0) + mouthPress ép hai môi. Đo trên mặt phim: lưới nghỉ hé 1,108 mm, Press 1 → khe
///   0,415 mm, 0 cặp cắt mới, 0 tam giác lật. Không dùng "jawOpen nhỏ + mouthClose": khe 0,49 mm sát ngưỡng và đẻ
///   8–16 cặp môi cắt mới (sâu tới 0,35 mm); mouthClose ở hàm đóng không dời gì.
/// - FF: RollLower 0,3 (không 0,5: cuộn 0,5 lật 10–13 tam giác môi dưới) + UpperUp 0,2, hàm hé 0,05.
pub fn nut_viseme(v: Viseme) -> &'static [(NutArkit, f32)] {
    use NutArkit::*;
    match v {
        Viseme::Sil => &[],
        Viseme::Pp => &[(MouthPressLeft, 1.0), (MouthPressRight, 1.0)],
        Viseme::Ff => &[(JawOpen, 0.05), (MouthRollLower, 0.3), (MouthUpperUpLeft, 0.2), (MouthUpperUpRight, 0.2)],
        Viseme::Th => &[(JawOpen, 0.15), (TongueOut, 0.3)],
        Viseme::Dd => &[(JawOpen, 0.2)],
        Viseme::Kk => &[(JawOpen, 0.25)],
        Viseme::Ch => &[(JawOpen, 0.15), (MouthFunnel, 0.5)],
        Viseme::Ss => &[(JawOpen, 0.1), (MouthStretchLeft, 0.3), (MouthStretchRight, 0.3)],
        Viseme::Nn => &[(JawOpen, 0.15)],
        Viseme::Rr => &[(JawOpen, 0.15), (MouthPucker, 0.4)],
        Viseme::Aa => &[(JawOpen, 0.6)],
        Viseme::E => &[(JawOpen, 0.3), (MouthStretchLeft, 0.3), (MouthStretchRight, 0.3)],
        Viseme::Ih => &[(JawOpen, 0.2), (MouthSmileLeft, 0.3), (MouthSmileRight, 0.3)],
        Viseme::Oh => &[(JawOpen, 0.4), (MouthFunnel, 0.6)],
        Viseme::Ou => &[(JawOpen, 0.2), (MouthPucker, 0.8)],
    }
}

/// Trọng số núm của một viseme ở w = 1 (đã chứa jawOpen của nó).
pub fn trong_nut_viseme(v: Viseme) -> TrongNut {
    let mut w = [0.0; 52];
    nut_viseme(v).iter().for_each(|(n, x)| w[n.chi_so()] = *x);
    w
}

/// `am_vi` = (âm vị, bắt đầu s, kết thúc s). Khung f ở thời điểm f/fps lấy viseme của âm vị ĐẦU TIÊN (theo thứ tự
/// danh sách) phủ nó, không có → im lặng. Số khung = ceil(kết thúc lớn nhất · fps) + 1. O(khung + âm vị).
pub fn viseme(am_vi: &[(AmVi, f32, f32)], fps: f32) -> Vec<TrongNut> {
    let het = am_vi.iter().map(|a| a.2).fold(0.0, f32::max);
    let so = (het * fps).ceil() as usize + 1;
    let bang: [TrongNut; 15] = Viseme::TAT_CA.map(trong_nut_viseme);
    let mut chon: Vec<Option<Viseme>> = vec![None; so];
    for &(a, s, e) in am_vi {
        // Khung f phủ khi s ≤ f/fps < e; dò lại biên bằng đúng phép so của định nghĩa (tránh lệch làm tròn).
        let mut f = ((s * fps).floor().max(0.0) as usize).min(so);
        while f < so && (f as f32 / fps) < s {
            f += 1;
        }
        let v = sang_viseme(a);
        while f < so && (f as f32 / fps) < e {
            chon[f].get_or_insert(v);
            f += 1;
        }
    }
    chon.into_iter().map(|v| v.map_or([0.0; 52], |v| bang[v as usize])).collect()
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::gia::cau_mau;

    /// Bản chậm theo định nghĩa (dò từng khung) để so.
    fn viseme_cham(am_vi: &[(AmVi, f32, f32)], fps: f32) -> Vec<TrongNut> {
        let het = am_vi.iter().map(|a| a.2).fold(0.0, f32::max);
        (0..(het * fps).ceil() as usize + 1)
            .map(|f| {
                let t = f as f32 / fps;
                am_vi.iter().find(|a| t >= a.1 && t < a.2).map_or([0.0; 52], |a| trong_nut_viseme(sang_viseme(a.0)))
            })
            .collect()
    }

    #[test]
    fn cau_mau_ra_khung() {
        let k = viseme(&cau_mau(), 30.0);
        assert_eq!(k.len(), 19);
        assert!(k[0][NutArkit::MouthPressLeft.chi_so()] > 0.0);
        assert!(k[5][NutArkit::JawOpen.chi_so()] > 0.5);
    }

    #[test]
    fn du_15_viseme_hop_le() {
        for v in Viseme::TAT_CA {
            let w = trong_nut_viseme(v);
            assert!(w.iter().all(|x| (0.0..=1.0).contains(x)), "{v:?}");
            assert_eq!(v == Viseme::Sil, w.iter().all(|x| *x == 0.0), "{v:?}: chỉ sil rỗng");
            // Mỗi núm khai báo một lần (không cộng dồn ngầm).
            let ds = nut_viseme(v);
            assert!(ds.iter().enumerate().all(|(i, a)| ds[..i].iter().all(|b| b.0 != a.0)), "{v:?} trùng núm");
        }
    }

    /// Cấu trúc "không cộng hàm hai lần": jawOpen của khung = đúng jawOpen trong bảng viseme (không cộng thêm), và đầu
    /// ra là `TrongNut` thuần (kiểu trả về; không có kênh xoay hàm nào khác).
    #[test]
    fn ham_khong_cong_hai_lan() {
        let j = NutArkit::JawOpen.chi_so();
        let am: Vec<(AmVi, f32, f32)> = [AmVi::A, AmVi::P, AmVi::O, AmVi::Im, AmVi::B, AmVi::M]
            .iter().enumerate().map(|(i, &a)| (a, i as f32 * 0.1, i as f32 * 0.1 + 0.1)).collect();
        let k: Vec<TrongNut> = viseme(&am, 60.0);
        for (f, w) in k.iter().enumerate() {
            let t = f as f32 / 60.0;
            let mong = am.iter().find(|a| t >= a.1 && t < a.2).map_or(0.0, |a| trong_nut_viseme(sang_viseme(a.0))[j]);
            assert_eq!(w[j], mong, "khung {f}");
        }
    }

    #[test]
    fn nhanh_trung_ban_cham() {
        let mut s = 0x9e3779b9u32;
        let mut r = || { s ^= s << 13; s ^= s >> 17; s ^= s << 5; (s >> 8) as f32 / (1u32 << 24) as f32 };
        let am: Vec<(AmVi, f32, f32)> = (0..400).map(|_| {
            let a = AmVi::TAT_CA[(r() * 21.0) as usize % 21];
            let b = r() * 20.0;
            (a, b, b + r() * 0.3)
        }).collect();
        for fps in [24.0, 30.0, 60.0] {
            assert_eq!(viseme(&am, fps), viseme_cham(&am, fps));
        }
        assert_eq!(viseme(&[], 30.0).len(), 1);
    }
}
