//! Nút Xuất ở giao diện thật chạy NỀN: bấm → kiểm dữ liệu (chỉ clone `Arc`) → luồng riêng tạo thư mục, chọn tên mới, dựng
//! byte và ghi tệp; giao diện không đứng. Kết quả về qua `nhan_xuat_nen` (mỗi khung, không chặn) → `thong_bao_xuat` /
//! bảng lỗi. Đang xuất mà bấm nữa → báo "đang xuất", không chạy chồng.
//! `bat` = false (mặc định, test) → nút chạy đồng bộ như `xuat_dang`; `dung_app_tai` (app thật) bật `bat`.
//! `hoi_duong` (app thật) → hộp "Lưu" của hệ điều hành trước (`hop_thoai::hoi`): huỷ → không làm gì; chọn → xuất nền đúng
//! đường đó (hộp đã hỏi ghi đè). Tóc/áo/biểu cảm vào tệp qua `du_lieu_xuat_kem` (lưu ý dễ hiểu nối sau thông báo).
use crate::ghep::xuat::{xuat_tep_voi_chia, CachXuat};
use crate::ghep::xuat_moi::xuat_tep_moi_chia;
use crate::ung_dung_xuat::{chu_chia, ten_tep};
use crate::hop_thoai::{hoi, HopTep};
use crate::kieu::LoiApp;
use crate::ung_dung::UngDungXuong;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::time::{Duration, Instant};
use xuong_bang::kieu::DangXuat;

/// Kết quả luồng xuất: thông báo thành công đã soạn sẵn.
type KqNen = Result<String, LoiApp>;
/// Kết quả hộp "Lưu": `Ok(None)` = huỷ.
type KqHop = Result<Option<PathBuf>, String>;

/// Trạng thái xuất nền của app.
#[derive(Default)]
pub struct XuatNen {
    /// true = nút Xuất chạy ở luồng riêng.
    pub bat: bool,
    cho: Option<Receiver<KqNen>>,
    hop: Option<(DangXuat, Receiver<KqHop>)>,
}

/// Chữ báo khi đang xuất.
pub const DANG_XUAT: &str = "đang xuất…";

/// Cỡ tệp dễ đọc: "3,4 MB" / "512 KB".
fn co_tep(byte: usize) -> String {
    if byte >= 1_000_000 {
        format!("{:.1} MB", byte as f64 / 1e6).replace('.', ",")
    } else {
        format!("{} KB", byte.div_ceil(1000))
    }
}

/// Nối lưu ý (nếu có) sau thông báo.
fn kem_luu_y(mut s: String, luu_y: &[String]) -> String {
    if !luu_y.is_empty() {
        s.push_str(". Lưu ý: ");
        s.push_str(&luu_y.join("; "));
    }
    s
}

impl UngDungXuong {
    /// Nút Xuất: có hộp thoại → hỏi chỗ lưu; không thì nền nếu `xuat_nen.bat`, không nữa thì đồng bộ.
    pub fn bam_xuat(&mut self, dang: DangXuat) {
        if self.hoi_duong {
            if self.dang_xuat_nen() {
                self.thong_bao_xuat = Some(format!("{DANG_XUAT} (chờ xong rồi bấm lại)"));
                return;
            }
            let ten_goi_y = self.ten_goc_xuat();
            self.xuat_nen.hop = Some((dang, hoi(HopTep::Luu { ten_goi_y, duoi: dang.duoi() })));
            self.thong_bao_xuat = Some("Đang chờ chọn chỗ lưu…".into());
        } else if self.xuat_nen.bat {
            self.xuat_nen_bat_dau(dang);
        } else {
            let _ = self.xuat_dang(dang); // lỗi đã vào nhật ký, thành công vào `thong_bao_xuat`
        }
    }

    /// Đang có lượt xuất chạy nền (hoặc đang chờ hộp "Lưu").
    pub fn dang_xuat_nen(&self) -> bool {
        self.xuat_nen.cho.is_some() || self.xuat_nen.hop.is_some()
    }

    /// Bắt đầu xuất nền (không chặn), tên tự sinh trong thư mục xuất. Đang xuất → chỉ báo, không chạy chồng.
    pub fn xuat_nen_bat_dau(&mut self, dang: DangXuat) {
        if self.dang_xuat_nen() {
            self.thong_bao_xuat = Some(format!("{DANG_XUAT} (chờ xong rồi bấm lại)"));
            return;
        }
        let (tm, goc) = (self.thu_muc_xuat_hien_hanh(), self.ten_goc_xuat());
        let cach = self.cach_xuat_chia(); // đọc `du_an.tach` ở luồng giao diện; phép chia chạy trong closure (luồng xuất)
        self.chay_nen(tm.clone(), move |nv, cd, luu_y| {
            std::fs::create_dir_all(&tm).map_err(|e| e.to_string())?;
            let (duong, k, tk) = xuat_tep_moi_chia(&tm, &goc, dang.duoi(), nv, cd, &cach)?;
            Ok(kem_luu_y(format!("đã xuất {} ({} byte{})", ten_tep(&duong), k.byte.len(), chu_chia(tk, tk.map_or(false, |t| t.cham_tran))), luu_y))
        });
    }

    /// Xuất nền ra đúng `duong` (người dùng đã chọn trong hộp "Lưu"; dạng theo nút bấm, ghi đè được).
    pub fn xuat_nen_vao(&mut self, dang: DangXuat, duong: PathBuf) {
        let cach = CachXuat { dang: Some(dang.duoi().into()), ..self.cach_xuat_chia() };
        self.chay_nen(duong.clone(), move |nv, cd, luu_y| {
            let (k, tk) = xuat_tep_voi_chia(&duong, nv, cd, &cach)?;
            Ok(kem_luu_y(format!("Đã xuất: {} ({}{})", ten_tep(&duong), co_tep(k.byte.len()), chu_chia(tk, tk.map_or(false, |t| t.cham_tran))), luu_y))
        });
    }

    /// Lấy dữ liệu xuất (lỗi → bảng lỗi) rồi chạy `viec` ở luồng riêng; `duong_loi` = đường hiện trong dòng lỗi.
    fn chay_nen<F>(&mut self, duong_loi: PathBuf, viec: F)
    where
        F: FnOnce(&xuong_kieu::kieu::NhanVat, &[xuong_kieu::kieu::ChuyenDong], &[String]) -> Result<String, String> + Send + 'static,
    {
        self.thong_bao_xuat = None;
        let (nv, cd, luu_y) = match self.du_lieu_xuat_kem() {
            Ok(d) => d,
            Err(noi_dung) => {
                self.nhat_ky.ghi(&LoiApp::Tep { duong: duong_loi.display().to_string(), noi_dung });
                return;
            }
        };
        xuong_nhat_ky::buoc!(
            "tep",
            "xuất nền bắt đầu → {}{} ({} đỉnh, {} xương, có chuyển động: {})",
            duong_loi.display(),
            if duong_loi.is_file() { " (tệp đã có: sẽ GHI ĐÈ)" } else { "" },
            nv.dinh.len(),
            nv.khung.so_xuong(),
            cd.is_some()
        );
        let (gui, nhan) = channel();
        let mo = std::thread::Builder::new().name("xuong-xuat".into()).spawn(move || {
            let cd = cd.as_deref().map_or(&[][..], std::slice::from_ref);
            let t0 = std::time::Instant::now();
            let kq = viec(&nv, cd, &luu_y);
            xuong_nhat_ky::buoc!("tep", "xuất nền xong sau {:.0} ms: {}", t0.elapsed().as_secs_f64() * 1e3, kq.as_ref().map_or_else(|e| format!("LỖI {e}"), Clone::clone));
            let kq = kq.map_err(|noi_dung| LoiApp::Tep { duong: duong_loi.display().to_string(), noi_dung });
            let _ = gui.send(kq);
        });
        match mo {
            Ok(_) => {
                self.xuat_nen.cho = Some(nhan);
                self.thong_bao_xuat = Some(DANG_XUAT.into());
            }
            Err(e) => self.nhat_ky.ghi(&LoiApp::Tep { duong: "luồng xuất".into(), noi_dung: e.to_string() }),
        }
    }

    /// Nhận kết quả hộp "Lưu" / xuất nền nếu đã xong (không chặn; mỗi khung gọi một lần). Lỗi → nhật ký, xong → `thong_bao_xuat`.
    pub fn nhan_xuat_nen(&mut self) {
        if let Some((dang, nhan)) = &self.xuat_nen.hop {
            let (dang, kq) = match nhan.try_recv() {
                Ok(kq) => (*dang, kq),
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => (*dang, Err("hộp chọn tệp đóng đột ngột".into())),
            };
            self.xuat_nen.hop = None;
            match kq {
                Ok(Some(duong)) => self.xuat_nen_vao(dang, duong),
                Ok(None) => self.thong_bao_xuat = Some("Đã huỷ xuất".into()),
                Err(e) => {
                    self.thong_bao_xuat = None;
                    self.nhat_ky.ghi(&LoiApp::Tep { duong: "hộp lưu tệp".into(), noi_dung: format!("không mở được hộp chọn chỗ lưu: {e}") });
                }
            }
            return;
        }
        let Some(nhan) = &self.xuat_nen.cho else { return };
        let kq = match nhan.try_recv() {
            Ok(kq) => kq,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Err(LoiApp::Tep { duong: "luồng xuất".into(), noi_dung: "luồng xuất dừng đột ngột".into() }),
        };
        self.xuat_nen.cho = None;
        match kq {
            Ok(tb) => self.thong_bao_xuat = Some(tb),
            Err(e) => {
                self.thong_bao_xuat = None;
                self.nhat_ky.ghi(&e);
            }
        }
    }

    /// CHỈ cho test/chụp: chờ lượt xuất nền xong, tối đa `han`. true = không còn lượt nào đang chạy.
    pub fn cho_xuat_nen_xong(&mut self, han: Duration) -> bool {
        let het = Instant::now() + han;
        while self.dang_xuat_nen() {
            self.nhan_xuat_nen();
            if Instant::now() >= het {
                return false;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        true
    }
}
