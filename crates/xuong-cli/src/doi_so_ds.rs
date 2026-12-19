//! Dựng danh sách đối số riêng của từng lệnh con (`chay`, `luong`, `xem`, `xuat`) từ các cờ đã quét ở `doi_so.rs`.
use std::collections::BTreeMap;

use xuong_loi::Loi;

use crate::kieu::{DsChay, DsLuong, DsXem, DsXuat};

fn sai(t: impl Into<String>) -> Loi {
    Loi::YeuCauSai(t.into())
}

/// Tách "k=v" của cờ `co`.
fn cap(co: &str, v: &str) -> Result<(String, String), Loi> {
    match v.split_once('=') {
        Some((k, g)) if !k.is_empty() => Ok((k.to_string(), g.to_string())),
        _ => Err(sai(format!("`{co}` cần dạng ten=gia_tri, nhận được `{v}`"))),
    }
}

/// Thêm vào bảng; trùng tên thì báo lỗi.
fn them<T>(bang: &mut BTreeMap<String, T>, co: &str, k: String, v: T) -> Result<(), Loi> {
    if bang.contains_key(&k) {
        return Err(sai(format!("`{co} {k}=...` được truyền hai lần")));
    }
    bang.insert(k, v);
    Ok(())
}

pub(crate) fn ds_chay(dung: String, co: Vec<(String, String)>) -> Result<DsChay, Loi> {
    let mut d = DsChay { dung, ..Default::default() };
    for (c, v) in co {
        if c == "--xem" {
            d.xem = Some(v);
            continue;
        }
        let (k, g) = cap(&c, &v)?;
        match c.as_str() {
            "--vao" => them(&mut d.vao, &c, k, g.into())?,
            "--ra" => them(&mut d.ra, &c, k, g.into())?,
            "--ts" => them(&mut d.ts, &c, k, g)?,
            _ => them(&mut d.ts_tep, &c, k, g.into())?,
        }
    }
    if let Some(k) = d.ts.keys().find(|k| d.ts_tep.contains_key(*k)) {
        return Err(sai(format!("tham số `{k}` được truyền bằng cả --ts và --ts-tep")));
    }
    Ok(d)
}

pub(crate) fn ds_luong(tep: String, co: Vec<(String, String)>) -> Result<DsLuong, Loi> {
    let mut d = DsLuong { tep: tep.into(), ra: None, bien: BTreeMap::new(), dung_nho: true, kiem: false, xem: false, cua_so: false };
    for (c, v) in co {
        match c.as_str() {
            "--ra" => d.ra = Some(v.into()),
            "--khong-nho" => d.dung_nho = false,
            "--kiem" => d.kiem = true,
            "--xem" => d.xem = true,
            "--cua-so" => d.cua_so = true,
            _ => {
                let (k, g) = cap(&c, &v)?;
                them(&mut d.bien, &c, k, g)?;
            }
        }
    }
    Ok(d)
}

pub(crate) fn ds_xem(tep: String, co: Vec<(String, String)>) -> DsXem {
    let mut d = DsXem { tep: tep.into(), ghi_chu: String::new(), kenh: "hien_tai".into(), ten: String::new() };
    for (c, v) in co {
        match c.as_str() {
            "--kenh" => d.kenh = v,
            "--ten" => d.ten = v,
            _ => d.ghi_chu = v,
        }
    }
    d
}

/// `xuat [--dang d] <vao> <ra>`: đúng hai đối số vị trí; mỗi cờ chỉ truyền một lần.
pub(crate) fn ds_xuat(vi_tri: &[String], co: Vec<(String, String)>) -> Result<DsXuat, Loi> {
    let (vao, ra) = match vi_tri {
        [v, r] => (v.clone(), r.clone()),
        [] | [_] => return Err(sai("thiếu đối số: xuong xuat [--dang glb|vrm|web] <vào> <ra>")),
        [_, _, thua, ..] => return Err(sai(format!("thừa đối số `{thua}`: xuong xuat [--dang glb|vrm|web] <vào> <ra>"))),
    };
    let mut d = DsXuat { dang: None, vao, ra: ra.into(), nguon: None, clip: None, k: None, gia: false };
    let mut da_co: Vec<String> = Vec::new();
    for (c, v) in co {
        if da_co.contains(&c) {
            return Err(sai(format!("tuỳ chọn `{c}` được truyền hai lần")));
        }
        match c.as_str() {
            "--dang" => d.dang = Some(v),
            "--nguon" => d.nguon = Some(v.into()),
            "--clip" => d.clip = Some(v),
            "--k" => d.k = Some(v),
            _ => d.gia = true,
        }
        da_co.push(c);
    }
    Ok(d)
}
