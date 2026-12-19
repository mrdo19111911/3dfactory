//! Interface công khai của chuyển động mặt tự động: nhìn theo, chớp, liếc nhỏ, âm vị → viseme → núm.

pub use xuong_mat::kieu::{NutArkit, TrongNut, Trs, Vec3};

/// Âm vị đầu vào (bộ rút gọn 21 âm vị, mỗi âm vị đúng một viseme; bộ âm vị theo ngôn ngữ — tiếng Việt hay Anh —
/// vẫn là câu hỏi mở 4, ánh xạ vào bộ này).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AmVi { Im, P, B, M, F, V, Th, T, D, N, K, G, Ch, S, R, L, A, E, I, O, U }

impl AmVi {
    pub const TAT_CA: [AmVi; 21] = {
        use AmVi::*;
        [Im, P, B, M, F, V, Th, T, D, N, K, G, Ch, S, R, L, A, E, I, O, U]
    };
}

/// 15 viseme (bộ Oculus/OVR): sil, PP, FF, TH, DD, kk, CH, SS, nn, RR, aa, E, ih, oh, ou.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Viseme { Sil, Pp, Ff, Th, Dd, Kk, Ch, Ss, Nn, Rr, Aa, E, Ih, Oh, Ou }

impl Viseme {
    pub const TAT_CA: [Viseme; 15] = [
        Viseme::Sil, Viseme::Pp, Viseme::Ff, Viseme::Th, Viseme::Dd, Viseme::Kk, Viseme::Ch, Viseme::Ss,
        Viseme::Nn, Viseme::Rr, Viseme::Aa, Viseme::E, Viseme::Ih, Viseme::Oh, Viseme::Ou,
    ];
    /// Tên chuẩn OVR.
    pub fn ten(self) -> &'static str {
        ["sil", "PP", "FF", "TH", "DD", "kk", "CH", "SS", "nn", "RR", "aa", "E", "ih", "oh", "ou"][self as usize]
    }
}

/// Giới hạn góc nhãn cầu (độ): lên, xuống, ngang.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GioiHanMat { pub len: f32, pub xuong: f32, pub ngang: f32 }

/// Giới hạn góc không hợp lệ (NaN, vô hạn, ≤ 0): tên trường sai.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoiGioiHan(pub &'static str);

impl GioiHanMat {
    pub const MAC_DINH: GioiHanMat = GioiHanMat { len: 25.0, xuong: 30.0, ngang: 35.0 };

    /// Dựng có kiểm tra: mỗi giới hạn phải hữu hạn và > 0 (kẹp `clamp` và phép chia trọng số cần vậy).
    pub fn moi(len: f32, xuong: f32, ngang: f32) -> Result<GioiHanMat, LoiGioiHan> {
        for (ten, x) in [("len", len), ("xuong", xuong), ("ngang", ngang)] {
            if !(x.is_finite() && x > 0.0) {
                return Err(LoiGioiHan(ten));
            }
        }
        Ok(GioiHanMat { len, xuong, ngang })
    }
}

/// Một mắt trong hệ ĐẦU ở tư thế nghỉ (cùng hệ lưới nghỉ của mặt): tâm quay nhãn cầu (m) và trục nhìn nghỉ
/// (đơn vị). Lấy từ `xuong_mat_vung::nhan_cau_hinh::MatCau { tam, truc }` — không có hằng riêng nhân vật.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MatDau { pub tam: Vec3, pub truc: Vec3 }

/// Góc nhãn cầu (độ) theo đúng cách vùng nhãn cầu (MAT-5.3) quay xương: véc-tơ trục–góc nằm trong mặt XY của
/// hệ đầu, `ngang` = thành phần quanh +Y (dương = trục nhìn về +x, trái nhân vật), `doc` = thành phần quanh −X
/// (dương = lên). Các núm eyeLook* tuyến tính theo hai số này (log-quat), nên góc ↔ trọng số là phép chia.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GocMat { pub ngang: f32, pub doc: f32 }

/// Kết quả nhìn theo một khung: góc mỗi mắt [L, R] SAU kẹp, và mắt nào bị kẹp (điểm ngoài tầm quay).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KetQuaNhin { pub goc: [GocMat; 2], pub kep: [bool; 2] }

/// Thông số liếc nhỏ (saccade nhỏ quanh điểm nhìn).
/// Lần liếc thứ k bắt đầu ở `k·chu_ky + u·lech_thoi` (u ∈ [0, 1) theo seed) ⇒ khoảng cách hai lần ∈
/// [chu_ky − lech_thoi, chu_ky + lech_thoi]. Biên độ mỗi lần (độ dài bước nhảy) ∈ [bien_do_min, bien_do_max].
/// Thời gian chuyển theo "main sequence": `t_co_ban + t_moi_do · biên độ` (≈ 22–25 ms ở 0,5–2°).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSoLiec {
    pub chu_ky: f32,
    pub lech_thoi: f32,
    pub bien_do_min: f32,
    pub bien_do_max: f32,
    pub t_co_ban: f32,
    pub t_moi_do: f32,
}

impl ThamSoLiec {
    /// Khoảng cách 0,34–0,94 s (trung bình 1,5625 lần/s; mọi cửa sổ 1 s có 1–3 lần); biên độ 0,5–2°.
    pub const MAC_DINH: ThamSoLiec =
        ThamSoLiec { chu_ky: 0.64, lech_thoi: 0.30, bien_do_min: 0.5, bien_do_max: 2.0, t_co_ban: 0.021, t_moi_do: 0.0022 };

    /// Chuẩn hoá: trường NaN/vô hạn/âm → giá trị mặc định (biên độ âm → mặc định); `bien_do_min > bien_do_max` → đổi chỗ,
    /// để biên độ liếc không vượt trần `bien_do_max`. Thông số hợp lệ giữ nguyên.
    pub fn chuan_hoa(self) -> ThamSoLiec {
        let m = ThamSoLiec::MAC_DINH;
        let tot = |x: f32, mac: f32| if x.is_finite() && x >= 0.0 { x } else { mac };
        let (a, b) = (tot(self.bien_do_min, m.bien_do_min), tot(self.bien_do_max, m.bien_do_max));
        ThamSoLiec {
            chu_ky: tot(self.chu_ky, m.chu_ky),
            lech_thoi: tot(self.lech_thoi, m.lech_thoi),
            bien_do_min: a.min(b),
            bien_do_max: a.max(b),
            t_co_ban: tot(self.t_co_ban, m.t_co_ban),
            t_moi_do: tot(self.t_moi_do, m.t_moi_do),
        }
    }
}

/// Thông số chớp (giây): chu kỳ trung bình, thời gian nhắm, thời gian mở.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSoChop { pub chu_ky: f32, pub dong: f32, pub mo: f32 }

impl ThamSoChop {
    pub const MAC_DINH: ThamSoChop = ThamSoChop { chu_ky: 4.0, dong: 0.06, mo: 0.09 };
}

/// Số ngẫu nhiên tất định trong [0, 1) từ (seed, k) — splitmix64. Dùng chung cho chớp/liếc.
pub fn bam01(seed: u64, k: i64) -> f32 {
    let mut z = seed.wrapping_add((k as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 40) as f32 / (1u64 << 24) as f32
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn viseme_va_bam() {
        assert_eq!(Viseme::TAT_CA.len(), 15);
        assert_eq!(Viseme::Kk.ten(), "kk");
        let a = bam01(7, 3);
        assert!((0.0..1.0).contains(&a) && a == bam01(7, 3) && a != bam01(8, 3));
    }

    #[test]
    fn gioi_han_moi_kiem_tra() {
        assert_eq!(GioiHanMat::moi(25.0, 30.0, 35.0), Ok(GioiHanMat::MAC_DINH));
        assert_eq!(GioiHanMat::moi(-1.0, 30.0, 35.0), Err(LoiGioiHan("len")));
        assert_eq!(GioiHanMat::moi(25.0, f32::NAN, 35.0), Err(LoiGioiHan("xuong")));
        assert_eq!(GioiHanMat::moi(25.0, 30.0, 0.0), Err(LoiGioiHan("ngang")));
        assert_eq!(GioiHanMat::moi(25.0, 30.0, f32::INFINITY), Err(LoiGioiHan("ngang")));
    }

    #[test]
    fn tham_so_liec_chuan_hoa() {
        assert_eq!(ThamSoLiec::MAC_DINH.chuan_hoa(), ThamSoLiec::MAC_DINH);
        let x = ThamSoLiec { bien_do_min: 3.0, bien_do_max: 1.0, chu_ky: f32::NAN, ..ThamSoLiec::MAC_DINH }.chuan_hoa();
        assert_eq!((x.bien_do_min, x.bien_do_max, x.chu_ky), (1.0, 3.0, 0.64));
    }
}
