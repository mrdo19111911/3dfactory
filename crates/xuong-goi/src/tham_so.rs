//! Tham số tự vẽ của gói: các khối `[[tham_so]]` trong `goi.toml`, chung cho MỌI loại gói.
//! Kho tách `[[tham_so]]` ra, đưa phần còn lại cho hàm `doc` của loại gói như cũ. Ghi đè = đặt giá trị vào bảng TOML
//! tại `khoa` rồi gọi lại đúng hàm `doc`; không có mã ghi đè riêng cho từng loại.
//! Tệp không khai `[[tham_so]]`: `doc` nhận NGUYÊN văn bản gốc, nên dữ liệu và lời báo lỗi y như trước.
use crate::{kiem_ten, Doc, Kho};
use std::collections::{BTreeMap, BTreeSet};
use toml::{Table, Value};

/// Một tham số gói khai: `khoa` là đường tới khoá trong chính tệp gói (đoạn toàn chữ số = chỉ số mảng).
#[derive(Clone, Debug, PartialEq)]
pub struct ThamSo {
    pub khoa: String,
    pub ten: String,
    pub kieu: KieuThamSo,
    /// Giá trị trong tệp (bật-tắt: 1.0 / 0.0).
    pub mac_dinh: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum KieuThamSo {
    /// `nguyen` = khoá trong tệp là số nguyên TOML.
    So { min: f32, max: f32, buoc: Option<f32>, nguyen: bool },
    BatTat,
}

/// Số khối `[[tham_so]]` tối đa của một gói.
pub const THAM_SO_TOI_DA: usize = 16;

/// Phần kho giữ cho một gói có khai `[[tham_so]]`: bảng TOML đã bỏ `tham_so` (để ghi đè) + các tham số đã kiểm.
pub(crate) struct GoiThamSo {
    bang: Table,
    ds: Vec<ThamSo>,
}

const KHOA_KHOI: &str = "tham_so";
const KHOA_DUOC: [&str; 5] = ["khoa", "ten", "min", "max", "buoc"];

/// Đọc một gói: tách `[[tham_so]]` (nếu có), đưa phần còn lại cho `doc`, kiểm các tham số.
pub(crate) fn doc_goi<T>(doc: Doc<T>, ma: &str, noi_dung: &str) -> Result<(T, Option<GoiThamSo>), String> {
    let nguyen_van = || doc(ma, noi_dung).map(|t| (t, None));
    if !noi_dung.contains(KHOA_KHOI) {
        return nguyen_van();
    }
    // không phải TOML hợp lệ hay không có khoá `tham_so` ở gốc: `doc` tự lo, lời báo giữ nguyên
    let Ok(mut bang) = toml::from_str::<Table>(noi_dung) else { return nguyen_van() };
    let Some(khoi) = bang.remove(KHOA_KHOI) else { return nguyen_van() };
    let t = doc(ma, &ra_chu(&bang)?)?;
    let ds = kiem_ds(doc, ma, &mut bang, khoi)?;
    Ok((t, Some(GoiThamSo { bang, ds })))
}

fn ra_chu(bang: &Table) -> Result<String, String> {
    toml::to_string(bang).map_err(|e| format!("không ghi lại được toml: {e}"))
}

/// Giá trị tại đường `khoa` trong bảng; đoạn toàn chữ số trên mảng = chỉ số.
fn tro<'a>(bang: &'a mut Table, khoa: &str) -> Option<&'a mut Value> {
    let mut doan = khoa.split('.');
    let mut v = bang.get_mut(doan.next()?)?;
    for d in doan {
        v = match v {
            // chỉ số: toàn chữ số, không có số 0 đứng đầu thừa (`00`, `01` không phải chỉ số ⇒ không dẫn tới)
            Value::Array(a) if chi_so(d) => a.get_mut(d.parse::<usize>().ok()?)?,
            Value::Table(t) => t.get_mut(d)?,
            _ => return None,
        };
    }
    Some(v)
}

/// Đoạn khoá là chỉ số mảng: toàn chữ số, `0` hoặc không bắt đầu bằng `0`.
fn chi_so(d: &str) -> bool {
    !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()) && (d == "0" || !d.starts_with('0'))
}

fn gia_tri_toml(v: f32, nguyen: bool) -> Value {
    if nguyen {
        Value::Integer(v.round() as i64)
    } else {
        Value::Float(f64::from(v))
    }
}

fn kiem_ds<T>(doc: Doc<T>, ma: &str, bang: &mut Table, khoi: Value) -> Result<Vec<ThamSo>, String> {
    let Value::Array(mang) = khoi else { return Err("khoá `tham_so` phải là mảng bảng [[tham_so]]".to_string()) };
    if mang.len() > THAM_SO_TOI_DA {
        return Err(format!("quá {THAM_SO_TOI_DA} khối [[tham_so]] (đang {})", mang.len()));
    }
    let mut ds = Vec::with_capacity(mang.len());
    let mut da_co = BTreeSet::new();
    for (i, v) in mang.into_iter().enumerate() {
        let Value::Table(m) = v else { return Err(format!("tham số thứ {}: phải là bảng [[tham_so]]", i + 1)) };
        let ts = kiem_mot(doc, ma, bang, &m, i)?;
        if !da_co.insert(ts.khoa.clone()) {
            return Err(format!("tham số `{}`: trùng `khoa`", ts.khoa));
        }
        ds.push(ts);
    }
    Ok(ds)
}

fn kiem_mot<T>(doc: Doc<T>, ma: &str, bang: &mut Table, m: &Table, i: usize) -> Result<ThamSo, String> {
    let khoa = match m.get("khoa") {
        Some(Value::String(s)) => s.clone(),
        Some(_) => return Err(format!("tham số thứ {}: `khoa` phải là chuỗi", i + 1)),
        None => return Err(format!("tham số thứ {}: thiếu khoá `khoa`", i + 1)),
    };
    let loi = |ly_do: String| format!("tham số `{khoa}`: {ly_do}");
    if let Some(k) = m.keys().find(|k| !KHOA_DUOC.contains(&k.as_str())) {
        return Err(loi(format!("khoá lạ `{k}`")));
    }
    let ten = match m.get("ten") {
        Some(Value::String(s)) => s.clone(),
        Some(_) => return Err(loi("`ten` phải là chuỗi".to_string())),
        None => return Err(loi("thiếu khoá `ten`".to_string())),
    };
    kiem_ten(&ten).map_err(loi)?;
    let so = |k: &str| match m.get(k) {
        None => Ok(None),
        Some(Value::Integer(n)) => Ok(Some(*n as f32)),
        Some(Value::Float(x)) => Ok(Some(*x as f32)),
        Some(_) => Err(loi(format!("`{k}` phải là số"))),
    };
    let (min, max, buoc) = (so("min")?, so("max")?, so("buoc")?);
    let (kieu, mac_dinh) = match tro(bang, &khoa).cloned() {
        Some(Value::Boolean(b)) if min.is_none() && max.is_none() && buoc.is_none() => {
            (KieuThamSo::BatTat, if b { 1.0 } else { 0.0 })
        }
        Some(Value::Boolean(_)) => return Err(loi("khoá bật-tắt không được có `min` / `max` / `buoc`".to_string())),
        Some(Value::Integer(n)) => (kieu_so(min, max, buoc, true, n as f32).map_err(loi)?, n as f32),
        Some(Value::Float(x)) => (kieu_so(min, max, buoc, false, x as f32).map_err(loi)?, x as f32),
        _ => return Err(loi("không dẫn tới một số hay true/false trong tệp".to_string())),
    };
    if let KieuThamSo::So { min, max, nguyen, .. } = kieu {
        for bien in [min, max] {
            let cu = std::mem::replace(tro(bang, &khoa).expect("đã thấy khoá"), gia_tri_toml(bien, nguyen));
            let chu = ra_chu(bang);
            *tro(bang, &khoa).expect("đã thấy khoá") = cu;
            doc(ma, &chu?).map_err(|e| loi(format!("khoảng ngoài mức cho phép: {e}")))?;
        }
    }
    Ok(ThamSo { khoa, ten, kieu, mac_dinh })
}

fn kieu_so(min: Option<f32>, max: Option<f32>, buoc: Option<f32>, nguyen: bool, gia: f32) -> Result<KieuThamSo, String> {
    let (Some(min), Some(max)) = (min, max) else { return Err("khoá số phải có cả `min` và `max`".to_string()) };
    if !min.is_finite() || !max.is_finite() {
        return Err("`min` / `max` phải là số hữu hạn".to_string());
    }
    if min >= max {
        return Err(format!("`min` ({min}) phải nhỏ hơn `max` ({max})"));
    }
    if nguyen && (min.fract() != 0.0 || max.fract() != 0.0) {
        return Err("khoá là số nguyên nên `min` / `max` phải nguyên".to_string());
    }
    if !(min..=max).contains(&gia) {
        return Err(format!("giá trị trong tệp ({gia}) nằm ngoài [{min}, {max}]"));
    }
    if buoc.is_some_and(|b| !b.is_finite() || b <= 0.0) {
        return Err("`buoc` phải là số hữu hạn > 0".to_string());
    }
    Ok(KieuThamSo::So { min, max, buoc, nguyen })
}

impl ThamSo {
    /// Giá trị ghi đè `v` như kho áp: không hữu hạn ⇒ `None`; số ⇒ kẹp `[min, max]` (`nguyen` thì làm tròn);
    /// bật-tắt ⇒ 1.0 nếu `v >= 0.5`, ngược lại 0.0.
    pub fn kep(&self, v: f32) -> Option<f32> {
        if !v.is_finite() {
            return None;
        }
        Some(match self.kieu {
            KieuThamSo::So { min, max, nguyen: true, .. } => v.clamp(min, max).round(),
            KieuThamSo::So { min, max, .. } => v.clamp(min, max),
            KieuThamSo::BatTat => f32::from(u8::from(v >= 0.5)),
        })
    }
}

impl<T: Clone> Kho<T> {
    /// Tham số gói `ma` khai; rỗng nếu không có gói hoặc gói không khai.
    pub fn tham_so(&self, ma: &str) -> &[ThamSo] {
        self.muc(ma).and_then(|(_, g)| g).map_or(&[], |g| &g.ds)
    }

    /// Bản của gói `ma` sau khi ghi đè. `gia_tri`: `ThamSo.khoa` → số. `None` = không có gói.
    pub fn lay_voi(&self, ma: &str, gia_tri: &BTreeMap<String, f32>) -> Option<Result<T, String>> {
        let (t, goi) = self.muc(ma)?;
        let Some(goi) = goi else { return Some(Ok(t.clone())) };
        let mut bang: Option<Table> = None;
        for ts in &goi.ds {
            let Some(v) = gia_tri.get(&ts.khoa).and_then(|&v| ts.kep(v)) else { continue };
            let moi = match ts.kieu {
                KieuThamSo::BatTat => Value::Boolean(v >= 0.5),
                KieuThamSo::So { nguyen, .. } => gia_tri_toml(v, nguyen),
            };
            let b = bang.get_or_insert_with(|| goi.bang.clone());
            if let Some(o) = tro(b, &ts.khoa) {
                *o = moi;
            }
        }
        let Some(bang) = bang else { return Some(Ok(t.clone())) };
        Some(ra_chu(&bang).and_then(|chu| (self.doc)(ma, &chu)))
    }
}
