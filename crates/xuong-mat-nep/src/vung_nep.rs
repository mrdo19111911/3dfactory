//! 8 vùng nếp: mặt nạ thủ tục mềm trên UV (chữ nhật/elip có mép trơn) + hàm lấy mẫu + vùng đối xứng.
//! DỮ LIỆU GIẢ: tâm/bán trục là ước lượng trên UV chuẩn hoá [0,1]² của một mặt nhìn thẳng (u = 0,5 là
//! trục giữa, nửa u > 0,5 là bên trái nhân vật). Khi có bản đồ UV da thật, chỉ cần thay bảng
//! `mat_na(v)` (hoặc nạp từ dữ liệu); hàm lấy mẫu và mọi chữ ký giữ nguyên.

use crate::kieu::{DoDamNep, HinhMatNa, MatNa, VungNep, SO_VUNG_NEP};

/// Mặt nạ của vùng. GIẢ: toạ độ ước lượng, chờ UV da thật.
pub fn mat_na(v: VungNep) -> MatNa {
    use HinhMatNa::*;
    let m = |u: f32, vv: f32, ru: f32, rv: f32, hinh: HinhMatNa| MatNa { tam: [u, vv], ban_truc: [ru, rv], hinh, mem: 0.4 };
    match v {
        VungNep::TranNgang => m(0.50, 0.10, 0.15, 0.05, ChuNhat),
        VungNep::GiuaMay => m(0.50, 0.185, 0.04, 0.035, Elip),
        VungNep::DuoiMatL => m(0.67, 0.26, 0.05, 0.04, Elip),
        VungNep::DuoiMatR => m(0.33, 0.26, 0.05, 0.04, Elip),
        VungNep::SongMui => m(0.50, 0.26, 0.04, 0.04, Elip),
        VungNep::RanhMuiMaL => m(0.58, 0.415, 0.04, 0.065, Elip),
        VungNep::RanhMuiMaR => m(0.42, 0.415, 0.04, 0.065, Elip),
        VungNep::Cam => m(0.50, 0.62, 0.06, 0.04, Elip),
    }
}

/// Hình chữ nhật bao [u0, v0, u1, v1] của mặt nạ (giữ chữ ký cũ).
pub fn mat_na_uv(v: VungNep) -> [f32; 4] {
    let m = mat_na(v);
    [m.tam[0] - m.ban_truc[0], m.tam[1] - m.ban_truc[1], m.tam[0] + m.ban_truc[0], m.tam[1] + m.ban_truc[1]]
}

/// Lấy mẫu mặt nạ tại `uv`: 1 ở lõi, giảm trơn (smoothstep) ở mép, 0 ngoài hình. Kết quả ∈ [0, 1].
pub fn lay_mau(m: &MatNa, uv: [f32; 2]) -> f32 {
    let du = (uv[0] - m.tam[0]) / m.ban_truc[0].max(1e-6);
    let dv = (uv[1] - m.tam[1]) / m.ban_truc[1].max(1e-6);
    let d = match m.hinh {
        HinhMatNa::ChuNhat => du.abs().max(dv.abs()),
        HinhMatNa::Elip => (du * du + dv * dv).sqrt(),
    };
    let mem = m.mem.clamp(1e-3, 1.0);
    let x = ((1.0 - d) / mem).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Giá trị mặt nạ của cả 8 vùng tại `uv`.
pub fn lay_mau_tat_ca(uv: [f32; 2]) -> DoDamNep {
    let mut kq = [0.0f32; SO_VUNG_NEP];
    for v in VungNep::TAT_CA {
        kq[v as usize] = lay_mau(&mat_na(v), uv);
    }
    kq
}

/// Độ đậm nếp tại `uv` từ độ đậm 8 vùng: max(mặt nạ · độ đậm). Dùng để nướng ảnh nếp tự sinh (Q17).
pub fn nep_tai_uv(dam: &DoDamNep, uv: [f32; 2]) -> f32 {
    lay_mau_tat_ca(uv).iter().zip(dam).map(|(m, d)| m * d).fold(0.0, f32::max).clamp(0.0, 1.0)
}

/// Vùng gương (L ↔ R); vùng giữa trả chính nó.
pub fn doi_xung(v: VungNep) -> VungNep {
    match v {
        VungNep::DuoiMatL => VungNep::DuoiMatR,
        VungNep::DuoiMatR => VungNep::DuoiMatL,
        VungNep::RanhMuiMaL => VungNep::RanhMuiMaR,
        VungNep::RanhMuiMaR => VungNep::RanhMuiMaL,
        k => k,
    }
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn mat_na_guong() {
        for v in VungNep::TAT_CA {
            let (a, b) = (mat_na_uv(v), mat_na_uv(doi_xung(v)));
            assert!((a[0] - (1.0 - b[2])).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-6, "{v:?}");
            assert_eq!(doi_xung(doi_xung(v)), v);
        }
    }

    #[test]
    fn lay_mau_tam_1_ngoai_0_trong_0_1() {
        for v in VungNep::TAT_CA {
            let m = mat_na(v);
            assert_eq!(lay_mau(&m, m.tam), 1.0, "{v:?}");
            assert_eq!(lay_mau(&m, [m.tam[0] + m.ban_truc[0] * 1.01, m.tam[1]]), 0.0);
            // Gương u → 1 − u cho cùng giá trị ở vùng đối xứng.
            let p = [m.tam[0] + m.ban_truc[0] * 0.8, m.tam[1] + 0.01];
            let g = lay_mau(&mat_na(doi_xung(v)), [1.0 - p[0], p[1]]);
            assert!((lay_mau(&m, p) - g).abs() < 1e-5, "{v:?}");
        }
        for i in 0..=50 {
            for j in 0..=50 {
                let s = lay_mau_tat_ca([i as f32 / 50.0, j as f32 / 50.0]);
                assert!(s.iter().all(|x| (0.0..=1.0).contains(x)));
            }
        }
    }

    #[test]
    fn nep_tai_uv_theo_do_dam() {
        let tam = mat_na(VungNep::TranNgang).tam;
        let mut d = [0.0; SO_VUNG_NEP];
        assert_eq!(nep_tai_uv(&d, tam), 0.0);
        d[VungNep::TranNgang as usize] = 0.7;
        assert!((nep_tai_uv(&d, tam) - 0.7).abs() < 1e-6);
    }
}
