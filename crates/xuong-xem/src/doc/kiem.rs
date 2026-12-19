//! Kiểm bufferView và accessor (kể cả phần THƯA) nằm gọn trong bộ đệm, trước khi đọc bất cứ thứ gì,
//! để các bước đọc sau (crate gltf) không panic vì tràn / trừ tràn số và không cấp phát khổng lồ.
use super::Tep;

/// Trần số phần tử của accessor KHÔNG có bufferView (dữ liệu nền toàn 0): con số này chỉ nằm trong JSON,
/// không bị cỡ bộ đệm chặn, nên phải có trần để file hỏng không bắt cấp phát hàng tỉ phần tử.
pub(crate) const TRAN_KHONG_VIEW: usize = 1 << 24;

/// Kiểm JSON theo luật của crate gltf, TRỪ một luật chặt hơn chuẩn: accessor không có bufferView mà cũng
/// không thưa vẫn hợp lệ theo glTF 2.0 (khởi tạo toàn 0), nên không coi là lỗi.
pub(crate) fn kiem_json(tl: &gltf::Document) -> Result<(), String> {
    use gltf::json::validation::{Error, Validate};
    let goc = tl.as_json();
    let mut loi: Vec<String> = Vec::new();
    goc.validate(goc, gltf::json::Path::new, &mut |duong, e| {
        let duong = duong().to_string();
        let accessor_rong = matches!(e, Error::Missing) && duong.starts_with("accessors[") && duong.ends_with("].bufferView");
        if !accessor_rong {
            loi.push(format!("{duong}: {e}"));
        }
    });
    if loi.is_empty() { Ok(()) } else { Err(format!("invalid glTF: {}", loi.join("; "))) }
}

pub(crate) fn kiem_bo_dem(t: &Tep) -> Result<(), String> {
    for v in t.tai_lieu.views() {
        let dai = t.bo_dem.get(v.buffer().index()).map(|d| d.0.len()).unwrap_or(0);
        if v.offset().checked_add(v.length()).map_or(true, |cuoi| cuoi > dai) {
            return Err(format!("bufferView {} vượt ra ngoài bộ đệm", v.index()));
        }
    }
    for a in t.tai_lieu.accessors() {
        // count = 0 làm bộ đọc của crate gltf trừ tràn (count − 1); glTF bắt buộc count ≥ 1.
        if a.count() == 0 {
            return Err(format!("accessor {} có count = 0 (glTF yêu cầu ≥ 1)", a.index()));
        }
        match a.view() {
            Some(v) => trong_view(&v, a.offset(), a.count(), a.size())
                .map_err(|e| format!("accessor {} vượt ra ngoài bufferView{e}", a.index()))?,
            None if a.count() > TRAN_KHONG_VIEW => {
                return Err(format!("accessor {} không có dữ liệu mà count = {} (trần {TRAN_KHONG_VIEW})", a.index(), a.count()));
            }
            None => {} // không view, không thưa → toàn 0: hợp lệ
        }
        if let Some(s) = a.sparse() {
            kiem_thua(t, &a, &s).map_err(|e| format!("accessor {} (phần thưa): {e}", a.index()))?;
        }
    }
    Ok(())
}

/// `so` phần tử cỡ `co` byte, bắt đầu ở `lech`, bước = stride của view (hoặc `co`) có nằm trọn trong view không.
fn trong_view(v: &gltf::buffer::View, lech: usize, so: usize, co: usize) -> Result<(), String> {
    let buoc = v.stride().unwrap_or(co);
    let cuoi = so.checked_sub(1).and_then(|n| n.checked_mul(buoc)).and_then(|x| x.checked_add(lech)).and_then(|x| x.checked_add(co));
    match cuoi {
        Some(c) if c <= v.length() => Ok(()),
        _ => Err(format!(" {} (lệch {lech}, {so} phần tử × bước {buoc}, view dài {})", v.index(), v.length())),
    }
}

/// Phần thưa: 1 ≤ count thưa ≤ count; chỉ số và giá trị nằm trọn trong view; chỉ số < count và tăng dần.
fn kiem_thua(t: &Tep, a: &gltf::Accessor, s: &gltf::accessor::sparse::Sparse) -> Result<(), String> {
    let n = s.count();
    if n == 0 || n > a.count() {
        return Err(format!("count thưa = {n}, phải trong 1..={}", a.count()));
    }
    let (ci, gt) = (s.indices(), s.values());
    let co = ci.index_type().size();
    trong_view(&ci.view(), ci.offset(), n, co).map_err(|e| format!("chỉ số thưa vượt ra ngoài bufferView{e}"))?;
    trong_view(&gt.view(), gt.offset(), n, a.size()).map_err(|e| format!("giá trị thưa vượt ra ngoài bufferView{e}"))?;
    // View đã nằm trong bộ đệm (vòng đầu) và đoạn chỉ số nằm trong view (vừa kiểm) → cắt lát an toàn.
    let v = ci.view();
    let Some(bo) = t.bo_dem.get(v.buffer().index()) else { return Err("thiếu bộ đệm của chỉ số thưa".into()) };
    let du_lieu = &bo.0[v.offset() + ci.offset()..v.offset() + v.length()];
    let buoc = v.stride().unwrap_or(co);
    let mut truoc: Option<usize> = None;
    for k in 0..n {
        let b = &du_lieu[k * buoc..k * buoc + co];
        let i = match co {
            1 => b[0] as usize,
            2 => u16::from_le_bytes([b[0], b[1]]) as usize,
            _ => u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize,
        };
        if i >= a.count() {
            return Err(format!("chỉ số thưa {i} ≥ count {}", a.count()));
        }
        if truoc.is_some_and(|p| i <= p) {
            return Err(format!("chỉ số thưa phải tăng dần (gặp {i} sau {})", truoc.unwrap_or(0)));
        }
        truoc = Some(i);
    }
    Ok(())
}
