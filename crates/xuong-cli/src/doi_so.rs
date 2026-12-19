//! Phân tích dòng lệnh thành [`DoiSo`]. Thuần: không đụng đĩa, không đọc biến môi trường.

use xuong_loi::Loi;

pub use crate::kieu::{Chung, DoiSo, DsChay, DsLuong, DsXem, DsXuat, Lenh};
use crate::doi_so_ds::{ds_chay, ds_luong, ds_xem, ds_xuat};

fn sai(t: impl Into<String>) -> Loi {
    Loi::YeuCauSai(t.into())
}

/// (tên cờ, có nhận giá trị không)
type BangCo = &'static [(&'static str, bool)];

const CO_CHUNG: BangCo = &[("--plugins", true), ("--viewer", true), ("--json", false), ("--help", false), ("--version", false)];

fn co_rieng(lenh_con: &str) -> BangCo {
    match lenh_con {
        "chay" => &[("--vao", true), ("--ra", true), ("--ts", true), ("--ts-tep", true), ("--xem", true)],
        "luong" => &[("--ra", true), ("--bien", true), ("--khong-nho", false), ("--kiem", false), ("--xem", false), ("--cua-so", false)],
        "xem" => &[("--ghi-chu", true), ("--ghi_chu", true), ("--kenh", true), ("--ten", true)],
        "xuat" => &[("--dang", true), ("--nguon", true), ("--clip", true), ("--k", true), ("--gia", false)],
        _ => &[],
    }
}

/// Kết quả quét thô: lệnh con, đối số vị trí, và các cờ (cờ bật/tắt có giá trị rỗng).
#[derive(Default)]
struct Tho {
    lenh_con: Option<String>,
    vi_tri: Vec<String>,
    co: Vec<(String, String)>,
}

fn quet(ds: &[String]) -> Result<Tho, Loi> {
    let mut tho = Tho::default();
    let mut i = 0;
    while i < ds.len() {
        let t = &ds[i];
        i += 1;
        let (ten, kem) = if t == "-h" {
            ("--help".to_string(), None)
        } else if t.len() > 2 && t.starts_with("--") {
            match t.split_once('=') {
                Some((k, v)) => (k.to_string(), Some(v.to_string())),
                None => (t.clone(), None),
            }
        } else {
            match tho.lenh_con {
                None => tho.lenh_con = Some(t.clone()),
                Some(_) => tho.vi_tri.push(t.clone()),
            }
            continue;
        };
        let rieng = co_rieng(tho.lenh_con.as_deref().unwrap_or(""));
        let can = CO_CHUNG.iter().chain(rieng).find(|(c, _)| *c == ten).map(|(_, can)| *can);
        let can = can.ok_or_else(|| sai(format!("tuỳ chọn `{ten}` không hợp lệ ở đây (gõ `xuong tro-giup`)")))?;
        let gia_tri = match (can, kem) {
            (false, None) => String::new(),
            (false, Some(_)) => return Err(sai(format!("tuỳ chọn `{ten}` không nhận giá trị"))),
            (true, Some(v)) => v,
            (true, None) => {
                let v = ds.get(i).ok_or_else(|| sai(format!("tuỳ chọn `{ten}` thiếu giá trị")))?;
                i += 1;
                v.clone()
            }
        };
        tho.co.push((ten, gia_tri));
    }
    Ok(tho)
}

/// Phân tích danh sách đối số (không gồm tên chương trình).
pub fn phan_tich(ds: &[String]) -> Result<DoiSo, Loi> {
    let tho = quet(ds)?;
    let mut chung = Chung::default();
    let (mut giup, mut phien_ban) = (false, false);
    let mut rieng = Vec::new();
    for (c, v) in tho.co {
        match c.as_str() {
            "--plugins" => chung.plugins = Some(v.into()),
            "--viewer" => chung.viewer = Some(v.into()),
            "--json" => chung.json = true,
            "--help" => giup = true,
            "--version" => phien_ban = true,
            _ => rieng.push((c, v)),
        }
    }
    let lenh = if giup {
        Lenh::TroGiup
    } else if phien_ban {
        Lenh::PhienBan
    } else {
        match tho.lenh_con.as_deref() {
            None => return Err(sai("thiếu lệnh con (gõ `xuong tro-giup` để xem cách dùng)")),
            Some("tro-giup") => Lenh::TroGiup,
            Some("plugin") if tho.vi_tri.is_empty() => Lenh::Plugin,
            Some("plugin") => return Err(sai(format!("`xuong plugin` không nhận đối số `{}`", tho.vi_tri[0]))),
            Some("lenh") => lenh_lenh(&mot(&tho.vi_tri, "lenh <plugin>[.<lenh>]")?)?,
            Some("chay") => Lenh::Chay(ds_chay(mot(&tho.vi_tri, "chay <plugin.lenh>")?, rieng)?),
            Some("luong") => Lenh::Luong(ds_luong(mot(&tho.vi_tri, "luong <tep.toml>")?, rieng)?),
            Some("xem") => Lenh::Xem(ds_xem(mot(&tho.vi_tri, "xem <tep.glb>")?, rieng)),
            Some("xuat") => Lenh::Xuat(ds_xuat(&tho.vi_tri, rieng)?),
            Some(k) => return Err(sai(format!("không có lệnh con `{k}` (gõ `xuong tro-giup`)"))),
        }
    };
    Ok(DoiSo { chung, lenh })
}

/// Lấy đúng MỘT đối số vị trí.
fn mot(vi_tri: &[String], mau: &str) -> Result<String, Loi> {
    match vi_tri {
        [m] => Ok(m.clone()),
        [] => Err(sai(format!("thiếu đối số: xuong {mau}"))),
        [_, thua, ..] => Err(sai(format!("thừa đối số `{thua}`: xuong {mau}"))),
    }
}

fn lenh_lenh(dich: &str) -> Result<Lenh, Loi> {
    match dich.split_once('.') {
        None if !dich.is_empty() => Ok(Lenh::Lenh { plugin: dich.to_string(), lenh: None }),
        Some((p, l)) if !p.is_empty() && !l.is_empty() => Ok(Lenh::Lenh { plugin: p.to_string(), lenh: Some(l.to_string()) }),
        _ => Err(sai(format!("`{dich}` phải có dạng plugin hoặc plugin.lenh"))),
    }
}
