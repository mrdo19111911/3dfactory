//! Khởi chạy app từ dòng lệnh: đọc đối số, chọn tầng (thật / giả), bật tự lưu, mở cửa sổ (`xuong_ve::chay`).
//! `main.rs` chỉ gọi các hàm ở đây.
use crate::kieu::LoiApp;
use crate::tu_luu::{TuLuu, CHU_KY};
use crate::ung_dung::UngDungXuong;
use std::path::{Path, PathBuf};

/// Đối số dòng lệnh: `xuong-app [--gia] [--mo <tệp.xuong.json>] [--thu-vien <thư mục>] [--nguon <tệp.npz>]`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DoiSo {
    /// In cách dùng rồi thoát.
    pub tro_giup: bool,
    /// Dùng tầng giả (`gia::bo_tang_gia`) thay tầng thật.
    pub gia: bool,
    /// Tệp dự án mở lúc đầu.
    pub du_an: Option<PathBuf>,
    /// Tệp GLB để xem (GD-7.2).
    pub glb: Option<PathBuf>,
    /// Thư mục thư viện mẫu (vắng → biến `XUONG_THU_VIEN`, vắng nữa → bỏ qua).
    pub thu_vien: Option<PathBuf>,
    /// Tệp nguồn NGUON (npz newcharmorph) cho tầng thân thật (GD-7.1); vắng → nguồn giả của lõi.
    pub nguon: Option<PathBuf>,
    /// Đối số sai (vd tệp .glb/.vrm trần): `main` in ra và thoát mã 2.
    pub loi: Option<String>,
}

pub const CACH_DUNG: &str = "Cách dùng: xuong-app [--gia] [--mo <tệp.xuong.json>] [--thu-vien <thư mục>] [--nguon <tệp.npz>]\n  --gia       dùng tầng giả (không cần dữ liệu thật)\n  --mo        mở tệp dự án .xuong.json lúc đầu\n  --thu-vien  thư mục thư viện mẫu (không có thì dùng biến XUONG_THU_VIEN)\n  --nguon     tệp nguồn .npz cho thân thật\n  App chưa mở được tệp .glb (dùng xuong-xem để xem GLB); mở dự án bằng --mo.";

/// Đọc đối số (không gồm tên chương trình). Đối số lạ bắt đầu bằng `-` bị bỏ qua.
pub fn doi_so(ds: &[String]) -> DoiSo {
    let mut d = DoiSo::default();
    let mut it = ds.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "-h" | "--help" => d.tro_giup = true,
            "--gia" => d.gia = true,
            "--mo" => d.du_an = it.next().map(PathBuf::from),
            "--thu-vien" => d.thu_vien = it.next().map(PathBuf::from),
            "--nguon" => d.nguon = it.next().map(PathBuf::from),
            s if s.starts_with('-') => eprintln!("xuong-app: bỏ qua đối số lạ {s}"),
            s => {
                let thap = s.to_ascii_lowercase();
                if thap.ends_with(".glb") || thap.ends_with(".vrm") {
                    d.loi = Some(format!("app chưa mở được .glb ({s}); dùng xuong-xem"));
                } else if thap.ends_with(crate::tep::DUOI) {
                    d.du_an = Some(PathBuf::from(s)); // như --mo
                } else {
                    d.glb = Some(PathBuf::from(s));
                }
            }
        }
    }
    d
}

/// Thư mục gốc dữ liệu app: `~/.xuong/` (không biết thư mục nhà → `<tạm>/xuong`).
pub fn goc_mac_dinh() -> PathBuf {
    TuLuu::thu_muc_mac_dinh().and_then(|p| p.parent().map(PathBuf::from)).unwrap_or_else(|| std::env::temp_dir().join("xuong"))
}

/// Tệp log panic: `~/.xuong/xuong.log` (không biết thư mục nhà → thư mục tạm).
pub fn duong_log() -> PathBuf {
    let goc = TuLuu::thu_muc_mac_dinh().and_then(|p| p.parent().map(PathBuf::from)).unwrap_or_else(std::env::temp_dir);
    let _ = std::fs::create_dir_all(&goc);
    goc.join("xuong.log")
}

/// Nhân vật mặc định khi mở app không tham số (tính từ thư mục gốc dự án).
pub const NGUON_MAC_DINH: &str = r"newcharmorph\du_lieu\antonia_e.npz";

/// App nạp nhân vật mặc định `npz`; thiếu tệp hoặc lỗi nạp → vẫn mở (nguồn giả) + lỗi dễ hiểu trên bảng lỗi.
pub fn app_mac_dinh(npz: &Path) -> UngDungXuong {
    if npz.is_file() {
        return UngDungXuong::moi_tu_nguon(npz, None);
    }
    xuong_nhat_ky::buoc!("nguon", "khởi động: thiếu nhân vật mặc định {} → app không nguồn", npz.display());
    let mut u = UngDungXuong::moi(None);
    let noi_dung = format!("Không thấy nhân vật mặc định Antonia ở {} — bấm Mở… để chọn tệp.", npz.display());
    u.nhat_ky.ghi(&LoiApp::Tep { duong: npz.display().to_string(), noi_dung });
    u
}

/// Tệp tóc hiện sẵn khi mở app thật (người dùng chốt: "Tóc trắng xoã lệch").
pub const TEP_TOC_MO_DAU: &str = "white_hair_arraged_to_one_side_with_bones.glb";

/// Mã kiểu tóc hiện sẵn: kiểu có NGUỒN `TEP_TOC_MO_DAU` trong `NGUON_TOC_DA_CHOT` và có tệp trên đĩa
/// (dưới `goc` = gốc dự án). Thiếu một trong hai → `None` (để trọc như trước, không báo lỗi).
pub fn toc_mo_dau(goc: &Path) -> Option<String> {
    let n = xuong_toc::kieu::NGUON_TOC_DA_CHOT.iter().find(|n| n.tep.ends_with(TEP_TOC_MO_DAU))?;
    let id = TEP_TOC_MO_DAU.strip_suffix(".glb")?;
    goc.join(n.tep).is_file().then(|| id.to_string())
}

/// Đặt tóc hiện sẵn `id` cho app vừa dựng (không vào Hoàn tác, không "chưa lưu"). Lượt tính đầu đã gửi thợ lúc dựng
/// app (chưa có tóc) → đánh dấu Toc bẩn, không thì tóc chỉ hiện khi thân bị tính lại (vd mặt game về sau ~8 s). Gửi NGAY
/// (không chờ lượt đầu về): luồng nền gộp vào lượt đang chạy (dự án mới nhất), Toc tính song song chuỗi thân, không tầng
/// nào tính lại; cảnh giữ thân tới khi tóc về (`lay_cho_ve`).
pub fn dat_toc_mo_dau(u: &mut UngDungXuong, id: Option<String>) {
    if id.is_none() {
        return;
    }
    u.du_an.toc = id;
    u.do_thi.danh_dau_tang(crate::kieu::TangId::Toc);
    let (g, mut d) = (u.do_thi.the_he(), u.du_an.clone());
    u.phu_mat_song(&mut d);
    crate::nhat_ky_app::ly_do(|| format!("tóc mở đầu {:?} (XUONG_TOC)", u.du_an.toc));
    crate::nhat_ky_app::gui(g, &[crate::kieu::TangId::Toc], &[]);
    u.da_gui = Some(u.tho.gui_the_he(d, vec![crate::kieu::TangId::Toc], g));
}

/// Biến môi trường chỉ thư mục gói (`xuong_goi::tim_goc`; vắng → `<gốc dự án>/xuong/goi`).
pub const BIEN_GOI: &str = "XUONG_GOI";

/// Biến môi trường chỉ thư mục shader `.wgsl` nạp nóng (chỉ `dung_app` đọc; vắng → không nạp nóng).
pub const BIEN_SHADER: &str = "XUONG_SHADER_DIR";

/// Dựng app theo đối số (chưa mở cửa sổ) với dữ liệu ở `~/.xuong/` (= `dung_app_tai(d, &goc_mac_dinh())`) + thư mục
/// gói theo `XUONG_GOI` (NƠI DUY NHẤT đọc biến này; test dựng bằng `dung_app_tai` chỉ có gói nhúng).
pub fn dung_app(d: &DoiSo) -> UngDungXuong {
    // tóc tệp theo danh mục (G-3''; NƠI DUY NHẤT đọc tệp danh mục): `XUONG_TOC_TEP` = tệp khác, `=0` tắt; test dựng bằng
    // `dung_app_tai` không có. Đọc TRƯỚC khi dựng app: kho tóc có danh mục trước lần dựng tóc đầu (dự án mở lúc đầu)
    let tep = crate::ghep::toc_tep::duong(&crate::ghep::goc_du_an()).map(|p| {
        let (mut b, loi) = crate::ghep::toc_tep::doc_tep(&p);
        let lo = loi.as_deref().map_or(String::new(), |e| format!("; LỖI: {e}"));
        xuong_nhat_ky::buoc!("toc", "danh mục tóc tệp {}: {} kiểu, ẩn {} mã{lo}", p.display(), b.toc.len(), b.an.len());
        // mức nền chân tóc (P-4): `chan_toc.toml` cạnh danh mục, đi kèm danh mục tới kho tóc
        let (chan, loi_chan) = crate::ghep::chan_toc::doc_tep(&crate::ghep::chan_toc::duong(&p));
        b.chan_toc = chan;
        (p, b, loi, loi_chan)
    });
    let mut u = dung_app_voi(d, &goc_mac_dinh(), tep.as_ref().map(|t| t.1.clone()));
    if let Some((p, _, loi, loi_chan)) = tep {
        for noi_dung in loi.into_iter().chain(loi_chan) {
            u.nhat_ky.ghi(&LoiApp::Tep { duong: p.display().to_string(), noi_dung });
        }
    }
    // var_os: đường dẫn không phải Unicode vẫn dùng được; chuỗi rỗng coi như chưa đặt
    let bien = std::env::var_os(BIEN_GOI).filter(|v| !v.is_empty()).map(PathBuf::from);
    let (goc, loi) = xuong_goi::tim_goc(bien.as_deref(), Some(&crate::ghep::goc_du_an()));
    if let Some(t) = &loi {
        crate::goi::ghi_loi(&mut u.nhat_ky, t);
    }
    u.dat_goc_goi(goc);
    if let Some(sd) = std::env::var_os(BIEN_SHADER).filter(|v| !v.is_empty()).map(PathBuf::from) {
        if sd.is_dir() {
            u.dat_thu_muc_shader(Some(sd));
        } else {
            let noi_dung = format!("{BIEN_SHADER} không phải thư mục: nạp nóng shader tắt");
            u.nhat_ky.ghi(&LoiApp::Tep { duong: sd.display().to_string(), noi_dung });
        }
    }
    // thẻ Công cụ: plugin theo `XUONG_PLUGINS` (NƠI DUY NHẤT đọc biến này; `dung_app_tai` để rỗng)
    u.cong_cu = crate::cong_cu::CongCu::mo(std::env::var_os("XUONG_PLUGINS").filter(|v| !v.is_empty()).map(PathBuf::from));
    u
}

/// Dựng app theo đối số, mọi tệp của app nằm dưới `goc`:
/// - hook panic ghi `goc/xuong.log` (`loi::cai_hook_panic`; cài một lần/tiến trình, gọi lại chỉ đổi tệp);
///   nhật ký lỗi (bảng lỗi) cũng ghi nối vào tệp đó; dòng tóm tắt trễ (`DoTre::ghi_log`) mỗi 10 s có mẫu mới;
/// - tự lưu `goc/tu_luu/` mỗi `CHU_KY`; Ctrl+S khi dự án chưa có tệp → `goc/du_an/`;
/// - tầng thật/giả, mở dự án nếu có, quét thư viện mẫu nếu có thư mục.
pub fn dung_app_tai(d: &DoiSo, goc: &Path) -> UngDungXuong {
    dung_app_voi(d, goc, None)
}

/// `dung_app_tai` + danh mục tóc tệp `tep` đưa cho app (và kho tóc) ngay sau khi dựng nguồn.
fn dung_app_voi(d: &DoiSo, goc: &Path, tep: Option<crate::ghep::toc_tep::BangTocTep>) -> UngDungXuong {
    let _ = std::fs::create_dir_all(goc);
    let log = goc.join("xuong.log");
    crate::loi::cai_hook_panic(&log);
    let mut u = match (&d.nguon, d.gia) {
        (_, true) => UngDungXuong::gia(0),
        (Some(n), false) => UngDungXuong::moi_tu_nguon(n, d.glb.clone()),
        (None, false) if d.glb.is_some() => UngDungXuong::moi(d.glb.clone()),
        (None, false) => app_mac_dinh(&crate::ghep::goc_du_an().join(NGUON_MAC_DINH)),
    };
    if let Some(b) = tep {
        crate::goi::toc::dat_tep(&mut u, b);
    }
    u.xuat_nen.bat = true; // nút Xuất ghi tệp ở luồng riêng, giao diện không đứng
    u.hoi_duong = !d.gia; // hộp thoại hệ điều hành chỉ ở app thật (test/`--gia` dùng tên tự sinh)
    u.toc_song.bat = !d.gia; // tóc đung đưa chỉ ở app thật (test cũ giữ tóc cứng theo Head)
    u.mat_song.chop = !d.gia; // chớp mắt tự động chỉ ở app thật (test cũ không bị Mat bẩn định kỳ)
    u.canh.hien_xuong = d.gia; // xương vàng chỉ bật sẵn ở --gia/test; app thật mặc định tắt (khỏi che hình)
    u.nhat_ky.duong = Some(log.clone());
    u.log_tre = Some(log);
    u.thu_muc_du_an = Some(goc.join("du_an"));
    if !d.gia && d.du_an.is_none() && d.glb.is_none() && d.nguon.is_none() && crate::ghep::goc_du_an().join(NGUON_MAC_DINH).is_file() {
        // app thật, đường MẶC ĐỊNH (không tệp nhân vật ngoài, không tệp dự án, không rơi về nguồn giả): tóc hiện sẵn, đặt thẳng
        // (không qua Lenh::ChonToc → không vào Hoàn tác, không "chưa lưu")
        dat_toc_mo_dau(&mut u, toc_mo_dau(&crate::ghep::goc_du_an()));
    }
    u.bat_tu_luu(goc.join("tu_luu"), CHU_KY);
    if let Some(p) = &d.du_an {
        let _ = u.mo(p); // lỗi đã vào bảng lỗi
    }
    let bien = std::env::var_os(crate::ung_dung_thu_vien::BIEN_THU_VIEN);
    if let Some(goc) = crate::ung_dung_thu_vien::chon_thu_muc(d.thu_vien.as_deref(), bien) {
        u.nap_thu_vien(&goc);
    }
    u
}

/// Mở cửa sổ với app `u` (phải gọi từ luồng chính; luồng khác → lỗi, không mở cửa sổ).
pub fn chay_voi(u: UngDungXuong) -> Result<(), LoiApp> {
    let kq = xuong_ve::chay(Box::new(u));
    xuong_nhat_ky::buoc!("dong_app", "cửa sổ đã đóng: {}", kq.as_ref().map_or_else(|e| format!("LỖI {e}"), |()| "bình thường".into()));
    xuong_nhat_ky::xa_lap();
    kq.map_err(|e| LoiApp::Tep { duong: "cửa sổ".into(), noi_dung: e })
}

/// Chạy app với tầng thật, xem `tep` (nếu có).
pub fn chay(tep: Option<PathBuf>) -> Result<(), LoiApp> {
    chay_voi(dung_app(&DoiSo { glb: tep, ..Default::default() }))
}
