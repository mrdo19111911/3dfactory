//! Thêm hàng da CSR cho một primitive: gom MỌI bộ JOINTS_k/WEIGHTS_k (k bất kỳ; u8/u16; trọng số f32 hoặc
//! chuẩn hoá u8/u16), bỏ ô trọng số 0, cộng dồn ô trùng xương, chuẩn hoá Σw = 1 (f64), xếp trọng số giảm dần.
use super::Tep;
use xuong_kieu::kieu::Da;

/// Cách gắn của primitive.
pub(crate) enum CachGan<'a> {
    /// Có skin: chỉ số joint trong skin của nút → chỉ số xương (None = joint không thuộc skin 0).
    Skin(&'a [Option<u32>]),
    /// Không skin, là con của xương: gắn cứng 100 % vào xương này.
    Cung(u32),
    /// Không skin, không dưới xương: hàng rỗng (đứng yên).
    Khong,
}

/// Đếm điều bất thường để ghi một cảnh báo gọn cho cả primitive.
#[derive(Default)]
pub(crate) struct DemDa {
    pub dinh_toan_0: usize,
    pub khop_ngoai: usize,
}

/// Thêm `n` hàng vào `da` (đã có `con_tro[0] = 0`).
pub(crate) fn them_da(da: &mut Da, t: &Tep, pri: &gltf::Primitive, gan: &CachGan, n: usize, dem: &mut DemDa) {
    let khop = match gan {
        CachGan::Skin(k) => *k,
        CachGan::Cung(x) => {
            for _ in 0..n {
                da.xuong.push(*x);
                da.trong_so.push(1.0);
                da.con_tro.push(da.xuong.len() as u32);
            }
            return;
        }
        CachGan::Khong => {
            da.con_tro.extend(std::iter::repeat_n(da.xuong.len() as u32, n));
            return;
        }
    };
    let doc = pri.reader(|b| t.bo_dem.get(b.index()).map(|d| &d.0[..]));
    let mut bo: Vec<(Vec<[u16; 4]>, Vec<[f32; 4]>)> = Vec::new();
    for k in 0u32.. {
        match (doc.read_joints(k), doc.read_weights(k)) {
            (Some(j), Some(w)) => bo.push((j.into_u16().take(n).collect(), w.into_f32().take(n).collect())),
            _ => break,
        }
    }
    let mut hang: Vec<(u32, f64)> = Vec::with_capacity(16);
    for i in 0..n {
        hang.clear();
        for (j, w) in &bo {
            let (Some(j), Some(w)) = (j.get(i), w.get(i)) else { continue };
            for c in 0..4 {
                let ts = w[c] as f64;
                if !(ts > 0.0 && ts.is_finite()) {
                    continue;
                }
                let Some(&Some(x)) = khop.get(j[c] as usize) else {
                    dem.khop_ngoai += 1;
                    continue;
                };
                match hang.iter_mut().find(|(cu, _)| *cu == x) {
                    Some(o) => o.1 += ts,
                    None => hang.push((x, ts)),
                }
            }
        }
        let tong: f64 = hang.iter().map(|h| h.1).sum();
        if hang.is_empty() || tong <= 0.0 {
            dem.dinh_toan_0 += 1;
        }
        // Sắp ổn định giảm dần theo trọng số (bất biến của Da).
        hang.sort_by(|a, b| b.1.total_cmp(&a.1));
        for &(x, w) in &hang {
            da.xuong.push(x);
            da.trong_so.push((w / tong) as f32);
        }
        da.con_tro.push(da.xuong.len() as u32);
    }
}
