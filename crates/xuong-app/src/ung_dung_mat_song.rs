//! Mắt sống (G4): chớp mắt tự động + mắt nhìn theo máy quay. Trạng thái app (không vào `DuAn`/hoàn tác/tự lưu):
//! `buoc_mat_song` tính trọng số mỗi khung; đổi đủ lớn (> `NGUONG`) → `do_thi.danh_dau_tang(Mat)` (chỉ Mat → GanDa →
//! Ve bẩn; thân/áo/tóc không tính lại). `phu_mat_song` ghi đè khoá đó vào BẢN dự án gửi thợ.
//! Nhìn theo: điểm nhìn = vị trí máy quay; mắt = xương LeftEye/RightEye (thiếu → Head) theo ma trận da khung Dong;
//! hướng nghỉ của mắt coi là +z (quay theo `ma_tran_da`). Chưa liếc nhỏ (`liec_ts`) / giới hạn riêng (`MatDau`).
use crate::kieu::{DuAn, TangId};
use crate::ung_dung::UngDungXuong;
use std::time::Instant;
use xuong_kieu::kieu::{Quat, TenVrm, Vec3};
use xuong_mat_song::chop::chop;
use xuong_mat_song::kieu::{NutArkit, Trs};
use xuong_mat_song::nhin_theo::{nhin_theo, NUT_NHIN};

/// Đổi tối thiểu so với lần gửi gần nhất mới đánh dấu Mat bẩn (chớp đổi ~10 khung/lần chớp, nhìn theo khi quay máy);
/// riêng khoá về ĐÚNG 0 khi giá trị đã gửi ≠ 0 thì luôn gửi (không để mí kẹt ở trọng số dư ≤ `NGUONG`).
const NGUONG: f32 = 0.01;
const SEED: u64 = 0x4D41_545F_534F_4E47;

/// Cờ bật/tắt (`LenhXem::ChopMat` / `NhinTheo`). Mặc định tắt cả hai (test cũ không bị Mat bẩn định kỳ);
/// app thật bật `chop` ở `dung_app_tai`.
#[derive(Clone, Debug, Default)]
pub struct MatSong {
    pub chop: bool,
    pub nhin: bool,
    /// Mốc giờ (khung đầu tiên bật).
    bat_dau: Option<Instant>,
    /// Trọng số đã gửi gần nhất (10 khoá của `trong_so`).
    da_gui: Option<[(&'static str, f32); 10]>,
}

impl MatSong {
    /// Trọng số chớp ĐÃ GỬI (eyeBlinkLeft / Right) khác 0 = mí đang nhắm dở (Chia nhỏ hoãn lập bảng, X-7).
    pub(crate) fn dang_chop(&self) -> bool {
        self.da_gui.is_some_and(|w| w[0].1 != 0.0 || w[1].1 != 0.0)
    }
}

/// 10 trọng số tại giờ `t`: eyeBlinkLeft/Right (khi `chop`) + 8 eyeLook* (khi có `nhin` = (điểm nhìn, mắt trái, mắt phải)).
/// Phần tắt = 0.
pub fn trong_so(t: f32, chop_mat: bool, nhin: Option<(Vec3, Trs, Trs)>) -> [(&'static str, f32); 10] {
    let mut ra = [("", 0.0); 10];
    let mut w = [0.0f32; 52];
    if chop_mat {
        chop(t, SEED, &mut w);
    }
    for (k, n) in [NutArkit::EyeBlinkLeft, NutArkit::EyeBlinkRight].into_iter().enumerate() {
        ra[k] = (n.ten(), w[n.chi_so()]);
    }
    let nh = nhin.map(|(d, l, r)| nhin_theo(d, &l, &r)).unwrap_or_default();
    for (k, n) in NUT_NHIN.iter().flatten().enumerate() {
        ra[2 + k] = (n.ten(), nh[k]);
    }
    ra
}

/// Có cần gửi `moi` không so với `da_gui`: lệch > `NGUONG`, hoặc một khoá về đúng 0 trong khi đã gửi ≠ 0.
pub fn can_gui(moi: &[(&'static str, f32); 10], da_gui: &[(&'static str, f32); 10]) -> bool {
    moi.iter().zip(da_gui.iter()).any(|(a, b)| (a.1 - b.1).abs() > NGUONG || (a.1 == 0.0 && b.1 != 0.0))
}

impl UngDungXuong {
    /// Mắt trái, mắt phải (thế giới, tư thế hiện tại) từ kết quả tầng Xuong + Dong; `None` = chưa có.
    fn hai_mat(&self) -> Option<(Trs, Trs)> {
        let nv = self.kho.get(&TangId::Xuong)?.du_lieu.nhan_vat.as_ref()?;
        let mtd = self.kho.get(&TangId::Dong)?.du_lieu.ma_tran_da.as_ref()?;
        let dau = nv.khung.vrm_xuong(TenVrm::Head)?;
        let mat = |v| {
            let b = nv.khung.vrm_xuong(v).unwrap_or(dau);
            let m = *mtd.get(b)?;
            let r = Quat::from_mat4(&m).normalize();
            Some(Trs { t: m.transform_point3(nv.khung.dau(b)), r, s: Vec3::ONE })
        };
        Some((mat(TenVrm::LeftEye)?, mat(TenVrm::RightEye)?))
    }

    /// Một bước mắt sống theo đồng hồ app `bay_gio` (gọi trong `khung` sau `buoc_phat`).
    pub fn buoc_mat_song(&mut self, bay_gio: Instant) {
        self.xem.de_dung.chop_mat = self.mat_song.chop;
        self.xem.de_dung.nhin_theo = self.mat_song.nhin;
        let nhin = if self.mat_song.nhin {
            let may = self.keo_gizmo.nhin.as_ref().map_or_else(|| self.nhin_du_phong().0, |(m, _)| m.clone());
            self.hai_mat().map(|(l, r)| (may.mat(), l, r))
        } else {
            None
        };
        let ms = &mut self.mat_song;
        let t = bay_gio.saturating_duration_since(*ms.bat_dau.get_or_insert(bay_gio)).as_secs_f32();
        let moi = trong_so(t, ms.chop, nhin);
        let cu = ms.da_gui.get_or_insert([("", 0.0); 10]);
        if can_gui(&moi, cu) {
            *cu = moi;
            crate::nhat_ky_app::ly_do_lap(|| "mắt sống (chớp / nhìn)".into());
            self.do_thi.danh_dau_tang(TangId::Mat);
        }
    }

    /// Ghi đè khoá mắt sống vào `d` (bản gửi thợ; không đụng `self.du_an`). Chớp lấy max với giá trị người dùng
    /// đặt (biểu cảm nhắm mắt vẫn nhắm); eyeLook* ghi đè khi bật nhìn theo.
    pub fn phu_mat_song(&self, d: &mut DuAn) {
        let Some(w) = self.mat_song.da_gui else { return };
        for (k, (ten, v)) in w.iter().enumerate() {
            let hien = d.mat.get(*ten).copied().unwrap_or(0.0);
            if k < 2 && self.mat_song.chop {
                d.mat.insert((*ten).to_string(), hien.max(*v));
            } else if k >= 2 && self.mat_song.nhin {
                d.mat.insert((*ten).to_string(), *v);
            }
        }
    }
}
