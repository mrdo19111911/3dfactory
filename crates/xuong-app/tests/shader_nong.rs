//! Nạp nóng shader (`src/goi/shader.rs`): app dựng trong tiến trình (tầng giả, không cửa sổ), bộ vẽ giả ghi lại mỗi
//! lần `dung_lai_shader` kèm nguồn. Nhịp điều khiển bằng `Instant` tự cộng `Duration`, không ngủ thật.
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use xuong_app::kieu::LuoiVe;
use xuong_app::ung_dung::UngDungXuong;
use xuong_kieu::kieu::{AnhRgba8, Vec3};
use xuong_ve::kieu::{BoVe, IdAnh, IdLuoi, NguonShader};

/// Bộ vẽ giả: ghi nguồn mỗi lần gọi; kết quả lấy từ `kich_ban` (hết thì `Ok(true)`).
#[derive(Default)]
struct Gia {
    goi: Vec<NguonShader>,
    kich_ban: VecDeque<Result<bool, String>>,
}

impl BoVe for Gia {
    fn tai_luoi(&mut self, _l: &LuoiVe) -> IdLuoi {
        0
    }
    fn ghi_dinh(&mut self, _id: IdLuoi, _dau: u32, _vi_tri: &[Vec3], _phap: &[Vec3]) {}
    fn tai_anh(&mut self, _a: &AnhRgba8) -> IdAnh {
        0
    }
    fn bo(&mut self, _id: IdLuoi) {}
    fn bo_anh(&mut self, _id: IdAnh) {}
    fn dung_lai_shader(&mut self, nguon: &NguonShader) -> Result<bool, String> {
        self.goi.push(nguon.clone());
        self.kich_ban.pop_front().unwrap_or(Ok(true))
    }
}

fn thu_muc(ten: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("xuong_shader_nong_{ten}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn app(sd: Option<&Path>) -> UngDungXuong {
    let mut u = UngDungXuong::gia(0);
    u.dat_thu_muc_shader(sd.map(Path::to_path_buf));
    u
}

fn ghi(sd: &Path, ten: &str, nd: &[u8]) {
    std::fs::write(sd.join(format!("{ten}.wgsl")), nd).unwrap();
}

/// Mốc thời gian `ms` mili giây sau `t0`.
fn sau(t0: Instant, ms: u64) -> Instant {
    t0 + Duration::from_millis(ms)
}

#[test]
fn khong_thu_muc_khong_bao_gio_goi() {
    let mut u = app(None);
    let mut bv = Gia::default();
    let t0 = Instant::now();
    for i in 0..5 {
        u.buoc_shader(sau(t0, i * 600), &mut bv);
    }
    assert!(bv.goi.is_empty());
}

#[test]
fn nhip_dau_goi_mot_lan_khong_doi_khong_goi_lai() {
    let sd = thu_muc("dau");
    ghi(&sd, "da", b"fn a() {}");
    let (mut u, mut bv, t0) = (app(Some(&sd)), Gia::default(), Instant::now());
    u.buoc_shader(t0, &mut bv);
    assert_eq!(bv.goi.len(), 1);
    assert_eq!(bv.goi[0].len(), 1);
    assert_eq!(bv.goi[0]["da"], "fn a() {}");
    for i in 1..4 {
        u.buoc_shader(sau(t0, i * 600), &mut bv);
    }
    assert_eq!(bv.goi.len(), 1, "không đổi → không gọi lại");
    assert_eq!(u.nhat_ky.so_loi(), 0);
    std::fs::remove_dir_all(&sd).ok();
}

#[test]
fn thu_muc_trong_khong_goi() {
    let sd = thu_muc("trong");
    let (mut u, mut bv, t0) = (app(Some(&sd)), Gia::default(), Instant::now());
    u.buoc_shader(t0, &mut bv);
    assert!(bv.goi.is_empty());
    std::fs::remove_dir_all(&sd).ok();
}

#[test]
fn sua_tep_goi_lai_voi_du_ca_hai_tep() {
    let sd = thu_muc("sua");
    ghi(&sd, "da", b"da1");
    ghi(&sd, "toc", b"toc1");
    let (mut u, mut bv, t0) = (app(Some(&sd)), Gia::default(), Instant::now());
    u.buoc_shader(t0, &mut bv);
    ghi(&sd, "da", b"da hai dai hon");
    u.buoc_shader(sau(t0, 100), &mut bv);
    assert_eq!(bv.goi.len(), 1, "chưa đủ 0,5 s: chưa dò");
    u.buoc_shader(sau(t0, 600), &mut bv);
    assert_eq!(bv.goi.len(), 2);
    assert_eq!(bv.goi[1].len(), 2, "nguồn gửi đi có cả hai tệp");
    assert_eq!(bv.goi[1]["da"], "da hai dai hon");
    assert_eq!(bv.goi[1]["toc"], "toc1");
    std::fs::remove_dir_all(&sd).ok();
}

#[test]
fn xoa_tep_goi_lai_khong_con_tep_do() {
    let sd = thu_muc("xoa");
    ghi(&sd, "da", b"da1");
    ghi(&sd, "toc", b"toc1");
    let (mut u, mut bv, t0) = (app(Some(&sd)), Gia::default(), Instant::now());
    u.buoc_shader(t0, &mut bv);
    std::fs::remove_file(sd.join("da.wgsl")).unwrap();
    u.buoc_shader(sau(t0, 600), &mut bv);
    assert_eq!(bv.goi.len(), 2);
    assert_eq!(bv.goi[1].keys().collect::<Vec<_>>(), ["toc"]);
    std::fs::remove_dir_all(&sd).ok();
}

#[test]
fn loi_chi_mot_dong_roi_cho_tep_doi() {
    let sd = thu_muc("loi");
    ghi(&sd, "da", b"hong");
    let (mut u, mut bv, t0) = (app(Some(&sd)), Gia::default(), Instant::now());
    bv.kich_ban.push_back(Err("da.wgsl: sai".into()));
    u.buoc_shader(t0, &mut bv);
    assert_eq!(u.nhat_ky.so_loi(), 1);
    for i in 1..4 {
        u.buoc_shader(sau(t0, i * 600), &mut bv);
    }
    assert_eq!(bv.goi.len(), 1, "không dựng lại khi tệp chưa đổi");
    assert_eq!(u.nhat_ky.so_loi(), 1, "không báo thêm");
    ghi(&sd, "da", b"da da sua lai dung");
    u.buoc_shader(sau(t0, 5000), &mut bv);
    assert_eq!(bv.goi.len(), 2, "tệp đổi → thử lại");
    assert_eq!(u.nhat_ky.so_loi(), 1);
    std::fs::remove_dir_all(&sd).ok();
}

#[test]
fn chua_xong_thi_khung_ke_goi_lai() {
    let sd = thu_muc("cho");
    ghi(&sd, "da", b"da1");
    let (mut u, mut bv, t0) = (app(Some(&sd)), Gia::default(), Instant::now());
    bv.kich_ban.extend([Ok(false), Ok(false)]);
    u.buoc_shader(t0, &mut bv);
    u.buoc_shader(sau(t0, 16), &mut bv);
    u.buoc_shader(sau(t0, 32), &mut bv);
    assert_eq!(bv.goi.len(), 3, "gọi lại mỗi khung cho tới Ok(true)");
    assert!(bv.goi.iter().all(|n| n["da"] == "da1"));
    u.buoc_shader(sau(t0, 48), &mut bv);
    u.buoc_shader(sau(t0, 700), &mut bv);
    assert_eq!(bv.goi.len(), 3, "đã áp xong → thôi");
    std::fs::remove_dir_all(&sd).ok();
}

#[test]
fn tep_la_bi_bo_qua() {
    let sd = thu_muc("la");
    ghi(&sd, "khong_co_ten_nay", b"x");
    std::fs::write(sd.join("da.txt"), b"x").unwrap();
    let (mut u, mut bv, t0) = (app(Some(&sd)), Gia::default(), Instant::now());
    u.buoc_shader(t0, &mut bv);
    ghi(&sd, "khong_co_ten_nay", b"doi roi");
    u.buoc_shader(sau(t0, 600), &mut bv);
    assert!(bv.goi.is_empty());
    std::fs::remove_dir_all(&sd).ok();
}

#[test]
fn khong_utf8_nhip_hai_moi_bao() {
    let sd = thu_muc("utf8");
    ghi(&sd, "da", &[0xff, 0xfe, 0xfd]);
    let (mut u, mut bv, t0) = (app(Some(&sd)), Gia::default(), Instant::now());
    u.buoc_shader(t0, &mut bv);
    assert_eq!(u.nhat_ky.so_loi(), 0, "nhịp 1 chưa báo");
    u.buoc_shader(sau(t0, 600), &mut bv);
    assert_eq!(u.nhat_ky.so_loi(), 1, "nhịp 2 báo một dòng");
    assert!(u.nhat_ky.xem().loi[0].noi_dung.contains("da.wgsl"));
    u.buoc_shader(sau(t0, 1200), &mut bv);
    assert_eq!(u.nhat_ky.so_loi(), 1);
    assert!(bv.goi.is_empty());
    std::fs::remove_dir_all(&sd).ok();
}
