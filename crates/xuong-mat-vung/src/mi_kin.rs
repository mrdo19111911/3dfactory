//! NHẮM KÍN TRONG BỘ GIẢI TIẾP XÚC của vùng mí (MAT-5.2). Gỡ cặp da cắt nhau ở dáng nhắm × liếc (`mi_tiep`) kéo hai
//! mép mí về trung bình dời của chúng → mép tách, hở khe nhắm (đo: 0,46–0,86 mm khi nhắm + nhìn xuống/vào). Luật:
//! dáng nhắm kín (blink = 1) đã HẾT cắt nhưng còn khe nhìn dọc trục mắt (lưới mắt quay theo nhìn) thì bộ giải nhận
//! thêm đẩy = đúng phép khép kín da mặt trước của `mi_truoc::khep` (mí nằm ngoài quay thêm lướt qua trước mép kia;
//! da lún đẩy ra theo bán kính); vòng sau gỡ cắt lại nếu đẩy đó gây cắt — lặp tới khi vừa kín vừa sạch.
//! Không áp cho dáng có nhìn LÊN: hai mí theo nhìn lên khác hệ số nên ép kín ở đó tạo cặp cắt sâu (đo: 0,36–0,62 mm);
//! khe nhắm + nhìn lên chỉ ghi số (quyết định 2026-12-11), phần lớn đã khép bằng `mi_len::sua_len`.

use crate::go_cai_cap::Day;
use crate::kieu::{NutArkit, TrongNut, Vec3};
use crate::mi_khe::NhoKhe;
use crate::mi_truoc::{da_gan, khep_da, DatTruoc};
use crate::mi_truong::TruongMi;
use crate::nhan_cau::quay_nhin;
use crate::nhan_cau_hinh::MatCau;
use crate::vung_chung::NenVung;

/// Mức blink từ đó coi là nhắm kín.
const KIN: f32 = 0.999;

/// Đặt lưới mắt hai bên của dáng `p` quay theo nhìn `w` quanh tâm mắt.
pub fn xoay_mat(p: &mut [Vec3], nen: &[Vec3], mat: &[MatCau; 2], w: &TrongNut) {
    for (ben, m) in mat.iter().enumerate() {
        let q = quay_nhin(w, ben);
        for &i in m.tam_giac.iter().flatten() {
            p[i as usize] = m.tam + q * (nen[i as usize] - m.tam);
        }
    }
}

/// Dữ liệu khép kín cho bộ giải.
pub struct Kin<'a> {
    pub nen: &'a NenVung,
    pub mat: &'a [MatCau; 2],
    pub tr: &'a TruongMi,
    pub an: &'a [bool],
    pub dat: &'a DatTruoc,
    /// Da gần mắt (`mi_truoc::da_gan`), dựng một lần.
    pub da: Vec<[u32; 3]>,
}

impl<'a> Kin<'a> {
    pub fn moi(nen: &'a NenVung, mat: &'a [MatCau; 2], tr: &'a TruongMi, an: &'a [bool], dat: &'a DatTruoc) -> Kin<'a> {
        Kin { nen, mat, tr, an, dat, da: da_gan(nen, mat) }
    }

    /// Có xét khe nhắm ở dáng trái `w` không: nhắm kín, không nhìn lên.
    pub fn xet(&self, w: &TrongNut) -> bool {
        w[NutArkit::EyeBlinkLeft.chi_so()] >= KIN && w[NutArkit::EyeLookUpLeft.chi_so()] <= 0.0
    }

    /// Đẩy khép khe nhắm trên dáng `q` (bên trái mang dáng `w`); rỗng nếu đã kín.
    /// `nho`: nhớ đo khe của dáng này từ lần gọi trước (trùng bit với đo lại).
    pub fn day(&self, q: &[Vec3], w: &TrongNut, nho: &mut Option<NhoKhe>) -> Vec<Day> {
        let mut p = q.to_vec();
        xoay_mat(&mut p, &self.nen.dinh, self.mat, w);
        let [l, _] = khep_da(&p, &self.da, self.nen, self.mat, self.tr, self.an, self.dat, nho);
        l.iter().enumerate().filter(|(_, d)| d.length() > 1e-9).map(|(i, d)| (i as u32, d.normalize(), d.length())).collect()
    }
}
