//! Ghi lưới vào `BoDem` + JSON `mesh` (Python: `_glb_xuong.them_da` + `_glb_luoi.them_luoi`).
//! Thứ tự accessor như Python: JOINTS_n/WEIGHTS_n → POSITION → NORMAL → TEXCOORD_0 → TANGENT → chỉ số từng
//! primitive → nút gạt. Mọi primitive dùng chung thuộc tính đỉnh, skin và danh sách target.

use crate::hinh;
use crate::kieu::{ChiSoTam, DaK, HinhXuat, KieuKhop, LoiXuat, LuoiXuat};
use serde_json::{json, Map, Value};
use std::borrow::Cow;
use glam::Vec4;
use xuong_kieu::kieu::{Vec2, Vec3};
use xuong_glb::kieu::{BoDem, Dich, KieuPhan, LoiGlb};

fn glb(ten: &str) -> impl Fn(LoiGlb) -> LoiXuat + '_ {
    move |e| LoiXuat::Glb(format!("{ten}: {e}"))
}

/// Bộ cột thứ `s` (4 cột) của bảng N×`k` phẳng theo hàng. K = 4 → chính bảng (mượn, không chép).
fn cot_bo<T: Copy>(bang: &[T], k: usize, s: usize) -> Cow<'_, [T]> {
    if k == 4 {
        return Cow::Borrowed(bang);
    }
    let mut v = Vec::with_capacity(bang.len() / k * 4);
    bang.chunks_exact(k).for_each(|hang| v.extend_from_slice(&hang[4 * s..4 * s + 4]));
    Cow::Owned(v)
}

/// Mảng phẳng f32 từ véc-tơ (cấp đúng một lần).
fn phang<T, const N: usize>(v: &[T], mang: impl Fn(&T) -> [f32; N]) -> Vec<f32> {
    let mut ra = Vec::with_capacity(v.len() * N);
    v.iter().for_each(|x| ra.extend_from_slice(&mang(x)));
    ra
}

/// JOINTS_n / WEIGHTS_n: mỗi bộ 4 cột của bảng N×K.
fn ghi_da(dem: &mut BoDem, da: &DaK, n: usize, thuoc: &mut Map<String, Value>) -> Result<(), LoiXuat> {
    let k = da.k as usize;
    if k < 4 || k % 4 != 0 || da.khop.len() != n * k || da.trong_so.len() != n * k {
        return Err(LoiXuat::DauVaoSai(format!(
            "da K={k}: cần bội 4, bảng {} khớp / {} trọng số, kỳ vọng {n}×K",
            da.khop.len(),
            da.trong_so.len()
        )));
    }
    for s in 0..k / 4 {
        let cot = |i: usize| i * k + 4 * s..i * k + 4 * s + 4;
        let kh = match da.kieu_khop {
            KieuKhop::U8 => {
                let mut v = Vec::with_capacity(n * 4);
                for i in 0..n {
                    for &x in &da.khop[cot(i)] {
                        v.push(u8::try_from(x).map_err(|_| LoiXuat::DauVaoSai(format!("khớp {x} > 255 với kiểu u8")))?);
                    }
                }
                dem.them_u8(&v, KieuPhan::Vec4, Some(Dich::Dinh), false)
            }
            KieuKhop::U16 => dem.them_u16(&cot_bo(&da.khop, k, s), KieuPhan::Vec4, Some(Dich::Dinh), false),
        }
        .map_err(glb(&format!("JOINTS_{s}")))?;
        let w = cot_bo(&da.trong_so, k, s);
        let tr = dem.them_f32(&w, KieuPhan::Vec4, Some(Dich::Dinh), false).map_err(glb(&format!("WEIGHTS_{s}")))?;
        thuoc.insert(format!("JOINTS_{s}"), json!(kh));
        thuoc.insert(format!("WEIGHTS_{s}"), json!(tr));
    }
    Ok(())
}

fn chi_so(dem: &mut BoDem, c: &ChiSoTam) -> Result<u32, LoiGlb> {
    match c {
        ChiSoTam::U16(v) => dem.them_u16(v, KieuPhan::Scalar, Some(Dich::ChiSo), false),
        ChiSoTam::U32(v) => dem.them_u32(v, KieuPhan::Scalar, Some(Dich::ChiSo), false),
    }
}

/// Ghi toàn bộ lưới và trả JSON `mesh` (`primitives`, và `weights`/`extras.targetNames` khi có nút gạt).
/// `da` = None → không JOINTS/WEIGHTS. `so_vat_lieu` = số vật liệu sẽ ghi (primitive trỏ ngoài → `DauVaoSai`).
/// Thuộc tính độ dài khác `vi_tri` → `DauVaoSai`.
pub fn ghi_mesh(
    dem: &mut BoDem,
    ten: &str,
    luoi: &LuoiXuat,
    da: Option<&DaK>,
    hinh_xuat: &[HinhXuat],
    so_vat_lieu: usize,
) -> Result<Value, LoiXuat> {
    let n = luoi.vi_tri.len();
    if luoi.phap.len() != n || luoi.uv.as_ref().is_some_and(|u| u.len() != n) || luoi.tiep_tuyen.as_ref().is_some_and(|t| t.len() != n) {
        return Err(LoiXuat::DauVaoSai("lưới: pháp tuyến/uv/tiếp tuyến khác số đỉnh".into()));
    }
    if luoi.nguyen_thuy.is_empty() {
        return Err(LoiXuat::DauVaoSai("lưới không có primitive".into()));
    }
    if let Some(p) = luoi.nguyen_thuy.iter().find(|p| p.vat_lieu as usize >= so_vat_lieu) {
        return Err(LoiXuat::DauVaoSai(format!("primitive trỏ vật liệu {} ≥ {so_vat_lieu}", p.vat_lieu)));
    }
    let mut thuoc = Map::new();
    if let Some(d) = da {
        ghi_da(dem, d, n, &mut thuoc)?;
    }
    let vt = dem.them_f32(&phang(&luoi.vi_tri, Vec3::to_array), KieuPhan::Vec3, Some(Dich::Dinh), true).map_err(glb("POSITION"))?;
    thuoc.insert("POSITION".into(), json!(vt));
    let ph = dem.them_f32(&phang(&luoi.phap, Vec3::to_array), KieuPhan::Vec3, Some(Dich::Dinh), false).map_err(glb("NORMAL"))?;
    thuoc.insert("NORMAL".into(), json!(ph));
    if let Some(uv) = &luoi.uv {
        let p = phang(uv, Vec2::to_array);
        let a = dem.them_f32(&p, KieuPhan::Vec2, Some(Dich::Dinh), false).map_err(glb("TEXCOORD_0"))?;
        thuoc.insert("TEXCOORD_0".into(), json!(a));
    }
    if let Some(tt) = &luoi.tiep_tuyen {
        let p = phang(tt, Vec4::to_array);
        let a = dem.them_f32(&p, KieuPhan::Vec4, Some(Dich::Dinh), false).map_err(glb("TANGENT"))?;
        thuoc.insert("TANGENT".into(), json!(a));
    }
    let chi: Vec<u32> = luoi.nguyen_thuy.iter().map(|p| chi_so(dem, &p.chi_so).map_err(glb("chỉ số"))).collect::<Result<_, _>>()?;
    let targets = hinh::ghi(dem, hinh_xuat, n)?;
    let prims: Vec<Value> = luoi
        .nguyen_thuy
        .iter()
        .zip(&chi)
        .map(|(p, &c)| {
            let mut o = json!({ "attributes": thuoc, "indices": c, "material": p.vat_lieu, "mode": 4 });
            if !targets.is_empty() {
                o["targets"] = Value::Array(targets.clone());
            }
            o
        })
        .collect();
    let mut mesh = json!({ "name": ten, "primitives": prims });
    if !hinh_xuat.is_empty() {
        mesh["weights"] = json!(vec![0.0; hinh_xuat.len()]);
        mesh["extras"] = hinh::extras(&hinh::ten(hinh_xuat))?;
    }
    Ok(mesh)
}
