//! Hàm trợ giúp của `kiem_gd_7_0.rs` (tách để mỗi tệp ≤ 300 dòng; nội dung phép thử không đổi).

use std::path::PathBuf;
use std::time::{Duration, Instant};

use xuong_app::gia::{self, TangGia};
use xuong_app::kieu::*;
use xuong_app::ung_dung::UngDungXuong;
use xuong_bang::chay_thu::dau_vao;
use xuong_ve::gia::BoVeGia;
use xuong_ve::kieu::UngDung;

pub const HAN: Duration = Duration::from_secs(10);

pub fn app(ms: u64) -> (UngDungXuong, Vec<TangGia>) {
    let tang = gia::bo_tang_gia(ms);
    let may = tang.iter().cloned().map(|t| Box::new(t) as Box<dyn MayTang>).collect();
    let mut u = UngDungXuong::moi_voi_may(may, None);
    u.xem = xuong_bang::gia::bo_cuc();
    (u, tang)
}

pub struct Khung {
    pub ctx: egui::Context,
    pub bv: BoVeGia,
    pub gio: f64,
    pub ms: Vec<f64>,
}

impl Khung {
    pub fn moi() -> Self {
        Khung { ctx: xuong_bang::chay_thu::ctx_moi(), bv: BoVeGia::default(), gio: 0.0, ms: vec![] }
    }
    pub fn chay(&mut self, u: &mut UngDungXuong) {
        let t = Instant::now();
        self.gio += 1.0 / 60.0;
        self.ctx.run_pass(dau_vao(1280.0, 800.0, vec![], self.gio), |c| u.giao_dien(c)).drop_without_applying_deltas();
        let _ = u.khung(1.0 / 60.0, &mut self.bv);
        self.ms.push(t.elapsed().as_secs_f64() * 1e3);
    }
    pub fn dem(&self) -> [usize; 5] {
        [self.bv.so_tai_luoi, self.bv.so_ghi_dinh, self.bv.so_tai_anh, self.bv.so_bo, self.bv.so_bo_anh]
    }
}

pub fn than(ten: &str, v: f32) -> Lenh {
    Lenh::DatThanh { tang: TangId::Than, ten: ten.into(), cu: None, moi: Some(v) }
}

/// Chạy khung tới khi tầng giả tính xong và kết quả đã lên cảnh.
pub fn on_dinh(u: &mut UngDungXuong, k: &mut Khung) {
    assert!(u.cho_tinh_xong(HAN), "tầng giả không tính xong");
    for _ in 0..3 {
        k.chay(u);
    }
}

pub fn p99(v: &[f64]) -> (f64, f64) {
    let mut s = v.to_vec();
    s.sort_by(f64::total_cmp);
    (s[(s.len() * 99 / 100).min(s.len() - 1)], *s.last().unwrap())
}

pub fn thu_muc(ten: &str) -> PathBuf {
    let nano = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_moi/kiem_dot4").join(format!("gd70_{nano}_{ten}"));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Tầng GanDa tự viết trả lưới vi phạm bất biến (phap ngắn) rồi lưới đúng: app không được sập (không panic ở khung()).
pub struct TangXau {
    pub lan: usize,
}

impl MayTang for TangXau {
    fn tang(&self) -> TangId {
        TangId::GanDa
    }
    fn tinh(&mut self, _d: &DuAn, _v: &[&KetQuaTang]) -> Result<KetQuaTang, LoiApp> {
        self.lan += 1;
        let mut l = gia::luoi_ong(8, 1.0 + self.lan as f32, 0.1);
        if self.lan == 1 {
            l.phap.clear(); // vi phạm bất biến
        }
        Ok(KetQuaTang { tang: Some(TangId::GanDa), luoi: vec![l], ..Default::default() })
    }
}
