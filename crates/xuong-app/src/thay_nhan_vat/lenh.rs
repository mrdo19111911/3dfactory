//! Nối thay nhân vật vào app: nhận thẻ từ lượt công cụ, nút Thay / Giữ / Quay lại / Sinh lại xương, nhận nguồn dựng
//! xong (mỗi khung, không chặn), dữ liệu xem của bảng Dáng người. Nhật ký `buoc!` nhóm cong_cu / nguon / loi (T-6).
use super::{dong_chep, dung_nguon, ChoThay, KetQuaRa, KqDung, Viec};
use crate::kieu_ghep::NguonGhep;
use crate::ung_dung::UngDungXuong;
use std::sync::mpsc::{channel, TryRecvError};
use std::sync::Arc;
use std::time::{Duration, Instant};
use xuong_bang::kieu::LuoiTinhXem;
use xuong_chuyen_xuong::BaoCaoChuyen;

impl UngDungXuong {
    /// Lượt công cụ trả lưới: đặt thẻ chờ quyết (thẻ cũ, nếu có, nhường chỗ). KHÔNG thay.
    pub(crate) fn dat_cho_thay(&mut self, dung: String, ra: KetQuaRa) {
        let t = &ra.the;
        xuong_nhat_ky::buoc!("cong_cu", "kết quả {dung} CHỜ QUYẾT (không tự thay): {}; chú thích {:?}; ô Sinh lại xương {:?}; nhân vật gốc để chép: {}",
            t.so_lieu, t.chu_thich, t.sinh_xuong, ra.cu.as_ref().map_or("KHÔNG có".into(), |c| format!("{} đỉnh, {} xương", c.dinh.len(), c.khung.so_xuong())));
        self.thay.cho = Some(ChoThay { ra: Arc::new(ra), dung });
    }

    /// Nút `Thay nhân vật`: dựng nguồn mới ở luồng nền (đang dựng ⇒ bỏ qua).
    pub(crate) fn bam_thay(&mut self, sinh_xuong: bool) {
        let Some(c) = &self.thay.cho else { return xuong_nhat_ky::buoc!("cong_cu", "bấm Thay nhân vật: BỎ QUA (không có thẻ chờ)") };
        if self.thay.dang.is_some() {
            return xuong_nhat_ky::buoc!("cong_cu", "bấm Thay nhân vật: BỎ QUA (đang dựng)");
        }
        let sinh = sinh_xuong && c.ra.cu.is_some() && c.ra.the.sinh_xuong.is_some();
        xuong_nhat_ky::buoc!("cong_cu", "người dùng chọn THAY nhân vật bằng {} (sinh lại xương: {sinh})", c.ra.tep.display());
        let ra = c.ra.clone();
        self.chay_dung(Viec::Thay, ra, sinh);
        self.dat_dang_thay(true);
    }

    /// Nút `Giữ nhân vật`: bỏ thẻ, tệp kết quả vẫn còn.
    pub(crate) fn bam_giu(&mut self) {
        let Some(c) = self.thay.cho.take() else { return };
        xuong_nhat_ky::buoc!("cong_cu", "người dùng chọn GIỮ nhân vật; tệp kết quả còn ở {}", c.ra.tep.display());
        self.thong_bao_xuat = Some(format!("Đã giữ nhân vật; kết quả vẫn ở {}", c.ra.tep.display()));
        self.sua_the(|t| *t = None);
    }

    /// Nút `Sinh lại xương` (bảng Dáng người): chép xương cho lưới tĩnh đang xem; không có nhân vật gốc ⇒ báo, không làm.
    pub(crate) fn bam_sinh_lai_xuong(&mut self) {
        let Some(ra) = self.thay.tinh.clone().filter(|r| r.cu.is_some()) else {
            self.thong_bao_xuat = Some(crate::thay_nhan_vat::KHONG_GOC.into());
            return xuong_nhat_ky::buoc!("cong_cu", "bấm Sinh lại xương: không có nhân vật gốc để chép");
        };
        if self.thay.dang.is_none() {
            xuong_nhat_ky::buoc!("cong_cu", "bấm Sinh lại xương cho {}", ra.tep.display());
            self.chay_dung(Viec::SinhLai, ra, true);
        }
    }

    /// Nút `Quay lại nhân vật cũ`.
    pub(crate) fn bam_quay_lai(&mut self) {
        if self.tra_nhan_vat_cu("bấm Quay lại nhân vật cũ") {
            self.thong_bao_xuat = Some("Đã quay lại nhân vật cũ".into());
        }
    }

    fn chay_dung(&mut self, viec: Viec, ra: Arc<KetQuaRa>, sinh: bool) {
        let (gui, nhan) = channel::<KqDung>();
        let kq = std::thread::Builder::new().name("xuong-thay-nhan-vat".into()).spawn(move || {
            let t0 = Instant::now();
            let kq = dung_nguon(&ra, sinh);
            xuong_nhat_ky::buoc!("cong_cu", "dựng nhân vật mới ({viec:?}, sinh xương {sinh}): {:.0} ms, {}", t0.elapsed().as_secs_f64() * 1e3, kq.as_ref().map_or_else(|e| format!("LỖI: {e}"), |_| "xong".into()));
            let _ = gui.send((viec, ra, kq));
        });
        match kq {
            Ok(_) => self.thay.dang = Some(nhan),
            Err(e) => self.thong_bao_xuat = Some(format!("Không thay được nhân vật: không tạo được luồng ({e})")),
        }
    }

    fn dat_dang_thay(&mut self, dang: bool) {
        self.sua_the(|t| t.iter_mut().for_each(|t| t.dang_thay = dang));
    }

    /// Sửa thẻ kết quả (bản gốc của công cụ) rồi chép sang `xem.cong_cu` ngay (khỏi chờ khung sau).
    fn sua_the(&mut self, f: impl FnOnce(&mut Option<xuong_bang::kieu::TheThayXem>)) {
        if let Some(k) = &mut self.cong_cu.xem.ket_qua {
            f(&mut k.the);
        }
        self.xem.cong_cu = self.cong_cu.xem.clone();
    }

    /// Mỗi khung: nhận nguồn dựng xong (không chặn).
    pub(crate) fn nhan_thay(&mut self) {
        let Some(rx) = &self.thay.dang else { return };
        let (viec, ra, kq) = match rx.try_recv() {
            Ok(v) => v,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => {
                self.thay.dang = None;
                self.dat_dang_thay(false);
                self.thong_bao_xuat = Some("Không thay được nhân vật: luồng dựng dừng đột ngột".into());
                return xuong_nhat_ky::buoc!("loi", "luồng dựng nhân vật mới dừng đột ngột");
            }
        };
        self.thay.dang = None;
        self.dat_dang_thay(false);
        match kq {
            Err(t) => {
                xuong_nhat_ky::buoc!("loi", "KHÔNG thay nhân vật ({viec:?}): {t}; thẻ còn nguyên");
                self.thong_bao_xuat = Some(format!("Không thay được nhân vật: {t}"));
            }
            Ok((n, bc)) => self.ap_nguon_moi(viec, ra, n, bc),
        }
    }

    /// Đặt nguồn vừa dựng: Thay ⇒ tự lưu + cất nhân vật cũ vào ngăn; Sinh lại ⇒ chỉ thay lưới tĩnh đang xem (ngăn giữ nguyên).
    fn ap_nguon_moi(&mut self, viec: Viec, ra: Arc<KetQuaRa>, n: NguonGhep, bc: Option<BaoCaoChuyen>) {
        let mut ngan = std::mem::take(&mut self.thay.ngan);
        if viec == Viec::Thay {
            if let Some(tl) = &mut self.tu_luu {
                match tl.luu_ngay(Instant::now(), &self.du_an) {
                    Ok(p) => xuong_nhat_ky::buoc!("tep", "tự lưu trước khi thay nhân vật → {p:?}"),
                    Err(e) => xuong_nhat_ky::buoc!("loi", "tự lưu trước khi thay nhân vật LỖI: {e:?}"),
                }
            }
            let cu = self.cat_nhan_vat();
            xuong_nhat_ky::buoc!("nguon", "CẤT nhân vật cũ vào ngăn (lịch sử {} bước; ngăn thành {})", cu.so_buoc_lui(), ngan.len() + 1);
            ngan.push(cu);
        }
        if let Some(b) = &bc {
            xuong_nhat_ky::buoc!("cong_cu", "chép xương: {} đỉnh, lệch p99 {:.3} mm, max {:.3} mm, {} đỉnh xa, {:.0} ms", b.so_dinh, b.lech_p99_mm, b.lech_max_mm, b.so_dinh_xa, b.ms);
        }
        crate::nhat_ky_nguon::dat_ly_do(|| format!("{viec:?} nhân vật bằng kết quả công cụ {}", ra.tep.display()));
        self.doi_nguon(n);
        self.thay.ngan = ngan;
        self.thay.tinh = Some(ra.clone());
        if viec == Viec::Thay {
            self.thay.cho = None;
        }
        self.sua_the(|t| if viec == Viec::Thay { *t = None }); // `doi_nguon` dựng lại `xem`: chép thẻ công cụ sang ngay
        let mut tb = vec![if viec == Viec::Thay { "Đã thay nhân vật (Hoàn tác để quay lại)".to_string() } else { "Đã sinh lại xương".to_string() }];
        tb.extend(bc.as_ref().and_then(dong_chep));
        tb.extend(ra.dong_mau.clone().filter(|_| viec == Viec::Thay));
        self.thong_bao_xuat = Some(tb.join(" · "));
    }

    /// Dữ liệu bảng Dáng người khi nguồn là lưới tĩnh; số bước hoàn tác hiển thị (+1 khi còn nhân vật cũ để trả).
    pub(crate) fn dong_bo_xem_thay(&mut self) {
        let t = &self.thay;
        let x = &mut self.xem;
        x.tao_than.luoi_tinh = t.la_tinh.then(|| LuoiTinhXem {
            co_nhan_vat_cu: !t.ngan.is_empty(),
            sinh_xuong: (x.thong_tin.so_xuong == 0).then(|| t.tinh.as_ref().is_some_and(|r| r.cu.is_some())),
        });
        x.thong_tin.so_buoc_lui += usize::from(!t.ngan.is_empty());
    }

    /// CHỈ cho test: chờ nguồn dựng xong và đã đặt, tối đa `han`. true = xong.
    pub fn cho_thay_xong(&mut self, han: Duration) -> bool {
        let het = Instant::now() + han;
        while self.thay.dang.is_some() {
            if Instant::now() >= het {
                return false;
            }
            std::thread::sleep(Duration::from_millis(2));
            self.nhan_thay();
        }
        true
    }
}
