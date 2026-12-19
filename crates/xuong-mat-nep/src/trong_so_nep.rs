//! TrongNut → độ đậm 8 vùng nếp. Bảng chỉ khai báo NỬA (núm giữa hoặc núm Left); nửa phải sinh tự động
//! bằng `doi_ben` (núm) + `doi_xung` (vùng), và phép cộng được sắp để đổi bên cho kết quả trùng bit:
//! cặp L/R đổ vào vùng giữa cộng thành (a + b) trước (phép cộng hai số giao hoán chính xác), cặp đổ vào
//! vùng hai bên cộng theo cùng thứ tự ở hai bên. Trộn với độ nén cạnh (MAT-9.2) bằng max, kẹp [0, 1].

use crate::kieu::{DoDamNep, NutArkit, TrongNut, VungNep, SO_VUNG_NEP};
use crate::vung_nep::doi_xung;
use xuong_mat::bang_arkit::doi_ben;

/// Nửa bảng (núm giữa hoặc núm Left, vùng giữa hoặc vùng L, hệ số).
/// Ước lượng theo giải phẫu FACS; chưa hiệu chỉnh trên ảnh/lưới thật (MAT-9.2 đo tương quan với độ nén).
pub fn bang_nua() -> Vec<(NutArkit, VungNep, f32)> {
    use NutArkit::*;
    use VungNep::*;
    vec![
        (BrowInnerUp, TranNgang, 1.0),
        (BrowOuterUpLeft, TranNgang, 0.5),
        (BrowDownLeft, GiuaMay, 0.6),
        (BrowDownLeft, SongMui, 0.2),
        (EyeSquintLeft, DuoiMatL, 0.8),
        (CheekSquintLeft, DuoiMatL, 0.6),
        (MouthSmileLeft, DuoiMatL, 0.3),
        (NoseSneerLeft, SongMui, 0.6),
        (NoseSneerLeft, GiuaMay, 0.2),
        (NoseSneerLeft, RanhMuiMaL, 0.4),
        (MouthSmileLeft, RanhMuiMaL, 1.0),
        (CheekSquintLeft, RanhMuiMaL, 0.3),
        (MouthUpperUpLeft, RanhMuiMaL, 0.4),
        (MouthShrugLower, Cam, 1.0),
        (MouthPressLeft, Cam, 0.3),
        (MouthRollLower, Cam, 0.3),
    ]
}

/// Bảng đầy đủ (núm, vùng, hệ số): mỗi dòng của nửa bảng kèm dòng gương ngay sau nếu núm có bên.
pub fn bang() -> Vec<(NutArkit, VungNep, f32)> {
    let mut kq = Vec::new();
    for (n, v, k) in bang_nua() {
        kq.push((n, v, k));
        if doi_ben(n) != n {
            kq.push((doi_ben(n), doi_xung(v), k));
        }
    }
    kq
}

/// Độ đậm = max(Σ w·hệ số theo bảng, độ nén cạnh của vùng nếu có), kẹp [0, 1].
/// `nen_canh` (nếu có) = độ đậm tự động mỗi vùng (8 số) đã tính sẵn từ `nen_canh.rs`.
pub fn nep(w: &TrongNut, nen_canh: Option<&[f32]>) -> DoDamNep {
    let mut d = [0.0f32; SO_VUNG_NEP];
    for (n, v, k) in bang_nua() {
        let m = doi_ben(n);
        if m == n {
            d[v as usize] += w[n.chi_so()] * k;
        } else if doi_xung(v) == v {
            d[v as usize] += w[n.chi_so()] * k + w[m.chi_so()] * k;
        } else {
            d[v as usize] += w[n.chi_so()] * k;
            d[doi_xung(v) as usize] += w[m.chi_so()] * k;
        }
    }
    if let Some(nc) = nen_canh {
        d.iter_mut().zip(nc).for_each(|(x, y)| *x = x.max(*y));
    }
    d.map(|x| if x.is_nan() { 0.0 } else { x.clamp(0.0, 1.0) })
}

#[cfg(test)]
mod thu {
    use super::*;
    use xuong_mat::kieu::SO_NUT;

    /// Trọng số giả ngẫu nhiên [0, 1) (xorshift) để thử đối xứng.
    fn w_ngau(seed: u64) -> TrongNut {
        let mut x = seed | 1;
        std::array::from_fn(|_| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x >> 40) as f32 / (1u64 << 24) as f32 })
    }

    #[test]
    fn nhuong_may_ra_tran() {
        let mut w = [0.0; SO_NUT];
        w[NutArkit::BrowInnerUp.chi_so()] = 1.0;
        let d = nep(&w, None);
        assert_eq!(d[VungNep::TranNgang as usize], 1.0);
        assert!(d.iter().enumerate().all(|(i, &x)| i == VungNep::TranNgang as usize || x <= 0.1));
        assert_eq!(nep(&[0.0; SO_NUT], Some(&[0.3; 8]))[7], 0.3);
    }

    #[test]
    fn w_0_thi_tat_ca_0() {
        assert_eq!(nep(&[0.0; SO_NUT], None), [0.0; SO_VUNG_NEP]);
    }

    #[test]
    fn doi_ben_num_thi_doi_ben_vung_trung_bit() {
        for seed in 1..200u64 {
            let w = w_ngau(seed);
            let mut g = [0.0; SO_NUT];
            for n in NutArkit::tat_ca() {
                g[doi_ben(n).chi_so()] = w[n.chi_so()];
            }
            let (a, b) = (nep(&w, None), nep(&g, None));
            for v in VungNep::TAT_CA {
                assert_eq!(a[v as usize].to_bits(), b[doi_xung(v) as usize].to_bits(), "{v:?} seed {seed}");
            }
        }
    }

    #[test]
    fn nua_bang_hop_le_va_bang_day_du_guong() {
        for (n, v, k) in bang_nua() {
            assert!(!n.ten().ends_with("Right"), "{n:?}: nửa bảng chỉ dùng núm giữa/Left");
            assert!(doi_ben(n) != n || doi_xung(v) == v, "{n:?}: núm giữa không được lái vùng một bên");
            assert!(!matches!(v, VungNep::DuoiMatR | VungNep::RanhMuiMaR) && (0.0..=1.0).contains(&k));
        }
        let b = bang();
        for &(n, v, k) in &b {
            assert!(b.contains(&(doi_ben(n), doi_xung(v), k)), "thiếu dòng gương của {n:?}");
        }
    }

    #[test]
    fn du_8_vung_moi_vung_co_num_lai() {
        let b = bang();
        for v in VungNep::TAT_CA {
            assert!(!v.ten().is_empty());
            assert!(b.iter().any(|&(n, vv, k)| vv == v && k > 0.0 && {
                let mut w = [0.0; SO_NUT];
                w[n.chi_so()] = 1.0;
                nep(&w, None)[v as usize] > 0.0
            }), "{v:?} không có núm lái");
        }
    }

    #[test]
    fn dau_ra_trong_0_1() {
        for seed in 1..100u64 {
            let mut w = w_ngau(seed);
            w.iter_mut().for_each(|x| *x = *x * 4.0 - 2.0); // cả giá trị ngoài [0, 1]
            assert!(nep(&w, Some(&[1.5, -1.0, 0.2, 0.0, 0.0, 0.0, 0.0, 0.0])).iter().all(|x| (0.0..=1.0).contains(x)));
        }
        assert!(nep(&[f32::NAN; SO_NUT], None).iter().all(|x| (0.0..=1.0).contains(x)));
    }
}
