//! Vùng lưỡi: thè lưỡi (MAT-5.8). Lưỡi 5 đốt dọc trục rigify gốc → đầu; chỉ đỉnh lưỡi dời (da, răng, chỗ nối
//! sàn miệng đứng yên); lưỡi mềm: đốt trước dời nhiều, dẹt + hẹp để qua khe răng cửa; cổng theo jawOpen
//! (khép hàm → tự giới hạn `g0`). Thiết kế: `luoi_dich`; lái: `luoi_lai`; nền: `luoi_nen`; mô hình hàm: `luoi_ham`.
//! Chuyển động hàm KHÔNG cộng ở đây (vùng hàm đã dời lưỡi cứng); vùng lưỡi chỉ sinh delta riêng so khung hàm.

use crate::kieu::{LoiMat, NutArkit, RaVung, TrongNut, Trs, VaoVung, Vec3, VungMat, VungTen, XuongMat};
use crate::luoi_dich::thiet_ke;
use crate::luoi_ham::ham_luoi;
use crate::luoi_kieu::{DichLuoi, HamLuoi, ThamSoLuoi, SO_DOT};
use crate::luoi_lai::{lai_luoi, ma_hoa};
use crate::luoi_nen::{trong_so_dot, NenLuoi};
use xuong_mat::kieu::{Da, KhopDinh, KHONG_CHA};

/// Vùng lưỡi: thè lưỡi (MAT-5.8).
pub struct VungLuoi;

const NUT: &[NutArkit] = {
    use NutArkit::*;
    &[TongueOut]
};

/// Dựng vùng lưỡi với mô hình hàm cho trước (điểm nối MAT-5.7). Trả `RaVung` và thiết kế.
pub fn dung_luoi_voi_ham(vao: &VaoVung, ham: &HamLuoi, ts: &ThamSoLuoi) -> Result<(RaVung, DichLuoi), LoiMat> {
    let nen = NenLuoi::moi(vao)?;
    let dich = thiet_ke(vao, &nen, ham, ts)?;
    let dot = nen.tam_dot()?;
    let goc = nen.truc[0];
    let mut xuong = vec![XuongMat { ten: "luoi.goc".into(), cha: KHONG_CHA, dau: KhopDinh::co_dinh(goc), duoi: KhopDinh::co_dinh(goc + Vec3::Z * 0.01) }];
    for (k, (v, c)) in dot.iter().enumerate() {
        let w = vec![1.0 / v.len() as f32; v.len()];
        let dau = KhopDinh { chi_so: v.clone(), trong_so: w, lech: Vec3::ZERO };
        let toi = dot.get(k + 1).map_or(nen.truc[nen.truc.len() - 1], |x| x.1);
        let duoi = KhopDinh { lech: if toi.distance(*c) > 1e-6 { toi - *c } else { Vec3::Z * 0.005 }, ..dau.clone() };
        xuong.push(XuongMat { ten: format!("luoi.{}", k + 1), cha: k as u16, dau, duoi });
    }
    let dau_luoi = nen.dinh[nen.dau_luoi() as usize];
    xuong.push(XuongMat { ten: "MCH-luoi.mo_ham".into(), cha: 0, dau: KhopDinh::co_dinh(dau_luoi), duoi: KhopDinh::co_dinh(dau_luoi + Vec3::Z * 0.005) });
    let mut hang: Vec<Option<[(usize, f32); 2]>> = vec![None; nen.dinh.len()];
    for (j, &i) in nen.luoi.iter().enumerate() {
        hang[i as usize] = Some(trong_so_dot(nen.u[j]));
    }
    let mut da = Da { con_tro: vec![0], ..Default::default() };
    for h in &hang {
        match h {
            Some(c) => c.iter().filter(|x| x.1 > 0.0).for_each(|&(k, w)| { da.xuong.push(k as u32 + 1); da.trong_so.push(w); }),
            None => { da.xuong.push(0); da.trong_so.push(1.0); }
        }
        da.con_tro.push(da.xuong.len() as u32);
    }
    debug_assert_eq!(xuong.len(), SO_DOT + 2);
    Ok((RaVung { xuong, da, bang: ma_hoa(&dich), sua: Vec::new() }, dich))
}

/// Dựng vùng lưỡi, ngắm theo hàm thật (MAT-5.7); không dựng được hàm thật thì theo hàm tạm (MAT-1.2).
pub fn dung_luoi(vao: &VaoVung, ts: &ThamSoLuoi) -> Result<(RaVung, DichLuoi), LoiMat> {
    dung_luoi_voi_ham(vao, &ham_luoi(vao)?, ts)
}

impl VungMat for VungLuoi {
    fn ten(&self) -> VungTen {
        VungTen::Luoi
    }
    fn nut(&self) -> &'static [NutArkit] {
        NUT
    }
    fn dung(&self, vao: &VaoVung) -> Result<RaVung, LoiMat> {
        dung_luoi(vao, &ThamSoLuoi::default()).map(|r| r.0)
    }
    fn lai(&self, ra: &RaVung, w: &TrongNut, tu_the: &mut [Trs]) {
        lai_luoi(&ra.bang, w, tu_the);
    }
    fn theo(&self) -> &'static [(&'static str, &'static str, f32)] {
        &[]
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::luoi_gia::mieng_gia;
    use xuong_mat::kieu::Muc;
    use xuong_mat::tron::tron;

    fn tron_luoi(ra: &RaVung, nen: &[Vec3], to: f32, jo: f32) -> Vec<Vec3> {
        let mut w = [0.0f32; 52];
        w[NutArkit::TongueOut.chi_so()] = to;
        w[NutArkit::JawOpen.chi_so()] = jo;
        let mut out = vec![Vec3::ZERO; nen.len()];
        tron(&[&VungLuoi], std::slice::from_ref(ra), &w, nen, &mut out);
        out.iter().zip(nen).map(|(a, b)| *a - *b).collect()
    }

    #[test]
    fn mieng_gia_the_va_tu_gioi_han() {
        let g = mieng_gia();
        let (ra, dich) = dung_luoi(&g.dau.vao(Muc::Phim), &ThamSoLuoi::default()).unwrap();
        assert_eq!(ra.xuong.len(), 7);
        assert_eq!(ra.da.so_dinh(), g.dau.nv.dinh.len());
        let nen = &g.dau.nv.dinh;
        let la_luoi = |i: usize| g.luoi.contains(&(i as u32));
        let mo = tron_luoi(&ra, nen, 1.0, 0.3);
        let lon_luoi = (0..nen.len()).filter(|&i| la_luoi(i)).map(|i| mo[i].z).fold(0.0f32, f32::max);
        assert!(lon_luoi > 0.02, "thè khi há: {lon_luoi}");
        assert!((0..nen.len()).filter(|&i| !la_luoi(i)).all(|i| mo[i].length() < 1e-6), "ngoài lưỡi không dời");
        let kin = tron_luoi(&ra, nen, 1.0, 0.0);
        let ra_kin = kin.iter().map(|v| v.length()).fold(0.0f32, f32::max);
        assert!(ra_kin <= 0.002 + 1e-6 && dich.g0 > 0.0 && dich.g0 < 1.0, "khép: {ra_kin}, g0 {}", dich.g0);
        // Răng dưới giả bắt đầu ở z = 0,047: khép hàm, lưỡi tự dừng trước răng (biên 0,01 × rộng miệng).
        let mui = g.luoi.iter().map(|&i| nen[i as usize].z + kin[i as usize].z).fold(f32::MIN, f32::max);
        assert!(mui < 0.047 && ra_kin > 1e-4, "đầu lưỡi khép {mui}");
        assert!(tron_luoi(&ra, nen, 0.0, 1.0).iter().all(|v| v.length() < 1e-6));
        assert!(mo.iter().chain(&kin).all(|v| v.is_finite()));
    }

    #[test]
    fn dau_vao_xau_tra_loi() {
        let g = xuong_mat::gia::dau_gia();
        assert!(VungLuoi.dung(&g.vao(Muc::Phim)).is_err(), "đầu không miệng");
        let mut m = mieng_gia();
        m.dau.nv.dinh[m.luoi[0] as usize] = Vec3::NAN;
        assert!(VungLuoi.dung(&m.dau.vao(Muc::Phim)).is_err());
        assert_eq!(VungLuoi.ten(), VungTen::Luoi);
    }
}
