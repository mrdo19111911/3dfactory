//! BoDem: gom mảng → bufferView căn 4 byte + accessor (min/max chính xác, cấm NaN/inf).
//! Chuyển từ `bo_xuong/_glb_dem.py::BoDem.them`; thêm kiểu thành phần thứ 5 là i16 (SHORT, 5122).
use crate::kieu::{BoDem, Dich, KieuPhan, LoiGlb, Value};
use serde_json::json;

pub(crate) const SHORT: u32 = 5122;
pub(crate) const UBYTE: u32 = 5121;
pub(crate) const USHORT: u32 = 5123;
pub(crate) const UINT: u32 = 5125;
pub(crate) const FLOAT: u32 = 5126;
pub(crate) const DICH_DINH: u32 = 34962;
pub(crate) const DICH_CHI_SO: u32 = 34963;

/// Số thành phần và tên glTF của một KieuPhan.
pub(crate) fn so_phan(k: KieuPhan) -> (usize, &'static str) {
    match k {
        KieuPhan::Scalar => (1, "SCALAR"),
        KieuPhan::Vec2 => (2, "VEC2"),
        KieuPhan::Vec3 => (3, "VEC3"),
        KieuPhan::Vec4 => (4, "VEC4"),
        KieuPhan::Mat4 => (16, "MAT4"),
    }
}

/// Một kiểu thành phần ghi được: mã glTF, cỡ byte, ghi little-endian, đổi sang số JSON.
pub(crate) trait PhanTu: Copy + PartialOrd {
    const MA: u32;
    const CO: usize;
    /// Ghi little-endian vào đúng `CO` byte của `o`.
    fn ghi(self, o: &mut [u8]);
    fn so_json(self) -> Value;
    fn huu_han(self) -> bool {
        true
    }
}

macro_rules! phan_tu_nguyen {
    ($t:ty, $ma:expr) => {
        impl PhanTu for $t {
            const MA: u32 = $ma;
            const CO: usize = std::mem::size_of::<$t>();
            fn ghi(self, o: &mut [u8]) {
                o.copy_from_slice(&self.to_le_bytes());
            }
            fn so_json(self) -> Value {
                Value::from(self as i64)
            }
        }
    };
}
phan_tu_nguyen!(u8, UBYTE);
phan_tu_nguyen!(u16, USHORT);
phan_tu_nguyen!(u32, UINT);
phan_tu_nguyen!(i16, SHORT);

impl PhanTu for f32 {
    const MA: u32 = FLOAT;
    const CO: usize = 4;
    fn ghi(self, o: &mut [u8]) {
        o.copy_from_slice(&self.to_le_bytes());
    }
    /// f32 → f64 chính xác (như `float(x)` của Python), nên đọc lại ép f32 ra đúng giá trị cũ.
    fn so_json(self) -> Value {
        Value::from(self as f64)
    }
    fn huu_han(self) -> bool {
        self.is_finite()
    }
}

/// Thêm một bufferView chứa `du` (đệm 0 tới bội 4). byteOffset luôn chia hết cho 4. Trả chỉ số view.
pub(crate) fn them_view(bo: &mut BoDem, du: &[u8], dich: Option<Dich>) -> Result<u32, LoiGlb> {
    let dau = bo.bin.len();
    let cuoi = dau + du.len() + (4 - du.len() % 4) % 4;
    if cuoi > u32::MAX as usize {
        return Err(LoiGlb::QuaLon(format!("BIN sẽ dài {cuoi} byte (> 4 GiB)")));
    }
    bo.bin.extend_from_slice(du);
    bo.bin.resize(cuoi, 0);
    Ok(them_view_json(bo, dau, du.len(), dich))
}

/// Ghi JSON bufferView cho `dai` byte bắt đầu ở `dau` của BIN (đã có sẵn trong `bo.bin`). Trả chỉ số view.
fn them_view_json(bo: &mut BoDem, dau: usize, dai: usize, dich: Option<Dich>) -> u32 {
    let mut v = json!({ "buffer": 0, "byteOffset": dau, "byteLength": dai });
    match dich {
        Some(Dich::Dinh) => v["target"] = json!(DICH_DINH),
        Some(Dich::ChiSo) => v["target"] = json!(DICH_CHI_SO),
        None => {}
    }
    bo.views.push(v);
    bo.views.len() as u32 - 1
}

/// Kiểm phần không phụ thuộc giá trị (đích, số phần tử, cỡ BIN). Mảng đã khác rỗng và chia hết `so`.
fn kiem_tinh<T: PhanTu>(bo: &BoDem, dai: usize, kieu: KieuPhan, dich: Option<Dich>) -> Result<(), LoiGlb> {
    let so = so_phan(kieu).0;
    match dich {
        Some(Dich::Dinh) if (T::CO * so) % 4 != 0 => {
            return Err(LoiGlb::DauVaoSai(format!("thuộc tính đỉnh phải có phần tử bội 4 byte (đang {} byte)", T::CO * so)))
        }
        Some(Dich::ChiSo) if kieu != KieuPhan::Scalar || !matches!(T::MA, UBYTE | USHORT | UINT) => {
            return Err(LoiGlb::DauVaoSai("chỉ số tam giác phải là SCALAR u8/u16/u32".into()))
        }
        _ if dai / so > u32::MAX as usize => return Err(LoiGlb::QuaLon("số phần tử > u32".into())),
        _ => {}
    }
    let co = dai * T::CO;
    let cuoi = bo.bin.len() + co + (4 - co % 4) % 4;
    if cuoi > u32::MAX as usize {
        return Err(LoiGlb::QuaLon(format!("BIN sẽ dài {cuoi} byte (> 4 GiB)")));
    }
    Ok(())
}

/// Min/max từng thành phần (giá trị đã hữu hạn).
pub(crate) fn min_max<T: PhanTu>(du: &[T], so: usize) -> (Vec<Value>, Vec<Value>) {
    let mut mn: Vec<T> = du[..so].to_vec();
    let mut mx = mn.clone();
    for hang in du.chunks_exact(so) {
        for (j, &x) in hang.iter().enumerate() {
            if x < mn[j] {
                mn[j] = x;
            }
            if x > mx[j] {
                mx[j] = x;
            }
        }
    }
    (mn.into_iter().map(T::so_json).collect(), mx.into_iter().map(T::so_json).collect())
}

/// Thêm mảng phẳng kiểu bất kỳ: một bufferView + một accessor. Trả chỉ số accessor.
/// Ghi THẲNG vào BIN (không qua mảng byte tạm); lỗi → BIN cắt về như cũ. Thứ tự báo lỗi như bản kiểm tuần tự cũ:
/// rỗng → không chia hết → NaN/inf → đích/số phần tử/cỡ BIN.
pub(crate) fn them_chung<T: PhanTu>(
    bo: &mut BoDem,
    du: &[T],
    kieu: KieuPhan,
    dich: Option<Dich>,
    co_min_max: bool,
) -> Result<u32, LoiGlb> {
    let (so, ten) = so_phan(kieu);
    if du.is_empty() {
        return Err(LoiGlb::DauVaoSai("mảng rỗng (glTF cấm accessor count = 0)".into()));
    }
    if du.len() % so != 0 {
        return Err(LoiGlb::DauVaoSai(format!("độ dài {} không chia hết cho {so} ({ten})", du.len())));
    }
    let khong_huu_han = |du: &[T]| du.iter().position(|x| !x.huu_han()).map(|vi_tri| LoiGlb::KhongHuuHan { vi_tri });
    if let Err(e) = kiem_tinh::<T>(bo, du.len(), kieu, dich) {
        return Err(khong_huu_han(du).unwrap_or(e));
    }
    let dau = bo.bin.len();
    let co = du.len() * T::CO;
    bo.bin.resize(dau + co + (4 - co % 4) % 4, 0);
    let mut xau = false;
    for (o, &x) in bo.bin[dau..dau + co].chunks_exact_mut(T::CO).zip(du) {
        xau |= !x.huu_han();
        x.ghi(o);
    }
    if xau {
        bo.bin.truncate(dau);
        return Err(khong_huu_han(du).expect("đã thấy NaN/inf"));
    }
    let view = them_view_json(bo, dau, co, dich);
    let mut ac = json!({ "bufferView": view, "componentType": T::MA, "count": du.len() / so, "type": ten });
    if co_min_max {
        let (mn, mx) = min_max(du, so);
        ac["min"] = Value::Array(mn);
        ac["max"] = Value::Array(mx);
    }
    bo.acc.push(ac);
    Ok(bo.acc.len() as u32 - 1)
}

pub(crate) fn them_f32(bo: &mut BoDem, du: &[f32], k: KieuPhan, d: Option<Dich>, mm: bool) -> Result<u32, LoiGlb> {
    them_chung(bo, du, k, d, mm)
}
pub(crate) fn them_u8(bo: &mut BoDem, du: &[u8], k: KieuPhan, d: Option<Dich>, mm: bool) -> Result<u32, LoiGlb> {
    them_chung(bo, du, k, d, mm)
}
pub(crate) fn them_u16(bo: &mut BoDem, du: &[u16], k: KieuPhan, d: Option<Dich>, mm: bool) -> Result<u32, LoiGlb> {
    them_chung(bo, du, k, d, mm)
}
pub(crate) fn them_u32(bo: &mut BoDem, du: &[u32], k: KieuPhan, d: Option<Dich>, mm: bool) -> Result<u32, LoiGlb> {
    them_chung(bo, du, k, d, mm)
}
pub(crate) fn them_i16(bo: &mut BoDem, du: &[i16], k: KieuPhan, d: Option<Dich>, mm: bool) -> Result<u32, LoiGlb> {
    them_chung(bo, du, k, d, mm)
}

/// Ảnh đã mã hoá: kiểm mime + chữ ký đầu file, thêm bufferView (không target, không accessor).
pub(crate) fn them_anh(bo: &mut BoDem, byte: &[u8], mime: &str) -> Result<u32, LoiGlb> {
    let chu_ky: &[u8] = match mime {
        "image/png" => b"\x89PNG\r\n\x1a\n",
        "image/jpeg" => b"\xFF\xD8\xFF",
        _ => return Err(LoiGlb::DauVaoSai(format!("mime ảnh lạ '{mime}' (chỉ image/png, image/jpeg)"))),
    };
    if !byte.starts_with(chu_ky) {
        return Err(LoiGlb::DauVaoSai(format!("byte ảnh không có chữ ký của {mime}")));
    }
    them_view(bo, byte, None)
}

#[cfg(test)]
#[path = "dem_thu.rs"]
mod thu;
