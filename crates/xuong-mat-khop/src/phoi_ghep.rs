//! Ghép toàn mặt cho combo (MAT-6.3): mọi vùng (bảng lái + hình sửa của vùng) + hình sửa phối hợp (hệ thế giới) theo
//! kích hoạt. `dang_vao` GIỮ cách tính tham chiếu `xuong_mat::tron::tron` (đúng bit như trước): bộ sinh 6.3 nhạy với
//! làm tròn — đổi sang `BoTron` (lệch ~5e-7 m) làm combo 0/18 của `phoi_that` đổi số (đo 2026-12-11), nên chưa đổi
//! khi điều phối chưa quyết. `dang_vao_bo_tron` = cùng phép ghép qua bộ trộn MAT-7.1 `xuong_mat::BoTron`.

use crate::kieu::{HinhSua, LoiMat, NutArkit, RaVung, TrongNut, Vec3, VungMat};
use xuong_mat::tron::{kich_hoat, tron};
use xuong_mat::tron_doi::{ap_doi_bien, doi_bien_mac_dinh};
use xuong_mat::{BoTron, HeSua};

/// Mặt đã dựng: vùng + kết quả dựng từng vùng + lưới nghỉ.
pub struct MatGhep<'a> {
    pub vung: &'a [&'a dyn VungMat],
    pub ra: &'a [RaVung],
    pub nen: &'a [Vec3],
}

/// Trọng số núm từ danh sách (núm, giá trị); núm lặp thì cộng.
pub fn trong_so(nut: &[(NutArkit, f32)]) -> TrongNut {
    let mut w = [0.0f32; 52];
    nut.iter().for_each(|(n, k)| w[n.chi_so()] += *k);
    w
}

impl MatGhep<'_> {
    /// `out` = lưới ở trọng số `w` với thêm các hình sửa phối hợp `sua` (bản tham chiếu: `tron` mọi vùng rồi cộng
    /// hình sửa phối hợp; bỏ qua đỉnh hình sửa vượt lưới).
    pub fn dang_vao(&self, w: &TrongNut, sua: &[HinhSua], out: &mut [Vec3]) {
        tron(self.vung, self.ra, w, self.nen, out);
        for s in sua {
            let k = kich_hoat(s, w);
            if k > 0.0 {
                for (&i, d) in s.hinh.chi_so.iter().zip(&s.hinh.delta_khung) {
                    if let Some(o) = out.get_mut(i as usize) {
                        *o += Vec3::from(*d) * k;
                    }
                }
            }
        }
    }

    /// Như `dang_vao` nhưng qua `BoTron` (dựng mỗi lần gọi; đường phát lại thật giữ một `BoTron` qua nhiều khung).
    /// Lệch `dang_vao` cỡ làm tròn f32 (< 1e-6 m). Lỗi đầu vào (xương/đỉnh vượt, delta lệch) → `Err`.
    pub fn dang_vao_bo_tron(&self, w: &TrongNut, sua: &[HinhSua], out: &mut [Vec3]) -> Result<(), LoiMat> {
        let mut bo = BoTron::moi(self.vung, self.ra, self.nen)?;
        bo.them_sua(sua, HeSua::TheGioi)?;
        bo.chay(w, out)
    }

    /// Như `dang_vao`, cấp phát lưới mới (núm THÔ, nghĩa rig phim cũ — không đổi biến).
    pub fn dang(&self, nut: &[(NutArkit, f32)], sua: &[HinhSua]) -> Vec<Vec3> {
        let mut out = vec![Vec3::ZERO; self.nen.len()];
        self.dang_vao(&trong_so(nut), sua, &mut out);
        out
    }

    /// Như `dang` nhưng núm đi qua núm dẫn xuất mặc định của app (`trong_so_doi`) — cùng nghĩa với `BoTron::chay`
    /// (đo / sinh hình phối hợp 6.3). Hình vẫn dựng trong không gian thô: kích hình phối hợp tính trên w đã đổi.
    pub fn dang_doi(&self, nut: &[(NutArkit, f32)], sua: &[HinhSua]) -> Vec<Vec3> {
        let mut out = vec![Vec3::ZERO; self.nen.len()];
        self.dang_vao(&trong_so_doi(nut), sua, &mut out);
        out
    }
}

/// Trọng số núm SAU núm dẫn xuất mặc định của bộ trộn app (`xuong_mat::tron_doi`: mouthClose = Close / jawOpen theo
/// ARKit, kẹp khép hẳn khi Close > jaw) — như `BoTron::chay` áp trước khi trộn.
pub fn trong_so_doi(nut: &[(NutArkit, f32)]) -> TrongNut {
    ap_doi_bien(doi_bien_mac_dinh(), &trong_so(nut))
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::kieu::HinhKhung;
    use crate::phoi_hop::tao_phoi_hop;
    use xuong_mat::gia::dau_gia;
    use xuong_mat::gia_vung::VungGia;
    use xuong_mat::kieu::Muc;

    #[test]
    fn ghep_dau_gia_cong_sua() {
        let v = VungGia { dau: dau_gia() };
        let ra = vec![v.dung(&v.dau.vao(Muc::Phim)).unwrap()];
        let nen = v.dau.nv.dinh.clone();
        let vung: [&dyn VungMat; 1] = [&v];
        let m = MatGhep { vung: &vung, ra: &ra, nen: &nen };
        assert!(m.dang(&[], &[]).iter().zip(&nen).all(|(a, b)| a.distance(*b) < 1e-6));
        let s = tao_phoi_hop(NutArkit::JawOpen, NutArkit::MouthClose, HinhKhung { chi_so: vec![0], delta_khung: vec![[0.0, 0.0, 0.004]] });
        let c = [(NutArkit::JawOpen, 1.0), (NutArkit::MouthClose, 1.0)];
        let (a, b) = (m.dang(&c, &[]), m.dang(&c, std::slice::from_ref(&s)));
        assert!((b[0].z - a[0].z - 0.004).abs() < 1e-6);
        assert!(a[1..].iter().zip(&b[1..]).all(|(x, y)| x == y));
        let mut r = vec![Vec3::ZERO; nen.len()];
        m.dang_vao_bo_tron(&trong_so(&c), std::slice::from_ref(&s), &mut r).unwrap();
        assert!(b.iter().zip(&r).all(|(x, y)| x.distance(*y) < 1e-6), "BoTron khớp cách ghép tham chiếu");
    }
}
