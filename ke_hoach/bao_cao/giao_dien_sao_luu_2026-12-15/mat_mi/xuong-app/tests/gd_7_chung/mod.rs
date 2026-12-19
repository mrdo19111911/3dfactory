//! Trợ giúp chung cho test tác giả GD-7.x: chạy khung không cửa sổ (BoVeGia), chờ tính xong, đo trễ lệnh → cảnh.
#![allow(dead_code)]
use std::time::{Duration, Instant};
use xuong_app::kieu::{Lenh, TangId};
use xuong_app::ung_dung::UngDungXuong;
use xuong_ve::gia::BoVeGia;
use xuong_ve::kieu::UngDung;

pub const HAN: Duration = Duration::from_secs(30);

pub struct Khung {
    pub ctx: egui::Context,
    pub bv: BoVeGia,
    pub gio: f64,
    /// ms của từng khung (giao_dien + khung).
    pub ms: Vec<f64>,
}

impl Khung {
    pub fn moi() -> Self {
        Khung { ctx: xuong_bang::chay_thu::ctx_moi(), bv: BoVeGia::default(), gio: 0.0, ms: Vec::new() }
    }

    /// Một khung UI đầy đủ.
    pub fn chay(&mut self, u: &mut UngDungXuong) {
        let t = Instant::now();
        self.gio += 1.0 / 60.0;
        let vao = xuong_bang::chay_thu::dau_vao(1280.0, 800.0, Vec::new(), self.gio);
        self.ctx.run_pass(vao, |c| u.giao_dien(c)).drop_without_applying_deltas();
        let _ = u.khung(1.0 / 60.0, &mut self.bv);
        self.ms.push(t.elapsed().as_secs_f64() * 1e3);
    }

    /// Chờ tính xong (chỉ test) rồi chạy 1 khung để cảnh nhận kết quả + gỡ cờ Ve.
    pub fn on_dinh(&mut self, u: &mut UngDungXuong) {
        assert!(u.cho_tinh_xong(HAN), "tính không xong trong hạn; lỗi: {:?}", u.nhat_ky.xem());
        self.chay(u);
        self.chay(u);
        assert!(u.do_thi.ban().is_empty(), "còn bẩn: {:?}", u.do_thi.ban());
    }

    /// Gửi `lenh`, chạy khung (chỉ `khung`, không vẽ bảng) tới khi thế hệ lưới của `tang` trên cảnh tăng.
    /// Trả ms từ lúc gửi lệnh tới khung cảnh đổi.
    pub fn tre_lenh(&mut self, u: &mut UngDungXuong, lenh: &[Lenh], tang: TangId) -> f64 {
        let cu = u.canh.the_he_tang(tang);
        let t = Instant::now();
        u.xu_ly(lenh);
        while u.canh.the_he_tang(tang) == cu {
            assert!(t.elapsed() < HAN, "cảnh tầng {tang:?} không đổi; lỗi: {:?}", u.nhat_ky.xem());
            let _ = u.khung(1.0 / 60.0, &mut self.bv);
            std::thread::sleep(Duration::from_micros(200));
        }
        t.elapsed().as_secs_f64() * 1e3
    }
}

/// Lưới (vị trí) đang hiện của tầng `t` (lấy từ kho kết quả của app).
pub fn vi_tri(u: &UngDungXuong, t: TangId) -> Vec<xuong_kieu::kieu::Vec3> {
    u.kho.get(&t).map(|k| k.luoi.iter().flat_map(|l| l.vi_tri.iter().copied()).collect()).unwrap_or_default()
}

/// Lệch lớn nhất giữa hai dãy điểm (cùng độ dài).
pub fn lech(a: &[xuong_kieu::kieu::Vec3], b: &[xuong_kieu::kieu::Vec3]) -> f32 {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).map(|(p, q)| (*p - *q).length()).fold(0.0, f32::max)
}

/// Phân vị `p` (0..1) của dãy ms.
pub fn phan_vi(ms: &[f64], p: f64) -> f64 {
    let mut v = ms.to_vec();
    v.sort_by(|a, b| a.total_cmp(b));
    v[((v.len() - 1) as f64 * p).round() as usize]
}
