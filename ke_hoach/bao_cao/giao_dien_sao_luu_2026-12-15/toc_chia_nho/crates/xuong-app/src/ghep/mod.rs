//! Ghép các miền thành tầng (`MayTang`). Mỗi file một tầng/nhóm tầng, một mục chủ:
//! than (GD-7.1), da (GD-7.3), mat (GD-7.4), toc_vai (GD-7.5), dong + dong_clip + xuat (GD-7.6).
//! Tầng `Ve` không có máy: app dựng cảnh từ kết quả các tầng (`canh.rs`).
//! Nguồn miền gom ở `kieu_ghep::NguonGhep` (giả: `NguonGhep::gia()`; thật: `nguon_tu_tep`).
use crate::kieu::{MayTang, XemBoCuc};
use crate::kieu_ghep::NguonGhep;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use xuong_bang::kieu::ThanhXem;

pub mod da;
pub mod do_lot;
pub mod do_lot_che;
pub mod do_lot_glb;
pub mod do_lot_kc;
pub mod go_bo;
pub mod dong;
pub mod dong_clip;
pub mod mat;
pub mod mat_mi;
pub mod long_mu;
pub mod mat_mi_soi;
pub mod quang_nguc;
pub mod mat_nguon;
pub mod mau_ao;
pub mod mac_san_glb;
pub mod may_san_glb;
pub mod nguon_glb;
pub mod nhan_ten;
pub mod phan_glb;
pub(crate) mod phan_glb_ve;
pub mod than;
pub mod toc_vai;
pub mod toc_tep;
pub mod toc_that;
pub mod toc_xuyen_tam;
pub mod chan_toc;
pub mod tu_the_gan;
pub mod vai_glb;
pub(crate) mod vai_gop;
pub mod vai_that;
pub mod vat_lieu_tep;
pub mod xuat;
pub mod xuat_ao;
pub mod xuat_gop;
pub mod xuat_mat;
pub mod xuat_moi;
pub mod chia_da;
pub mod chia_hinh;
pub mod chia_xuat;

/// Thư mục gốc dự án (dữ liệu tóc/vải/mặt, nhân vật mặc định): biến `SP4_GOC`, vắng → `D:\single-person-v4`.
pub fn goc_du_an() -> PathBuf {
    std::env::var_os("SP4_GOC").map(PathBuf::from).unwrap_or_else(|| r"D:\single-person-v4".into())
}

/// Bộ máy mọi tầng tính được (trừ `Ve`) trên nguồn GIẢ (`NguonGhep::gia()`), theo thứ tự tính.
pub fn tat_ca() -> Vec<Box<dyn MayTang>> {
    tat_ca_voi(NguonGhep::gia())
}

/// Bộ máy mọi tầng trên nguồn `n` (máy người dùng chung cho Than + Xuong).
pub fn tat_ca_voi(n: NguonGhep) -> Vec<Box<dyn MayTang>> {
    let may: than::MayChung = Arc::new(Mutex::new(n.may_nguoi));
    let mut toc = n.toc;
    if let Some(p) = &n.phan_mat {
        // G-9: đỉnh hai cầu mắt (tam giác làm phẳng) cho bước "chồng theo mắt" của kho tóc
        toc.dat_dinh_mat(p.tam[1].iter().flatten().copied().collect());
    }
    vec![
        Box::new(than::TangThan { may: may.clone() }),
        Box::new(than::TangXuong { may, tuy_chon: n.tuy_chon }),
        Box::new(da::TangDa::default()),
        Box::new(mat::TangMat::default()),
        Box::new(toc_vai::TangToc { kho: toc }),
        Box::new(toc_vai::TangVai { kho: n.vai, mau: Default::default(), che: None, tep: n.phan_tep.clone() }),
        Box::new(dong::TangDong::moi(n.clip)),
        Box::new(da::TangGanDa { phan: n.phan_mat, tep: n.phan_tep }),
    ]
}

/// Danh mục cho các bảng từ nguồn (thanh thân, 52 núm ARKit, tóc, đồ, clip). Cây xương điền khi tầng Xuong xong.
pub fn danh_muc(n: &NguonGhep) -> XemBoCuc {
    let mut x = XemBoCuc::default();
    x.tao_than.thanh = n
        .may_nguoi
        .thanh()
        .iter()
        .map(|t| ThanhXem {
            ten: t.ten.clone(),
            nhom: t.nhom.clone(),
            min: t.nho_nhat,
            max: t.lon_nhat,
            mac_dinh: t.mac_dinh,
            gia_tri: t.mac_dinh,
        })
        .collect();
    xuong_bang::ten_viet::xep_thanh(&mut x.tao_than.thanh);
    x.tao_mat.num = mat::danh_muc_num();
    x.chon_toc.kieu = n.toc.danh_muc();
    x.chon_do.mon = n.vai.danh_muc();
    x.chuyen_dong.clip = n.clip.danh_muc();
    x.chuyen_dong.toc_do = 1.0;
    x.dong_thoi_gian.fps = dong_clip::FPS as f32;
    x.thong_tin.tep = n.mo_ta.clone();
    x
}

/// Nguồn THẬT của NGUON: nạp `tep` (npz newcharmorph) → `xuong_nguon::kieu::MayHinh`; clip = 7 động tác DONG;
/// tóc/vải vẫn là TẦNG GIẢ. Gọi ở luồng chính lúc mở app (tiêu chí GD-7.1: ≤ 3 s, đo trên máy người dùng).
pub fn nguon_tu_tep(tep: &Path) -> Result<NguonGhep, String> {
    let nv = xuong_nguon::doc_ncm::nap(tep).map_err(|e| format!("nạp {}: {e}", tep.display()))?;
    let goc = goc_du_an();
    let mat = xuong_nguon::doc_mat::nap(&xuong_nguon::kieu::NguonMat::mac_dinh(&goc), &nv);
    // Lưới lạ / thiếu tệp lông mi → thân vẽ một lưới một màu như cũ.
    let phan_mat = mat.as_ref().ok().and_then(|du| mat_mi::nap(&goc, &nv, &du.khop).map_err(|e| eprintln!("chia bộ phận mặt: {e}")).ok());
    let mut may_than = xuong_nguon::kieu::MayHinh::moi(Arc::new(nv));
    may_than.dat_kep(false); // kẹp do `than::ap_thanh` làm (mức thường × `ten_viet::muc_vuot`), để kéo vượt mức được
    let may: Box<dyn xuong_kieu::kieu::MayHinhNguoi + Send> = Box::new(may_than);
    let may = match mat {
        Ok(du) => mat_nguon::boc(may, du),
        Err(_) => may,
    };
    let mut n = NguonGhep::gia_voi(may, &format!("NGUON: {}", tep.display()));
    n.phan_mat = phan_mat.map(Arc::new);
    n.toc = Box::new(toc_that::KhoTocThat::moi(goc.clone()));
    n.vai = do_lot::boc(Box::new(vai_that::KhoVaiThat::moi(goc.clone())), goc, 1.0);
    let khung = n.may_nguoi.dung_nhan_vat(&n.tuy_chon).ok().map(|nv| nv.khung);
    n.clip = Box::new(dong_clip::KhoClipDong::moi(khung.as_ref()));
    Ok(n)
}
