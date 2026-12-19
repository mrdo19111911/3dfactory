//! Luật D (đợt 13 vòng 2) — chọn ô CHỦ của một phần tử đếm (tam giác, cạnh, cặp tam giác) trong một tư thế.
//!
//! 1. Xương chủ của phần tử = xương CHÍNH có tổng trọng số da lớn nhất trên các đỉnh của phần tử (cộng f64; hoà →
//!    chỉ số xương nhỏ hơn). Trọng số trên xương phụ được cộng vào xương chính nó phục vụ (`bang_chinh`).
//! 2. Đi từ xương chủ lên các tổ tiên (theo `cha`); xương đầu tiên là xương của một ô ỨNG VIÊN (ô đã đếm phần tử) →
//!    ô đó (nhiều ô cùng xương → ô đứng trước).
//! 3. Không có → luật cũ: ứng viên có tâm khớp lúc nghỉ gần trọng tâm lúc nghỉ của phần tử nhất (Euclid, f64; hoà →
//!    ô đứng trước). Nhân vật không da cũng đi thẳng bước này.
//!
//! Quy xương phụ → xương chính (`bang_chinh`), theo ghi xương phụ `GhiPhu` lưu trong nhân vật, không theo tên:
//! - ghi "xoan": xương xoắn nằm dọc `tren` → `tren`.
//! - ghi "ban_le" / "khop_cau" / "ngon": xương sửa khớp giữa `tren` và `duoi` → `duoi` (ô của khớp ấy là ô đặt ở
//!   đầu xương `duoi`).
//! - ghi KẼ (ghi "ngon" có khoá `ke::KHOA_KE`): nút n có phần trộn t = `he_so[n]` (thiếu → ½); t > ½ (đi theo
//!   chuỗi B nhiều hơn) → xương đại diện chuỗi B (`bo_sung[KHOA_KE]`), còn lại (kể cả t = ½) → chuỗi A (`duoi`).
//! - Xương không phải `LopXuong::Chinh` mà không có trong ghi nào → tổ tiên `Chinh` gần nhất. Đích là xương phụ (hiếm)
//!   → quy tiếp đến khi gặp xương chính.

use super::do_o::VungDo;
use xuong_kieu::kieu::*;
use xuong_phu::kieu::GhiPhu;
use xuong_phu::ngon::ke::KHOA_KE;

/// Xương chính mà mỗi xương phục vụ (xương chính → chính nó).
pub fn bang_chinh(nv: &NhanVat) -> Vec<usize> {
    let k = &nv.khung;
    let n = k.so_xuong();
    let mut dich: Vec<Option<usize>> = vec![None; n];
    for g in GhiPhu::doc_tu(nv).unwrap_or_default() {
        let a = if g.loai == "xoan" { Some(g.tren.as_str()) } else { g.duoi.as_deref() };
        let b = g.bo_sung.get(KHOA_KE).map(|s| s.as_str());
        for (i, ten) in g.ten.iter().enumerate() {
            let t = g.he_so.get(i).copied().unwrap_or(0.5);
            let d = if b.is_some() && t > 0.5 { b } else { a };
            if let (Some(x), Some(d)) = (k.vi_tri(ten), d.and_then(|d| k.vi_tri(d))) {
                dich[x] = Some(d);
            }
        }
    }
    (0..n)
        .map(|i| {
            let mut x = i;
            for _ in 0..=n {
                if k.xuong[x].lop == LopXuong::Chinh {
                    return x;
                }
                match dich[x].or(k.xuong[x].cha) {
                    Some(y) => x = y,
                    None => return x,
                }
            }
            i
        })
        .collect()
}

/// Xương chủ (đã quy về xương chính) của tập đỉnh `dinh`; không da / không trọng số → None.
pub fn xuong_chu(nv: &NhanVat, chinh: &[usize], dinh: &[u32]) -> Option<usize> {
    let da = nv.da.as_ref()?;
    let mut w: Vec<(usize, f64)> = Vec::new();
    for &v in dinh.iter().filter(|&&v| (v as usize) < da.so_dinh()) {
        let (xs, ws) = da.hang(v as usize);
        for (&x, &wi) in xs.iter().zip(ws) {
            let c = chinh.get(x as usize).copied().unwrap_or(x as usize);
            match w.iter_mut().find(|e| e.0 == c) {
                Some(e) => e.1 += wi as f64,
                None => w.push((c, wi as f64)),
            }
        }
    }
    w.into_iter().filter(|e| e.1 > 0.0).min_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0))).map(|e| e.0)
}

/// Ô chủ của phần tử có đỉnh `dinh`, trong các ô ứng viên `ung` (chỉ số trong `vds`, tăng dần, không rỗng).
pub fn chon_o(nv: &NhanVat, chinh: &[usize], vds: &[VungDo], ung: &[usize], dinh: &[u32]) -> usize {
    let k = &nv.khung;
    let mut b = xuong_chu(nv, chinh, dinh);
    for _ in 0..=k.so_xuong() {
        let Some(x) = b else { break };
        if let Some(&j) = ung.iter().find(|&&j| vds[j].vung.xuong == x) {
            return j;
        }
        b = k.xuong.get(x).and_then(|xx| xx.cha).map(|c| chinh.get(c).copied().unwrap_or(c));
    }
    let tt = dinh.iter().map(|&v| nv.dinh[v as usize].as_dvec3()).sum::<DVec3>() / dinh.len().max(1) as f64;
    let kc = |j: usize| tt.distance_squared(vds[j].tam_nghi.as_dvec3());
    // so NGẶT: hoà giữ ô đứng trước
    ung.iter().copied().fold(ung[0], |m, j| if kc(j) < kc(m) { j } else { m })
}
