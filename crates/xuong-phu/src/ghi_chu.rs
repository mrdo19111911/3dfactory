//! Ghi/đọc danh sách `GhiPhu` dạng văn bản đơn giản trong `NhanVat.ghi_chu[KHOA_GHI_CHU]` (không cần serde).
//!
//! Dạng: dòng đầu `phien_ban=1` (trường mới chỉ THÊM dòng tuỳ chọn, tệp cũ đọc như cũ); mỗi ghi mở bằng dòng `[ghi]`, sau đó các dòng `khoa=gia_tri`:
//! `loai`, `tren`, `duoi` (bỏ dòng = None), `ten` / `he_so` (danh sách ngăn dấu phẩy; bỏ dòng = rỗng),
//! `ban_kinh`, `rong`, `hinh=α,β,γ` (bỏ = None), `bang_k=<so_phi>,<so_psi>:k,k,…` (bỏ = None),
//! `k_ngoai`/`k_trong` (lỗi thời; bỏ dòng khi bằng +0), và `+<khoa>` cho `bo_sung`. Chuỗi được thoát `%`, `,`, `=`,
//! xuống dòng thành `%XX`. Số f32/f64 in bằng `Display` (ngắn nhất mà đọc lại đúng từng bit).

use std::str::FromStr;

use crate::kieu::{BangK, GhiPhu, LoiPhu, KHOA_GHI_CHU};
use xuong_kieu::kieu::NhanVat;

const PHIEN_BAN: &str = "phien_ban=1";

fn thoat(s: &str) -> String {
    let mut r = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '%' | ',' | '=' | '\n' | '\r' | '[' | '+' => r.push_str(&format!("%{:02X}", c as u32)),
            _ => r.push(c),
        }
    }
    r
}

fn bo_thoat(s: &str) -> Result<String, LoiPhu> {
    let b = s.as_bytes();
    let mut ra = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            let hex = s.get(i + 1..i + 3).ok_or_else(|| LoiPhu::GhiHong(format!("thoát cụt trong '{s}'")))?;
            let v = u8::from_str_radix(hex, 16).map_err(|_| LoiPhu::GhiHong(format!("thoát sai '%{hex}'")))?;
            ra.push(v);
            i += 3;
        } else {
            ra.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(ra).map_err(|_| LoiPhu::GhiHong(format!("không phải UTF-8: '{s}'")))
}

fn so<T: FromStr>(s: &str, khoa: &str) -> Result<T, LoiPhu> {
    s.parse::<T>().map_err(|_| LoiPhu::GhiHong(format!("{khoa}: '{s}' không phải số")))
}

fn ds_so<T: FromStr>(s: &str, khoa: &str) -> Result<Vec<T>, LoiPhu> {
    if s.is_empty() {
        return Ok(Vec::new());
    }
    s.split(',').map(|x| so(x, khoa)).collect()
}

fn noi<T: ToString>(v: &[T]) -> String {
    v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")
}

fn ghi_bang(b: &BangK) -> String {
    format!("{},{}:{}", b.so_phi, b.so_psi, noi(&b.k))
}

fn doc_bang(v: &str) -> Result<BangK, LoiPhu> {
    let (co, k) = v.split_once(':').ok_or_else(|| LoiPhu::GhiHong(format!("bang_k thiếu ':' trong '{v}'")))?;
    let (p, s) = co.split_once(',').ok_or_else(|| LoiPhu::GhiHong(format!("bang_k: cỡ '{co}' sai")))?;
    BangK::moi(so(p, "bang_k")?, so(s, "bang_k")?, ds_so(k, "bang_k")?)
}

fn doc_hinh(v: &str) -> Result<[f64; 3], LoiPhu> {
    let h: Vec<f64> = ds_so(v, "hinh")?;
    h.try_into().map_err(|_| LoiPhu::GhiHong(format!("hinh cần 3 số: '{v}'")))
}

/// Phần số của một ghi (sau `ten`/`he_so`).
fn ghi_so(g: &GhiPhu, s: &mut String) {
    s.push_str(&format!("ban_kinh={}\n", g.ban_kinh));
    if g.rong.to_bits() != 0 {
        s.push_str(&format!("rong={}\n", g.rong));
    }
    if let Some(h) = &g.hinh {
        s.push_str(&format!("hinh={}\n", noi(h)));
    }
    if let Some(b) = &g.bang_k {
        s.push_str(&format!("bang_k={}\n", ghi_bang(b)));
    }
    for (k, v) in [("k_ngoai", g.k_ngoai), ("k_trong", g.k_trong)] {
        if v.to_bits() != 0 {
            s.push_str(&format!("{k}={v}\n"));
        }
    }
}

impl GhiPhu {
    /// Danh sách ghi → văn bản.
    pub fn thanh_chuoi_ds(ds: &[GhiPhu]) -> String {
        let mut s = String::from(PHIEN_BAN);
        s.push('\n');
        for g in ds {
            s.push_str("[ghi]\n");
            s.push_str(&format!("loai={}\ntren={}\n", thoat(&g.loai), thoat(&g.tren)));
            if let Some(d) = &g.duoi {
                s.push_str(&format!("duoi={}\n", thoat(d)));
            }
            if !g.ten.is_empty() {
                let v: Vec<String> = g.ten.iter().map(|t| thoat(t)).collect();
                s.push_str(&format!("ten={}\n", v.join(",")));
            }
            if !g.he_so.is_empty() {
                s.push_str(&format!("he_so={}\n", noi(&g.he_so)));
            }
            ghi_so(g, &mut s);
            for (k, v) in &g.bo_sung {
                s.push_str(&format!("+{}={}\n", thoat(k), thoat(v)));
            }
        }
        s
    }

    /// Văn bản → danh sách ghi. Sai phiên bản, khoá lạ, số hỏng → `LoiPhu::GhiHong`.
    pub fn tu_chuoi_ds(s: &str) -> Result<Vec<GhiPhu>, LoiPhu> {
        let mut dong = s.lines().filter(|d| !d.trim().is_empty());
        if dong.next().map(str::trim) != Some(PHIEN_BAN) {
            return Err(LoiPhu::GhiHong(format!("thiếu dòng '{PHIEN_BAN}'")));
        }
        let mut ds: Vec<GhiPhu> = Vec::new();
        for d in dong {
            if d == "[ghi]" {
                ds.push(GhiPhu::default());
                continue;
            }
            let g = ds.last_mut().ok_or_else(|| LoiPhu::GhiHong(format!("dòng '{d}' trước [ghi]")))?;
            let (k, v) = d.split_once('=').ok_or_else(|| LoiPhu::GhiHong(format!("dòng thiếu '=': '{d}'")))?;
            match k {
                "loai" => g.loai = bo_thoat(v)?,
                "tren" => g.tren = bo_thoat(v)?,
                "duoi" => g.duoi = Some(bo_thoat(v)?),
                "ten" => g.ten = v.split(',').map(bo_thoat).collect::<Result<_, _>>()?,
                "he_so" => g.he_so = ds_so(v, k)?,
                "ban_kinh" => g.ban_kinh = so(v, k)?,
                "rong" => g.rong = so(v, k)?,
                "hinh" => g.hinh = Some(doc_hinh(v)?),
                "bang_k" => g.bang_k = Some(doc_bang(v)?),
                "k_ngoai" => g.k_ngoai = so(v, k)?,
                "k_trong" => g.k_trong = so(v, k)?,
                _ if k.starts_with('+') => {
                    g.bo_sung.insert(bo_thoat(&k[1..])?, bo_thoat(v)?);
                }
                _ => return Err(LoiPhu::GhiHong(format!("khoá lạ '{k}'"))),
            }
        }
        Ok(ds)
    }

    /// Ghi ĐÈ danh sách vào `nv.ghi_chu[KHOA_GHI_CHU]`.
    pub fn ghi_vao(ds: &[GhiPhu], nv: &mut NhanVat) {
        nv.ghi_chu.insert(KHOA_GHI_CHU.to_string(), GhiPhu::thanh_chuoi_ds(ds));
    }

    /// Nối thêm `ds` vào danh sách đã có trong `nv` (chưa có → như `ghi_vao`).
    pub fn them_vao(ds: &[GhiPhu], nv: &mut NhanVat) -> Result<(), LoiPhu> {
        let mut cu = GhiPhu::doc_tu(nv)?;
        cu.extend_from_slice(ds);
        GhiPhu::ghi_vao(&cu, nv);
        Ok(())
    }

    /// Đọc danh sách từ `nv`; chưa có khoá → rỗng.
    pub fn doc_tu(nv: &NhanVat) -> Result<Vec<GhiPhu>, LoiPhu> {
        match nv.ghi_chu.get(KHOA_GHI_CHU) {
            Some(s) => GhiPhu::tu_chuoi_ds(s),
            None => Ok(Vec::new()),
        }
    }
}
