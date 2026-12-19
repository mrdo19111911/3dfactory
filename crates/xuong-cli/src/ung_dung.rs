//! Điều phối: phân tích đối số → gọi lệnh con → in kết quả → mã thoát.

use std::env;
use std::path::PathBuf;

use xuong_loi::Loi;

use crate::doi_so::{phan_tich, Chung, Lenh};
use crate::in_ra::{self, Ra};
use crate::{cua_so, kho, khung_rs, lenh_chay, lenh_kiem, lenh_liet_ke, lenh_luong, lenh_xuat, xem};

/// Mã thoát ứng với lỗi: 1 = lỗi khi chạy (chương trình ngoài, đĩa); 2 = dùng sai / mô tả sai / không thấy.
pub fn ma_thoat(loi: &Loi) -> i32 {
    match loi {
        Loi::ChayLoi(_) | Loi::Dia(_) => 1,
        Loi::KhongThay(_) | Loi::YeuCauSai(_) | Loi::MoTaSai(_) => 2,
    }
}

/// Chạy `xuong` với danh sách đối số (không gồm tên chương trình); trả về mã thoát.
pub fn chay_chinh(ds: &[String]) -> i32 {
    // `xuong kiem ...`: xuong-kiem có bộ tuỳ chọn riêng, nên chuyển nguyên và trả mã thoát của nó.
    if ds.first().map(String::as_str) == Some("kiem") {
        return lenh_kiem::chay(&ds[1..]);
    }
    match thuc_hien(ds) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("xuong: {e}");
            ma_thoat(&e)
        }
    }
}

fn bien(ten: &str) -> Option<String> {
    env::var(ten).ok()
}

fn thu_muc_plugins(chung: &Chung, hien_tai: &std::path::Path) -> PathBuf {
    let exe = env::current_exe().ok();
    let thu_muc_exe = exe.as_deref().and_then(|p| p.parent());
    kho::tim_plugins(chung.plugins.as_deref(), bien("XUONG_PLUGINS").as_deref(), thu_muc_exe, hien_tai)
}

/// Mở cửa sổ xem bằng `xuong-xem` nằm cùng thư mục với file chạy `xuong`.
fn mo_cua_so(tep: &std::path::Path) -> Result<PathBuf, String> {
    let exe = env::current_exe().ok();
    cua_so::mo(exe.as_deref().and_then(|p| p.parent()), tep)
}

fn thuc_hien(ds: &[String]) -> Result<(), Loi> {
    let doi_so = phan_tich(ds)?;
    let chung = &doi_so.chung;
    let ra: Ra = match &doi_so.lenh {
        Lenh::TroGiup => in_ra::tro_giup(),
        Lenh::PhienBan => in_ra::phien_ban(),
        lenh => {
            let hien_tai = env::current_dir()?;
            let plugins = thu_muc_plugins(chung, &hien_tai);
            let tim_viewer = || kho::tim_viewer(chung.viewer.as_deref(), bien("XUONG_VIEWER").as_deref(), &plugins, &hien_tai);
            if let Lenh::Xem(x) = lenh {
                // `xem` không cần kho plugin
                xem::thuc_hien(x, &tim_viewer()?, &hien_tai)?
            } else if let Lenh::Xuat(x) = lenh {
                // `xuat` cũng không cần kho plugin
                lenh_xuat::thuc_hien(x, &hien_tai)?
            } else {
                let (mut kho, canh_bao) = kho::dung_kho(&plugins)?;
                kho.dang_ky(Box::new(khung_rs::KhungRs))?; // plugin Rust nội bộ (GD-9.2)
                for c in canh_bao {
                    eprintln!("xuong: cảnh báo: {c}");
                }
                match lenh {
                    Lenh::Plugin => lenh_liet_ke::liet_ke(&kho),
                    Lenh::Lenh { plugin, lenh } => lenh_liet_ke::chi_tiet(&kho, plugin, lenh.as_deref())?,
                    Lenh::Chay(c) => lenh_chay::thuc_hien(&kho, c, &hien_tai, &tim_viewer)?,
                    Lenh::Luong(l) => lenh_luong::thuc_hien(&kho, l, &hien_tai, &tim_viewer, &mo_cua_so)?,
                    Lenh::Xem(_) | Lenh::Xuat(_) | Lenh::TroGiup | Lenh::PhienBan => unreachable!("đã xử lý ở trên"),
                }
            }
        }
    };
    in_ra::in_ket_qua(&ra, chung.json);
    Ok(())
}
