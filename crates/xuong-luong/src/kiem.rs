//! Kiểm luồng (không chạy gì) và lập KẾ HOẠCH: thứ tự chạy, nguồn của từng cổng vào, tên file của từng cổng ra.

use std::collections::{BTreeMap, BTreeSet};

use xuong_loi::plugin::tach_dung;
use xuong_loi::{Buoc, KhoPlugin, Loi, Luong, MoTaLenh};

use crate::ten_tep::{kiem_ten_tep, kiem_trung_tep};
use crate::thu_tu::sap_topo;

/// Một cổng vào lấy file từ đâu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Nguon {
    /// cổng `cong` của bước ở vị trí `buoc` (chỉ số trong `Luong::buoc`)
    Buoc { buoc: usize, cong: String },
    /// file có sẵn (đường dẫn như viết trong luồng)
    Tep(String),
}

/// Một bước đã kiểm xong.
#[derive(Debug, Clone)]
pub(crate) struct BuocKiem {
    pub lenh: MoTaLenh,
    pub vao: BTreeMap<String, Nguon>,
    /// MỌI cổng ra của lệnh → tên file (kể cả tên tự đặt)
    pub ra: BTreeMap<String, String>,
}

#[derive(Debug, Clone)]
pub(crate) struct KeHoach {
    /// chỉ số bước theo thứ tự chạy
    pub thu_tu: Vec<usize>,
    /// cùng thứ tự với `Luong::buoc`
    pub buoc: Vec<BuocKiem>,
}

/// Gắn tiền tố "bước `<id>`: " vào thông báo, giữ nguyên loại lỗi.
pub(crate) fn gan_buoc(id: &str, loi: Loi) -> Loi {
    let them = |t: String| format!("bước `{id}`: {t}");
    match loi {
        Loi::KhongThay(t) => Loi::KhongThay(them(t)),
        Loi::YeuCauSai(t) => Loi::YeuCauSai(them(t)),
        Loi::MoTaSai(t) => Loi::MoTaSai(them(t)),
        Loi::ChayLoi(t) => Loi::ChayLoi(them(t)),
        Loi::Dia(t) => Loi::Dia(them(t)),
    }
}

pub(crate) fn lap_ke_hoach(kho: &KhoPlugin, luong: &Luong) -> Result<KeHoach, Loi> {
    kiem_id(luong)?;
    let mut lenh = Vec::with_capacity(luong.buoc.len());
    for b in &luong.buoc {
        lenh.push(tim_lenh(kho, b).map_err(|e| gan_buoc(&b.id, e))?);
    }
    let mut buoc = Vec::with_capacity(luong.buoc.len());
    for (b, l) in luong.buoc.iter().zip(&lenh) {
        let mot = kiem_buoc(luong, &lenh, b, l).map_err(|e| gan_buoc(&b.id, e))?;
        buoc.push(mot);
    }
    kiem_trung_tep(luong, &buoc)?;
    kiem_xem(luong, &buoc)?;
    let phu_thuoc: Vec<BTreeSet<usize>> = buoc
        .iter()
        .map(|b| b.vao.values().filter_map(|n| if let Nguon::Buoc { buoc, .. } = n { Some(*buoc) } else { None }).collect())
        .collect();
    let thu_tu = sap_topo(&phu_thuoc).map_err(|ket| {
        let ten: Vec<&str> = ket.iter().map(|&i| luong.buoc[i].id.as_str()).collect();
        Loi::MoTaSai(format!("luồng `{}` có vòng lặp giữa các bước: {}", luong.ten, ten.join(", ")))
    })?;
    Ok(KeHoach { thu_tu, buoc })
}

fn kiem_id(luong: &Luong) -> Result<(), Loi> {
    let mut da_co = BTreeSet::new();
    for b in &luong.buoc {
        let hop_le = !b.id.is_empty() && b.id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
        if !hop_le {
            return Err(Loi::MoTaSai(format!("id bước `{}` không hợp lệ (chỉ a-z, 0-9, _)", b.id)));
        }
        if !da_co.insert(b.id.as_str()) {
            return Err(Loi::MoTaSai(format!("id bước `{}` bị trùng", b.id)));
        }
    }
    Ok(())
}

fn tim_lenh(kho: &KhoPlugin, b: &Buoc) -> Result<MoTaLenh, Loi> {
    let (p, l) = tach_dung(&b.dung)?;
    kho.tim(p)?.tim_lenh(l)
}

/// Kiểm một bước so với mô tả lệnh của nó. Lỗi trả về CHƯA có tiền tố bước.
fn kiem_buoc(luong: &Luong, lenh: &[MoTaLenh], b: &Buoc, l: &MoTaLenh) -> Result<BuocKiem, Loi> {
    if let Some(t) = b.tham_so.keys().find(|t| !l.tham_so.contains_key(*t)) {
        return Err(Loi::YeuCauSai(format!("`{}` không có tham số tên `{t}`", b.dung)));
    }
    if let Some((t, _)) = l.tham_so.iter().find(|(t, v)| v.is_empty() && !b.tham_so.contains_key(*t)) {
        return Err(Loi::YeuCauSai(format!("`{}` thiếu tham số bắt buộc `{t}`", b.dung)));
    }
    if let Some(c) = l.vao.iter().find(|c| !c.tuy_chon && !b.vao.contains_key(&c.ten)) {
        return Err(Loi::YeuCauSai(format!("`{}` thiếu cổng vào `{}` ({})", b.dung, c.ten, c.loai)));
    }
    let mut vao = BTreeMap::new();
    for (cong, gia_tri) in &b.vao {
        let dich = l
            .vao
            .iter()
            .find(|c| &c.ten == cong)
            .ok_or_else(|| Loi::YeuCauSai(format!("`{}` không có cổng vào tên `{cong}`", b.dung)))?;
        let nguon = doc_nguon(luong, lenh, cong, gia_tri, &dich.loai)?;
        vao.insert(cong.clone(), nguon);
    }
    if let Some(t) = b.ra.keys().find(|t| !l.ra.iter().any(|c| &c.ten == *t)) {
        return Err(Loi::YeuCauSai(format!("`{}` không có cổng ra tên `{t}`", b.dung)));
    }
    let mut ra = BTreeMap::new();
    for c in &l.ra {
        let ten = match b.ra.get(&c.ten) {
            Some(t) => {
                kiem_ten_tep(&c.ten, t)?;
                t.clone()
            }
            None => format!("{}_{}.{}", b.id, c.ten, c.loai),
        };
        ra.insert(c.ten.clone(), ten);
    }
    Ok(BuocKiem { lenh: l.clone(), vao, ra })
}

/// Hiểu giá trị của một cổng vào: `${id.cong}` (phải là TOÀN BỘ giá trị) hoặc đường dẫn file có sẵn.
fn doc_nguon(luong: &Luong, lenh: &[MoTaLenh], cong: &str, gia_tri: &str, loai_dich: &str) -> Result<Nguon, Loi> {
    let v = gia_tri.trim();
    let Some(trong) = v.strip_prefix("${").and_then(|s| s.strip_suffix('}')) else {
        if v.contains("${") {
            return Err(Loi::YeuCauSai(format!("cổng vào `{cong}`: `{v}` phải là đúng một `${{id.cong}}` hoặc một đường dẫn")));
        }
        if v.is_empty() {
            return Err(Loi::YeuCauSai(format!("cổng vào `{cong}`: đường dẫn rỗng")));
        }
        return Ok(Nguon::Tep(v.to_string()));
    };
    let (id, cong_nguon) = match trong.trim().split_once('.') {
        Some((i, c)) if !i.is_empty() && !c.is_empty() && !trong.contains("${") => (i.trim(), c.trim()),
        _ => return Err(Loi::YeuCauSai(format!("cổng vào `{cong}`: `{v}` phải có dạng `${{id.cong}}`"))),
    };
    let vi_tri = luong
        .buoc
        .iter()
        .position(|b| b.id == id)
        .ok_or_else(|| Loi::KhongThay(format!("cổng vào `{cong}` trỏ tới bước `{id}` không có trong luồng")))?;
    let nguon = lenh[vi_tri].ra.iter().find(|c| c.ten == cong_nguon).ok_or_else(|| {
        Loi::KhongThay(format!("cổng vào `{cong}` trỏ tới `{id}.{cong_nguon}` nhưng `{}` không có cổng ra đó", luong.buoc[vi_tri].dung))
    })?;
    if nguon.loai != loai_dich {
        return Err(Loi::YeuCauSai(format!(
            "cổng vào `{cong}` cần file loại `{loai_dich}` nhưng `{id}.{cong_nguon}` ra file loại `{}`",
            nguon.loai
        )));
    }
    Ok(Nguon::Buoc { buoc: vi_tri, cong: cong_nguon.to_string() })
}

fn kiem_xem(luong: &Luong, buoc: &[BuocKiem]) -> Result<(), Loi> {
    for x in &luong.xem {
        tim_xem(luong, buoc, x)?;
    }
    Ok(())
}

/// Tra một mục "id.cong" của `Luong::xem` → (vị trí bước, tên cổng).
pub(crate) fn tim_xem<'a>(luong: &Luong, buoc: &[BuocKiem], x: &'a str) -> Result<(usize, &'a str), Loi> {
    let (id, cong) = match x.split_once('.') {
        Some((i, c)) if !i.is_empty() && !c.is_empty() => (i, c),
        _ => return Err(Loi::MoTaSai(format!("mục xem `{x}` phải có dạng id.cong"))),
    };
    let vi_tri = luong
        .buoc
        .iter()
        .position(|b| b.id == id)
        .ok_or_else(|| Loi::KhongThay(format!("mục xem `{x}`: luồng không có bước `{id}`")))?;
    if !buoc[vi_tri].ra.contains_key(cong) {
        return Err(Loi::KhongThay(format!("mục xem `{x}`: bước `{id}` không có cổng ra `{cong}`")));
    }
    Ok((vi_tri, cong))
}
