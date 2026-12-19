//! Hàm phụ dùng chung của `kiem_gd_xuat_nut` (chỉ dời từ file gốc).

use crate::gd_7_chung::*;
use crate::kiem_gd7_chung::*;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use xuong_app::kieu::Lenh;
use xuong_app::ung_dung::UngDungXuong;
use xuong_bang::cai_dat::BangCaiDat;
use xuong_bang::chay_thu::{bam, chay_bang, ctx_moi, dau_vao};
use xuong_bang::kieu::XemCaiDat;

pub fn thu(ten: &str) -> PathBuf {
    static DEM: AtomicU32 = AtomicU32::new(0);
    let p = std::env::temp_dir().join(format!("kiem9_nut_{}_{}_{ten}", std::process::id(), DEM.fetch_add(1, Ordering::Relaxed)));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

pub fn tep_trong(p: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(p).map(|d| d.map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default();
    v.sort();
    v
}

pub fn app_xuat(nv: xuong_kieu::kieu::NhanVat, thu_muc: &Path) -> UngDungXuong {
    let mut u = app_nv(nv);
    u.thu_muc_xuat = Some(thu_muc.to_path_buf());
    assert!(u.cho_tinh_xong(HAN), "{:?}", u.nhat_ky.xem());
    u
}

pub fn loi_vrm(byte: &[u8]) -> Vec<String> {
    xuong_kiem_vrm::chay::kiem_byte(byte).into_iter().filter(|l| l.muc == xuong_kiem_vrm::kieu::Muc::Loi).map(|l| format!("{l:?}")).collect()
}

/// Phiên bảng thật: vẽ `BangCaiDat` theo `u.xem.cai_dat`, bấm nút theo chữ, trả lệnh phát ra.
pub struct Bam {
    ctx: egui::Context,
    b: BangCaiDat,
    k: usize,
}

impl Bam {
    pub fn moi() -> Self {
        Bam { ctx: ctx_moi(), b: BangCaiDat::default(), k: 0 }
    }
    fn khung(&mut self, xem: &XemCaiDat, sk: Vec<egui::Event>) -> Vec<Lenh> {
        self.k += 1;
        chay_bang(&self.ctx, &mut self.b, xem, dau_vao(1280.0, 800.0, sk, self.k as f64 / 60.0)).lenh
    }
    pub fn bam_chu(&mut self, u: &mut UngDungXuong, chu: &str) -> Vec<Lenh> {
        u.dong_bo_xem();
        let xem = u.xem.cai_dat.clone();
        self.khung(&xem, vec![]);
        self.khung(&xem, vec![]);
        let o = self.b.vi_tri.lay(chu).unwrap_or_else(|| panic!("không thấy nút {chu}")).center();
        let mut ra = Vec::new();
        for sk in bam(o).into_iter().chain([vec![]]) {
            ra.extend(self.khung(&xem, sk));
        }
        ra
    }
}