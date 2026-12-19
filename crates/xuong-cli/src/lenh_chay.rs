//! Lệnh `xuong chay <plugin.lenh>`: lập yêu cầu từ dòng lệnh, chạy, in file ra.

use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::json;
use xuong_loi::plugin::tach_dung;
use xuong_loi::{KhoPlugin, Loi, MoTaLenh, YeuCau};

use crate::doi_so::DsChay;
use crate::in_ra::{duong, Ra};
use crate::kho::tuyet_doi;
use crate::xem::dua_len;

/// Hàm tìm thư mục viewer; chỉ được gọi khi thật sự cần đưa lên trang xem.
pub type TimViewer<'a> = &'a dyn Fn() -> Result<PathBuf, Loi>;

/// Dựng `YeuCau` (đường dẫn tuyệt đối theo `hien_tai`); cổng ra không truyền thì tự đặt trong `./xuong_ra/`.
/// Chưa tạo thư mục nào.
fn lap_yeu_cau(mo_ta: &MoTaLenh, plugin: &str, ds: &DsChay, hien_tai: &Path) -> Result<YeuCau, Loi> {
    let goc_ra = hien_tai.join("xuong_ra");
    let nhan = format!("{plugin}_{}", mo_ta.ten);
    let mut yc = YeuCau { thu_muc_lam_viec: goc_ra.join("_nhap").join(&nhan), ..Default::default() };
    for (k, p) in &ds.vao {
        yc.vao.insert(k.clone(), tuyet_doi(hien_tai, p));
    }
    for (k, p) in &ds.ra {
        yc.ra.insert(k.clone(), tuyet_doi(hien_tai, p));
    }
    for c in &mo_ta.ra {
        yc.ra.entry(c.ten.clone()).or_insert_with(|| goc_ra.join(format!("{nhan}_{}.{}", c.ten, c.loai)));
    }
    yc.tham_so = ds.ts.clone();
    for (k, p) in &ds.ts_tep {
        let p = tuyet_doi(hien_tai, p);
        let gia_tri = fs::read_to_string(&p).map_err(|e| Loi::KhongThay(format!("--ts-tep {k}: không đọc được {}: {e}", p.display())))?;
        yc.tham_so.insert(k.clone(), gia_tri);
    }
    Ok(yc)
}

/// Chạy lệnh. Mọi thứ sai về yêu cầu được báo TRƯỚC khi tạo thư mục hay gọi plugin.
pub fn thuc_hien(kho: &KhoPlugin, ds: &DsChay, hien_tai: &Path, tim_viewer: TimViewer) -> Result<Ra, Loi> {
    let (ten_plugin, ten_lenh) = tach_dung(&ds.dung)?;
    let mo_ta = kho.tim(ten_plugin)?.tim_lenh(ten_lenh)?;
    let yc = lap_yeu_cau(&mo_ta, ten_plugin, ds, hien_tai)?;
    mo_ta.kiem(ten_plugin, &yc)?;
    let viewer = match &ds.xem {
        Some(c) if !yc.ra.contains_key(c) => return Err(Loi::YeuCauSai(format!("--xem: {} không có cổng ra tên `{c}`", ds.dung))),
        Some(_) => Some(tim_viewer()?),
        None => None,
    };

    fs::create_dir_all(&yc.thu_muc_lam_viec)?;
    for cha in yc.ra.values().filter_map(|p| p.parent()) {
        fs::create_dir_all(cha)?;
    }
    let kq = kho.chay(&ds.dung, &yc)?;

    let mut chu = format!("{} xong trong {} ms\n", ds.dung, kq.thoi_gian_ms);
    for (k, p) in &kq.ra {
        let _ = writeln!(chu, "  {k}: {}", p.display());
    }
    if !kq.van_ban.trim().is_empty() {
        let _ = writeln!(chu, "{}", kq.van_ban.trim_end());
    }
    let mut da_xem = None;
    if let (Some(c), Some(v)) = (&ds.xem, viewer) {
        let dich = dua_len(&v, &yc.ra[c], &ds.dung, "hien_tai", "")?;
        let _ = writeln!(chu, "đã đưa lên trang xem: {}", dich.display());
        da_xem = Some(duong(&dich));
    }
    let ra: serde_json::Map<String, serde_json::Value> = kq.ra.iter().map(|(k, p)| (k.clone(), duong(p).into())).collect();
    let json = json!({ "dung": ds.dung, "ra": ra, "thoi_gian_ms": kq.thoi_gian_ms as u64, "van_ban": kq.van_ban, "xem": da_xem });
    Ok(Ra { van_ban: chu, json })
}
