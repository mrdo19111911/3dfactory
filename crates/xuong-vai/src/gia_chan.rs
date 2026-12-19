//! Dữ liệu GIẢ cho VAI-3.4: thân trụ của `gia::than_tru` + hai chân (đùi, cẳng) là trụ kín gắn da cứng vào
//! xương LeftUpperLeg/RightUpperLeg/LeftLowerLeg/RightLowerLeg; và 6 tư thế thử mang tên bộ tư thế của DONG
//! (A, T, giơ tay 160°, squat, ngồi, cúi 40° + quay đầu 70°). Thân giả KHÔNG có tay → A/T/giơ tay chỉ khác
//! nhau ở tay (vắng) nên phần chân giống tư thế nghỉ; squat/ngồi gập đùi + cẳng; cúi gập ngực + xoay đầu.

use crate::gia::{than_tru, ThanGia};
use crate::kieu::{BoKhung, Da, Vec3, Xuong};
use xuong_kieu::kieu::{khung_tu_dau_duoi, nghi_cuc_bo, LopXuong, Mat4, Quat, TenVrm, TuThe};
use xuong_va_cham::gia::luoi_tron_xoay;

/// Khớp hông của đùi trái (+x); phải đối xứng. Dài đùi, dài cẳng, bán kính chân (mét).
pub const KHOP_DUI: Vec3 = Vec3::new(0.085, 0.83, 0.0);
pub const DAI_DUI: f32 = 0.40;
pub const DAI_CANG: f32 = 0.40;
pub const R_CHAN: f32 = 0.07;

/// Thân có chân: 7 xương (Hips, Chest, Head, LeftUpperLeg, RightUpperLeg, LeftLowerLeg, RightLowerLeg).
pub fn than_co_chan() -> ThanGia {
    let mut t = than_tru();
    let mut xs: Vec<Xuong> = t.khung.xuong.clone();
    let mut vrm = t.khung.ten_vrm.clone();
    let mau: [(&str, TenVrm, f32, f32, usize); 4] = [
        ("dui_trai", TenVrm::LeftUpperLeg, 1.0, 0.0, 0),
        ("dui_phai", TenVrm::RightUpperLeg, -1.0, 0.0, 0),
        ("cang_trai", TenVrm::LeftLowerLeg, 1.0, DAI_DUI, 3),
        ("cang_phai", TenVrm::RightLowerLeg, -1.0, DAI_DUI, 4),
    ];
    for (ten, v, dau_x, ha, cha) in mau {
        let dau = Vec3::new(dau_x * KHOP_DUI.x, KHOP_DUI.y - ha, 0.0);
        let dai = if ha > 0.0 { DAI_CANG } else { DAI_DUI };
        let nghi = khung_tu_dau_duoi(dau, dau - Vec3::Y * dai, Vec3::Z).expect("xương chân giả");
        vrm.push((v, xs.len()));
        xs.push(Xuong { ten: ten.into(), cha: Some(cha), nghi, dai, lop: LopXuong::Chinh });
    }
    t.khung = BoKhung::moi(xs, vrm).expect("khung chân giả hợp lệ");
    for b in 3..7u32 {
        let x = &t.khung.xuong[b as usize];
        let (dau, dai) = (x.nghi.w_axis.truncate(), x.dai);
        let vong: Vec<(f32, f32)> = (0..9).map(|i| (-dai * i as f32 / 8.0, R_CHAN)).rev().collect();
        let (d, tg) = luoi_tron_xoay(dau, &vong, 24, -dai, 0.0);
        noi_luoi(&mut t, &d, &tg, b);
    }
    t
}

/// Nối lưới (d, tg) vào thân, da cứng vào xương `b`.
fn noi_luoi(t: &mut ThanGia, d: &[Vec3], tg: &[[u32; 3]], b: u32) {
    let o = t.dinh.len() as u32;
    t.dinh.extend_from_slice(d);
    t.tam.extend(tg.iter().map(|x| x.map(|i| i + o)));
    let da: &mut Da = &mut t.da;
    for _ in d {
        da.xuong.push(b);
        da.trong_so.push(1.0);
        da.con_tro.push(da.xuong.len() as u32);
    }
}

/// Tên 6 tư thế thử (thứ tự cố định).
pub const TEN_TU_THE: [&str; 6] = ["A", "T", "gio_tay_160", "squat", "ngoi", "cui_40_quay_dau_70"];

/// Tư thế thử thứ `i` của khung `than_co_chan()`: góc gập đùi về trước (rad, quanh x), gập cẳng về sau,
/// gập ngực, quay đầu. Xoay áp vào hệ thế giới của xương lúc nghỉ (cha nghỉ không xoay).
pub fn tu_the_thu(k: &BoKhung, i: usize) -> TuThe {
    let r = f32::to_radians;
    let (dui, cang, nguc, dau) = match i {
        3 => (r(100.0), r(120.0), 0.0, 0.0),
        4 => (r(90.0), r(90.0), 0.0, 0.0),
        5 => (0.0, 0.0, r(40.0), r(70.0)),
        _ => (0.0, 0.0, 0.0, 0.0),
    };
    let mut cb = nghi_cuc_bo(k);
    // Đùi gập về trước (+z): xoay quanh x âm. Cẳng gập về sau so với đùi.
    for (b, q) in [(3, Quat::from_rotation_x(-dui)), (4, Quat::from_rotation_x(-dui))] {
        cb[b].r = q * cb[b].r;
    }
    for b in [5usize, 6] {
        // Cục bộ trong hệ đùi: trục x của xương đùi = −x thế giới (Y xuống, Z phụ = +z) → góc âm.
        cb[b].r = Quat::from_rotation_x(-cang) * cb[b].r;
    }
    cb[1].r = Quat::from_rotation_x(nguc) * cb[1].r;
    cb[2].r = Quat::from_rotation_y(dau) * cb[2].r;
    TuThe { cuc_bo: cb, hinh: Vec::new() }
}

/// Nội suy cầu từ tư thế nghỉ tới `dich` theo tỉ lệ `a` ∈ [0, 1] (chỉ xoay; dời giữ nghỉ).
pub fn noi_suy_tu_the(k: &BoKhung, dich: &TuThe, a: f32) -> TuThe {
    let mut cb = nghi_cuc_bo(k);
    cb.iter_mut().zip(&dich.cuc_bo).for_each(|(n, d)| n.r = n.r.slerp(d.r, a));
    TuThe { cuc_bo: cb, hinh: Vec::new() }
}

/// Ma trận xương → thế giới của tư thế `tt`.
pub fn ma_tran(k: &BoKhung, tt: &TuThe) -> Vec<Mat4> {
    let mut mt = Vec::new();
    xuong_kieu::kieu::the_gioi(k, tt, &mut mt);
    mt
}
