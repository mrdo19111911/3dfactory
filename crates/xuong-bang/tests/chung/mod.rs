//! Tiện ích dùng chung cho test bảng (GD-3.1..3.3): một phiên egui nhiều khung trên CÙNG Context, bọc bảng vào
//! dải trái như app, dữ liệu giả lớn.
#![allow(dead_code)]
use egui::{Event, Pos2, Rect};
use xuong_bang::chay_thu::{chay_bang, ctx_moi, dau_vao, keo, KetQuaChay};
use xuong_bang::kieu::*;

/// Nhiều khung liên tiếp trên cùng một Context (trạng thái egui — tiêu điểm, kéo — giữ qua các khung).
pub struct Phien {
    pub ctx: egui::Context,
    pub k: usize,
    pub rong: f32,
    pub cao: f32,
}

impl Phien {
    pub fn moi(rong: f32, cao: f32) -> Self {
        Phien { ctx: ctx_moi(), k: 0, rong, cao }
    }

    pub fn khung<B: Bang>(&mut self, b: &mut B, xem: &B::Xem, sk: Vec<Event>) -> KetQuaChay {
        let kq = chay_bang(&self.ctx, b, xem, dau_vao(self.rong, self.cao, sk, self.k as f64 / 60.0));
        self.k += 1;
        kq
    }

    /// Chạy lần lượt các khung, gom mọi lệnh phát ra.
    pub fn nhieu<B: Bang>(&mut self, b: &mut B, xem: &B::Xem, khung: Vec<Vec<Event>>) -> Vec<Lenh> {
        khung.into_iter().flat_map(|sk| self.khung(b, xem, sk).lenh).collect()
    }

    /// Bấm (nhấn + nhả) tại `o` rồi thêm một khung trống.
    pub fn bam<B: Bang>(&mut self, b: &mut B, xem: &B::Xem, o: Pos2) -> Vec<Lenh> {
        let mut ds = xuong_bang::chay_thu::bam(o);
        ds.push(Vec::new());
        self.nhieu(b, xem, ds)
    }

    /// Kéo trong 8 bước.
    pub fn keo<B: Bang>(&mut self, b: &mut B, xem: &B::Xem, tu: Pos2, toi: Pos2) -> Vec<Lenh> {
        self.nhieu(b, xem, keo(tu, toi, 8))
    }

    /// Bấm vào ô chữ `o` rồi gõ `chu`, thêm một khung để bảng vẽ lại theo chữ mới.
    pub fn go<B: Bang>(&mut self, b: &mut B, xem: &B::Xem, o: Rect, chu: &str) -> Vec<Lenh> {
        let mut l = self.bam(b, xem, o.center());
        l.extend(self.nhieu(b, xem, vec![vec![Event::Text(chu.to_owned())], Vec::new()]));
        l
    }
}

/// Điểm bắt đầu / kết thúc kéo nằm chắc trong phần thanh của một hàng `o` (bất kể bề rộng bảng).
pub fn diem_keo(o: Rect) -> (Pos2, Pos2) {
    (egui::pos2(o.left() + o.width() * 0.5, o.center().y), egui::pos2(o.right() - 60.0, o.center().y))
}

/// Lệnh kéo đúng dạng: BatDauKeo, ≥ 1 lệnh giữa (thoả `dung`), KetThucKeo — và không gì khác.
pub fn dung_mot_lan_keo(l: &[Lenh], dung: impl Fn(&Lenh) -> bool) -> bool {
    l.len() >= 3
        && l[0] == Lenh::BatDauKeo
        && l[l.len() - 1] == Lenh::KetThucKeo
        && l[1..l.len() - 1].iter().all(dung)
}

/// Bọc một bảng vào dải trái như app (Panel 300 điểm, co 220..520, cuộn dọc) để đo bề rộng bảng.
pub struct TrongDai<B>(pub B);

impl<B: Bang> Bang for TrongDai<B> {
    type Xem = B::Xem;

    fn ten(&self) -> &'static str {
        self.0.ten()
    }

    fn ve(&mut self, ui: &mut egui::Ui, xem: &B::Xem, ra: &mut Vec<Lenh>) {
        egui::Panel::left("dai_thu").default_size(300.0).size_range(220.0..=520.0).show(ui, |ui| {
            egui::ScrollArea::vertical().id_salt("cuon_thu").auto_shrink([false, false]).show(ui, |ui| {
                self.0.ve(ui, xem, ra);
            });
        });
    }
}

/// Cây `n` xương (mỗi xương tối đa 3 con → cây vừa sâu vừa rộng), xương `xoay` có xoay tay.
pub fn cay_lon(n: usize, xoay: &[usize], chon: Option<usize>) -> XemCayXuong {
    let xuong = (0..n)
        .map(|i| XuongXem {
            ten: format!("xuong_{i:03}"),
            cha: if i == 0 { None } else { Some((i - 1) / 3) },
            xoay_tay: if xoay.contains(&i) { Quat::from_rotation_y(0.3) } else { Quat::IDENTITY },
        })
        .collect();
    XemCayXuong { xuong, chon }
}

/// `m` nút gạt; nút chia hết cho 7 đang chỉnh tay.
pub fn nut_gat_lon(m: usize) -> XemNutGat {
    let nut = (0..m)
        .map(|k| NutGatXem { ten: format!("nut_gat_{k:02}"), gia_tri: 0.5, tay: (k % 7 == 0).then_some(0.25) })
        .collect();
    XemNutGat { nut }
}
