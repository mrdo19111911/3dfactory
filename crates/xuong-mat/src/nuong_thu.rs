//! Test nướng MAT-7.2 trên đầu giả (`gia_vung::VungGia`: hàm xương 1 do jawOpen, khoé 10/11 do Smile).

use super::*;
use crate::gia::dau_gia;
use crate::gia_vung::VungGia;
use crate::kieu::{Muc, RaVung, VungMat, VungTen, TEN_ARKIT};
use xuong_kieu::kieu::Quat;

fn lech(a: &[Vec3], b: &[Vec3]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x.distance(*y)).fold(0.0, f32::max)
}

/// Rig game ở w = 1 từng núm trùng rig phim; trả lệch max (m).
fn so_phim(bo: &mut BoTron, g: &MatGame, nen: &[Vec3]) -> f32 {
    let (mut a, mut b) = (vec![Vec3::ZERO; nen.len()], vec![Vec3::ZERO; nen.len()]);
    let mut lon = 0.0f32;
    for nut in NutArkit::tat_ca() {
        let mut w = mot_nut(nut.chi_so());
        if let Some(c) = nut_nen(nut) {
            w[c.chi_so()] = 1.0;
        }
        bo.chay(&w, &mut a).unwrap();
        chay_game(g, nen, &w, &mut b).unwrap();
        lon = lon.max(lech(&a, &b));
    }
    lon
}

#[test]
fn nuong_dau_gia() {
    let v = VungGia { dau: dau_gia() };
    let ra = vec![v.dung(&v.dau.vao(Muc::Game)).unwrap()];
    let vung: [&dyn VungMat; 1] = [&v];
    let nen = v.dau.nv.dinh.clone();
    let mut bo = BoTron::moi(&vung, &ra, &nen).unwrap();
    let g = nuong(&mut bo).unwrap();
    assert_eq!(g.hinh.iter().map(|h| h.ten.as_str()).collect::<Vec<_>>(), TEN_ARKIT.to_vec());
    assert_eq!(g.xuong.len(), 1, "chỉ xương hàm giả là xương thật");
    assert_eq!(g.xuong[0].ten, ra[0].xuong[1].ten);
    assert_eq!(g.xuong[0].cha, KHONG_CHA);
    assert_eq!(g.bang.dong.len(), 1);
    assert_eq!(g.bang.dong[0].0, NutArkit::JawOpen);
    assert!(g.hinh[NutArkit::JawOpen.chi_so()].chi_so.is_empty(), "hàm giả thuần xương: phần dư rỗng");
    assert!(!g.hinh[NutArkit::MouthSmileLeft.chi_so()].chi_so.is_empty());
    assert!(g.hinh[NutArkit::EyeBlinkLeft.chi_so()].chi_so.is_empty());
    let lon = so_phim(&mut bo, &g, &nen);
    assert!(lon < 1e-6, "game vs phim ở w = 1: {lon} m");
}

/// Vùng giả có xương hàm bị cả jawOpen lẫn mouthClose lái, và một xương chỉ eyeLookUpLeft lái.
struct VungTron(VungGia);

impl VungMat for VungTron {
    fn ten(&self) -> VungTen {
        VungTen::Ham
    }
    fn nut(&self) -> &'static [NutArkit] {
        &[NutArkit::JawOpen, NutArkit::MouthClose, NutArkit::EyeLookUpLeft]
    }
    fn dung(&self, vao: &crate::kieu::VaoVung) -> Result<RaVung, LoiMat> {
        let mut r = self.0.dung(vao)?;
        let q = Trs { r: Quat::from_rotation_x(-0.1), ..Trs::DON_VI };
        r.bang.dong.push((NutArkit::MouthClose, 1, q));
        r.bang.dong.push((NutArkit::EyeLookUpLeft, 2, Trs { r: Quat::from_rotation_y(0.2), ..Trs::DON_VI }));
        Ok(r)
    }
    fn lai(&self, ra: &RaVung, w: &TrongNut, tu_the: &mut [Trs]) {
        crate::tron::lai_theo_bang(&ra.bang, w, tu_the);
    }
    fn theo(&self) -> &'static [(&'static str, &'static str, f32)] {
        &[]
    }
}

#[test]
fn xuong_lai_chung_khong_giu() {
    let v = VungTron(VungGia { dau: dau_gia() });
    let ra = vec![v.dung(&v.0.dau.vao(Muc::Game)).unwrap()];
    let vung: [&dyn VungMat; 1] = [&v];
    let nen = v.0.dau.nv.dinh.clone();
    let mut bo = BoTron::moi(&vung, &ra, &nen).unwrap();
    let g = nuong(&mut bo).unwrap();
    let ten: Vec<&str> = g.xuong.iter().map(|x| x.ten.as_str()).collect();
    assert_eq!(ten, vec![ra[0].xuong[2].ten.as_str()], "hàm bị mouthClose lái chung → nướng thành nút gạt");
    assert!(!g.hinh[NutArkit::JawOpen.chi_so()].chi_so.is_empty(), "jawOpen không có xương thật → nút gạt đủ");
    assert!(!g.hinh[NutArkit::MouthClose.chi_so()].chi_so.is_empty(), "mouthClose nướng trên dáng jawOpen = 1");
    assert!(so_phim(&mut bo, &g, &nen) < 1e-6);
    let mut out = vec![Vec3::ZERO; nen.len()];
    assert!(chay_game(&g, &nen[1..], &[0.0; 52], &mut out).is_err(), "lệch độ dài phải báo lỗi");
}

#[test]
fn hop_dong_chay_game() {
    let v = VungGia { dau: dau_gia() };
    let ra = vec![v.dung(&v.dau.vao(Muc::Game)).unwrap()];
    let vung: [&dyn VungMat; 1] = [&v];
    let nen = v.dau.nv.dinh.clone();
    let mut bo = BoTron::moi(&vung, &ra, &nen).unwrap();
    let mut g = nuong(&mut bo).unwrap();
    let (mut a, mut b) = (vec![Vec3::ZERO; nen.len()], vec![Vec3::ZERO; nen.len()]);
    for x in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert!(chay_game(&g, &nen, &mot_nut(3).map(|k| if k > 0.0 { x } else { k }), &mut a).is_err(), "w = {x}");
    }
    let i = NutArkit::MouthSmileLeft.chi_so();
    let mut w = mot_nut(i);
    w[i] = 1.7;
    chay_game(&g, &nen, &w, &mut a).unwrap();
    chay_game(&g, &nen, &mot_nut(i), &mut b).unwrap();
    assert_eq!(a, b, "w > 1 kẹp về 1");
    w[i] = -0.4;
    chay_game(&g, &nen, &w, &mut a).unwrap();
    assert_eq!(a, nen, "w < 0 kẹp về 0");
    let mut nen_nan = nen.clone();
    nen_nan[0].x = f32::NAN;
    assert!(chay_game(&g, &nen_nan, &mot_nut(i), &mut a).is_err(), "đỉnh nghỉ NaN");
    g.hinh[i].delta[0].y = f32::NAN;
    assert!(chay_game(&g, &nen, &mot_nut(i), &mut a).is_err(), "delta NaN");
    g.hinh[i].delta[0].y = 0.0;
    g.hinh[i].chi_so[0] = nen.len() as u32;
    assert!(chay_game(&g, &nen, &mot_nut(i), &mut a).is_err(), "chỉ số đỉnh vượt");
}

#[test]
fn khop_dinh_cheo() {
    // R_k = j_k·S thật → đúng S; R_k = j_k² (cung) → Σ j³ / Σ j² (= 5/6: cũng là minimax của 4 mức chéo).
    let s = Vec3::new(0.1, -2.0, 0.3);
    let r: Vec<Vec3> = MUC_CLOSE_CHEO.iter().map(|m| s * m.0).collect();
    assert!(khop_dinh(&r, &MUC_CLOSE_CHEO).distance(s) < 1e-5);
    let r: Vec<Vec3> = MUC_CLOSE_CHEO.iter().map(|m| Vec3::Y * m.0 * m.0).collect();
    assert!((khop_dinh(&r, &MUC_CLOSE_CHEO).y - 5.0 / 6.0).abs() < 1e-5);
    assert_eq!(khop_dinh(&r[3..], &MUC_CLOSE_CU), Vec3::Y);
}
