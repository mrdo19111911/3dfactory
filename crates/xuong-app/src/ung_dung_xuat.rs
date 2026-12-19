//! Nút "Xuất GLB…" / "Xuất VRM…" (`LenhXem::Xuat`): app tự chọn đường dẫn (KHÔNG mở hộp thoại hệ điều hành) rồi gọi
//! `xuat_tep` (`ung_dung_ghep.rs`). Thư mục: cạnh tệp dự án đang mở; chưa có tệp → `thu_muc_xuat` nếu đặt, không thì
//! `~/.xuong/xuat/`. Tên: `<tên dự án | tên nhân vật | "xuong">.<glb|vrm>`; trùng thì thêm `_2`, `_3`… — không bao giờ
//! ghi đè tệp có sẵn. Giao diện thật (`xuat_nen.bat`, xem `ung_dung_xuat_nen.rs`) ghi tệp ở luồng riêng; test/`xuong xuat` dùng
//! `xuat_dang` đồng bộ. Thành công → `thong_bao_xuat` (hiện ở bảng Thông tin); lỗi → nhật ký (bảng lỗi), tệp không ra.
use crate::kieu::LoiApp;
use crate::ghep::chia_xuat::ThongKeChia;
use crate::ghep::xuat::CachXuat;
use crate::ung_dung::UngDungXuong;
use crate::ung_dung_luu::thu_muc_du_an_mac_dinh;
use std::path::{Path, PathBuf};
use xuong_bang::kieu::DangXuat;

/// Số thứ tự tối đa thử khi tên bị trùng.
const MAX_SO: u32 = 9999;

/// `~/.xuong/xuat/` (cạnh `~/.xuong/du_an/`); không biết thư mục nhà → `<tạm>/xuong/xuat`.
pub fn thu_muc_xuat_mac_dinh() -> PathBuf {
    thu_muc_du_an_mac_dinh().parent().map_or_else(|| std::env::temp_dir().join("xuong"), Path::to_path_buf).join("xuat")
}

/// Tên gốc sạch (chỉ chữ/số/`_`/`-`, không rỗng) từ `s`; rỗng → "xuong". Trùng tên thiết bị Windows (CON, PRN, AUX, NUL,
/// COM1–9, LPT1–9, mọi kiểu hoa/thường) thì thêm `_` ("AUX" → "AUX_") để không ghi vào thiết bị.
pub fn ten_goc_sach(s: &str) -> String {
    let t: String = s.chars().map(|c| if c.is_alphanumeric() || c == '_' || c == '-' { c } else { '_' }).collect();
    let t = t.trim_matches('_');
    if t.is_empty() {
        "xuong".into()
    } else if crate::ghep::xuat::la_ten_goc_thiet_bi(t) {
        format!("{t}_")
    } else {
        t.to_string()
    }
}

/// Đường dẫn CHƯA tồn tại trong `thu_muc` cho `goc` + đuôi `duoi`. None = hết số thứ tự.
pub fn duong_xuat_moi(thu_muc: &Path, goc: &str, duoi: &str) -> Option<PathBuf> {
    let ten = |so: u32| if so == 1 { format!("{goc}.{duoi}") } else { format!("{goc}_{so}.{duoi}") };
    (1..=MAX_SO).map(|so| thu_muc.join(ten(so))).find(|p| !p.exists())
}

/// Chỉ tên tệp (dòng trạng thái ngắn, số tam giác + cờ "dừng ở trần" không bị cắt ở cửa sổ 1280 px).
pub(crate) fn ten_tep(p: &Path) -> String {
    p.file_name().map_or_else(|| p.display().to_string(), |t| t.to_string_lossy().into_owned())
}

/// Đoạn thông báo cho lần xuất có tách: ", tách: A → B tam giác" (+ " (tệp nặng)" nếu B > 300.000, + " (dừng ở trần)" nếu
/// bảng chia lúc xuất chạm trần: `cham_tran`); tắt → rỗng.
pub(crate) fn chu_chia(tk: Option<ThongKeChia>, cham_tran: bool) -> String {
    tk.map_or_else(String::new, |t| {
        let (a, b) = (xuong_bang::chia_nho::so_cham(t.tam.0), xuong_bang::chia_nho::so_cham(t.tam.1));
        format!(", tách: {a} → {b} tam giác{}{}", if t.tam.1 > 300_000 { " (tệp nặng)" } else { "" }, if cham_tran { " (dừng ở trần)" } else { "" })
    })
}

impl UngDungXuong {
    /// Cách xuất theo phép Tách của dự án (`du_an.tach`): có → `chia = Some(tham_so_tach)`. Đọc ở luồng giao diện, phép chia
    /// chạy ở luồng xuất (`xuat_byte_voi_chia`).
    pub(crate) fn cach_xuat_chia(&self) -> CachXuat {
        CachXuat { chia: self.du_an.tach.map(crate::tach::tham_so_tach), ..CachXuat::default() }
    }

    /// Thư mục xuất hiện hành (xem đầu tệp).
    pub fn thu_muc_xuat_hien_hanh(&self) -> PathBuf {
        let canh_du_an = self.duong_du_an.as_deref().and_then(Path::parent).filter(|p| !p.as_os_str().is_empty());
        canh_du_an.map(Path::to_path_buf).or_else(|| self.thu_muc_xuat.clone()).unwrap_or_else(thu_muc_xuat_mac_dinh)
    }

    /// Tên gốc của tệp xuất: tên tệp dự án (bỏ `.xuong.json`), không có thì tên nhân vật.
    pub(crate) fn ten_goc_xuat(&self) -> String {
        let tu_du_an = self.duong_du_an.as_deref().and_then(Path::file_name).and_then(|t| t.to_str()).map(|t| {
            t.strip_suffix(crate::tep::DUOI).or_else(|| t.rsplit_once('.').map(|(a, _)| a)).unwrap_or(t).to_string()
        });
        ten_goc_sach(&tu_du_an.or_else(|| self.nhan_vat_hien_tai().map(|n| n.ten.clone())).unwrap_or_default())
    }

    /// Xuất nhân vật hiện tại ra tệp MỚI (xem đầu tệp). Trả đường dẫn đã ghi. Lỗi đã vào nhật ký.
    pub fn xuat_dang(&mut self, dang: DangXuat) -> Result<PathBuf, LoiApp> {
        self.thong_bao_xuat = None;
        let tm = self.thu_muc_xuat_hien_hanh();
        let goc = self.ten_goc_xuat();
        let cach = self.cach_xuat_chia();
        let loi = |noi_dung: String| LoiApp::Tep { duong: tm.display().to_string(), noi_dung };
        let t0 = std::time::Instant::now();
        let kq = std::fs::create_dir_all(&tm).map_err(|e| loi(e.to_string())).and_then(|()| {
            let (nv, cd) = self.du_lieu_xuat().map_err(loi)?;
            let cd = cd.as_deref().map_or(&[][..], std::slice::from_ref);
            crate::ghep::xuat_moi::xuat_tep_moi_chia(&tm, &goc, dang.duoi(), &nv, cd, &cach)
                .map_err(|e| LoiApp::Tep { duong: tm.display().to_string(), noi_dung: e })
        });
        let (duong, kq, tk) = match kq {
            Ok(x) => x,
            Err(e) => {
                xuong_nhat_ky::buoc!("tep", "xuất {} vào {} LỖI: {e}", dang.duoi(), tm.display());
                self.nhat_ky.ghi(&e);
                return Err(e);
            }
        };
        xuong_nhat_ky::buoc!("tep", "xuất {} → {} ({} byte, {:.0} ms, chia: {tk:?})", dang.duoi(), duong.display(), kq.byte.len(), t0.elapsed().as_secs_f64() * 1e3);
        self.thong_bao_xuat = Some(format!("đã xuất {} ({} byte{})", ten_tep(&duong), kq.byte.len(), chu_chia(tk, tk.map_or(false, |t| t.cham_tran))));
        Ok(duong)
    }
}
