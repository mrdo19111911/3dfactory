//! Khoảng cách "tới da ĐẦU" cho việc tìm chân tóc — phần của TOC-3.8 (`dung_toc`).
//!
//! `chan_toc::tim_chan` lấy đỉnh có kc tới da ≤ ngưỡng làm chân. Nếu đo tới CẢ thân thì ngọn tóc dài nằm
//! trên vai/lưng (đã đẩy ra 1 mm) cũng thành "chân" → độ sâu 0 → da gắn cứng vào Head → khi xoay đầu/giơ
//! tay, phần tóc đó cắt sâu vào vai/lưng (đo trên thân A: tới 10 cm). Luật chung: chân tóc chỉ ở vùng đầu.
//! Vùng đầu = hộp bao các đỉnh thân có trọng số Head ≥ 0,5, nới `LE_HOP_DAU`. Trong hộp: giữ kc tới thân.
//! Ngoài hộp: kc = max(kc thân, ngưỡng + ε) + khoảng cách tới hộp → không bao giờ là chân, và thành phần
//! không có chân thật lấy hàng GẦN ĐẦU nhất (đầu trên của lọn) làm chân thay vì hàng chạm vai. O(n).

use crate::kieu::{Da, TenVrm, ThanToc, Vec3};

/// Nới hộp đầu (m).
pub const LE_HOP_DAU: f32 = 0.01;

/// Hộp bao (min, max) các đỉnh thân có trọng số xương `xuong` ≥ 0,5; không có → None.
pub fn hop_xuong(dinh: &[Vec3], da: &Da, xuong: usize) -> Option<(Vec3, Vec3)> {
    let mut hop: Option<(Vec3, Vec3)> = None;
    for (i, &p) in dinh.iter().enumerate() {
        if i + 1 >= da.con_tro.len() || !p.is_finite() {
            continue;
        }
        let (a, b) = (da.con_tro[i] as usize, da.con_tro[i + 1] as usize);
        if (a..b).any(|k| da.xuong[k] as usize == xuong && da.trong_so[k] >= 0.5) {
            hop = Some(hop.map_or((p, p), |(lo, hi)| (lo.min(p), hi.max(p))));
        }
    }
    hop
}

/// kc dùng để tìm chân (xem đầu tệp). `kc_than[i]` = kc có dấu tới lưới thân. Thân không có Head (hoặc
/// không đỉnh nào thuộc Head) → trả nguyên `kc_than`.
pub fn kc_chan(dinh_toc: &[Vec3], kc_than: &[f32], than: &ThanToc, nguong_chan: f32) -> Vec<f32> {
    let hop = than.khung.vrm_xuong(TenVrm::Head).and_then(|h| hop_xuong(than.dinh, than.da, h));
    let Some((lo, hi)) = hop else { return kc_than.to_vec() };
    let (lo, hi) = (lo - Vec3::splat(LE_HOP_DAU), hi + Vec3::splat(LE_HOP_DAU));
    let san = nguong_chan.max(0.0) + 1e-4;
    dinh_toc
        .iter()
        .zip(kc_than)
        .map(|(&p, &k)| {
            let ngoai = (lo - p).max(p - hi).max(Vec3::ZERO).length();
            if ngoai > 0.0 { k.max(san) + ngoai } else { k }
        })
        .collect()
}
