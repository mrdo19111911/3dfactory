//! `impl UngDung` (vòng khung của cửa sổ) cho `UngDungXuong`; mô tả từng khung ở đầu `ung_dung.rs`.
use crate::chia_nho_canh::DauHieuNghi;
use crate::chia_nho_dau::dau_nghi;
use crate::kieu::{KetQuaTang, TangId};
use crate::tho::RIENG;
use crate::ung_dung::UngDungXuong;
use std::collections::BTreeMap;
use std::time::Instant;
use xuong_bang::bo_cuc::The;
use xuong_ve::do_khung;
use xuong_ve::kieu::{BoVe, Canh, LenhCam, SuKienChuot, Tia, UngDung};

impl UngDung for UngDungXuong {
    fn giao_dien(&mut self, ctx: &egui::Context) {
        self.dat_co_chu(ctx);
        self.nhan_tha_tep(ctx);
        self.diem_anh = ctx.pixels_per_point();
        self.dong_bo_xem();
        self.phim_tat(ctx);
        let mut ra = Vec::new();
        let (bang, xem) = (&mut self.bang, &self.xem);
        self.vung_3d = ctx.root_ui(|ui| bang.ve_bo_cuc(ui, xem, &mut ra));
        let tro = ctx.input(|i| i.pointer.latest_pos());
        self.chuot_tren_bang = self.vung_3d.is_positive() && tro.is_some_and(|p| !self.vung_3d.contains(p));
        if self.bang.the != self.the_cu {
            self.the_cu = self.bang.the;
            self.lenh_cam_cho = Some(match self.the_cu {
                The::BieuCam => LenhCam::CanMat,
                The::Toc => LenhCam::CanDau,
                _ => LenhCam::VuaKhung,
            });
        }
        self.xu_ly(&ra);
    }

    fn khung(&mut self, dt: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        self.so_khung += 1;
        self.buoc_phat(dt); // giờ mới → tầng Dong bẩn, gửi thợ ở `gui_tho` dưới
        self.ao_song.gio_cho += dt;
        self.nhan_ket_qua();
        self.nhan_xuat_nen();
        self.nhan_cong_cu(); // công cụ (plugin) chạy nền xong → thẻ kết quả chờ quyết
        self.nhan_thay(); // nhân vật mới (Thay / Sinh lại xương) dựng nền xong
        self.nhan_mo_nen();
        self.buoc_mat_song(Instant::now());
        let mut moi = self.lay_cho_ve();
        let t = Instant::now();
        let rieng = RIENG.map(|t| moi.contains_key(&t).then_some(t));
        self.tao_dang_toc_vai(&mut moi);
        // Cảnh bỏ kết quả có thế hệ ≤ thế hệ đang hiện; lúc tạo dáng, bản tóc/áo CŨ đã lên cảnh với thế hệ của Dong.
        for t in rieng.into_iter().flatten() {
            if let (Some(k), Some(g)) = (moi.get_mut(&t), self.canh.the_he_tang(t)) {
                k.the_he = k.the_he.max(g + 1);
            }
        }
        let mut t = do_khung::cong(do_khung::TAO_DANG, t);
        if self.giua.is_empty() {
            self.buoc_toc_song(&mut moi); // tóc: LBS-Head → vật lý khi đã dựng xong
            t = do_khung::cong(do_khung::TOC_SONG, t);
            self.buoc_ao_song(&mut moi); // áo: mảnh rộng LBS → mô phỏng khi bật + đã dựng xong
            t = do_khung::cong(do_khung::AO_SONG, t);
        } else {
            // tóc/áo giữa chừng: theo xương; dựng vật lý (~3 s) cho từng hình trung gian là phí
            (self.toc_song.can_dat_lai, self.ao_song.can_dat_lai) = (true, true);
        }
        let kq: Vec<&KetQuaTang> = moi.values().collect();
        let d = self.dau_hieu_nghi(&moi); // Tách: tự lập lại khi hình nghỉ đổi, chỉ trên hình đã lên cảnh
        crate::tach::dong_bo(&self.du_an, &mut self.canh); // phép Tách của dự án → cảnh (hoàn tác / mở dự án tự đúng)
        self.canh.chia.dat_dau_hieu(d);
        self.canh.cap_nhat(&kq, bv);
        do_khung::cong(do_khung::CANH_LEN, t);
        if !self.canh.canh().vat.is_empty() {
            do_khung::moc("thân hiện");
        }
        self.bao_tre(&moi, Instant::now());
        if !self.dang_tinh() {
            self.do_thi.xong(TangId::Ve);
        }
        if crate::ghep::mat_nguon::co_mat_moi() {
            crate::nhat_ky_app::ly_do(|| "mặt 52 núm dựng xong (luồng nền)".into());
            self.canh.chia.co_mat_moi(); // hình nghỉ vùng môi đổi mà id lưới giữ: Tách lập lại bảng (một lần, sau khi hình lên)
            self.do_thi.danh_dau_tang(TangId::Than); // luồng nền dựng xong mặt 52 núm → tính lại
        }
        self.nhip_tham_so(); // tham số gói đổi (lệnh, hoàn tác, mở dự án…) → áp lại gói; TRƯỚC `gui_tho` để gửi ngay khung này
        self.gui_tho(); // lượt trước về đủ → gửi thế hệ đang chờ
        self.canh.co_nguoi = self.du_an.co_nguoi;
        self.canh.dat_ngoai_hinh(&self.du_an.ngoai_hinh);
        self.canh.xt.dong_bo_vat(&self.canh.vat);
        self.canh.chia.dong_bo_vat(&self.canh.vat); // vật liệu / hiện mới của khung này (cap_nhat chạy trước đã chép bản cũ)
        self.tu_vua_khung(); // đổi dáng mà chưa tự xoay máy → tự vừa khung (D38)
        self.canh.lenh_cam = self.lenh_cam_cho.take();
        if let Some(l) = self.canh.lenh_cam {
            self.theo_lenh_cam(l); // máy quay của bộ vẽ đổi theo lệnh → gizmo dùng máy HIỆN TẠI
        }
        self.cap_nhat_gizmo();
        let bay_gio = Instant::now();
        self.buoc_tu_luu(bay_gio);
        self.buoc_goi(bay_gio); // gói dữ liệu nạp nóng (`goi/`)
        self.buoc_shader(bay_gio, bv); // shader nạp nóng cho bản thử (`goi/shader.rs`)
        self.buoc_log_tre(bay_gio);
        self.canh.canh()
    }

    fn tieu_de(&self) -> String {
        crate::TEN_APP.into()
    }

    fn bieu_tuong(&self) -> Option<(Vec<u8>, u32, u32)> {
        Some((crate::BIEU_TUONG_RGBA.to_vec(), 64, 64))
    }

    fn chuot(&mut self, t: Tia, su_kien: SuKienChuot) -> bool {
        self.chuot_3d(t, su_kien)
    }
}

impl UngDungXuong {
    /// Dấu hiệu cho `ChiaCanh` khung này (`moi` = kết quả sắp lên cảnh). Tách tắt và không xem trước → mặc định, không
    /// tốn việc. `hoan`: đang kéo / chớp mắt / Than-Da-Vai chưa xong hoặc áo chưa lên cảnh. `cho` / `hien`: thế hệ
    /// gần nhất làm GanDa bẩn / thế hệ GanDa đang hiện (GanDa không bị đẩy thế hệ như Toc/Vai) — xem `ChiaCanh::hoan`.
    fn dau_hieu_nghi(&self, moi: &BTreeMap<TangId, KetQuaTang>) -> DauHieuNghi {
        if self.du_an.tach.is_none() && self.canh.xt.nhap.is_none() {
            return DauHieuNghi::default();
        }
        let ban = |t: TangId| self.do_thi.la_ban(t) && !self.bi_loi.contains(&t);
        let vai = self.cho_ve.contains_key(&TangId::Vai) || self.giua.contains(&TangId::Vai) || self.canh.cho_anh();
        let hoan = self.lich_su.dang_keo() || self.mat_song.dang_chop() || [TangId::Than, TangId::Da, TangId::Vai].into_iter().any(ban) || vai;
        let hien = moi.get(&TangId::GanDa).map(|k| k.the_he).max(self.canh.the_he_tang(TangId::GanDa)).unwrap_or(0);
        let cho = if self.bi_loi.contains(&TangId::GanDa) { 0 } else { self.do_thi.ban_tu(TangId::GanDa) };
        DauHieuNghi { nghi: dau_nghi(&self.du_an), hoan, cho, hien }
    }

    /// Kết quả đưa lên cảnh khung này. Lượt đang tính chưa về đủ → chưa đưa gì, để thân và đồ lót đổi trong CÙNG một khung
    /// (lệch một khung là lòi da). Cảnh chưa có thân thì đưa ngay cái đã có — trừ khi dự án có tóc mà tóc còn đang tính:
    /// thân lần đầu lên cùng khung với tóc (không bao giờ hiện nhân vật đầu trọc; tóc lỗi thì thôi chờ).
    fn lay_cho_ve(&mut self) -> BTreeMap<TangId, KetQuaTang> {
        let co_than = self.canh.the_he_tang(TangId::GanDa).is_some();
        if self.gui_khi_ranh && co_than && self.con_bay() {
            return BTreeMap::new();
        }
        let t = TangId::Toc;
        let co_toc = self.kho.get(&t).is_some_and(|k| !k.luoi.is_empty());
        if !co_than && self.du_an.toc.is_some() && self.co_may[t as usize] && self.do_thi.la_ban(t) && !self.bi_loi.contains(&t) && !co_toc {
            return BTreeMap::new();
        }
        std::mem::take(&mut self.cho_ve)
    }
}
