//! Đọc kiểu tóc sinh từ "gói" (`goi.toml`) + 5 gói mặc định nhúng sẵn. Khoá lạ, thiếu `ten`, số không hữu hạn
//! hoặc ngoài khoảng đều là lỗi một dòng. Khoá vắng lấy đúng giá trị `NEN` nên gói chỉ ghi chỗ khác mặc định.

use crate::sinh_kieu::{KieuSinh, NEN};
use serde::Deserialize;

/// Một gói kiểu tóc đã đọc. `kieu.id`/`kieu.ten` là chuỗi rỗng: mã và tên do nơi giữ gói quản.
#[derive(Clone, Debug, PartialEq)]
pub struct GoiToc {
    pub ten: String,
    pub thu_tu: Option<i32>,
    pub kieu: KieuSinh,
}

/// 5 gói mặc định nhúng sẵn: (mã, nội dung), theo thứ tự bảng cũ.
pub const MAC_DINH: [(&str, &str); 5] = [
    ("sinh_ngang_cam", include_str!("../goi_mac_dinh/toc/sinh_ngang_cam/goi.toml")),
    ("sinh_mai_ngang", include_str!("../goi_mac_dinh/toc/sinh_mai_ngang/goi.toml")),
    ("sinh_dai_thang", include_str!("../goi_mac_dinh/toc/sinh_dai_thang/goi.toml")),
    ("sinh_dai_song", include_str!("../goi_mac_dinh/toc/sinh_dai_song/goi.toml")),
    ("sinh_bui_cao", include_str!("../goi_mac_dinh/toc/sinh_bui_cao/goi.toml")),
];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Tho {
    ten: String,
    thu_tu: Option<i32>,
    so_lon: Option<i64>,
    so_doan: Option<i64>,
    y_ngon: Option<f32>,
    lech_ngon: Option<f32>,
    rong: Option<f32>,
    re_ngoi: Option<bool>,
    ngoi: Option<f32>,
    phong: Option<f32>,
    song: Option<Vec<f32>>,
    cup: Option<f32>,
    mai: Option<f32>,
    y_mai: Option<f32>,
    bui: Option<Vec<f32>>,
    mau: Option<Vec<f32>>,
}

/// Số hữu hạn và nằm trong [thap, cao]; lỗi nêu tên khoá và khoảng.
fn trong(khoa: &str, v: f32, thap: f32, cao: f32) -> Result<f32, String> {
    if v.is_finite() && (thap..=cao).contains(&v) {
        Ok(v)
    } else {
        Err(format!("khoá `{khoa}` = {v} ngoài khoảng {thap}..{cao}"))
    }
}

fn so_nguyen(khoa: &str, v: Option<i64>, mac_dinh: u32, thap: i64, cao: i64) -> Result<u32, String> {
    match v {
        None => Ok(mac_dinh),
        Some(x) if (thap..=cao).contains(&x) => Ok(x as u32),
        Some(x) => Err(format!("khoá `{khoa}` = {x} ngoài khoảng {thap}..{cao}")),
    }
}

/// Khoá số thực tuỳ chọn: vắng → `mac_dinh`.
fn thuc(khoa: &str, v: Option<f32>, mac_dinh: f32, thap: f32, cao: f32) -> Result<f32, String> {
    v.map_or(Ok(mac_dinh), |v| trong(khoa, v, thap, cao))
}

/// Hàm đọc (đúng dạng `xuong_goi::Doc<GoiToc>`): (mã gói, nội dung goi.toml) → gói hoặc lý do lỗi.
pub fn doc(_ma: &str, noi_dung: &str) -> Result<GoiToc, String> {
    let t: Tho = toml::from_str(noi_dung).map_err(|e| format!("goi.toml lỗi: {}", e.message()))?;
    let so_ky_tu = t.ten.chars().count();
    if !(1..=40).contains(&so_ky_tu) {
        return Err(format!("khoá `ten` dài {so_ky_tu} ký tự, ngoài khoảng 1..40"));
    }
    if t.re_ngoi == Some(false) && t.ngoi.is_some() {
        return Err("khoá `ngoi` vô nghĩa khi `re_ngoi` = false".into());
    }
    let ngoi = if t.re_ngoi == Some(false) { None } else { Some(thuc("ngoi", t.ngoi, 0.0, -0.1, 0.1)?) };
    let song = match t.song {
        None => NEN.song,
        Some(v) => match v[..] {
            [a, b, c] => [trong("song[0]", a, 0.0, 0.1)?, trong("song[1]", b, 0.01, 1.0)?, trong("song[2]", c, 0.0, 1.0)?],
            _ => return Err("khoá `song` phải có đúng 3 số".into()),
        },
    };
    let bui = match t.bui {
        None => NEN.bui,
        Some(v) => match v[..] {
            [g, r] => [trong("bui[0]", g, 0.0, 90.0)?, trong("bui[1]", r, 0.0, 0.1)?],
            _ => return Err("khoá `bui` phải có đúng 2 số".into()),
        },
    };
    let mau = match t.mau {
        None => NEN.mau,
        Some(v) => match v[..] {
            [r, g, b] => [trong("mau[0]", r, 0.0, 1.0)?, trong("mau[1]", g, 0.0, 1.0)?, trong("mau[2]", b, 0.0, 1.0)?],
            _ => return Err("khoá `mau` phải có đúng 3 số".into()),
        },
    };
    let kieu = KieuSinh {
        so_lon: so_nguyen("so_lon", t.so_lon, NEN.so_lon, 1, 1000)?,
        so_doan: so_nguyen("so_doan", t.so_doan, NEN.so_doan, 2, 40)?,
        y_ngon: thuc("y_ngon", t.y_ngon, NEN.y_ngon, -2.0, 1.0)?,
        lech_ngon: thuc("lech_ngon", t.lech_ngon, NEN.lech_ngon, 0.0, 0.5)?,
        rong: thuc("rong", t.rong, NEN.rong, 0.001, 0.1)?,
        ngoi,
        phong: thuc("phong", t.phong, NEN.phong, 0.0, 0.1)?,
        song,
        cup: thuc("cup", t.cup, NEN.cup, 0.0, 1.0)?,
        mai: thuc("mai", t.mai, NEN.mai, 0.0, 90.0)?,
        y_mai: thuc("y_mai", t.y_mai, NEN.y_mai, 0.0, 1.0)?,
        bui,
        mau,
        ..NEN
    };
    Ok(GoiToc { ten: t.ten, thu_tu: t.thu_tu, kieu })
}
