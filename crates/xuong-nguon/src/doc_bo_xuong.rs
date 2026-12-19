//! NGUON-2.4 — đọc npz của `bo_xuong` (`luu_nhan_vat`, `luu_chuyen_dong`) → NhanVat / ChuyenDong hệ glTF.
//!
//! Đáp án Python: `bo_xuong/_kieu_tep.py` (npz NÉN deflate — `np.savez_compressed`).
//! Nhân vật — khoá: dinh (N,3), tam (T,3), cha (B,), nghi (B,4,4), dai (B,), da_chi_so (N,K), da_trong_so (N,K),
//! json (0 chiều: {"ten", "lop", "ten_vrm": {vrm: tên xương}, "hinh": [tên]}), meta_khung, meta (JSON),
//! hinh_<i>_chi_so, hinh_<i>_delta. Da Python (N,K) → CSR BỎ ô trọng số 0. lop → `LopXuong::tu_ten`.
//! meta/meta_khung → `NhanVat.ghi_chu` (khoá "meta", "meta_khung", giá trị JSON nguyên văn).
//! Chuyển động — khoá: xoay (F,B,4) xyzw, tinh_tien (F,B,3), json ({"ten","fps","lap","hinh"}), meta, hinh_<i>.
//! Đổi trục: đọc vào hệ Python rồi gọi `doi_truc::nhan_vat` / `doi_truc::chuyen_dong` (xoay giữ, tinh_tien gốc đổi).
//! Kiểm: `vang/nguon/bx_nhan_vat.npz`, `bx_chuyen_dong.npz`: đỉnh/nghi ≤ 1e-6 sau đổi trục; tên/ten_vrm bằng tuyệt đối.
//!
//! Chi tiết đã chốt theo golden `bx_ky_vong`: ô da GIỮ khi w > 0 (file có 12 ô −5,55e-17 → bỏ, 408 ô chứ không
//! phải 420), giữ thứ tự cột của file; `ten_vrm` xếp theo thứ tự bảng VRM; `NhanVat.ten` = tên file bỏ đuôi;
//! `ChuyenDong.meta` = từng khoá của object JSON `meta` → giá trị JSON (chuỗi đã serialize).

use crate::doi_truc;
use crate::kieu::LoiNguon;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;
use tep::{ds_chuoi, vec3_f32, Tep};
use xuong_kieu::kieu::{BoKhung, ChuyenDong, Da, DMat4, Hinh, LopXuong, NhanVat, Quat, TenVrm, Vec3, Xuong};

#[path = "doc_bo_xuong_tep.rs"]
mod tep;

/// Bộ khung hệ Python: cha −1 → None, nghi numpy (hàng) → DMat4 → f32, lop, ten_vrm theo bảng VRM.
fn doc_khung(t: &mut Tep, j: &Value) -> Result<BoKhung, LoiNguon> {
    let ten = ds_chuoi(j, "ten", &t.tep)?;
    let lop = ds_chuoi(j, "lop", &t.tep)?;
    let (cha, dai, nghi) = (t.i64("cha")?, t.f64("dai")?, t.f64("nghi")?);
    let b = ten.len();
    t.so_co("cha", b, cha.len())?;
    t.so_co("dai", b, dai.len())?;
    t.so_co("json.lop", b, lop.len())?;
    t.so_co("nghi (B·16)", b * 16, nghi.len())?;
    let mut xuong = Vec::with_capacity(b);
    for i in 0..b {
        let lop_i = LopXuong::tu_ten(&lop[i]).ok_or_else(|| LoiNguon::TenLa { loai: "lớp xương", ten: lop[i].clone() })?;
        let m = DMat4::from_cols_slice(&nghi[i * 16..(i + 1) * 16]).transpose();
        xuong.push(Xuong { ten: ten[i].clone(), cha: usize::try_from(cha[i]).ok(), nghi: m.as_mat4(), dai: dai[i] as f32, lop: lop_i });
    }
    let loi_vrm = || LoiNguon::Json(t.tep.clone(), "json.ten_vrm: cần object {tên VRM: tên xương}".into());
    let mut vrm = Vec::new();
    for (v, x) in j.get("ten_vrm").and_then(Value::as_object).ok_or_else(loi_vrm)? {
        let tv = TenVrm::tu_ten(v).ok_or_else(|| LoiNguon::TenLa { loai: "tên VRM", ten: v.clone() })?;
        let x = x.as_str().ok_or_else(loi_vrm)?;
        let i = ten.iter().position(|n| n == x).ok_or_else(|| LoiNguon::TenLa { loai: "xương", ten: x.into() })?;
        vrm.push((tv, i));
    }
    vrm.sort_by_key(|(v, _)| v.chi_so());
    Ok(BoKhung::moi(xuong, vrm)?)
}

/// Da (N,K) → CSR, giữ ô w > 0 theo thứ tự cột của file.
fn doc_da(t: &mut Tep, n: usize) -> Result<Da, LoiNguon> {
    let (cs, ts) = (t.u32("da_chi_so")?, t.f32("da_trong_so")?);
    t.so_co("da_chi_so", ts.len(), cs.len())?;
    let k = ts.len().checked_div(n).unwrap_or(0);
    t.so_co("da_trong_so (N·K)", n * k, ts.len())?;
    let mut da = Da { con_tro: Vec::with_capacity(n + 1), xuong: Vec::new(), trong_so: Vec::new() };
    da.con_tro.push(0);
    for i in 0..n {
        for c in i * k..(i + 1) * k {
            if ts[c] > 0.0 {
                da.xuong.push(cs[c]);
                da.trong_so.push(ts[c]);
            }
        }
        da.con_tro.push(da.xuong.len() as u32);
    }
    Ok(da)
}

/// Đọc nhân vật (đã đổi sang glTF).
pub fn nap_nhan_vat(p: &Path) -> Result<NhanVat, LoiNguon> {
    let mut t = Tep::mo(p)?;
    let j = t.json("json")?;
    let khung = doc_khung(&mut t, &j)?;
    let dinh: Vec<Vec3> = t.f64("dinh")?.as_chunks::<3>().0.iter().map(|c| glam::DVec3::from_array(*c).as_vec3()).collect();
    let tam = t.u32("tam")?.as_chunks::<3>().0.to_vec();
    let da = doc_da(&mut t, dinh.len())?;
    let mut hinh = Vec::new();
    for (i, ten) in ds_chuoi(&j, "hinh", &t.tep)?.into_iter().enumerate() {
        let chi_so = t.u32(&format!("hinh_{i}_chi_so"))?;
        let delta = vec3_f32(&t.f32(&format!("hinh_{i}_delta"))?);
        hinh.push(Hinh { ten, chi_so, delta });
    }
    let mut ghi_chu = BTreeMap::new();
    for k in ["meta", "meta_khung"] {
        ghi_chu.insert(k.to_string(), t.chuoi(k)?);
    }
    let ten = p.file_stem().map_or(String::new(), |s| s.to_string_lossy().into_owned());
    let nv = NhanVat { ten, dinh, tam, khung, da: Some(da), hinh, ghi_chu, ..Default::default() };
    nv.kiem()?;
    Ok(doi_truc::nhan_vat(&nv))
}

/// Đọc chuyển động cho bộ khung `k` (để biết xương gốc khi đổi trục `tinh_tien`; kiểm số xương).
pub fn nap_chuyen_dong(p: &Path, k: &BoKhung) -> Result<ChuyenDong, LoiNguon> {
    let mut t = Tep::mo(p)?;
    let j = t.json("json")?;
    let b = k.so_xuong();
    let (xoay, tt) = (t.f64("xoay")?, t.f64("tinh_tien")?);
    let f = if b == 0 { 0 } else { xoay.len() / (4 * b) };
    t.so_co("xoay (F·B·4)", f * b * 4, xoay.len())?;
    t.so_co("tinh_tien (F·B·3)", f * b * 3, tt.len())?;
    let tep = t.tep.clone();
    let loi = |m: &str| LoiNguon::Json(tep.clone(), format!("json.{m}"));
    let ten = j.get("ten").and_then(Value::as_str).ok_or_else(|| loi("ten: cần chuỗi"))?.to_string();
    let fps = j.get("fps").and_then(Value::as_f64).ok_or_else(|| loi("fps: cần số"))? as f32;
    let lap = j.get("lap").and_then(Value::as_bool).ok_or_else(|| loi("lap: cần bool"))?;
    let mut hinh = Vec::new();
    for (i, ten_h) in ds_chuoi(&j, "hinh", &tep)?.into_iter().enumerate() {
        let v = t.f32(&format!("hinh_{i}"))?;
        t.so_co(&format!("hinh_{i} (F)"), f, v.len())?;
        hinh.push((ten_h, v));
    }
    let meta = match t.json("meta")? {
        Value::Object(m) => m.into_iter().map(|(k, v)| (k, v.to_string())).collect(),
        _ => return Err(loi("meta: cần object")),
    };
    let cd = ChuyenDong {
        ten,
        fps,
        so_khung: f,
        so_xuong: b,
        xoay: xoay.as_chunks::<4>().0.iter().map(|c| Quat::from_xyzw(c[0] as f32, c[1] as f32, c[2] as f32, c[3] as f32)).collect(),
        tinh_tien: tt.as_chunks::<3>().0.iter().map(|c| glam::DVec3::from_array(*c).as_vec3()).collect(),
        hinh,
        lap,
        meta,
    };
    let cd = doi_truc::chuyen_dong(&cd, k);
    cd.kiem(k)?;
    Ok(cd)
}

#[cfg(test)]
#[path = "doc_bo_xuong_vang.rs"]
mod vang;
