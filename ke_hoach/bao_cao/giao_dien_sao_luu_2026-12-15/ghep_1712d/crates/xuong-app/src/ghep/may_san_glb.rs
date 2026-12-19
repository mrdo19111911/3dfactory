//! Thân mở từ GLB có phải lưới Antonia không (để dùng đồ may sẵn `xuong/do_mac` như trong app, xem `vai_that.rs`).
//! Bộ xuất giữ nguyên `n` đỉnh thân Antonia ở chỗ 0..n (tóc, mi, áo, đồ lót… nối sau), nên "đỉnh Antonia i → đỉnh i của tệp"
//! là phép đồng nhất. Việc cần làm là CHỨNG MINH tệp đúng là lưới đó (không nhận theo tên tệp):
//! - tệp có đủ `n` đỉnh và `n` hàng da;
//! - MỌI tam giác của tệp chỉ dùng đỉnh < n đều là tam giác của Antonia (cùng chiều quay): sai một tam giác là loại;
//! - ít nhất `MOC_PHU` tam giác của Antonia có mặt. Phần thiếu là da dưới áo bị ẩn lúc xuất; đo trên tệp xuất từ app:
//!   trần 1,1%, Công sở 13,1%, Đồ chiến 22,1% (cả đồ lót tách khỏi thân). Mốc 50% cách xa mọi ca thật, mà một tệp
//!   cắt bớt tam giác nhiều hơn thế thì đi đường cũ.
//! Lúc xuất còn hai phép lên cả người: phóng đều `k` (thanh Chiều cao) và nâng `t` (đế giày). Hai số này đo từ đỉnh:
//! cụm giá trị khớp nhất (thanh dáng chỉ làm lệch một phần đỉnh, phần còn lại giữ đúng `k·A + t`).
use std::collections::HashSet;
use xuong_kieu::kieu::{Da, NhanVat, Vec3};
use xuong_vai::do_may::DoMay;
use xuong_vai::kieu::BoDo;

/// Tối thiểu tỉ lệ tam giác Antonia phải có mặt trong tệp.
pub const MOC_PHU: f32 = 0.5;
/// Độ rộng cửa sổ khi tìm cụm giá trị khớp nhất (m, hoặc không đơn vị với `k`).
const RONG: f32 = 1e-5;
const SO_CAP: usize = 30_000;

/// Thân Antonia nhận ra trong tệp.
pub struct ThanTep {
    /// `n` đỉnh đầu của tệp, tam giác của Antonia, khung và da của tệp.
    pub nv: NhanVat,
    /// Phóng đều và nâng lúc xuất: đỉnh tệp = `k·(đỉnh app) + t`.
    pub k: f32,
    pub t: Vec3,
}

/// Tam giác xoay vòng cho đỉnh nhỏ nhất đứng đầu (giữ chiều quay).
pub(super) fn khoa(t: &[u32; 3]) -> [u32; 3] {
    let m = (0..3).min_by_key(|&k| t[k]).unwrap_or(0);
    [t[m], t[(m + 1) % 3], t[(m + 2) % 3]]
}

/// `g` (thân của tệp, đã bỏ đồ lót) có `goc` (Antonia ở dáng gốc) ở `n` đỉnh đầu không.
pub fn nhan(g: &NhanVat, goc: &NhanVat) -> Option<ThanTep> {
    let n = goc.dinh.len();
    let da = g.da.as_ref()?;
    if n == 0 || g.dinh.len() < n || da.so_dinh() < n || da.con_tro.first() != Some(&0) {
        return None;
    }
    let antonia: HashSet<[u32; 3]> = goc.tam.iter().map(khoa).collect();
    let mut co = HashSet::new();
    for t in g.tam.iter().filter(|t| t.iter().all(|&i| (i as usize) < n)) {
        let k = khoa(t);
        if !antonia.contains(&k) {
            return None;
        }
        co.insert(k);
    }
    if (co.len() as f32) < MOC_PHU * antonia.len() as f32 {
        return None;
    }
    let cuoi = da.con_tro[n] as usize;
    let da = Da { con_tro: da.con_tro[..=n].to_vec(), xuong: da.xuong[..cuoi].to_vec(), trong_so: da.trong_so[..cuoi].to_vec() };
    let (k, t) = do_dong_dang(&g.dinh[..n], &goc.dinh);
    let nv = NhanVat { ten: g.ten.clone(), dinh: g.dinh[..n].to_vec(), tam: goc.tam.clone(), khung: g.khung.clone(), da: Some(da), ..Default::default() };
    Some(ThanTep { nv, k, t })
}

/// Sắp `v`, trả (trung vị của cửa sổ rộng `RONG` chứa nhiều giá trị nhất, số giá trị trong cửa sổ).
fn cum_dac(v: &mut [f32]) -> (f32, usize) {
    v.sort_by(f32::total_cmp);
    let (mut tot, mut j) = ((0, 0), 0);
    for i in 0..v.len() {
        while v[i] - v[j] > RONG {
            j += 1;
        }
        tot = tot.max((i + 1 - j, j));
    }
    (v.get(tot.1 + tot.0 / 2).copied().unwrap_or(0.0), tot.0)
}

/// (k, t) sao cho `g ≈ k·goc + t` ở phần lớn đỉnh. Không thấy cụm rõ (dưới 10%) → (1, 0): tệp không qua phép nào.
fn do_dong_dang(g: &[Vec3], goc: &[Vec3]) -> (f32, Vec3) {
    let n = goc.len();
    let mut x = 0x9E37_79B9_7F4A_7C15u64;
    let mut rua = || {
        x = x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (x >> 33) as usize % n
    };
    let mut ti: Vec<f32> = (0..SO_CAP)
        .filter_map(|_| {
            let (i, j) = (rua(), rua());
            let d = (goc[i] - goc[j]).length();
            (d > 0.3).then(|| (g[i] - g[j]).length() / d)
        })
        .collect();
    let (k, dem) = cum_dac(&mut ti);
    if dem * 10 < ti.len() {
        return (1.0, Vec3::ZERO);
    }
    let k = if (k - 1.0).abs() < 2e-6 { 1.0 } else { k };
    let tru = |a: usize| -> f32 {
        let mut v: Vec<f32> = g.iter().zip(goc).map(|(p, q)| (*p - *q * k)[a]).collect();
        let (t, _) = cum_dac(&mut v);
        if t.abs() < 2e-6 { 0.0 } else { t }
    };
    (k, Vec3::new(tru(0), tru(1), tru(2)))
}

/// Bộ đồ may sẵn mặc lên thân `than` của tệp: bỏ phép `k`, `t` để đưa về thân của app, may, rồi áp lại phép ấy lên đồ.
/// `k` = 1, `t` = 0 (thân app) → đúng như `DoMay::dinh_moi` + `bo_o`.
pub fn bo_may(may: &DoMay, than: &[Vec3], goc: &[Vec3], k: f32, t: Vec3) -> BoDo {
    if k == 1.0 && t == Vec3::ZERO {
        return may.bo_o(&may.dinh_moi(than, goc));
    }
    let ve: Vec<Vec3> = than.iter().map(|p| (*p - t) / k).collect();
    let mut dinh = may.dinh_moi(&ve, goc);
    dinh.iter_mut().for_each(|p| *p = *p * k + t);
    may.bo_o(&dinh)
}

#[cfg(test)]
mod thu {
    use super::*;

    /// 200 đỉnh trên đường xoắn; tam giác nối tiếp.
    fn than(n: usize) -> NhanVat {
        let dinh = (0..n).map(|i| Vec3::new((i as f32 * 0.7).sin() * 0.3, i as f32 * 0.01, (i as f32 * 0.7).cos() * 0.2)).collect();
        let tam = (0..n as u32 - 2).map(|i| [i, i + 1, i + 2]).collect();
        let da = Da { con_tro: (0..=n as u32).collect(), xuong: vec![0; n], trong_so: vec![1.0; n] };
        NhanVat { dinh, tam, da: Some(da), ..Default::default() }
    }

    #[test]
    fn nhan_va_do_dong_dang() {
        let goc = than(400);
        let mut g = goc.clone();
        g.dinh.iter_mut().for_each(|p| *p = *p * 1.06 + Vec3::new(0.0, 0.021, 0.0));
        g.dinh[10] += Vec3::X * 0.05; // một đỉnh bị thanh dáng kéo lệch
        g.dinh.push(Vec3::ZERO);
        g.tam.push([400, 401, 400]); // tam giác tóc: không tính
        let t = nhan(&g, &goc).expect("nhận");
        assert!((t.k - 1.06).abs() < 1e-5 && (t.t - Vec3::new(0.0, 0.021, 0.0)).length() < 2e-5, "{} {:?}", t.k, t.t);
        assert_eq!((t.nv.dinh.len(), t.nv.tam.len()), (400, 398));
        let mut dau = goc.clone();
        assert!(nhan(&dau, &goc).is_some_and(|t| t.k == 1.0 && t.t == Vec3::ZERO), "thân giữ nguyên: không phép nào");
        // bị loại: thiếu đỉnh, một tam giác lạ, mất quá nửa tam giác, thiếu da
        dau.dinh.truncate(399);
        assert!(nhan(&dau, &goc).is_none(), "cắt bớt đỉnh");
        let mut la = goc.clone();
        la.tam[5] = [5, 7, 6];
        assert!(nhan(&la, &goc).is_none(), "tam giác không phải của Antonia");
        let mut cat = goc.clone();
        cat.tam.truncate(150);
        assert!(nhan(&cat, &goc).is_none(), "mất quá nửa tam giác");
        let mut khong_da = goc.clone();
        khong_da.da = None;
        assert!(nhan(&khong_da, &goc).is_none());
    }
}
