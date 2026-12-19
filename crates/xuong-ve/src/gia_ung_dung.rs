//! `BoVeGia` (bộ vẽ không GPU, đếm lời gọi + byte) và `UngDungGia` (ứng dụng trên cảnh `luoi_gia()`).

use std::collections::BTreeMap;

use super::{luoi_gia, ong_dinh};
use crate::kieu::{AnhRgba8, BoVe, Canh, Den, Doan, IdAnh, IdLuoi, LenhCam, LuoiVe, SuKienChuot, Tia, UngDung, VatLieu, VatVe, Vec3};

/// Cài `BoVe` không GPU: cấp id tăng dần từ 1 (lưới và ảnh dùng chung bộ đếm), đếm lời gọi và byte.
/// Lời gọi sai (id lạ, tràn, lệch độ dài) bị bỏ qua và ghi vào `loi` — không panic.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoVeGia {
    pub so_tai_luoi: usize,
    pub so_ghi_dinh: usize,
    pub so_tai_anh: usize,
    pub so_bo: usize,
    pub so_bo_anh: usize,
    /// Byte gửi qua `tai_luoi` (12 B/vị trí + 12 B/pháp + 8 B/uv + 12 B/tam giác) và `tai_anh` (byte điểm ảnh).
    pub byte_tai: u64,
    /// Byte gửi qua `ghi_dinh` thành công (12 B/vị trí + 12 B/pháp) — cho XEM-8.4.
    pub byte_ghi: u64,
    /// Mô tả từng lời gọi sai đã bỏ qua.
    pub loi: Vec<String>,
    /// Lưới còn sống → số đỉnh.
    pub luoi: BTreeMap<IdLuoi, u32>,
    /// Ảnh còn sống → (rộng, cao).
    pub anh: BTreeMap<IdAnh, (u32, u32)>,
    id_cuoi: u32,
}

impl BoVeGia {
    fn cap_id(&mut self) -> u32 {
        self.id_cuoi += 1;
        self.id_cuoi
    }
}

impl BoVe for BoVeGia {
    fn tai_luoi(&mut self, l: &LuoiVe) -> IdLuoi {
        self.so_tai_luoi += 1;
        let so_uv = l.uv.as_ref().map_or(0, |u| u.len());
        self.byte_tai += (l.vi_tri.len() * 12 + l.phap.len() * 12 + so_uv * 8 + l.tam.len() * 12) as u64;
        let id = self.cap_id();
        self.luoi.insert(id, l.vi_tri.len() as u32);
        id
    }

    fn ghi_dinh(&mut self, id: IdLuoi, dau: u32, vi_tri: &[Vec3], phap: &[Vec3]) {
        self.so_ghi_dinh += 1;
        let Some(&n) = self.luoi.get(&id) else {
            return self.loi.push(format!("ghi_dinh: lưới {id} không có"));
        };
        if vi_tri.len() != phap.len() || dau as usize + vi_tri.len() > n as usize {
            return self.loi.push(format!("ghi_dinh: lưới {id} ({n} đỉnh), đầu {dau}, {} vị trí, {} pháp", vi_tri.len(), phap.len()));
        }
        self.byte_ghi += (vi_tri.len() * 24) as u64;
    }

    fn tai_anh(&mut self, a: &AnhRgba8) -> IdAnh {
        self.so_tai_anh += 1;
        self.byte_tai += a.dl.len() as u64;
        let id = self.cap_id();
        self.anh.insert(id, (a.rong, a.cao));
        id
    }

    fn bo(&mut self, id: IdLuoi) {
        self.so_bo += 1;
        if self.luoi.remove(&id).is_none() {
            self.loi.push(format!("bo: lưới {id} không có"));
        }
    }

    fn bo_anh(&mut self, id: IdAnh) {
        self.so_bo_anh += 1;
        if self.anh.remove(&id).is_none() {
            self.loi.push(format!("bo_anh: ảnh {id} không có"));
        }
    }
}

/// Cài `UngDung` trên `luoi_gia()`: khung đầu tải 5 lưới qua `BoVe`; mỗi khung ống nhấp nhô đổi đỉnh theo
/// thời gian (`ghi_dinh`); cảnh có 1 đèn có bóng, nền dải màu, sàn, 3 đoạn trục toạ độ.
#[derive(Clone, Debug, Default)]
pub struct UngDungGia {
    /// Thời gian đã chạy (giây).
    pub gio: f32,
    pub so_khung: u64,
    /// Số sự kiện chuột đã nhận.
    pub so_chuot: u32,
    /// Tia của sự kiện chuột gần nhất.
    pub tia_cuoi: Option<Tia>,
    vat: Vec<VatVe>,
    den: Vec<Den>,
    doan: Vec<Doan>,
    hop: (Vec3, Vec3),
    /// `true` = dùng vật liệu thật của `luoi_gia()`; `false` (mặc định) = ghim `Don` qua `vl_kiem_cu` (ảnh chuẩn cũ).
    that: bool,
}

/// Ghim cách tô lúc chụp ảnh chuẩn cũ (XEM-1.4, 6.2…): khi đó mọi vật liệu đi đường `don.wgsl`
/// (màu đặc, tô sáng chung). Vật liệu thật chỉ ảnh hưởng ảnh chuẩn của chính nó (XEM-3.3, 5.x).
pub fn vl_kiem_cu(v: &VatLieu) -> VatLieu {
    VatLieu::Don(match v {
        VatLieu::Don(c) => *c,
        VatLieu::Da(d) => d.mau_goc,
        VatLieu::Toc(t) => t.mau,
        VatLieu::Vai(x) => x.mau_goc,
        VatLieu::Mat(_) => [0.8; 3],
    })
}

impl UngDungGia {
    /// Vật liệu ghim `Don` (đường ảnh chuẩn cũ XEM-1.4, 6.2…).
    pub fn moi() -> Self {
        Self::default()
    }

    /// Vật liệu THẬT của `luoi_gia()` (da/tóc/vải…) — cho ảnh chuẩn bóng/nền (XEM-4.2, 4.3).
    pub fn moi_vat_lieu_that() -> Self {
        Self { that: true, ..Self::default() }
    }

    /// Tải 5 lưới giả, dựng đèn, đoạn và hộp bao.
    fn nap(&mut self, bv: &mut dyn BoVe) {
        let (mut nho, mut lon) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
        for (i, (l, vl)) in luoi_gia().into_iter().enumerate() {
            for p in &l.vi_tri {
                nho = nho.min(*p);
                lon = lon.max(*p);
            }
            let luoi = bv.tai_luoi(&l);
            self.vat.push(VatVe { luoi, vat_lieu: if self.that { vl } else { vl_kiem_cu(&vl) }, hien: true, ma_chon: i as u32 + 1 });
        }
        // ống nhấp nhô có thể phồng thêm 20 % bán kính so với lúc t = 0 → nới hộp
        self.hop = (nho - Vec3::splat(0.02), lon + Vec3::splat(0.02));
        self.den = vec![Den::default()];
        self.doan = vec![
            (Vec3::ZERO, Vec3::X * 0.3, [1.0, 0.2, 0.2]),
            (Vec3::ZERO, Vec3::Y * 0.3, [0.2, 1.0, 0.2]),
            (Vec3::ZERO, Vec3::Z * 0.3, [0.2, 0.4, 1.0]),
        ];
    }
}

impl UngDung for UngDungGia {
    fn giao_dien(&mut self, ctx: &egui::Context) {
        egui::Window::new("Cảnh giả").show(ctx, |ui| {
            ui.label(format!("khung {} · {:.2} s · {} vật", self.so_khung, self.gio, self.vat.len()));
        });
    }

    fn khung(&mut self, dt: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        let dau = self.vat.is_empty();
        if dau {
            self.nap(bv);
        }
        self.gio += dt;
        self.so_khung += 1;
        // tính đỉnh ống ≈ "gắn da" của cảnh giả → báo cho bộ đo (XEM-8.1)
        let t = std::time::Instant::now();
        let (vi_tri, phap) = ong_dinh(self.gio);
        crate::bo_do::bao_gan_da(t.elapsed().as_secs_f64() * 1e3);
        bv.ghi_dinh(self.vat[0].luoi, 0, &vi_tri, &phap);
        Canh {
            vat: &self.vat,
            den: &self.den,
            moi_truong: 0.0,
            // ghim nền/sàn đường cũ: ảnh chuẩn cũ (XEM-1.4, 6.2…) chụp với nền này (XEM-4.3)
            nen: crate::nen::NEN_KIEM_CU,
            san: true,
            doan: &self.doan,
            gizmo: None,
            khung_day: false,
            lenh_cam: dau.then_some(LenhCam::VuaKhung),
            hop: self.hop,
            co_nguoi: 1.0,
        }
    }

    fn tieu_de(&self) -> String {
        "xuong-ve · cảnh giả".into()
    }

    fn chuot(&mut self, t: Tia, _su_kien: SuKienChuot) -> bool {
        self.so_chuot += 1;
        self.tia_cuoi = Some(t);
        false
    }
}
