//! Gói CharMorph thô (`names`, `cnt`, `idx`, `delta|weights`) → L3 (`Hinh`) và 93 nhóm đầu (`NhomTrongSo`);
//! tên ô vật liệu từ `config.yaml`. Con của `doc_mat`.
//!
//! `names`: tên UTF-8 nối bằng byte NUL — mảng u1 (L3, joints) hoặc MỘT chuỗi `|S` vô hướng (weights);
//! bỏ chuỗi rỗng cuối. `cnt` âm (morph đầy / separator) → `KhongHoTro`. Giá trị phải đúng `rong` × số ô
//! (weights 1, delta 3), sai → `SaiCo` (không panic khi cắt mảng sau đó).

use super::la_nhom_mat;
use crate::doi_truc;
use crate::kieu::{LoiNguon, NhomTrongSo};
use std::path::Path;
use xuong_kieu::kieu::{Hinh, LoiKieu, Vec3};
use xuong_npz::kieu::{DuLieu, MangNd};
use xuong_npz::npz::Npz;

/// Gói CharMorph đã đọc: mục i = ô `con_tro[i]..con_tro[i+1]`; `gia_tri` = giá trị phẳng (`rong` số mỗi ô).
pub(super) struct GoiCm {
    pub ten: Vec<String>,
    pub con_tro: Vec<usize>,
    pub chi_so: Vec<u32>,
    pub gia_tri: Vec<f32>,
}

/// Tách `names` theo byte NUL. Chấp nhận chuỗi (`|S`) hoặc mảng số nguyên mọi phần tử trong 0..=255 (u1;
/// xuong-npz nới u1/i2/u2 thành I32 nên kiểm theo GIÁ TRỊ). Kiểu khác / giá trị ngoài byte → `KhongHoTro`.
pub(super) fn ten_nul(m: &MangNd, noi: &str) -> Result<Vec<String>, LoiNguon> {
    let s = match &m.du_lieu {
        DuLieu::Chuoi(v) => v.join(""),
        DuLieu::I32(v) => {
            let b = v.iter().map(|&x| u8::try_from(x)).collect::<Result<Vec<u8>, _>>();
            let b = b.map_err(|_| LoiNguon::KhongHoTro(format!("{noi}: names có giá trị ngoài 0..=255 (không phải u1)")))?;
            String::from_utf8(b).map_err(|e| LoiNguon::KhongHoTro(format!("{noi}: names không phải UTF-8: {e}")))?
        }
        d => return Err(LoiNguon::KhongHoTro(format!("{noi}: names kiểu {} (cần u1 hoặc |S)", d.ten_kieu()))),
    };
    let mut ten: Vec<String> = s.split('\0').map(str::to_string).collect();
    while ten.last().is_some_and(|t| t.is_empty()) {
        ten.pop();
    }
    Ok(ten)
}

/// Đọc gói CharMorph tệp `p`, khoá giá trị `khoa_gt` với `rong` số mỗi ô.
pub(super) fn doc_goi(p: &Path, khoa_gt: &str, rong: usize, n: usize) -> Result<GoiCm, LoiNguon> {
    doc_goi_npz(&mut Npz::mo(p)?, &p.display().to_string(), khoa_gt, rong, n)
}

/// Như `doc_goi` trên npz đã mở (`noi` chỉ để báo lỗi): kiểm cnt ≥ 0, tổng cnt = số idx, giá trị = rong · số ô,
/// mọi chỉ số < n.
pub(super) fn doc_goi_npz(z: &mut Npz, noi: &str, khoa_gt: &str, rong: usize, n: usize) -> Result<GoiCm, LoiNguon> {
    let ten = ten_nul(&z.doc("names")?, noi)?;
    let cnt = z.doc("cnt")?.i64()?;
    if cnt.len() != ten.len() || cnt.iter().any(|&c| c < 0) {
        return Err(LoiNguon::KhongHoTro(format!("{noi}: {} tên ≠ {} cnt, hoặc cnt âm (morph đầy)", ten.len(), cnt.len())));
    }
    let mut con_tro = vec![0usize];
    con_tro.extend(cnt.iter().scan(0usize, |s, &c| {
        *s += c as usize;
        Some(*s)
    }));
    let idx = z.doc("idx")?.i64()?;
    let gia_tri = z.doc(khoa_gt)?.f32()?;
    let k = *con_tro.last().unwrap_or(&0);
    if idx.len() != k {
        return Err(LoiNguon::SaiCo { vat: format!("{noi}: idx (tổng cnt)"), can: k, co: idx.len() });
    }
    if gia_tri.len() != rong * k {
        return Err(LoiNguon::SaiCo { vat: format!("{noi}: {khoa_gt}"), can: rong * k, co: gia_tri.len() });
    }
    if let Some(&d) = idx.iter().find(|&&d| d < 0 || d as usize >= n) {
        return Err(LoiKieu::ChiSoNgoai { vat: format!("{noi}: idx"), chi_so: d.max(0) as usize, gioi_han: n }.into());
    }
    Ok(GoiCm { ten, con_tro, chi_so: idx.into_iter().map(|x| x as u32).collect(), gia_tri })
}

/// L3: mỗi mục → `Hinh`, delta đổi trục (dx, dz, −dy) — chỉ hoán vị/đổi dấu nên không mất bit.
pub(super) fn doc_l3(p: &Path, n: usize) -> Result<Vec<Hinh>, LoiNguon> {
    let g = doc_goi(p, "delta", 3, n)?;
    Ok(g.ten
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let (a, b) = (g.con_tro[i], g.con_tro[i + 1]);
            let delta = g.gia_tri[3 * a..3 * b].chunks(3).map(|c| doi_truc::huong(Vec3::from_slice(c))).collect();
            Hinh { ten: t.clone(), chi_so: g.chi_so[a..b].to_vec(), delta }
        })
        .collect())
}

/// 93 nhóm đầu (`la_nhom_mat`), thứ tự tệp, giữ ô trọng số 0.
pub(super) fn nhom_mat(g: &GoiCm) -> NhomTrongSo {
    let mut nhom = NhomTrongSo::rong();
    for (i, t) in g.ten.iter().enumerate().filter(|(_, t)| la_nhom_mat(t)) {
        let (a, b) = (g.con_tro[i], g.con_tro[i + 1]);
        nhom.them(t, &g.chi_so[a..b], &g.gia_tri[a..b]);
    }
    nhom
}

/// Trọng số (f64, N) của một nhóm theo tên trong gói weights; không có nhóm → toàn 0.
pub(super) fn trong_so(g: &GoiCm, ten: &str, n: usize) -> Vec<f64> {
    let mut ra = vec![0.0; n];
    if let Some(i) = g.ten.iter().position(|t| t == ten) {
        for o in g.con_tro[i]..g.con_tro[i + 1] {
            ra[g.chi_so[o] as usize] = g.gia_tri[o] as f64;
        }
    }
    ra
}

/// Danh sách `materials:` của config.yaml.
pub(super) fn ten_vat_lieu(p: &Path) -> Result<Vec<String>, LoiNguon> {
    let s = std::fs::read_to_string(p).map_err(|e| LoiNguon::Io(p.display().to_string(), e))?;
    tach_vat_lieu(&s, &p.display().to_string())
}

/// Bỏ chú thích ` #…` (hoặc cả dòng `#…`) và khoảng trắng cuối.
fn bo_chu_thich(d: &str) -> &str {
    let het = if d.trim_start().starts_with('#') { 0 } else { d.find(" #").unwrap_or(d.len()) };
    d[..het].trim_end()
}

/// Tách danh sách YAML phẳng `materials:` (khoá ở cột 0, không thư viện YAML): mục `- tên` (thụt lề hoặc cột 0),
/// bỏ dòng trống/chú thích, dừng ở khoá cấp trên kế tiếp; bỏ nháy bao tên. Không có khoá / danh sách rỗng →
/// `ThieuKhoa`; dòng thụt lề không phải mục `- ` (danh sách lồng, khoá con) → `KhongHoTro`.
pub(super) fn tach_vat_lieu(s: &str, noi: &str) -> Result<Vec<String>, LoiNguon> {
    let thieu = || LoiNguon::ThieuKhoa { tep: noi.to_string(), khoa: "materials".into() };
    let mut dong = s.lines().map(bo_chu_thich).skip_while(|d| *d != "materials:");
    dong.next().ok_or_else(thieu)?;
    let mut ra = Vec::new();
    for d in dong.filter(|d| !d.trim().is_empty()) {
        match d.trim_start().strip_prefix("- ") {
            Some(t) => ra.push(t.trim().trim_matches(|c| c == '"' || c == '\'').to_string()),
            None if !d.starts_with(' ') => break,
            None => return Err(LoiNguon::KhongHoTro(format!("{noi}: dòng lạ trong materials: '{d}'"))),
        }
    }
    if ra.is_empty() {
        return Err(thieu());
    }
    Ok(ra)
}
