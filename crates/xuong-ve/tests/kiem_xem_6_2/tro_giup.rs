//! Hàm trợ giúp của `kiem_xem_6_2.rs` (tách để mỗi tệp ≤ 300 dòng; nội dung phép thử không đổi).

use xuong_ve::chon::chieu_px;
use xuong_ve::gia::UngDungGia;
use xuong_ve::gizmo::{ban_kinh_the_gioi, co_so_vong, Gizmo, Truc, SO_DOAN_TOI_DA};
use xuong_ve::kieu::*;

pub const VUNG: [u32; 4] = [0, 0, 960, 640];
pub const TAM: Vec3 = Vec3::new(0.2, 1.0, -0.1);

pub struct Rng(pub u64);
impl Rng {
    pub fn u(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    pub fn f(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * ((self.u() >> 40) as f32 / (1u64 << 24) as f32)
    }
}

pub fn may(huong: f32, nghieng: f32, kc: f32) -> MayQuay {
    let mut m = MayQuay::default();
    (m.huong, m.nghieng, m.tam, m.khoang_cach, m.ti_le) = (huong, nghieng, TAM + Vec3::new(0.03, -0.02, 0.01), kc, 1.5);
    m
}

pub fn diem(gz: &Gizmo, truc: Truc, th: f32, r: f32) -> Vec3 {
    let (_, e1, e2) = co_so_vong(gz.he, truc);
    gz.tam + (e1 * th.cos() + e2 * th.sin()) * r
}

/// Kéo con trỏ dọc cung `cung` rad từ góc `th0`; trả góc tích luỹ, bước nhảy lớn nhất. None nếu không chiếu được.
pub fn keo_cung(gz: &mut Gizmo, truc: Truc, m: &MayQuay, th0: f32, cung: f32, n: usize) -> Option<(f32, f32)> {
    let r = ban_kinh_the_gioi(m, gz.tam, gz.ban_kinh_px, VUNG[3])?;
    gz.bat_dau_truc(truc, chieu_px(m, diem(gz, truc, th0, r), VUNG)?, m, VUNG);
    let (mut truoc, mut nhay) = (0f32, 0f32);
    for i in 1..=n {
        gz.keo(chieu_px(m, diem(gz, truc, th0 + cung * i as f32 / n as f32, r), VUNG)?, m, VUNG);
        let g = gz.goc_keo()?.1;
        nhay = nhay.max((g - truoc).abs());
        truoc = g;
    }
    gz.ket_thuc().map(|(_, g, _)| (g, nhay))
}

pub fn he_ngau_nhien(r: &mut Rng) -> Quat {
    let v = Vec3::new(r.f(-1.0, 1.0), r.f(-1.0, 1.0), r.f(-1.0, 1.0));
    Quat::from_axis_angle(if v.length() > 0.1 { v.normalize() } else { Vec3::Y }, r.f(0.0, 6.28))
}

pub fn cos_nhin(gz: &Gizmo, truc: Truc, m: &MayQuay) -> f32 {
    co_so_vong(gz.he, truc).0.dot((m.mat() - gz.tam).normalize()).abs()
}

// ---------- ảnh ----------
pub struct CanhGizmo {
    pub trong: UngDungGia,
    pub gz: Gizmo,
    pub may: MayQuay,
    pub doan: Vec<Doan>,
}

pub const ANH: (u32, u32) = (640, 400);

impl UngDung for CanhGizmo {
    fn giao_dien(&mut self, ctx: &egui::Context) {
        self.trong.giao_dien(ctx);
    }
    fn khung(&mut self, dt: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        self.doan.clear();
        self.gz.ve_vao(&self.may, ANH.1, &mut self.doan);
        let c = self.trong.khung(dt, bv);
        Canh { doan: &self.doan, lenh_cam: None, ..c }
    }
    fn tieu_de(&self) -> String {
        "gizmo".into()
    }
}

/// Dựng LẠI cảnh theo mô tả của tiêu chí (cảnh giả + gizmo, vòng Y kéo 70°), viết độc lập với test tác giả.
pub fn canh() -> CanhGizmo {
    let mut m = MayQuay::default();
    (m.huong, m.nghieng, m.ti_le) = (0.6, 0.35, ANH.0 as f32 / ANH.1 as f32);
    m.vua_khung((Vec3::new(-0.7, 0.0, -0.5), Vec3::new(0.7, 1.0, 0.3)));
    let mut gz = Gizmo::moi(Vec3::new(0.05, 0.7, 0.05), Quat::IDENTITY);
    gz.ban_kinh_px = 70.0;
    let vung = [0, 0, ANH.0, ANH.1];
    let r = ban_kinh_the_gioi(&m, gz.tam, gz.ban_kinh_px, ANH.1).unwrap();
    let d = m.mat() - gz.tam;
    let th0 = d.dot(co_so_vong(gz.he, Truc::Y).2).atan2(d.dot(co_so_vong(gz.he, Truc::Y).1)) - 0.6;
    gz.bat_dau_truc(Truc::Y, chieu_px(&m, diem(&gz, Truc::Y, th0, r), vung).unwrap(), &m, vung);
    for i in 1..=7 {
        gz.keo(chieu_px(&m, diem(&gz, Truc::Y, th0 + (10.0 * i as f32).to_radians(), r), vung).unwrap(), &m, vung);
    }
    CanhGizmo { trong: UngDungGia::moi(), gz, may: m, doan: Vec::with_capacity(SO_DOAN_TOI_DA) }
}
