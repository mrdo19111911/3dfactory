//! Lệnh `xuong xuat [--dang glb|vrm|web] <vao> <ra>` (GD-9.1): xuất người ra tệp MỚI, không cửa sổ.
//! Thân việc nằm ở `xuong_app::xuat_cli` (đường ghép chung với nút Xuất của giao diện); file này chỉ đổi đối số ↔ lỗi.
//! Mã thoát: 2 khi dùng sai / không thấy / tệp đích đã có; 1 khi tính, xuất hoặc ghi lỗi.

use std::path::Path;

use serde_json::json;
use xuong_app::xuat_cli::{self, DangCli, KetQuaXuatCli, LoiXuatCli, YeuCauXuat};
use xuong_loi::Loi;

use crate::doi_so::DsXuat;
use crate::in_ra::{duong, Ra};
use crate::kho::tuyet_doi;

/// Lỗi xuất → lỗi của CLI (quyết định mã thoát).
pub fn loi_tu(e: LoiXuatCli) -> Loi {
    let chu = e.to_string();
    match e {
        LoiXuatCli::DauVaoSai(_) | LoiXuatCli::DaCoTep(_) => Loi::YeuCauSai(chu),
        LoiXuatCli::KhongThay(_) => Loi::KhongThay(chu),
        LoiXuatCli::Ghi(_) => Loi::Dia(chu),
        LoiXuatCli::Nap(_) | LoiXuatCli::Tinh(_) | LoiXuatCli::Xuat(_) => Loi::ChayLoi(chu),
    }
}

fn sai(t: impl Into<String>) -> Loi {
    Loi::YeuCauSai(t.into())
}

/// Dạng xuất: `--dang`; không có thì theo đuôi của `ra`. `--dang` mâu thuẫn với đuôi tệp (`--dang glb` + `x.vrm`) → lỗi;
/// đuôi lạ hoặc không đuôi thì theo `--dang`. (`--dang web` + `.glb` hợp lệ: bộ web cũng ra GLB.)
fn chon_dang(ds: &DsXuat) -> Result<DangCli, Loi> {
    let duoi = ds.ra.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let tu_duoi = match duoi.as_str() {
        "glb" => Some(DangCli::Glb),
        "vrm" => Some(DangCli::Vrm),
        _ => None,
    };
    match (&ds.dang, tu_duoi) {
        (Some(d), tu_duoi) => {
            let dang = DangCli::tu_chu(d).ok_or_else(|| sai(format!("--dang `{d}` không có (chỉ glb, vrm, web)")))?;
            match tu_duoi {
                Some(du) if du != dang && !(dang == DangCli::Web && du == DangCli::Glb) => Err(sai(format!(
                    "--dang {} mâu thuẫn với đuôi `.{duoi}` của `{}`: đổi --dang hoặc đổi đuôi tệp",
                    dang.ten(),
                    ds.ra.display()
                ))),
                _ => Ok(dang),
            }
        }
        (None, Some(du)) => Ok(du),
        (None, None) => Err(sai(format!("không suy được dạng xuất từ `{}`: thêm --dang glb|vrm|web", ds.ra.display()))),
    }
}

/// `--k`: số nguyên 0..=255 (0 = mặc định của dạng).
fn chon_k(k: &Option<String>) -> Result<u8, Loi> {
    match k {
        None => Ok(0),
        Some(s) => s.trim().parse::<u8>().map_err(|_| sai(format!("--k `{s}` không phải số nguyên 0..255"))),
    }
}

fn thanh_ra(kq: &KetQuaXuatCli) -> Ra {
    let mut chu = format!("đã xuất {}: {} ({} byte; nguồn: {})\n", kq.dang.ten(), kq.ra.display(), kq.so_byte, kq.nguon);
    for c in &kq.canh_bao {
        chu.push_str(&format!("  cảnh báo: {c}\n"));
    }
    let json = json!({ "dang": kq.dang.ten(), "ra": duong(&kq.ra), "so_byte": kq.so_byte, "nguon": kq.nguon, "canh_bao": kq.canh_bao });
    Ra { van_ban: chu, json }
}

pub fn thuc_hien(ds: &DsXuat, hien_tai: &Path) -> Result<Ra, Loi> {
    let dang = chon_dang(ds)?;
    let yc = YeuCauXuat {
        dang,
        vao: if ds.vao == "gia" { ds.vao.clone() } else { duong(&tuyet_doi(hien_tai, Path::new(&ds.vao))) },
        ra: tuyet_doi(hien_tai, &ds.ra),
        nguon: ds.nguon.as_deref().map(|p| tuyet_doi(hien_tai, p)),
        gia: ds.gia,
        clip: ds.clip.clone(),
        k: chon_k(&ds.k)?,
    };
    xuat_cli::xuat(&yc).map(|kq| thanh_ra(&kq)).map_err(loi_tu)
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::doi_so::{phan_tich, Lenh};

    fn xuat(dong: &[&str]) -> Result<DsXuat, Loi> {
        match phan_tich(&dong.iter().map(|s| s.to_string()).collect::<Vec<_>>())?.lenh {
            Lenh::Xuat(x) => Ok(x),
            l => panic!("không phải xuat: {l:?}"),
        }
    }

    #[test]
    fn phan_tich_xuat_day_du_va_thieu() {
        let x = xuat(&["xuat", "--dang", "vrm", "a.xuong.json", "b.vrm", "--nguon=n.npz", "--clip", "di_bo", "--k", "8", "--gia"]).unwrap();
        assert_eq!((x.dang.as_deref(), x.vao.as_str(), x.clip.as_deref(), x.k.as_deref(), x.gia), (Some("vrm"), "a.xuong.json", Some("di_bo"), Some("8"), true));
        assert_eq!(x.nguon.as_deref(), Some(Path::new("n.npz")));
        assert!(matches!(xuat(&["xuat", "a"]), Err(Loi::YeuCauSai(_))));
        assert!(matches!(xuat(&["xuat", "a", "b", "c"]), Err(Loi::YeuCauSai(_))));
        assert!(matches!(xuat(&["xuat", "--gia", "--gia", "a", "b"]), Err(Loi::YeuCauSai(_))));
        assert!(matches!(xuat(&["xuat", "--khong-co", "a", "b"]), Err(Loi::YeuCauSai(_))));
    }

    #[test]
    fn dang_va_k_va_ma_thoat() {
        let mut x = xuat(&["xuat", "gia", "o.vrm"]).unwrap();
        assert_eq!(chon_dang(&x).unwrap(), DangCli::Vrm);
        x.ra = "o.GLB".into();
        assert_eq!(chon_dang(&x).unwrap(), DangCli::Glb);
        x.ra = "o.txt".into();
        assert!(chon_dang(&x).is_err());
        x.dang = Some("web".into());
        assert_eq!(chon_dang(&x).unwrap(), DangCli::Web);
        // --dang mâu thuẫn đuôi → lỗi mã 2; đuôi lạ/không đuôi → theo --dang; khớp đuôi → ok
        let mut y = xuat(&["xuat", "gia", "x.vrm", "--dang", "glb"]).unwrap();
        assert!(matches!(chon_dang(&y), Err(Loi::YeuCauSai(m)) if m.contains("mâu thuẫn")));
        y.ra = "x.VRM".into();
        y.dang = Some("vrm".into());
        assert_eq!(chon_dang(&y).unwrap(), DangCli::Vrm);
        y.ra = "x".into();
        y.dang = Some("glb".into());
        assert_eq!(chon_dang(&y).unwrap(), DangCli::Glb);
        y.ra = "x.web".into();
        assert_eq!(chon_dang(&y).unwrap(), DangCli::Glb);
        assert_eq!(chon_k(&None).unwrap(), 0);
        assert!(chon_k(&Some("300".into())).is_err() && chon_k(&Some("-1".into())).is_err());
        use crate::ung_dung::ma_thoat;
        assert_eq!(ma_thoat(&loi_tu(LoiXuatCli::DaCoTep("x".into()))), 2);
        assert_eq!(ma_thoat(&loi_tu(LoiXuatCli::KhongThay("x".into()))), 2);
        assert_eq!(ma_thoat(&loi_tu(LoiXuatCli::Xuat("x".into()))), 1);
        assert_eq!(ma_thoat(&loi_tu(LoiXuatCli::Ghi("x".into()))), 1);
    }
}
