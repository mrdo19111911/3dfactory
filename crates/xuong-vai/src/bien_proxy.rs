//! Biên của lưới trước khi giản lược proxy (VAI-3.2): (1) lấp lỗ NHỎ hơn độ phân giải proxy (chu vi < `HE_LO`
//! × cạnh đích) bằng quạt quanh trọng tâm — lỗ lớn (nách, cổ, lỗ thiết kế) giữ nguyên; (2) đánh dấu GÓC biên
//! cần giữ đúng chỗ: đỉnh biên không đa tạp / đầu chuỗi hở, và đỉnh có góc rẽ (đo ở thang `r` = cạnh đích dọc
//! cung biên, không theo từng cạnh nhỏ → bền với lưới nhiễu) ≥ `GOC_GOC` và lớn nhất trong cửa sổ ±r.

use crate::ke_tam::{ke_canh, vong_bien};
use crate::kieu::Vec3;

/// Lỗ có chu vi < HE_LO × cạnh đích thì lấp.
pub const HE_LO: f32 = 3.0;
/// Góc rẽ biên (độ) từ mức này trở lên là góc cần giữ.
pub const GOC_GOC: f32 = 50.0;

/// Lấp lỗ nhỏ (thêm đỉnh trọng tâm + quạt tam giác cùng hướng với tam giác kề). Chỉ lấp vòng là LỖ: thành phần
/// liên thông cạnh của nó có ≥ 2 vòng biên và vòng này không phải vòng chu vi lớn nhất (vòng duy nhất của mảnh
/// nhỏ = mép ngoài, lấp sẽ đóng kín mảnh). Trả số lỗ đã lấp.
pub fn lap_lo_nho(dinh: &mut Vec<Vec3>, tam: &mut Vec<[u32; 3]>, canh_dich: f32) -> u32 {
    let cc = canh_co_huong(tam);
    let tp = thanh_phan(tam);
    let vong: Vec<(Vec<u32>, f32, u32)> = vong_bien(tam)
        .into_iter()
        .filter(|v| v.len() >= 3 && khep(v, &cc))
        .map(|v| {
            let chu_vi = (0..v.len()).map(|k| (dinh[v[(k + 1) % v.len()] as usize] - dinh[v[k] as usize]).length()).sum();
            let t = cc[cc.partition_point(|x| (x.0, x.1) < (v[0], v[1]))].2;
            (v, chu_vi, tp[t as usize])
        })
        .collect();
    let mut so = 0;
    for (k, (v, chu_vi, c)) in vong.iter().enumerate() {
        let cung = vong.iter().enumerate().filter(|(_, x)| x.2 == *c);
        let (dem, lon_nhat) = cung.fold((0, k), |(d, m), (j, x)| (d + 1, if (x.1, j) > (vong[m].1, m) { j } else { m }));
        if *chu_vi >= HE_LO * canh_dich || dem < 2 || lon_nhat == k {
            continue;
        }
        let c = v.iter().fold(Vec3::ZERO, |s, &i| s + dinh[i as usize]) / v.len() as f32;
        let ic = dinh.len() as u32;
        dinh.push(c);
        // Cạnh biên đi a → b trong tam giác của nó; tam giác lấp đi b → a để cùng hướng.
        (0..v.len()).for_each(|k| tam.push([v[(k + 1) % v.len()], v[k], ic]));
        so += 1;
    }
    so
}

/// Cạnh có hướng (a, b, tam giác) sắp tăng.
fn canh_co_huong(tam: &[[u32; 3]]) -> Vec<(u32, u32, u32)> {
    let mut c: Vec<(u32, u32, u32)> = tam.iter().enumerate().flat_map(|(ti, t)| (0..3).map(move |k| (t[k], t[(k + 1) % 3], ti as u32))).collect();
    c.sort_unstable();
    c
}

/// Nhãn thành phần liên thông qua cạnh chung của mỗi tam giác (union-find).
fn thanh_phan(tam: &[[u32; 3]]) -> Vec<u32> {
    let mut cha: Vec<u32> = (0..tam.len() as u32).collect();
    fn goc(cha: &mut [u32], mut x: u32) -> u32 {
        while cha[x as usize] != x {
            cha[x as usize] = cha[cha[x as usize] as usize];
            x = cha[x as usize];
        }
        x
    }
    for (ti, k3) in ke_canh(tam).iter().enumerate() {
        for &tk in k3.iter().filter(|&&x| x != u32::MAX) {
            let (a, b) = (goc(&mut cha, ti as u32), goc(&mut cha, tk));
            cha[a.max(b) as usize] = a.min(b);
        }
    }
    (0..tam.len() as u32).map(|t| goc(&mut cha, t)).collect()
}

/// Vòng biên khép thật (cạnh cuối quay về đỉnh đầu) và không lặp đỉnh.
fn khep(v: &[u32], cc: &[(u32, u32, u32)]) -> bool {
    let (a, b) = (v[v.len() - 1], v[0]);
    let k = cc.partition_point(|x| (x.0, x.1) < (a, b));
    let mut s = v.to_vec();
    s.sort_unstable();
    k < cc.len() && (cc[k].0, cc[k].1) == (a, b) && s.windows(2).all(|w| w[0] != w[1])
}
/// Cờ góc cho mọi đỉnh (`true` = giữ cố định khi giản lược/làm đều).
pub fn danh_dau_goc(dinh: &[Vec3], tam: &[[u32; 3]], r: f32) -> Vec<bool> {
    let mut goc = vec![false; dinh.len()];
    let mut lan = vec![0u8; dinh.len()];
    let vong = vong_bien(tam);
    let cc = canh_co_huong(tam);
    vong.iter().flatten().for_each(|&i| lan[i as usize] = lan[i as usize].saturating_add(1));
    for v in &vong {
        if v.len() < 3 || !khep(v, &cc) {
            // Chuỗi hở (biên rẽ nhánh): giữ mọi đỉnh — hiếm, an toàn hơn đoán.
            v.iter().for_each(|&i| goc[i as usize] = true);
            continue;
        }
        let re = goc_re(dinh, v, r);
        let n = v.len();
        // Cửa sổ ±r theo cung: so với các đỉnh lân cận có |cung| ≤ r.
        let cung = cung_tich_luy(dinh, v);
        let tong = cung[n];
        for k in 0..n {
            if re[k] < GOC_GOC.to_radians() {
                continue;
            }
            let lon_nhat = (1..n).take_while(|&d| khoang_cung(&cung, tong, k, (k + d) % n) <= r).all(|d| {
                let j = (k + d) % n;
                re[j] < re[k] || (re[j] == re[k] && j > k)
            }) && (1..n).take_while(|&d| khoang_cung(&cung, tong, k, (k + n - d) % n) <= r).all(|d| {
                let j = (k + n - d) % n;
                re[j] < re[k] || (re[j] == re[k] && j > k)
            });
            goc[v[k] as usize] |= lon_nhat;
        }
    }
    vong.iter().flatten().filter(|&&i| lan[i as usize] > 1).for_each(|&i| goc[i as usize] = true);
    goc
}

/// Độ dài cung tích luỹ: c[k] = cung từ v[0] tới v[k]; c[n] = chu vi.
fn cung_tich_luy(dinh: &[Vec3], v: &[u32]) -> Vec<f32> {
    let n = v.len();
    let mut c = vec![0.0f32; n + 1];
    for k in 0..n {
        c[k + 1] = c[k] + (dinh[v[(k + 1) % n] as usize] - dinh[v[k] as usize]).length();
    }
    c
}

/// Khoảng cung ngắn nhất giữa k và j trên vòng chu vi `tong`.
fn khoang_cung(c: &[f32], tong: f32, k: usize, j: usize) -> f32 {
    let d = (c[j] - c[k]).abs();
    d.min(tong - d)
}

/// Góc rẽ (rad) ở mỗi đỉnh vòng: góc giữa (p − điểm lùi cung r) và (điểm tiến cung r − p); r tối thiểu là
/// cạnh kề, tối đa 1/4 chu vi.
fn goc_re(dinh: &[Vec3], v: &[u32], r: f32) -> Vec<f32> {
    let n = v.len();
    let c = cung_tich_luy(dinh, v);
    let rr = r.min(c[n] * 0.25);
    let p = |k: usize| dinh[v[k % n] as usize];
    (0..n)
        .map(|k| {
            let (mut tien, mut lui) = (1, 1);
            while tien < n / 2 && khoang_cung(&c, c[n], k, (k + tien) % n) < rr {
                tien += 1;
            }
            while lui < n / 2 && khoang_cung(&c, c[n], k, (k + n - lui) % n) < rr {
                lui += 1;
            }
            let (a, b) = ((p(k) - p(k + n - lui)).normalize_or_zero(), (p(k + tien) - p(k)).normalize_or_zero());
            a.dot(b).clamp(-1.0, 1.0).acos()
        })
        .collect()
}
