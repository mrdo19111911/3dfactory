//! Dòng nhật ký về dự án và nguồn: khác nhau giữa hai dự án (hoàn tác / làm lại / mở), nạp / đổi nguồn, nhân vật
//! sau tầng Xuong. Tắt nhật ký → trả ngay (xem `nhat_ky_app.rs`).
use crate::kieu::{DuAn, KetQuaTang, XemBoCuc};
use crate::kieu_ghep::NguonGhep;
use xuong_nhat_ky::{bo_so, buoc, buoc_gon, dang_bat};

/// Khác nhau giữa hai dự án theo từng khoá JSON cấp đầu: `khoá: cũ → mới` (mỗi bên ≤ 150 ký tự).
pub fn khac_du_an(cu: &DuAn, moi: &DuAn) -> String {
    let (Ok(serde_json::Value::Object(a)), Ok(serde_json::Value::Object(b))) = (serde_json::to_value(cu), serde_json::to_value(moi)) else {
        return "?".into();
    };
    let cat = |v: Option<&serde_json::Value>| {
        let s = v.map_or("(không có = mặc định)".into(), |v| v.to_string());
        s.char_indices().nth(150).map_or(s.clone(), |(i, _)| format!("{}…", &s[..i]))
    };
    let mut khoa: Vec<&String> = a.keys().chain(b.keys()).collect();
    khoa.sort();
    khoa.dedup();
    let ds: Vec<String> = khoa.into_iter().filter(|k| a.get(*k) != b.get(*k)).map(|k| format!("{k}: {} → {}", cat(a.get(k)), cat(b.get(k)))).collect();
    if ds.is_empty() {
        "không khác".into()
    } else {
        ds.join("; ")
    }
}

/// Hoàn tác / Làm lại: có bước không, bước đó đổi gì, số bước còn lại.
pub fn hoan_tac(ten: &str, co: bool, cu: &DuAn, moi: &DuAn, lui: usize, toi: usize) {
    if dang_bat() {
        let doi = if co { khac_du_an(cu, moi) } else { "hết bước".into() };
        buoc!("lenh", "{ten}: {doi} (còn {lui} bước lùi, {toi} bước tới)");
    }
}

/// Nạp / đổi nguồn: lý do, mô tả, loại máy người, số thanh / đỉnh / tam giác / núm, chia mặt, nguồn cũ.
pub fn nguon(ly_do: &str, cu: &str, n: &NguonGhep, xem: &XemBoCuc) {
    if !dang_bat() {
        return;
    }
    let may = &n.may_nguoi;
    let mut dinh = Vec::new();
    may.luoi_nghi(&mut dinh);
    let loai = match n.mo_ta.split(':').next() {
        Some("NGUON") => "THAM SỐ (MayHinh từ npz: thanh đổi hình)",
        Some("GLB") => "GLB CỐ ĐỊNH (MayNguoiCoDinh: thanh không đổi hình)",
        _ => "GIẢ",
    };
    buoc!(
        "nguon",
        "{ly_do}: {} | máy người {loai}; {} thanh, {} đỉnh nghỉ, {} tam giác, {} núm mặt; chia mặt (mi/mày): {}; thân GLB chia phần: {}; \
         {} kiểu tóc, {} món đồ, {} clip | nguồn cũ: {}",
        n.mo_ta,
        may.thanh().len(),
        dinh.len(),
        may.tam().len(),
        xem.tao_mat.num.len(),
        if n.phan_mat.is_some() { "có" } else { "không" },
        if n.phan_tep.is_some() { "có" } else { "không" },
        xem.chon_toc.kieu.len(),
        xem.chon_do.mon.len(),
        xem.chuyen_dong.clip.len(),
        if cu.is_empty() { "(chưa có)" } else { cu }
    );
}

/// Kết quả tầng Xuong: số xương, có bảng gắn da không (chỉ biết sau tầng Xuong). Gọn theo lần mở nguồn.
pub fn nhan_vat(so_lan_mo: u64, kq: &KetQuaTang) {
    let Some(nv) = kq.du_lieu.nhan_vat.as_ref().filter(|_| dang_bat()) else { return };
    let nd = format!(
        "nhân vật (tầng Xuong): {} xương, bảng gắn da: {}, {} đỉnh, {} tam giác",
        nv.khung.so_xuong(),
        if nv.da.is_some() { "CÓ" } else { "KHÔNG" },
        nv.dinh.len(),
        nv.tam.len()
    );
    buoc_gon("nguon_xuong", "nguon", Some(&format!("{so_lan_mo}|{}", bo_so(&nd))), format_args!("{nd}"));
}

/// Lý do của lần đổi / nạp nguồn kế tiếp (nơi gọi đặt, `doi_nguon` / `moi_ghep` lấy ra).
static LY_DO_NGUON: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

/// Đặt lý do cho lần nạp nguồn kế tiếp.
pub fn dat_ly_do(f: impl FnOnce() -> String) {
    if dang_bat() {
        *LY_DO_NGUON.lock().unwrap_or_else(|e| e.into_inner()) = f();
    }
}

/// Lấy (và xoá) lý do đã đặt; chưa đặt → `mac_dinh`.
pub fn lay_ly_do(mac_dinh: &str) -> String {
    let s = std::mem::take(&mut *LY_DO_NGUON.lock().unwrap_or_else(|e| e.into_inner()));
    if s.is_empty() {
        mac_dinh.into()
    } else {
        s
    }
}
