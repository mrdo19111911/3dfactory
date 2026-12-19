//! Trợ giúp chung cho test tác giả của nút Cài đặt & xuất (người có xương phụ, máy lỗi theo ý muốn, thư mục tạm).
#![allow(dead_code)]
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;
use xuong_app::gia_ghep::MayNguoiCoDinh;
use xuong_app::kieu_ghep::NguonGhep;
use xuong_app::ung_dung::UngDungXuong;
use xuong_kieu::kieu::{LoiKieu, MayHinhNguoi, NhanVat, ThanhTruot, TuyChonDung, Vec3};

/// Thư mục tạm riêng của một test (xoá nếu có sẵn rồi tạo lại).
pub fn thu_muc(ten: &str) -> PathBuf {
    static DEM: AtomicU32 = AtomicU32::new(0);
    let p = std::env::temp_dir().join(format!("xuong_tg_nut_{}_{}_{ten}", std::process::id(), DEM.fetch_add(1, Ordering::Relaxed)));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

/// Người giả VRM + xương phụ mặc định của DA (có `ghi_chu["xuong_phu"]`).
pub fn nguoi_phu() -> NhanVat {
    let nv = xuong_vrm::gia::nhan_vat_a();
    let p = xuong_phu::cau_hinh::them_mac_dinh(&nv).expect("thêm xương phụ vào người giả");
    assert!(p.ghi_chu.contains_key("xuong_phu"), "DA phải ghi luật vào ghi_chu");
    assert!(p.khung.so_xuong() > nv.khung.so_xuong(), "phải có xương phụ");
    p
}

/// App cố định trên `nv`, đã tính xong, xuất vào `thu_muc`.
pub fn app_voi(nv: NhanVat, thu_muc: PathBuf) -> UngDungXuong {
    let mut u = UngDungXuong::moi_ghep(NguonGhep::gia_voi(Box::new(MayNguoiCoDinh(nv)), "tác giả"), None);
    u.thu_muc_xuat = Some(thu_muc);
    assert!(u.cho_tinh_xong(std::time::Duration::from_secs(30)), "{:?}", u.nhat_ky.xem());
    u
}

/// Máy một thanh "x" (đổi khung xương); `hong` bật → `dung_nhan_vat` trả lỗi.
pub struct MayHong {
    pub nv: NhanVat,
    pub thanh: Vec<ThanhTruot>,
    pub hong: Arc<AtomicBool>,
}

impl MayHong {
    pub fn moi(nv: NhanVat) -> (Self, Arc<AtomicBool>) {
        let hong = Arc::new(AtomicBool::new(false));
        let t = ThanhTruot { ten: "x".into(), nho_nhat: 0.0, lon_nhat: 1.0, mac_dinh: 0.0, nhom: "t".into() };
        (MayHong { nv, thanh: vec![t], hong: hong.clone() }, hong)
    }
}

impl MayHinhNguoi for MayHong {
    fn thanh(&self) -> &[ThanhTruot] {
        &self.thanh
    }
    fn gia_tri(&self, _k: usize) -> f32 {
        0.0
    }
    fn dat_thanh(&mut self, _k: usize, _x: f32) {}
    fn thanh_doi_xuong(&self, _k: usize) -> bool {
        true
    }
    fn tam(&self) -> &[[u32; 3]] {
        &self.nv.tam
    }
    fn luoi_nghi(&self, ra: &mut Vec<Vec3>) {
        ra.clear();
        ra.extend_from_slice(&self.nv.dinh);
    }
    fn dung_nhan_vat(&self, _tc: &TuyChonDung) -> Result<NhanVat, LoiKieu> {
        if self.hong.load(Ordering::SeqCst) {
            Err(LoiKieu::TenTrung("máy giả cố ý hỏng".into()))
        } else {
            Ok(self.nv.clone())
        }
    }
}

/// Số tệp trong thư mục.
pub fn dem_tep(p: &std::path::Path) -> usize {
    std::fs::read_dir(p).map_or(0, |d| d.count())
}
