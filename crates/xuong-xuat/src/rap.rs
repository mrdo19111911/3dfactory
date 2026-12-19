//! HÀM RÁP GLB CÔNG KHAI (dùng chung cho bộ "glb", "vrm", "web"): nhận các phần đã chuẩn bị (`PhanGlb`) → JSON glTF
//! + `BoDem` (`rap_phan`) → byte GLB (`rap_glb`). Không tính toán nặng, chỉ ghi: người gọi tự chuẩn bị cây nút
//! (`cay_nut`), IBM (`skin`), da K (`cat_da`), lưới (`luoi`), nút gạt (`hinh`), hoạt ảnh (`hoat_anh`), ảnh (`vat_lieu`).
//!
//! Bố cục nút (như Python `ghi_glb`): 0..B−1 = xương, B = `goc_chung` (nếu nhiều gốc), cuối = nút lưới (mesh 0,
//! skin 0 nếu có da, không TRS) ở gốc scene. Thứ tự accessor: IBM → da → POSITION… → chỉ số → nút gạt → hoạt ảnh;
//! ảnh nhúng ghi CUỐI cùng (để accessor i ↔ bufferView i còn thẳng hàng với Python tới phần hoạt ảnh).

use crate::kieu::{AnhMa, CayNut, ChiSoTam, DaK, DuLieuHinh, HinhXuat, HoatAnhXuat, KieuKhop, LoiXuat, LuoiXuat};
use crate::{cay_nut, luoi, skin, vat_lieu};
use serde_json::{json, Value};
use xuong_glb::kieu::{BoDem, KieuPhan};
use xuong_kieu::kieu::{Mat4, MoTaVatLieu};

/// Các phần đã chuẩn bị của một GLB (mượn, không sao chép).
#[derive(Clone, Copy)]
pub struct PhanGlb<'a> {
    /// Tên mesh và nút lưới.
    pub ten: &'a str,
    pub cay: &'a CayNut,
    /// IBM từng xương (đúng B phần tử khi có `da`; bỏ qua khi `da` = None).
    pub ibm: &'a [Mat4],
    pub luoi: &'a LuoiXuat,
    /// None = lưới không gắn xương (không skin, không JOINTS/WEIGHTS).
    pub da: Option<&'a DaK>,
    pub hinh: &'a [HinhXuat],
    pub hoat_anh: &'a [HoatAnhXuat],
    /// Rỗng = một vật liệu mặc định "da".
    pub vat_lieu: &'a [MoTaVatLieu],
    pub anh: &'a [AnhMa],
}

/// Kết quả `rap_phan`: JSON glTF (chưa có accessors/bufferViews/buffers — `BoDem::dong_goi` điền), bộ đệm, chỉ số.
#[derive(Debug)]
pub struct DaRap {
    pub gltf: Value,
    pub dem: BoDem,
    /// Chỉ số nút lưới (nút cuối).
    pub nut_luoi: u32,
    /// Tổng số nút gồm cả nút lưới.
    pub so_nut: u32,
}

/// Kết quả `rap_glb`.
#[derive(Clone, Debug)]
pub struct GlbRap {
    pub byte: Vec<u8>,
    pub nut_luoi: u32,
    pub so_nut: u32,
}

fn glb(e: xuong_glb::kieu::LoiGlb) -> LoiXuat {
    LoiXuat::Glb(e.to_string())
}

/// Kiểm các phần ăn khớp nhau (số xương, kênh weights ↔ nút gạt) trước khi ghi.
fn kiem(p: &PhanGlb) -> Result<usize, LoiXuat> {
    let sai = |m: String| Err(LoiXuat::DauVaoSai(format!("ráp GLB: {m}")));
    let tong = p.cay.nut.len();
    let so_xuong = tong - usize::from(p.cay.goc_chung.is_some());
    if so_xuong == 0 || p.cay.skeleton().is_none() {
        return sai("cây nút không có xương/gốc".into());
    }
    if p.da.is_some() && p.ibm.len() != so_xuong {
        return sai(format!("{} IBM nhưng {so_xuong} xương", p.ibm.len()));
    }
    let h = p.hinh.len();
    for ha in p.hoat_anh {
        let f = ha.thoi_gian.len();
        if ha.hinh.as_ref().is_some_and(|w| w.len() != f * h) {
            return sai(format!("hoạt ảnh '{}': kênh weights không bằng {f} khung × {h} nút gạt", ha.ten));
        }
    }
    Ok(so_xuong)
}

/// Chỗ dành thêm cho phần đầu GLB + JSON (và phần mở rộng VRM gắn sau) để đóng gói ngay trên vùng nhớ BIN.
const CHO_JSON: usize = 256 << 10;

/// Ước (trên) cỡ BIN + `CHO_JSON`: đặt trước một lần cho `BoDem` → BIN không cấp phát lại khi lớn dần. Chỉ ảnh hưởng
/// tốc độ (ước thiếu → Vec tự nới), không ảnh hưởng nội dung.
fn uoc_co(p: &PhanGlb) -> usize {
    let n = p.luoi.vi_tri.len();
    let le = |b: usize| b + 3;
    let mut co = le(p.ibm.len() * 64) + 4 * le(n * 12) + le(n * 8);
    if let Some(d) = p.da {
        co += le(d.khop.len() * if d.kieu_khop == KieuKhop::U8 { 1 } else { 2 }) + le(d.trong_so.len() * 4) + 8;
    }
    for t in &p.luoi.nguyen_thuy {
        co += le(match &t.chi_so {
            ChiSoTam::U16(v) => v.len() * 2,
            ChiSoTam::U32(v) => v.len() * 4,
        });
    }
    for h in p.hinh {
        co += match &h.du_lieu {
            DuLieuHinh::Thua { chi_so, .. } => chi_so.len() * 16 + 6,
            DuLieuHinh::Dac(v) => le(v.len() * 12),
        };
    }
    for h in p.hoat_anh {
        let f = h.thoi_gian.len();
        co += le(f * 4) + h.xoay.len() * le(f * 16) + h.tinh_tien.len() * le(f * 12);
        co += h.hinh.as_ref().map_or(0, |w| le(w.len() * 4));
    }
    co + p.anh.iter().map(|a| le(a.byte.len())).sum::<usize>() + CHO_JSON
}

/// Ráp JSON + `BoDem` (chưa đóng gói) — để miền khác chèn `extensions`/`extras` vào `gltf` trước `dong_goi`.
/// Lỗi bất nhất giữa các phần → `DauVaoSai`; lỗi ghi → `Glb`.
pub fn rap_phan(p: &PhanGlb) -> Result<DaRap, LoiXuat> {
    let so_xuong = kiem(p)?;
    let skeleton = p.cay.skeleton().unwrap_or(0);
    let mut nodes = cay_nut::sang_json(p.cay)?;
    let mut dem = BoDem::moi();
    dem.du_tru(uoc_co(p));
    let skin_json = match p.da {
        Some(_) => {
            let phang: Vec<f32> = p.ibm.iter().flat_map(|m| m.to_cols_array()).collect();
            let acc = dem.them_f32(&phang, KieuPhan::Mat4, None, false).map_err(glb)?;
            Some(skin::json(so_xuong, skeleton, acc)?)
        }
        None => None,
    };
    let so_vat_lieu = p.vat_lieu.len().max(1);
    let mesh = luoi::ghi_mesh(&mut dem, p.ten, p.luoi, p.da, p.hinh, so_vat_lieu)?;
    let nut_luoi = nodes.len() as u32;
    let mut nut = json!({ "name": p.ten, "mesh": 0 });
    if skin_json.is_some() {
        nut["skin"] = json!(0);
    }
    nodes.push(nut);
    let mut scene = p.cay.goc_scene.clone();
    scene.push(nut_luoi);
    let mut gltf = json!({
        "asset": { "version": "2.0", "generator": "xuong-xuat" },
        "scene": 0,
        "scenes": [{ "nodes": scene }],
        "nodes": nodes,
        "meshes": [mesh],
    });
    if let Some(s) = skin_json {
        gltf["skins"] = json!([s]);
    }
    let ha: Vec<Value> = p.hoat_anh.iter().map(|h| crate::hoat_anh::ghi(&mut dem, h, nut_luoi)).collect::<Result<_, _>>()?;
    if !ha.is_empty() {
        gltf["animations"] = Value::Array(ha);
    }
    let view = vat_lieu::them_vao_dem(&mut dem, p.anh)?;
    let mime: Vec<&str> = p.anh.iter().map(|a| a.mime.as_str()).collect();
    let vl = vat_lieu::json(p.vat_lieu, &view, &mime)?;
    for (khoa, mang) in [("materials", vl.materials), ("textures", vl.textures), ("samplers", vl.samplers), ("images", vl.images)] {
        if !mang.is_empty() {
            gltf[khoa] = Value::Array(mang);
        }
    }
    Ok(DaRap { gltf, dem, nut_luoi, so_nut: nut_luoi + 1 })
}

/// Ráp rồi đóng gói thành byte GLB 2.0.
///
/// ```text
/// pub fn rap_glb(p: &PhanGlb) -> Result<GlbRap, LoiXuat>
/// ```
pub fn rap_glb(p: &PhanGlb) -> Result<GlbRap, LoiXuat> {
    let DaRap { gltf, dem, nut_luoi, so_nut } = rap_phan(p)?;
    let byte = dem.dong_goi(gltf).map_err(glb)?;
    Ok(GlbRap { byte, nut_luoi, so_nut })
}
