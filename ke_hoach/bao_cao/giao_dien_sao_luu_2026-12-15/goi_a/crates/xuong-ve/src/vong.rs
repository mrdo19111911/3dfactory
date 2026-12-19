//! Một khung hình trong cửa sổ: egui → `UngDung::khung(dt, &mut kho)` → máy quay → GPU → (chụp) → hiện.
//!
//! Biến môi trường (KIEN_TRUC §5 #9; cùng tên, cùng nghĩa với crate cũ `xuong-xem`; không đặt biến nào = chạy
//! thường; sai cú pháp = cảnh báo stderr + bỏ qua). Phần đọc thuần ở `tat_dinh.rs`, đồng hồ ở `dong_ho.rs`.
//!   XUONG_XEM_THOAT_SAU=<giây> | <n>k   tự đóng sau ngần ấy giây, hoặc đúng sau khung thứ n (`30k`).
//!                                       Có XUONG_XEM_DT thì giây là thời gian GIẢ LẬP: n = ⌈giây / dt⌉ khung.
//!   XUONG_XEM_CHUP=<file .bmp/.ppm/.png> chụp khung cuối rồi thoát; không hẹn thoát thì chụp ở khung 60 rồi chạy tiếp.
//!                                       `.png`: chụp lớn ngoài màn hình (`chup_lon`, XEM-7.1) cỡ XUONG_XEM_CO
//!                                       (không có thì cỡ vùng 3D), tới 3840×2160 dù cửa sổ nhỏ hơn.
//!   XUONG_XEM_DT=<giây> | <a>/<b>       mỗi khung (kể cả khung đầu) tiến đúng dt thay cho đồng hồ thật.
//!   XUONG_XEM_GIAY=<t>                  bộ vẽ KHÔNG biết hoạt ảnh: ứng dụng tự đọc `tat_dinh::cau_hinh().giay`,
//!                                       đặt hoạt ảnh tại t và dừng phát (như crate cũ).
//!   XUONG_XEM_GOC=truoc|ben|sau         đặt máy quay ngay khi có lưới.
//!   XUONG_XEM_CO=<W>x<H>                cỡ vùng vẽ theo điểm ảnh VẬT LÝ, khoá đổi cỡ; ảnh = W×H.
//!   XUONG_XEM_AN_BANG=1                 không gọi `giao_dien` (vùng 3D = cả cửa sổ).
//!   XUONG_XEM_AN_CUA_SO=1               cửa sổ ẩn; khung tự vẽ trong vòng sự kiện.
//!   XUONG_XEM_KHONG_VSYNC=1             tắt vsync (có biến là tắt).
//!   XUONG_XEM_QUAY=<thư mục>;<fps>;<giây> quay dãy anh_00001.png… (`quay_cua_so`, XEM-7.2): dt = 1/fps, cỡ như CHUP
//!                                       .png, thoát sau ảnh cuối; thư mục có ảnh trùng tên → lỗi, không ghi đè.
//! Chụp tất định: DT + GIAY + THOAT_SAU (`<n>k`) + AN_BANG + CO, ví dụ `XUONG_XEM_DT=1/60 XUONG_XEM_THOAT_SAU=10k`.

use std::path::PathBuf;
use std::time::Instant;

use crate::bo_do::BoDo;
use crate::chup_lon::{chup_bo_ve, la_png};

use crate::canh_ve::{the_he, BoVeGpu};
use crate::chup::AnhChup;
use crate::do_khung;
use crate::dong_ho::DongHo;
use crate::giao_dien::GiaoDien;
use crate::kieu::{LenhCam, MayQuay, UngDung};
use crate::man_hinh::ManHinh;
use crate::quay_cua_so::QuayCuaSo;
use crate::tat_dinh::cau_hinh;
use crate::thiet_bi::{DichVe, Gpu};

pub struct Vong {
    pub mh: ManHinh,
    pub gpu: Gpu,
    pub gd: GiaoDien,
    pub may_quay: MayQuay,
    /// Vùng nhìn 3D (x, y, rộng, cao) điểm ảnh vật lý = cửa sổ trừ bảng egui; cập nhật mỗi khung.
    pub vung: [u32; 4],
    pub ung_dung: Box<dyn UngDung>,
    dich: DichVe,
    bv: BoVeGpu,
    tieu_de: String,
    dong_ho: DongHo,
    chup: Option<PathBuf>,
    goc: Option<LenhCam>,
    da_dat_goc: bool,
    an_bang: bool,
    /// Bộ đo khung/giây và ms từng giai đoạn (XEM-8.1) — cho dòng tóm tắt.
    bo_do: BoDo,
    co_chup: Option<(u32, u32)>,
    /// Quay dãy ảnh (`XUONG_XEM_QUAY`), dựng ở khung đầu.
    quay: Option<QuayCuaSo>,
}

impl Vong {
    pub fn moi(mh: ManHinh, gpu: Gpu, ung_dung: Box<dyn UngDung>, tieu_de: String) -> Self {
        let c = cau_hinh();
        let (rong, cao) = mh.co();
        let (gd, dich, mut bv) = (GiaoDien::moi(&gpu, &mh), DichVe::moi(&gpu.may, rong, cao, mh.kieu()), BoVeGpu::moi(&gpu.may, &gpu.hang, mh.kieu()));
        bv.dung_san();
        let (dong_ho, chup, goc, an_bang, co_chup) = (DongHo::moi(c), c.chup.clone(), c.goc, c.an_bang, c.co);
        let bo_do = BoDo::default();
        Vong { mh, gpu, gd, may_quay: MayQuay::default(), vung: [0, 0, 1, 1], ung_dung, dich, bv, tieu_de, dong_ho, chup, goc, da_dat_goc: false, an_bang, bo_do, co_chup, quay: None }
    }

    /// Vẽ cảnh 3D (MSAA, gộp xuống `dich`) rồi egui đè lên.
    fn ve_vao(&self, lenh: &mut wgpu::CommandEncoder, dich: &wgpu::TextureView) {
        self.bv.ve_vao(lenh, &self.dich, dich, self.vung);
        let luot = lenh.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("egui"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: dich,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
            })],
            ..Default::default()
        });
        self.gd.ve(&mut luot.forget_lifetime());
    }

    /// Gọi ứng dụng lấy cảnh, đặt máy quay, đưa cảnh lên GPU. Trả ms CPU của phần `cap_nhat`.
    fn lay_canh(&mut self, dt: f32) -> f64 {
        let t = Instant::now();
        let canh = self.ung_dung.khung(dt, &mut self.bv.kho);
        do_khung::cong(do_khung::APP, t);
        let (rong, cao) = self.mh.co();
        self.vung = self.gd.vung_3d(rong, cao);
        self.may_quay.ti_le = self.vung[2] as f32 / self.vung[3].max(1) as f32;
        self.may_quay.dat_co(canh.co());
        let dat_lai = self.may_quay.tu_dong(!canh.vat.is_empty(), the_he(&canh), canh.hop);
        if let Some(g) = self.goc.filter(|_| dat_lai || !self.da_dat_goc) {
            self.may_quay.lenh(g, canh.hop);
            self.da_dat_goc = true;
        }
        if let Some(l) = canh.lenh_cam {
            self.may_quay.lenh(l, canh.hop);
        }
        let t = Instant::now();
        self.bv.cap_nhat(&canh, &self.may_quay);
        do_khung::cong(do_khung::GPU_GHI, t);
        t.elapsed().as_secs_f64() * 1e3
    }

    /// Chạy một khung hình. Trả `Ok(false)` khi đến lúc tự thoát.
    pub fn khung(&mut self) -> Result<bool, String> {
        let (dt, het_gio) = self.dong_ho.buoc();
        let co = self.mh.cua_so.inner_size();
        if co.width == 0 || co.height == 0 {
            // đang thu nhỏ: không vẽ, nghỉ một nhịp để khỏi quay vòng hết CPU
            std::thread::sleep(std::time::Duration::from_millis(30));
            return Ok(!het_gio);
        }
        // lỗi chuẩn bị quay trả SAU khi vẽ xong khung này (trả lỗi trước khung đầu làm tiến trình đổ lúc dọn)
        let mut loi_quay = None;
        if self.quay.is_none() && self.dong_ho.so_khung == 0 {
            match cau_hinh().quay.as_ref().map(QuayCuaSo::moi).transpose() {
                Ok(q) => self.quay = q,
                Err(e) => loi_quay = Some(e),
            }
        }
        let (dt, het_gio) = match &self.quay {
            Some(q) => (q.dt(), het_gio || q.khung_cuoi()),
            None => (dt, het_gio),
        };
        self.mh.doi_co(&self.gpu.may, co.width, co.height);
        let (rong, cao) = self.mh.co();
        self.dich.doi_co(&self.gpu.may, rong, cao);

        if let Some(ly_do) = crate::thiet_bi::mat_thiet_bi() {
            return Err(format!("{ly_do} — thử đặt WGPU_BACKEND=dx12 hoặc vulkan rồi mở lại"));
        }
        let t_ve = Instant::now();
        let mut lenh =self.gpu.may.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("khung") });
        let mut cac_lenh = self.gd.chay(&self.gpu, &self.mh, &mut *self.ung_dung, &mut lenh, self.an_bang);
        let ms_egui = t_ve.elapsed().as_secs_f64() * 1e3;
        do_khung::cong(do_khung::EGUI, t_ve);
        let tieu_de = self.ung_dung.tieu_de();
        if tieu_de != self.tieu_de {
            self.mh.cua_so.set_title(&tieu_de);
            self.tieu_de = tieu_de;
        }
        let ms_cap_nhat = self.lay_canh(dt);
        let ms_ghi = self.bv.kho.ms_ghi_khung() + ms_cap_nhat;

        let t_cho = Instant::now();
        let man = self.mh.lay_khung(&self.gpu.may)?;
        let t_ve = do_khung::cong(do_khung::CHO_MAN, t_cho);
        if let Some(m) = &man {
            self.ve_vao(&mut lenh, &m.texture.create_view(&wgpu::TextureViewDescriptor::default()));
        }
        let den_luc_chup = self.dong_ho.den_luc_chup(het_gio);
        self.dong_ho.so_khung += 1;
        let chup = self.chup.take_if(|_| den_luc_chup);
        let png = chup.as_deref().is_some_and(la_png);
        let anh = (chup.is_some() && !png).then(|| AnhChup::moi(&self.gpu.may, rong, cao, self.mh.kieu()));
        if let Some(a) = &anh {
            self.ve_vao(&mut lenh, &a.nhin);
        }
        cac_lenh.push(lenh.finish());
        self.gpu.hang.submit(cac_lenh);
        let ms_ve = ms_egui + t_ve.elapsed().as_secs_f64() * 1e3;
        do_khung::cong(do_khung::VE, t_ve);
        let byte = self.bv.kho.het_khung();
        self.bo_do.het_khung(ms_ghi, ms_ve, byte);
        if let Some(q) = self.quay.as_mut().filter(|q| !q.het()) {
            let co = self.co_chup.unwrap_or((self.vung[2], self.vung[3]));
            q.chup(&self.gpu.may, &self.gpu.hang, &self.bv, &self.may_quay, co, self.mh.kieu())?;
        }
        if let Some(duong) = chup {
            match &anh {
                Some(a) => a.luu(&self.gpu.may, &self.gpu.hang, &duong)?,
                None => {
                    let co = self.co_chup.unwrap_or((self.vung[2], self.vung[3]));
                    chup_bo_ve(&self.gpu.may, &self.gpu.hang, &self.bv, &self.may_quay, co, self.mh.kieu(), &duong)?;
                }
            }
            eprintln!("xuong-ve: đã chụp khung {} ra {}", self.dong_ho.so_khung, duong.display());
        }
        if let Some(m) = man {
            self.mh.cua_so.pre_present_notify();
            let t_cho = Instant::now();
            self.gpu.hang.present(m);
            do_khung::cong(do_khung::CHO_MAN, t_cho);
        }
        do_khung::het_khung();
        loi_quay.map_or(Ok(!het_gio), Err)
    }

    /// Dòng tóm tắt in lúc thoát (XEM-8.1): khung/giây, ms gắn da / ghi GPU / vẽ, byte lưới, card. Tắt vsync
    /// (`XUONG_XEM_KHONG_VSYNC`) → thêm dòng thứ hai `bo_do::DAU_KHONG_VSYNC …` (số không-vsync tách riêng).
    pub fn tom_tat(&self) -> String {
        let mut d = self.bo_do.clone();
        d.giay = self.dong_ho.giay_that() as f64;
        let dong = d.dong_tom_tat(&self.gpu.ten);
        if crate::tat_dinh::cau_hinh().khong_vsync { format!("{dong}\n{}", d.dong_khong_vsync(&self.gpu.ten)) } else { dong }
    }
}
