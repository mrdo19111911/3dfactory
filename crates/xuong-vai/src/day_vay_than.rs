//! Đẩy ĐỈNH váy ra khỏi HỢP LƯỚI THÂN (VAI-3.4 vòng 5) — bước cuối đường sản phẩm mỗi khung, sau
//! `DayDinhVay` (viên nang chân).
//!
//! Vì sao: trên thân A thật ở squat, lưới đùi LBS trồi lên phủ bụng/háng (thân tự chồng, tới ~56 mm). Váy bám
//! đúng da bụng (cách 1 cm) nên nằm TRONG đùi 15–19 mm. Viên nang chân không tả được chỗ đùi trồi đó; đẩy theo
//! pháp tuyến bụng thì vẫn trong đùi. Phải đẩy ra ngoài MẶT NGOÀI CÙNG của hợp bụng + đùi.
//!
//! Thuật toán (tuần tự, thứ tự cố định → lặp lại từng bit):
//! 1. Dựng (một lần): khoảng hở đích h_i = clamp(kc có dấu lúc nghỉ tới thân − `HO_NGHI`, 0, `HO_MAX`);
//!    láng giềng theo cạnh lưới (CSR). Lúc nghỉ kc ≥ h_i → không đỉnh nào dời.
//! 2. Mỗi khung (`KcHop` dựng trên thân đã LBS): `thoat` — lặp: (s, n) = kc(q); s ≥ h_i → xong; không thì
//!    q += n·(h_i − s). n là pháp tuyến hướng ra của mặt GẦN NHẤT: nếu đó là mặt bụng nằm trong đùi thì bước
//!    kế đến lượt mặt đùi → đi dần ra mặt ngoài cùng của hợp (tối đa `SO_BUOC` bước, tổng dời ≤ `DOI_MAX`).
//! 3. Làm trơn độ dời `SO_LAM_TRON` lượt như `DayDinhVay` (giữ độ dài ≥ độ dời cũ), rồi `thoat` lại từ điểm
//!    đã trơn để chắc chắn ra ngoài.

use crate::day_dinh_vay::{DayDinhVay, HO_MAX, HO_NGHI};
use crate::ke_tam::ds_canh;
use crate::kieu::{KetQuaToc, Manh, ThanMac, Vec3};
use xuong_toc::kieu::MoPhongToc;
use xuong_va_cham::kc_hop::KcHop;
use xuong_va_cham::kieu::TruongKc;

/// Số bước lặp tối đa của `thoat`.
pub const SO_BUOC: usize = 16;
/// Trần tổng độ dời một đỉnh mỗi khung (m).
pub const DOI_MAX: f32 = 0.10;
/// Số lượt làm trơn độ dời.
pub const SO_LAM_TRON: usize = 3;
/// Dung sai hàn đỉnh khi dựng `KcHop` thân (m).
pub const HAN: f32 = 1e-6;

/// Dữ liệu dựng sẵn cho một mảnh váy.
#[derive(Clone, Debug)]
pub struct DayVayThan {
    /// Khoảng hở đích mỗi đỉnh (m).
    pub ho: Vec<f32>,
    con_tro: Vec<u32>,
    ke: Vec<u32>,
}

impl DayVayThan {
    /// Dựng từ mảnh váy `m` và thân `than` (cả hai ở tư thế nghỉ).
    pub fn moi(m: &Manh, than: &ThanMac) -> DayVayThan {
        let kc = KcHop::moi(than.dinh, than.tam, HAN);
        let ho = m.dinh.iter().map(|&p| (kc.kc(p).0 - HO_NGHI).clamp(0.0, HO_MAX)).collect();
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
        let mut ghi = con_tro.clone();
        let mut ke = vec![0u32; canh.len() * 2];
        for &(a, b) in &canh {
            ke[ghi[a as usize] as usize] = b;
            ghi[a as usize] += 1;
            ke[ghi[b as usize] as usize] = a;
            ghi[b as usize] += 1;
        }
        DayVayThan { ho, con_tro, ke }
    }

    /// Đẩy `dinh` ra khỏi thân đã tạo dáng (`than_dinh`, tam giác `than_tam`). Trả số đỉnh có dời.
    pub fn day(&self, dinh: &mut [Vec3], than_dinh: &[Vec3], than_tam: &[[u32; 3]]) -> u32 {
        self.day_voi(dinh, &KcHop::moi(than_dinh, than_tam, HAN))
    }

    /// Như `day` với trường kc thân dựng sẵn.
    pub fn day_voi(&self, dinh: &mut [Vec3], kc: &impl TruongKc) -> u32 {
        assert_eq!(dinh.len(), self.ho.len(), "DayVayThan: số đỉnh khác lúc dựng");
        let goc: Vec<Vec3> = dinh.to_vec();
        let mut dd: Vec<Vec3> = goc.iter().enumerate().map(|(i, &p)| thoat(kc, p, self.ho[i]) - p).collect();
        if dd.iter().all(|d| *d == Vec3::ZERO) {
            return 0;
        }
        for _ in 0..SO_LAM_TRON {
            let cu = dd.clone();
            for (i, d) in dd.iter_mut().enumerate() {
                let ke = &self.ke[self.con_tro[i] as usize..self.con_tro[i + 1] as usize];
                if ke.is_empty() {
                    continue;
                }
                let tb = ke.iter().fold(Vec3::ZERO, |s, &j| s + cu[j as usize]) / ke.len() as f32;
                let tron = 0.5 * cu[i] + 0.5 * tb;
                let l = tron.length().max(cu[i].length());
                *d = if tron.length() > 1e-9 { tron * (l / tron.length()) } else { cu[i] };
            }
        }
        let mut so = 0;
        for (i, p) in dinh.iter_mut().enumerate() {
            let q = if dd[i] == Vec3::ZERO { goc[i] } else { thoat(kc, goc[i] + dd[i], self.ho[i]) };
            so += (q != goc[i]) as u32;
            *p = q;
        }
        so
    }
}

/// Đưa `p` ra ngoài hợp thân tới kc ≥ `ho` (xem bước 2 ở đầu tệp). Đã ngoài → trả `p` y nguyên.
pub fn thoat(kc: &impl TruongKc, p: Vec3, ho: f32) -> Vec3 {
    let mut q = p;
    for _ in 0..SO_BUOC {
        let (s, n) = kc.kc(q);
        if s >= ho || !s.is_finite() {
            break;
        }
        q += n * (ho - s);
    }
    let d = q - p;
    if d.length() > DOI_MAX { p + d * (DOI_MAX / d.length()) } else { q }
}

/// Đường sản phẩm mỗi khung (thay `vay_lo_xo::gan_da_vay` khi có lưới thân đã tạo dáng): gắn da theo lò xo
/// `mp`, đẩy khỏi viên nang chân (`day`), rồi đẩy khỏi hợp lưới thân (`day_than`; `than_dinh` = thân LBS khung này).
#[allow(clippy::too_many_arguments)]
pub fn gan_da_vay_than(
    mp: &MoPhongToc,
    dinh_nghi: &[Vec3],
    kq: &KetQuaToc,
    day: &DayDinhVay,
    day_than: &DayVayThan,
    than_dinh: &[Vec3],
    than_tam: &[[u32; 3]],
    ra: &mut Vec<Vec3>,
) {
    crate::vay_lo_xo::gan_da_vay(mp, dinh_nghi, kq, day, ra);
    day_than.day(ra, than_dinh, than_tam);
}
