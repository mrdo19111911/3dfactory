//! Test `de_chan` trên lưới tổng hợp: hai bàn chân = hộp gót (rộng 6 cm) + hộp mũi (rộng 9 cm), biết trước từng
//! góc; thử xoay quanh trục dọc, thiếu xương, thiếu ngón chân, dữ liệu da hỏng.

use super::*;
use glam::{Mat4, Quat};
use xuong_kieu::kieu::{BoKhung, Da, LopXuong, Xuong};
use xuong_kieu::toan::khung_tu_dau_duoi;

const NUA_GOT: f32 = 0.03;
const NUA_MUI: f32 = 0.045;

fn xuong(ten: &str, cha: Option<usize>, dau: Vec3, duoi: Vec3) -> Xuong {
    let nghi = khung_tu_dau_duoi(dau, duoi, Vec3::Z).unwrap_or(Mat4::IDENTITY);
    Xuong { ten: ten.into(), cha, nghi, dai: dau.distance(duoi), lop: LopXuong::Chinh }
}

/// Xoay quanh trục đứng qua `goc` (cùng phép với bàn chân).
fn xoay(p: Vec3, goc: Vec3, a: f32) -> Vec3 {
    Quat::from_rotation_y(a) * (p - goc) + goc
}

/// Một bàn chân tại x = `cx`, xoay `a`: trả (8 đỉnh gót + 8 đỉnh mũi) theo thứ tự hộp gót rồi hộp mũi.
fn hop(cx: f32, a: f32) -> Vec<Vec3> {
    let goc = Vec3::new(cx, 0.08, 0.0);
    let mut v = Vec::new();
    for (nua, z0, z1) in [(NUA_GOT, -0.05, -0.01), (NUA_MUI, 0.18, 0.26)] {
        for x in [cx - nua, cx + nua] {
            for z in [z0, z1] {
                for y in [0.0, 0.08] {
                    v.push(xoay(Vec3::new(x, y, z), goc, a));
                }
            }
        }
    }
    v
}

/// Nhân vật giả: bone 0 hips, 1 L foot, 2 L toes, 3 R foot, 4 R toes. Có thêm 2 đỉnh nhiễu dưới sàn.
fn nhan_vat(a: f32, co_toes: bool) -> NhanVat {
    let (cx, goc_t, goc_p) = (0.1, Vec3::new(0.1, 0.08, 0.0), Vec3::new(-0.1, 0.08, 0.0));
    let mut dinh = hop(cx, a);
    dinh.extend(hop(-cx, -a));
    let mut xs = vec![0u32; 0];
    let mut con_tro = vec![0u32];
    let mut ws = vec![];
    for (i, _) in dinh.iter().enumerate() {
        let (ben, trong) = (i / 16, i % 16);
        let b = 1 + 2 * ben as u32 + if trong >= 8 && co_toes { 1 } else { 0 };
        xs.push(b);
        ws.push(1.0);
        con_tro.push(xs.len() as u32);
    }
    // Nhiễu: đỉnh trội hips thấp hơn sàn; đỉnh chia 0,4 foot / 0,6 hips cũng thuộc hips.
    dinh.push(Vec3::new(0.1, -1.0, 0.0));
    xs.push(0);
    ws.push(1.0);
    con_tro.push(xs.len() as u32);
    dinh.push(Vec3::new(0.2, -0.5, 0.0));
    xs.extend([0, 1]);
    ws.extend([0.6, 0.4]);
    con_tro.push(xs.len() as u32);
    let r = |p: Vec3, g: Vec3| xoay(p, g, a);
    let rp = |p: Vec3, g: Vec3| xoay(p, g, -a);
    let t = |c: f32, f: &dyn Fn(Vec3, Vec3) -> Vec3, g: Vec3| (f(Vec3::new(c, 0.08, 0.0), g), f(Vec3::new(c, 0.02, 0.17), g), f(Vec3::new(c, 0.0, 0.26), g));
    let (ft, tt, ut) = t(cx, &r, goc_t);
    let (fp, tp, up) = t(-cx, &rp, goc_p);
    let mut x = vec![xuong("hips", None, Vec3::new(0.0, 0.9, 0.0), Vec3::new(0.0, 1.0, 0.0)), xuong("lf", Some(0), ft, tt)];
    x.push(xuong("lt", Some(1), tt, ut));
    x.push(xuong("rf", Some(0), fp, tp));
    x.push(xuong("rt", Some(3), tp, up));
    let mut vrm = vec![(TenVrm::Hips, 0), (TenVrm::LeftFoot, 1), (TenVrm::RightFoot, 3)];
    if co_toes {
        vrm.extend([(TenVrm::LeftToes, 2), (TenVrm::RightToes, 4)]);
    }
    NhanVat { dinh, khung: BoKhung::moi(x, vrm).unwrap(), da: Some(Da { con_tro, xuong: xs, trong_so: ws }), ..Default::default() }
}

fn gan(a: Vec3, b: Vec3) -> bool {
    a.distance(b) < 1e-6
}

fn the_gioi(nv: &NhanVat, bone: usize, p: Vec3) -> Vec3 {
    nv.khung.xuong[bone].nghi.transform_point3(p)
}

fn kiem(nv: &NhanVat, de: &DeBanChan, bone: usize, cx: f32, a: f32) {
    let goc = Vec3::new(cx, 0.08, 0.0);
    let w = |p: Vec3| the_gioi(nv, bone, p);
    // Trong = phía x = 0 (hộp chưa xoay: x' = cx ∓ nua, trong = −sign(cx)).
    let d = -cx.signum();
    let mong = |nua: f32, z: f32, trong: bool| xoay(Vec3::new(cx + if trong { d * nua } else { -d * nua }, 0.0, z), goc, a);
    assert!(gan(w(de.got_trong), mong(NUA_GOT, -0.01, true)) || gan(w(de.got_trong), mong(NUA_GOT, -0.05, true)), "gót trong {:?}", w(de.got_trong));
    // Độ rộng và chiều ngang: |trong − ngoài| = 2·nửa rộng, trong gần x = 0 hơn ngoài.
    assert!((de.nua_ngang_got() - NUA_GOT).abs() < 1e-3, "{}", de.nua_ngang_got());
    assert!((de.nua_ngang_mui() - NUA_MUI).abs() < 1e-3, "{}", de.nua_ngang_mui());
    let ngang = |p: Vec3| (w(p) - goc).dot(Quat::from_rotation_y(a) * Vec3::X * d);
    assert!(ngang(de.got_trong) > 0.0 && ngang(de.got_ngoai) < 0.0 && ngang(de.mui_trong) > 0.0 && ngang(de.mui_ngoai) < 0.0);
    assert!((ngang(de.mui_trong) - NUA_MUI).abs() < 1e-6 && (ngang(de.got_ngoai) + NUA_GOT).abs() < 1e-6);
    for p in [de.got_trong, de.got_ngoai, de.mui_trong, de.mui_ngoai] {
        assert!(w(p).y.abs() < 1e-6, "độ cao đế {}", w(p).y);
    }
    // Gót ở sau (u < 0), mũi ở trước.
    let u = Quat::from_rotation_y(a) * Vec3::Z;
    assert!((w(de.got_trong) - goc).dot(u) < 0.0 && (w(de.mui_trong) - goc).dot(u) > 0.17);
}

#[test]
fn hop_biet_truoc_ke_ca_xoay() {
    for a in [0.0f32, 0.4, -0.7] {
        let nv = nhan_vat(a, true);
        let de = de_tu_nhan_vat(&nv).unwrap();
        kiem(&nv, &de.trai.unwrap(), 1, 0.1, a);
        kiem(&nv, &de.phai.unwrap(), 3, -0.1, -a);
    }
}

#[test]
fn thieu_ngon_chan_dung_ti_le() {
    let nv = nhan_vat(0.3, false);
    let de = de_tu_nhan_vat(&nv).unwrap();
    kiem(&nv, &de.trai.unwrap(), 1, 0.1, 0.3);
}

#[test]
fn foot_trung_toe_theo_phuong_ngang_la_none() {
    let mut nv = nhan_vat(0.0, true);
    // Toes trái ngay dưới đầu foot trái: hình chiếu lên sàn trùng nhau.
    let foot = nv.khung.xuong[1].nghi.w_axis;
    nv.khung.xuong[2].nghi.w_axis = glam::Vec4::new(foot.x, foot.y - 0.05, foot.z, 1.0);
    let de = de_tu_nhan_vat(&nv).unwrap();
    assert!(de.trai.is_none() && de.phai.is_some());
}

#[test]
fn thieu_xuong_la_none() {
    let mut nv = nhan_vat(0.0, true);
    nv.khung.ten_vrm.retain(|(t, _)| !matches!(t, TenVrm::RightFoot | TenVrm::RightToes));
    let de = de_tu_nhan_vat(&nv).unwrap();
    assert!(de.trai.is_some() && de.phai.is_none());
    nv.da = None;
    assert_eq!(de_tu_nhan_vat(&nv).unwrap(), DeHaiChan::default());
    let mut rong = nhan_vat(0.0, true);
    rong.khung.ten_vrm.clear();
    assert_eq!(de_tu_nhan_vat(&rong).unwrap(), DeHaiChan::default());
}

#[test]
fn chi_so_hong_la_loi() {
    let hong = |f: &dyn Fn(&mut Da)| {
        let mut nv = nhan_vat(0.0, true);
        f(nv.da.as_mut().unwrap());
        de_tu_nhan_vat(&nv)
    };
    assert!(matches!(hong(&|d| d.xuong[0] = 99), Err(LoiNguon::KhongHoTro(_))));
    assert!(matches!(hong(&|d| { d.con_tro.pop(); }), Err(LoiNguon::SaiCo { .. })));
    assert!(matches!(hong(&|d| d.con_tro[3] = 0), Err(LoiNguon::KhongHoTro(_))));
    assert!(matches!(hong(&|d| { d.trong_so.pop(); }), Err(LoiNguon::SaiCo { .. })));
    assert!(matches!(hong(&|d| *d.con_tro.last_mut().unwrap() = 9999), Err(LoiNguon::KhongHoTro(_))));
}
