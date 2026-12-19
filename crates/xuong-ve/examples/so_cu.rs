//! Chụp lại 4 ảnh chuẩn XEM-1.1 qua bộ vẽ MỚI: nhân vật đọc bằng `xuong_xem::doc` (hoặc nhân vật giả
//! `xuong_xem::gia`), gắn da `xuong_xem::da`, lấy mẫu hoạt ảnh `xuong_xem::hoat`, lưới đưa qua `BoVe`.
//! Hành vi khớp `xuong_xem::ung_dung::XemNhanVat` (không xương hiện, không khung dây, hộp = lưới đã gắn da lần đầu).
//! Chạy: `so_cu [file.glb]` với cùng bộ biến `XUONG_XEM_*` như `kiem/anh_chuan/xem/LENH.md`.

use std::path::PathBuf;
use xuong_ve::kieu::*;
use xuong_ve::tat_dinh::cau_hinh;
use xuong_xem::kieu as cu;
use xuong_xem::{da, doc, gia, hoat};

struct SoCu {
    nv: cu::NhanVat,
    giay: f32,
    phat: bool,
    tu_the: cu::TuThe,
    tu_the_cu: Option<cu::TuThe>,
    bo_dem: da::BoDem,
    luoi: cu::LuoiRa,
    vat: Vec<VatVe>,
    hop: (Vec3, Vec3),
    ten: String,
}

fn hop_bao(dinh: &[Vec3]) -> (Vec3, Vec3) {
    match dinh.first() {
        None => (Vec3::ZERO, Vec3::ONE),
        Some(&p) => dinh.iter().fold((p, p), |(a, b), q| (a.min(*q), b.max(*q))),
    }
}

impl SoCu {
    fn moi(tep: Option<PathBuf>) -> Result<Self, String> {
        let (nv, ten) = match &tep {
            Some(t) => (doc::doc_glb(t)?, t.display().to_string()),
            None => (gia::nhan_vat_gia(24, 60), "(giả)".into()),
        };
        // XUONG_XEM_GIAY: đứng yên tại t (như crate cũ)
        let (giay, phat) = cau_hinh().giay.map_or((0.0, true), |t| (t, false));
        let tu_the = nv.tu_the_nghi();
        let hop = hop_bao(&nv.dinh);
        Ok(SoCu { nv, giay, phat, tu_the, tu_the_cu: None, bo_dem: da::BoDem::default(), luoi: cu::LuoiRa::default(), vat: Vec::new(), hop, ten })
    }

    fn tinh_tu_the(&mut self, dt: f32) {
        match self.nv.hoat_anh.first() {
            Some(ha) => {
                if self.phat {
                    self.giay = (self.giay + dt).rem_euclid(ha.dai_giay().max(1e-6));
                }
                hoat::lay_mau(&self.nv, ha, self.giay, &mut self.tu_the);
            }
            None => self.tu_the = self.nv.tu_the_nghi(),
        }
    }
}

impl UngDung for SoCu {
    fn giao_dien(&mut self, ctx: &egui::Context) {
        egui::Window::new("So với bộ vẽ cũ").show(ctx, |ui| {
            ui.label(format!("{} · {} đỉnh · t = {:.3} s", self.ten, self.nv.dinh.len(), self.giay));
        });
    }

    fn khung(&mut self, dt: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        self.tinh_tu_the(dt);
        let doi = self.tu_the_cu.as_ref().is_none_or(|c| c.cuc_bo != self.tu_the.cuc_bo || c.hinh != self.tu_the.hinh);
        if doi {
            da::gan_da_voi(&self.nv, &self.tu_the, &mut self.bo_dem, &mut self.luoi);
            self.tu_the_cu = Some(self.tu_the.clone());
            if let Some(v) = self.vat.first() {
                bv.ghi_dinh(v.luoi, 0, &self.luoi.dinh, &self.luoi.phap);
            } else {
                // lần đầu: hộp ôm lưới ĐÃ gắn da; da màu cũ pow((0.80, 0.62, 0.52), 2.2) (tuyến tính)
                self.hop = hop_bao(&self.luoi.dinh);
                let l = LuoiVe { vi_tri: self.luoi.dinh.clone(), phap: self.luoi.phap.clone(), uv: None, tam: self.nv.tam.clone(), dong: true };
                let mau_goc = [0.80f32, 0.62, 0.52].map(|c| c.powf(2.2));
                let vl = VatLieu::Da(VlDa { mau_goc, ..Default::default() });
                self.vat.push(VatVe { luoi: bv.tai_luoi(&l), vat_lieu: vl, hien: true, ma_chon: 1 });
            }
        }
        Canh { vat: &self.vat, den: &[], moi_truong: 0.0, nen: xuong_ve::nen::NEN_KIEM_CU, san: true, doan: &[], gizmo: None, khung_day: false, lenh_cam: None, hop: self.hop, co_nguoi: 1.0 }
    }

    fn tieu_de(&self) -> String {
        format!("xuong-ve so_cu — {}", self.ten)
    }
}

fn main() {
    let tep = std::env::args().nth(1).map(PathBuf::from);
    let kq = SoCu::moi(tep).and_then(|u| xuong_ve::chay(Box::new(u)));
    if let Err(e) = kq {
        eprintln!("LỖI: {e}");
        std::process::exit(1);
    }
}
