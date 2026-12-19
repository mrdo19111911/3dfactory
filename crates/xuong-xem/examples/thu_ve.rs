//! Thử riêng bộ vẽ: ống giả nhấp nhô, vài đoạn thẳng, một bảng egui nhỏ. Không dùng `da`/`doc`/`bang`.
//! Chạy: `cargo run -p xuong-xem --example thu_ve` (đặt `THU_VE_KHUNG_DAY=1` để bật sẵn khung dây).

use glam::Vec3;
use xuong_xem::gia::{nhan_vat_gia, CAO, CO_TAY, CUOI, KHUYU};
use xuong_xem::kieu::{Doan, KhungHinh, LenhCam, UngDung};

struct Thu {
    goc: Vec<Vec3>,
    dinh: Vec<Vec3>,
    phap: Vec<Vec3>,
    tam: Vec<[u32; 3]>,
    doan: Vec<Doan>,
    hop: (Vec3, Vec3),
    t: f32,
    khung_day: bool,
    lenh: Option<LenhCam>,
    fps: f32,
}

impl Thu {
    fn moi() -> Self {
        let nv = nhan_vat_gia(32, 48);
        let hop = nv.dinh.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), &p| (a.min(p), b.max(p)));
        let khop = [0.0, KHUYU, CO_TAY, CUOI].map(|x| Vec3::new(x, CAO, 0.0));
        let mut doan: Vec<Doan> = khop.windows(2).map(|c| (c[0], c[1], [1.0, 0.85, 0.1])).collect();
        // ba trục toạ độ tại gốc ống
        doan.extend([(Vec3::X, [0.9, 0.1, 0.1]), (Vec3::Y, [0.1, 0.7, 0.1]), (Vec3::Z, [0.1, 0.3, 0.9])].map(|(d, m)| (khop[0], khop[0] + d * 0.12, m)));
        Thu { dinh: nv.dinh.clone(), phap: vec![Vec3::ZERO; nv.dinh.len()], goc: nv.dinh, tam: nv.tam, doan, hop, t: 0.0, khung_day: std::env::var_os("THU_VE_KHUNG_DAY").is_some(), lenh: None, fps: 0.0 }
    }
}

impl UngDung for Thu {
    fn giao_dien(&mut self, ctx: &egui::Context) {
        egui::Window::new("Thử bộ vẽ").default_pos([16.0, 16.0]).show(ctx, |ui| {
            ui.label("Kéo trái: xoay · phải/giữa: dời · cuộn: phóng");
            ui.horizontal(|ui| {
                for (ten, lenh) in [("Trước", LenhCam::Truoc), ("Bên", LenhCam::Ben), ("Sau", LenhCam::Sau), ("Vừa khung", LenhCam::VuaKhung)] {
                    if ui.button(ten).clicked() {
                        self.lenh = Some(lenh);
                    }
                }
            });
            ui.checkbox(&mut self.khung_day, "khung dây");
            ui.label(format!("{} đỉnh · {} tam giác · {:.0} khung/giây", self.dinh.len(), self.tam.len(), self.fps));
        });
    }

    fn khung(&mut self, dt: f32) -> KhungHinh<'_> {
        self.t += dt;
        if dt > 0.0 {
            self.fps += (1.0 / dt - self.fps) * 0.05;
        }
        // nhấp nhô: bán kính ống phồng xẹp theo sóng chạy dọc trục x
        for (i, g) in self.goc.iter().enumerate() {
            let tia = Vec3::new(0.0, g.y - CAO, g.z);
            let pha = g.x * 30.0 - self.t * 4.0;
            self.dinh[i] = *g + tia * (0.35 * pha.sin());
            // pháp tuyến của mặt tròn xoay r(x): hướng tia trừ đi độ dốc dr/dx theo trục
            let doc = tia.length() * 0.35 * 30.0 * pha.cos();
            self.phap[i] = (tia.normalize_or_zero() - Vec3::X * doc).normalize_or_zero();
        }
        KhungHinh { dinh: &self.dinh, phap: &self.phap, tam: &self.tam, the_he: 1, doan: &self.doan, khung_day: self.khung_day, hop: self.hop, lenh_cam: self.lenh.take() }
    }

    fn tieu_de(&self) -> String {
        format!("thử bộ vẽ — {:.0} giây", self.t)
    }
}

fn main() {
    if let Err(e) = xuong_xem::ve::chay(Box::new(Thu::moi())) {
        eprintln!("LỖI: {e}");
        std::process::exit(1);
    }
}
