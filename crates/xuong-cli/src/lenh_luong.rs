//! Lệnh `xuong luong <tep.toml>`: kiểm hoặc chạy một luồng nhiều bước (phần thân ở crate `xuong-luong`).

use std::fmt::Write;
use std::path::Path;

use serde_json::{json, Value};
use xuong_loi::{KhoPlugin, Loi, Luong};
use xuong_luong::{chay_luong, doc_luong, kiem_luong, BaoCao, TuyChon};

use crate::cua_so::MoCuaSo;
use crate::doi_so::DsLuong;
use crate::in_ra::{duong, Ra};
use crate::kho::tuyet_doi;
use crate::lenh_chay::TimViewer;
use crate::xem::dua_len;

pub fn thuc_hien(kho: &KhoPlugin, ds: &DsLuong, hien_tai: &Path, tim_viewer: TimViewer, mo_cua_so: MoCuaSo) -> Result<Ra, Loi> {
    let tep = tuyet_doi(hien_tai, &ds.tep);
    if !tep.is_file() {
        return Err(Loi::KhongThay(format!("file luồng không có: {}", tep.display())));
    }
    let luong = doc_luong(&tep)?;
    if ds.kiem {
        let thu_tu = kiem_luong(kho, &luong)?;
        return Ok(Ra {
            van_ban: format!("luồng `{}` hợp lệ, {} bước; thứ tự chạy: {}", luong.ten, thu_tu.len(), thu_tu.join(" → ")),
            json: json!({ "luong": luong.ten, "thu_tu": thu_tu }),
        });
    }
    let thu_muc_goc = tep.parent().unwrap_or(hien_tai).to_path_buf();
    let thu_muc_ra = match &ds.ra {
        Some(p) => tuyet_doi(hien_tai, p),
        None => thu_muc_goc.join("ra").join(&luong.ten),
    };
    // Cần xem mà không tìm ra viewer thì báo ngay, đừng để chạy xong cả luồng mới hỏng.
    let viewer = if ds.xem && !luong.xem.is_empty() { Some(tim_viewer()?) } else { None };
    let tc = TuyChon { thu_muc_ra: thu_muc_ra.clone(), thu_muc_goc, bien: ds.bien.clone(), dung_nho: ds.dung_nho };
    let bao_cao = chay_luong(kho, &luong, &tc)?;

    let (mut chu, buoc) = in_buoc(&luong, &bao_cao);
    let _ = writeln!(chu, "kết quả ở: {}", thu_muc_ra.display());
    let mut da_xem = None;
    if ds.xem {
        match (bao_cao.xem.last(), viewer) {
            (Some(tep_xem), Some(v)) => {
                let dich = dua_len(&v, tep_xem, &ghi_chu(&luong), "hien_tai", "")?;
                let _ = writeln!(chu, "đã đưa lên trang xem: {}", dich.display());
                da_xem = Some(duong(&dich));
            }
            _ => {
                let _ = writeln!(chu, "luồng không khai mục `xem` nào nên không đưa gì lên trang xem");
            }
        }
    }
    let da_mo = if ds.cua_so { cua_so(&mut chu, bao_cao.xem.last().map(|p| p.as_path()), mo_cua_so) } else { None };
    let json = json!({ "luong": luong.ten, "thu_muc_ra": duong(&thu_muc_ra), "buoc": buoc, "xem": da_xem, "cua_so": da_mo });
    Ok(Ra { van_ban: chu, json })
}

/// `--cua-so`: mở mục xem cuối (file trong thư mục kết quả) bằng `xuong-xem`. Không mở được thì chỉ báo,
/// luồng vẫn tính là xong. Trả về đường dẫn file đã mở.
fn cua_so(chu: &mut String, tep_xem: Option<&Path>, mo_cua_so: MoCuaSo) -> Option<String> {
    let Some(tep) = tep_xem else {
        let _ = writeln!(chu, "luồng không khai mục `xem` nào nên không mở cửa sổ xem");
        return None;
    };
    match mo_cua_so(tep) {
        Ok(exe) => {
            let _ = writeln!(chu, "đã mở cửa sổ xem: {} {}", exe.display(), tep.display());
            Some(duong(tep))
        }
        Err(bao) => {
            let _ = writeln!(chu, "{bao}");
            None
        }
    }
}

/// Ghi chú trên trang xem = tên luồng + mô tả.
fn ghi_chu(luong: &Luong) -> String {
    if luong.mo_ta.is_empty() {
        luong.ten.clone()
    } else {
        format!("{} — {}", luong.ten, luong.mo_ta)
    }
}

/// Các dòng "cảnh báo: ..." trong văn bản của bước (vd người giả/tầng giả) — bản in thường cũng phải hiện.
pub(crate) fn canh_bao_buoc(van_ban: &str) -> Vec<&str> {
    van_ban.lines().map(str::trim).filter(|d| d.to_lowercase().starts_with("cảnh báo")).collect()
}

/// Mỗi bước một dòng (id, plugin.lệnh, ms, "(nhớ)"), rồi các file ra và các dòng cảnh báo của bước đó.
fn in_buoc(luong: &Luong, bao_cao: &BaoCao) -> (String, Vec<Value>) {
    let mut chu = format!("luồng `{}`: {} bước\n", luong.ten, bao_cao.buoc.len());
    let rong_id = bao_cao.buoc.iter().map(|b| b.id.chars().count()).max().unwrap_or(0);
    let rong_dung = bao_cao.buoc.iter().map(|b| b.dung.chars().count()).max().unwrap_or(0);
    let mut ds = Vec::new();
    for b in &bao_cao.buoc {
        let nho = if b.tu_nho { " (nhớ)" } else { "" };
        let _ = writeln!(chu, "  {:rong_id$}  {:rong_dung$}  {} ms{nho}", b.id, b.dung, b.thoi_gian_ms);
        for (k, p) in &b.ra {
            let _ = writeln!(chu, "      {k}: {}", p.display());
        }
        for dong in canh_bao_buoc(&b.van_ban) {
            let _ = writeln!(chu, "      {dong}");
        }
        let ra: serde_json::Map<String, Value> = b.ra.iter().map(|(k, p)| (k.clone(), duong(p).into())).collect();
        ds.push(json!({ "id": b.id, "dung": b.dung, "thoi_gian_ms": b.thoi_gian_ms as u64, "tu_nho": b.tu_nho,
                        "ra": ra, "van_ban": b.van_ban }));
    }
    (chu, ds)
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn in_buoc_hien_canh_bao_nguoi_gia() {
        let mut kq = xuong_luong::KetQuaBuoc { id: "nguoi".into(), dung: "khung_rs.nguoi".into(), ..Default::default() };
        kq.van_ban = "{\"so_xuong\":60}\ncảnh báo: du_lieu = `-`: dùng NGƯỜI GIẢ (tầng giả)\nkhông phải dòng cảnh báo".into();
        let bc = BaoCao { buoc: vec![kq], xem: vec![] };
        let luong = Luong { ten: "l".into(), mo_ta: String::new(), bien: Default::default(), buoc: vec![], xem: vec![] };
        let (chu, json) = in_buoc(&luong, &bc);
        assert!(chu.contains("      cảnh báo: du_lieu = `-`: dùng NGƯỜI GIẢ (tầng giả)"), "{chu}");
        assert_eq!(chu.matches("cảnh báo").count(), 1, "{chu}");
        assert_eq!(json.len(), 1);
        assert!(canh_bao_buoc("không có gì").is_empty());
    }
}
