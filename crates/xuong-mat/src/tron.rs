//! Trộn toàn mặt: TrongNut → tư thế xương mặt (qua từng `VungMat`) + hình sửa → lưới.
//! BẢN THAM CHIẾU (chậm, cấp phát mỗi lần gọi): đường phát lại mỗi khung dùng `tron_bo::BoTron` (MAT-7.1), có test
//! khớp với hàm này. LBS quanh đầu xương, hệ thế giới; delta hình sửa của vùng là hệ thế giới (quy ước ở `tron_bo`).

use crate::kieu::{BangLai, HinhSua, RaVung, TrongNut, VungMat};
use xuong_kieu::kieu::{q_thanh_truc_goc, q_tu_truc_goc, Trs, Vec3};

/// Cộng bảng lái vào `tu_the` (ghi đè các xương có trong bảng): dời cộng tuyến tính, xoay cộng log-quat,
/// co giãn 1 + Σ w(s − 1). Xương không có dòng nào giữ nguyên giá trị người gọi đặt.
pub fn lai_theo_bang(bang: &BangLai, w: &TrongNut, tu_the: &mut [Trs]) {
    let n = tu_the.len();
    let (mut t, mut r, mut s, mut co) = (vec![Vec3::ZERO; n], vec![Vec3::ZERO; n], vec![Vec3::ZERO; n], vec![false; n]);
    for (nut, b, trs) in &bang.dong {
        let (b, k) = (*b as usize, w[nut.chi_so()]);
        if b >= n {
            continue;
        }
        co[b] = true;
        t[b] += trs.t * k;
        r[b] += q_thanh_truc_goc(trs.r) * k;
        s[b] += (trs.s - Vec3::ONE) * k;
    }
    for b in (0..n).filter(|&b| co[b]) {
        tu_the[b] = Trs { t: t[b], r: q_tu_truc_goc(r[b]), s: Vec3::ONE + s[b] };
    }
}

/// Kích hoạt hình sửa = Π min(w[núm] / mốc, 1) (mốc ≤ 0 coi như 1).
pub fn kich_hoat(sua: &HinhSua, w: &TrongNut) -> f32 {
    sua.kich.iter().map(|(n, m)| (w[n.chi_so()] / if *m > 0.0 { *m } else { 1.0 }).clamp(0.0, 1.0)).product()
}

/// Đỉnh `p` dời theo xương có đầu `dau` và tư thế lệch `tt`: dau + r·(s ⊙ (p − dau)) + t.
fn dich_diem(p: Vec3, dau: Vec3, tt: &Trs) -> Vec3 {
    dau + tt.r * (tt.s * (p - dau)) + tt.t
}

/// `out = nen + Σ_vùng (LBS lệch quanh đầu xương) + Σ hình sửa`. `out.len() == nen.len()`;
/// `ra[k]` là kết quả `vung[k].dung`.
pub fn tron(vung: &[&dyn VungMat], ra: &[RaVung], w: &TrongNut, nen: &[Vec3], out: &mut [Vec3]) {
    out.copy_from_slice(nen);
    for (v, r) in vung.iter().zip(ra) {
        let mut tt = vec![Trs::DON_VI; r.xuong.len()];
        v.lai(r, w, &mut tt);
        let dau: Vec<Vec3> = r.xuong.iter().map(|x| x.dau.vi_tri(nen)).collect();
        for i in 0..r.da.so_dinh().min(nen.len()) {
            let (xs, ws) = r.da.hang(i);
            let p = nen[i];
            let d: Vec3 = xs.iter().zip(ws).map(|(&b, &k)| (dich_diem(p, dau[b as usize], &tt[b as usize]) - p) * k).sum();
            out[i] += d;
        }
        for s in &r.sua {
            let k = kich_hoat(s, w);
            if k > 0.0 {
                for (&ci, dk) in s.hinh.chi_so.iter().zip(&s.hinh.delta_khung) {
                    out[ci as usize] += Vec3::from(*dk) * k;
                }
            }
        }
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::gia::dau_gia;
    use crate::gia_vung::VungGia;
    use crate::kieu::{Muc, NutArkit};

    #[test]
    fn tron_dau_gia_huu_han() {
        let v = VungGia { dau: dau_gia() };
        let ra = vec![v.dung(&v.dau.vao(Muc::Phim)).unwrap()];
        let nen = v.dau.nv.dinh.clone();
        let mut out = vec![Vec3::ZERO; nen.len()];
        let mut w = [0.0; 52];
        tron(&[&v], &ra, &w, &nen, &mut out);
        assert!(out.iter().zip(&nen).all(|(a, b)| a.distance(*b) < 1e-6), "w = 0 phải giữ nguyên");
        w[NutArkit::JawOpen.chi_so()] = 1.0;
        w[NutArkit::MouthSmileLeft.chi_so()] = 0.5;
        tron(&[&v], &ra, &w, &nen, &mut out);
        assert!(out.iter().all(|p| p.is_finite()));
        let lon = out.iter().zip(&nen).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max);
        assert!(lon > 0.005 && lon < 0.1, "dời lớn nhất {lon}");
    }

    #[test]
    fn kich_hoat_tich() {
        let s = HinhSua { ten: "x".into(), kich: vec![(NutArkit::JawOpen, 1.0), (NutArkit::MouthClose, 0.5)], hinh: Default::default() };
        let mut w = [0.0; 52];
        w[NutArkit::JawOpen.chi_so()] = 0.5;
        w[NutArkit::MouthClose.chi_so()] = 1.0;
        assert!((kich_hoat(&s, &w) - 0.5).abs() < 1e-6);
    }
}
