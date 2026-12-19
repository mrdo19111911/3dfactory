//! Ghép doc + hoat + da + bang thành một `UngDung`: nạp file, tự nạp lại khi file đổi, tính tư thế và da mỗi khung hình.

use crate::bang::{self, ThongTin, TrangThai};
use crate::da::{self, BoDem};
use crate::kieu::*;
use crate::{gia, hoat};
use glam::{Mat4, Vec3};
use std::path::PathBuf;
use std::time::{Instant, SystemTime};

/// Phần nạp file và dò bản mới.
#[path = "ung_dung_nap.rs"]
mod nap;

/// Cứ ngần này giây xem file có bản mới không.
const CHU_KY_DO: f32 = 0.5;

/// (giờ sửa, cỡ) của một file — đổi tức là có bản mới.
type DauTep = (SystemTime, u64);

pub struct XemNhanVat {
    tep: Option<PathBuf>,
    /// Dấu của bản đang hiện.
    dau: Option<DauTep>,
    /// Dấu của bản vừa đọc lỗi và số lượt dò đã bỏ qua nó.
    dau_loi: Option<(DauTep, u32)>,
    cho_do: f32,
    nv: NhanVat,
    tt: TrangThai,
    tu_the: TuThe,
    /// Tư thế của lần gắn da gần nhất; `can_gan` = phải gắn lại dù tư thế giống (vừa nạp nhân vật).
    tu_the_cu: TuThe,
    can_gan: bool,
    bo_dem: BoDem,
    the_gioi: Vec<Mat4>,
    luoi: LuoiRa,
    doan: Vec<Doan>,
    the_he: u64,
    so_lan_nap: u32,
    so_lan_gan: u64,
    /// Hộp bao của lưới đã biến dạng: đo lại sau lần gắn da đầu tiên của mỗi lần nạp và mỗi khi bấm nút góc nhìn.
    hop: (Vec3, Vec3),
    tin: ThongTin,
}

fn hop_bao(dinh: &[Vec3]) -> (Vec3, Vec3) {
    if dinh.is_empty() {
        return (Vec3::ZERO, Vec3::ONE);
    }
    dinh.iter().fold((dinh[0], dinh[0]), |(a, b), p| (a.min(*p), b.max(*p)))
}

impl XemNhanVat {
    /// `tep = None`: hiện nhân vật giả. Có file thì nạp ngay; chưa nạp được thì tạm hiện nhân vật giả và dò tiếp.
    pub fn moi(tep: Option<PathBuf>) -> Self {
        let nv = gia::nhan_vat_gia(24, 60);
        let mut x = XemNhanVat {
            tep,
            dau: None,
            dau_loi: None,
            cho_do: 0.0,
            tt: TrangThai::moi(&nv),
            tu_the: nv.tu_the_nghi(),
            tu_the_cu: TuThe::default(),
            can_gan: true,
            bo_dem: BoDem::default(),
            the_gioi: Vec::new(),
            luoi: LuoiRa::default(),
            doan: Vec::new(),
            the_he: 1,
            so_lan_nap: 0,
            so_lan_gan: 0,
            hop: hop_bao(&nv.dinh),
            tin: ThongTin::default(),
            nv,
        };
        x.dat_tin("nhân vật giả");
        x.giu_giay();
        x.do_tep();
        x
    }

    pub fn nhan_vat(&self) -> &NhanVat {
        &self.nv
    }

    pub fn thong_tin(&self) -> &ThongTin {
        &self.tin
    }

    pub fn trang_thai(&mut self) -> &mut TrangThai {
        &mut self.tt
    }

    /// Số lần đã nạp file thành công.
    pub fn so_lan_nap(&self) -> u32 {
        self.so_lan_nap
    }

    /// Số lần đã thật sự gắn da (khung hình có tư thế không đổi thì không tính).
    pub fn so_lan_gan(&self) -> u64 {
        self.so_lan_gan
    }

    /// Hoạt ảnh (hoặc tư thế nghỉ) + chỉnh tay → `self.tu_the`.
    fn tinh_tu_the(&mut self, dt: f32) {
        match self.tt.hoat_anh.and_then(|i| self.nv.hoat_anh.get(i)) {
            Some(ha) => {
                if self.tt.phat {
                    self.tt.giay = (self.tt.giay + dt * self.tt.toc_do).rem_euclid(ha.dai_giay().max(1e-6));
                }
                hoat::lay_mau(&self.nv, ha, self.tt.giay, &mut self.tu_the);
            }
            None => {
                self.tu_the.cuc_bo.clear();
                self.tu_the.cuc_bo.extend(self.nv.xuong.iter().map(|x| x.nghi));
                self.tu_the.hinh.clear();
                self.tu_the.hinh.resize(self.nv.hinh.len(), 0.0);
            }
        }
        bang::ap_tay(&self.nv, &self.tt, &mut self.tu_the);
    }

    /// Gắn da nếu tư thế khác lần trước (đứng yên / tạm dừng thì dùng lại lưới cũ).
    fn gan_da(&mut self) {
        let giong = self.tu_the.cuc_bo == self.tu_the_cu.cuc_bo && self.tu_the.hinh == self.tu_the_cu.hinh;
        if giong && !self.can_gan {
            return;
        }
        let moi_nap = self.can_gan;
        let t0 = Instant::now();
        da::gan_da_voi(&self.nv, &self.tu_the, &mut self.bo_dem, &mut self.luoi);
        let ms = t0.elapsed().as_secs_f32() * 1000.0;
        // làm mượt con số hiển thị; lần đầu lấy thẳng
        self.tin.ms_gan_da = if self.tin.ms_gan_da > 0.0 { self.tin.ms_gan_da + (ms - self.tin.ms_gan_da) * 0.1 } else { ms };
        self.tu_the_cu.cuc_bo.clone_from(&self.tu_the.cuc_bo);
        self.tu_the_cu.hinh.clone_from(&self.tu_the.hinh);
        self.can_gan = false;
        self.so_lan_gan += 1;
        if moi_nap {
            // vừa nạp: lần vừa khung tự động đầu tiên phải ôm lưới ĐÃ biến dạng, không phải tư thế nghỉ
            self.hop = hop_bao(&self.luoi.dinh);
        }
    }
}

impl UngDung for XemNhanVat {
    fn giao_dien(&mut self, ctx: &egui::Context) {
        bang::ve_bang(ctx, &self.nv, &mut self.tt, &self.tin);
    }

    fn khung(&mut self, dt: f32) -> KhungHinh<'_> {
        self.cho_do += dt;
        if self.cho_do >= CHU_KY_DO {
            self.cho_do = 0.0;
            self.do_tep();
        }
        self.tt.khop(&self.nv);
        self.tinh_tu_the(dt);
        self.gan_da();
        self.tin.hinh_hien.clone_from(&self.tu_the.hinh);
        let lenh_cam = self.tt.lenh_cam.take();
        if lenh_cam.is_some() {
            // bấm nút góc nhìn: đo lại hộp theo tư thế đang hiện (cập nhật thưa, sàn không rung theo từng khung)
            self.hop = hop_bao(&self.luoi.dinh);
        }
        self.doan.clear();
        if self.tt.hien_xuong && !self.nv.xuong.is_empty() {
            da::the_gioi_vao(&self.nv, &self.tu_the, &mut self.the_gioi);
            self.doan = bang::doan_xuong(&self.nv, &self.the_gioi, self.tt.xuong_chon);
        }
        KhungHinh {
            dinh: &self.luoi.dinh,
            phap: &self.luoi.phap,
            tam: &self.nv.tam,
            the_he: self.the_he,
            doan: &self.doan,
            khung_day: self.tt.khung_day,
            hop: self.hop,
            lenh_cam,
        }
    }

    fn tieu_de(&self) -> String {
        format!("xuong-xem — {}", self.tin.tep)
    }
}

impl Drop for XemNhanVat {
    /// Dòng tóm tắt lúc thoát, để kiểm tự động đọc được số liệu trên bảng.
    fn drop(&mut self) {
        eprintln!(
            "xuong-xem: gắn da {:.2} ms/khung ({} lần), {} xương mỗi đỉnh, {} lần nạp — {}",
            self.tin.ms_gan_da, self.so_lan_gan, self.tin.xuong_moi_dinh, self.so_lan_nap, self.tin.trang_thai
        );
    }
}
