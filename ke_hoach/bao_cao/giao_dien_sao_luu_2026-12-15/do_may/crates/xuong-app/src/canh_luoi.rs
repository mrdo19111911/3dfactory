//! Đưa lưới của một tầng lên bộ vẽ (phần của `canh.rs`): dùng lại lưới cùng cấu trúc, chỉ ghi đoạn đỉnh đổi.
use crate::kieu::LuoiVe;
use xuong_ve::kieu::{BoVe, IdLuoi};

/// Lưới của một tầng đã tải lên bộ vẽ (giữ bản CPU để so đoạn đổi và tính hộp bao).
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct LuoiDaTai {
    pub(crate) id: IdLuoi,
    pub(crate) luoi: LuoiVe,
}

/// Đưa các lưới `moi` lên bộ vẽ, dùng lại lưới `cu` cùng vị trí khi cùng cấu trúc. Lưới cũ thừa → `bo`.
pub(crate) fn dua_len(cu: Vec<LuoiDaTai>, moi: &[LuoiVe], bv: &mut dyn BoVe) -> Vec<LuoiDaTai> {
    let mut cu = cu.into_iter();
    let mut ra = Vec::with_capacity(moi.len());
    for l in moi {
        match cu.next() {
            Some(mut c) if cung_cau_truc(&c.luoi, l) => {
                // Tam giác, UV giống hệt → chỉ chép đoạn đỉnh đổi, không nhân bản cả lưới mỗi khung.
                if let Some((dau, cuoi)) = doan_doi(&c.luoi, l) {
                    bv.ghi_dinh(c.id, dau as u32, &l.vi_tri[dau..=cuoi], &l.phap[dau..=cuoi]);
                    c.luoi.vi_tri[dau..=cuoi].copy_from_slice(&l.vi_tri[dau..=cuoi]);
                    c.luoi.phap[dau..=cuoi].copy_from_slice(&l.phap[dau..=cuoi]);
                }
                c.luoi.dong = l.dong;
                ra.push(c);
            }
            khac => {
                if let Some(c) = khac {
                    bv.bo(c.id);
                }
                ra.push(LuoiDaTai { id: bv.tai_luoi(l), luoi: l.clone() });
            }
        }
    }
    for c in cu {
        bv.bo(c.id);
    }
    ra
}

/// Kiểm bất biến của `LuoiVe` (xem `xuong_ve::kieu::LuoiVe`): `phap`/`uv` cùng độ dài `vi_tri`, mọi chỉ số tam
/// giác < số đỉnh, vị trí/pháp tuyến/UV hữu hạn (không NaN/vô cực). Err = mô tả lỗi đầu tiên gặp.
/// Một lượt qua dữ liệu, không cấp phát (trừ khi lỗi).
pub(crate) fn kiem_luoi(l: &LuoiVe) -> Result<(), String> {
    let n = l.vi_tri.len();
    if l.phap.len() != n {
        return Err(format!("phap có {} phần tử ≠ vi_tri {n}", l.phap.len()));
    }
    if let Some(uv) = &l.uv {
        if uv.len() != n {
            return Err(format!("uv có {} phần tử ≠ vi_tri {n}", uv.len()));
        }
        if let Some(i) = uv.iter().position(|p| !p.is_finite()) {
            return Err(format!("uv[{i}] không hữu hạn"));
        }
    }
    if let Some(i) = l.vi_tri.iter().position(|p| !p.is_finite()) {
        return Err(format!("vi_tri[{i}] không hữu hạn"));
    }
    if let Some(i) = l.phap.iter().position(|p| !p.is_finite()) {
        return Err(format!("phap[{i}] không hữu hạn"));
    }
    if let Some(i) = l.tam.iter().position(|t| t.iter().any(|&c| c as usize >= n)) {
        return Err(format!("tam[{i}] = {:?} có chỉ số ≥ số đỉnh {n}", l.tam[i]));
    }
    Ok(())
}

/// Bỏ các lưới sai bất biến khỏi kết quả của tầng `tang` (giữ thứ tự lưới tốt). Trả mô tả từng lưới bị bỏ.
pub(crate) fn loc_luoi_hong(tang: crate::kieu::TangId, luoi: &mut Vec<LuoiVe>) -> Vec<String> {
    let mut hong = Vec::new();
    let mut i = 0usize;
    luoi.retain(|l| {
        let kq = kiem_luoi(l).map_err(|e| hong.push(format!("tầng {tang:?}: lưới #{i} hỏng ({e}) — đã bỏ lưới này")));
        i += 1;
        kq.is_ok()
    });
    hong
}

/// Cùng số đỉnh, cùng tam giác, cùng UV → chỉ cần ghi đỉnh.
fn cung_cau_truc(a: &LuoiVe, b: &LuoiVe) -> bool {
    // cả hai lưới phải giữ bất biến phap/vi_tri cùng độ dài (lưới cũ sai bất biến → tải lại, không đọc tràn)
    let n = b.vi_tri.len();
    a.vi_tri.len() == n && a.phap.len() == n && b.phap.len() == n && a.tam == b.tam && a.uv == b.uv
}

/// Đoạn đỉnh [đầu, cuối] (gồm cả hai đầu) mà vị trí hoặc pháp tuyến khác nhau; None = không đổi gì.
fn doan_doi(a: &LuoiVe, b: &LuoiVe) -> Option<(usize, usize)> {
    let khac = |i: usize| a.vi_tri[i] != b.vi_tri[i] || a.phap[i] != b.phap[i];
    let n = b.vi_tri.len();
    let dau = (0..n).find(|&i| khac(i))?;
    let cuoi = (dau..n).rev().find(|&i| khac(i))?;
    Some((dau, cuoi))
}

