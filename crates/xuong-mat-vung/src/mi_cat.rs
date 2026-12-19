//! Dò cặp cạnh–tam giác cắt nhau NHANH cho bộ gỡ mí (`mi_cap`, gọi mỗi vòng giải, mỗi dáng, mỗi bên): cùng kết quả
//! với `go_cai_bam::cat_cap` (cặp có hộp bao chạm nhau thì chung ít nhất một ô ở mọi cách chia ô, phép thử cuối là
//! cùng `cat_canh`), nhưng ô là MẢNG ĐẶC trên hộp bao của vùng (đếm–xếp, không băm) và đánh dấu tam giác đã xét bằng
//! chỉ số cạnh (khỏi xoá). Lọc thêm hộp bao chạm nhau đúng (không theo ô): kết quả không phụ thuộc cỡ ô, bỏ được dương
//! tính giả suy biến của `cat_canh` (cạnh thẳng hàng với đỉnh tam giác ở xa). Kết quả xếp theo (cạnh, tam giác).

use crate::kieu::Vec3;
use crate::moi_ep_cat::cat_canh;

/// Cạnh ô (m) — cỡ cạnh da quanh mắt.
const O: f32 = 0.003;
/// Trần số ô (vùng quá rộng thì nới cỡ ô).
const TRAN_O: usize = 1 << 21;

/// Mọi cặp (chỉ số cạnh, chỉ số tam giác, độ sâu) cạnh `canh` cắt tam giác `tam` (không chung đỉnh) trên dáng `p`.
/// `ban` (theo đỉnh): chỉ thử cặp có ít nhất một đỉnh BẨN (đã dời so lần dò trước) — phần dò tăng dần của `mi_cap`.
pub fn cat_cap_nhanh(p: &[Vec3], canh: &[(u32, u32)], tam: &[[u32; 3]], ban: Option<&[bool]>) -> Vec<(usize, usize, f32)> {
    let Some((lo, hi)) = tam.iter().flatten().chain(canh.iter().flat_map(|c| [&c.0, &c.1])).map(|&i| p[i as usize]).fold(None, |h: Option<(Vec3, Vec3)>, v| {
        Some(h.map_or((v, v), |(a, b)| (a.min(v), b.max(v))))
    }) else {
        return Vec::new();
    };
    let mut o = O;
    let so = |o: f32| ((hi - lo) / o).floor().max(Vec3::ZERO) + Vec3::ONE;
    while { let s = so(o); (s.x * s.y * s.z) as usize > TRAN_O } {
        o *= 1.5;
    }
    let s = so(o);
    let (nx, ny, nz) = (s.x as usize, s.y as usize, s.z as usize);
    let o_cua = |v: Vec3| {
        let c = ((v - lo) / o).floor();
        [(c.x.max(0.0) as usize).min(nx - 1), (c.y.max(0.0) as usize).min(ny - 1), (c.z.max(0.0) as usize).min(nz - 1)]
    };
    let hop = |ds: &[u32]| ds.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), &i| (a.min(p[i as usize]), b.max(p[i as usize])));
    let moi_o = |(a, b): (Vec3, Vec3), f: &mut dyn FnMut(usize)| {
        let (a, b) = (o_cua(a), o_cua(b));
        for x in a[0]..=b[0] {
            for y in a[1]..=b[1] {
                for z in a[2]..=b[2] {
                    f((x * ny + y) * nz + z);
                }
            }
        }
    };
    // Đếm–xếp: dau[c]..dau[c + 1] là các tam giác của ô c.
    let mut dau = vec![0u32; nx * ny * nz + 1];
    let hop_tam: Vec<(Vec3, Vec3)> = tam.iter().map(|t| hop(t)).collect();
    hop_tam.iter().for_each(|&h| moi_o(h, &mut |c| dau[c + 1] += 1));
    for c in 1..dau.len() {
        dau[c] += dau[c - 1];
    }
    let mut con = dau.clone();
    let mut ds = vec![0u32; dau[dau.len() - 1] as usize];
    for (k, &h) in hop_tam.iter().enumerate() {
        moi_o(h, &mut |c| {
            ds[con[c] as usize] = k as u32;
            con[c] += 1;
        });
    }
    let ban_d = |i: u32| ban.is_none_or(|b| b.get(i as usize).copied().unwrap_or(true));
    let tam_ban: Vec<bool> = tam.iter().map(|t| t.iter().any(|&i| ban_d(i))).collect();
    let co_tam_ban = tam_ban.iter().any(|x| *x);
    let mut dau_xet = vec![u32::MAX; tam.len()];
    let mut ra = Vec::new();
    for (e, &(a, b)) in canh.iter().enumerate() {
        let canh_ban = ban_d(a) || ban_d(b);
        if !canh_ban && !co_tam_ban {
            continue;
        }
        let (el, eh) = hop(&[a, b]);
        let mut thu = |c: usize| {
            for &k in &ds[dau[c] as usize..dau[c + 1] as usize] {
                if dau_xet[k as usize] == e as u32 {
                    continue;
                }
                dau_xet[k as usize] = e as u32;
                if !canh_ban && !tam_ban[k as usize] {
                    continue;
                }
                let (t, (tl, th)) = (tam[k as usize], hop_tam[k as usize]);
                if t.contains(&a) || t.contains(&b) || !(tl.cmple(eh).all() && el.cmple(th).all()) {
                    continue;
                }
                if let Some(d) = cat_canh(p[a as usize], p[b as usize], t.map(|i| p[i as usize])) {
                    ra.push((e, k as usize, d));
                }
            }
        };
        moi_o((el, eh), &mut thu);
    }
    ra.sort_by_key(|x| (x.0, x.1));
    ra
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::go_cai_bam::{canh_cua, cat_cap};

    #[test]
    fn trung_cat_cap() {
        // Lưới hai tấm lượn sóng xuyên nhau, so tập cặp với bản băm.
        let mut p = Vec::new();
        let mut tam = Vec::new();
        for tam_so in 0..2u32 {
            let goc = p.len() as u32;
            for i in 0..20 {
                for j in 0..20 {
                    let (x, y) = (i as f32 * 4e-4, j as f32 * 4e-4);
                    let z = if tam_so == 0 { (x * 900.0).sin() * 5e-4 } else { (y * 700.0).cos() * 5e-4 };
                    p.push(Vec3::new(x, y, z));
                }
            }
            for i in 0..19u32 {
                for j in 0..19u32 {
                    let k = goc + i * 20 + j;
                    tam.push([k, k + 20, k + 1]);
                    tam.push([k + 1, k + 20, k + 21]);
                }
            }
        }
        // Xoay lệch trục để không có cạnh nằm đúng trên mặt phẳng toạ độ (ca suy biến của phép thử).
        let q = glam::Quat::from_euler(glam::EulerRot::XYZ, 0.3, -0.2, 0.7);
        p.iter_mut().for_each(|v| *v = q * *v);
        let canh = canh_cua(&tam);
        let moi: Vec<(usize, usize)> = cat_cap_nhanh(&p, &canh, &tam, None).iter().map(|x| (x.0, x.1)).collect();
        assert!(!moi.is_empty());
        // Cặp cắt THẬT luôn có hộp bao chạm nhau; phép thử `cat_canh` có dương tính giả suy biến (cạnh thẳng hàng với
        // đỉnh tam giác ở xa) nên vét cạn lọc theo hộp bao — bản băm cũ cũng vậy, chỉ khác ở các ca giả đó.
        let hop = |ds: &[u32]| ds.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), &i| (a.min(p[i as usize]), b.max(p[i as usize])));
        let cham = |x: (Vec3, Vec3), y: (Vec3, Vec3)| x.0.cmple(y.1).all() && y.0.cmple(x.1).all();
        let mut vet = Vec::new();
        for (e, &(a, b)) in canh.iter().enumerate() {
            for (k, t) in tam.iter().enumerate() {
                if !t.contains(&a) && !t.contains(&b) && cham(hop(&[a, b]), hop(t)) && cat_canh(p[a as usize], p[b as usize], t.map(|i| p[i as usize])).is_some() {
                    vet.push((e, k));
                }
            }
        }
        let thieu: Vec<_> = vet.iter().filter(|x| !moi.contains(x)).collect();
        let thua: Vec<_> = moi.iter().filter(|x| !vet.contains(x)).collect();
        if let Some(&&(e, k)) = thieu.first() {
            let (a, b) = canh[e];
            panic!("thiếu {} thừa {}: {e} {k} cạnh {:?} {:?} tam {:?}", thieu.len(), thua.len(), p[a as usize], p[b as usize], tam[k].map(|i| p[i as usize]));
        }
        assert_eq!(vet, moi, "vét cạn ≠ mới");
        let mut cu: Vec<(usize, usize)> = cat_cap(&p, &canh, &tam).iter().map(|x| (x.0, x.1)).filter(|&(e, k)| cham(hop(&[canh[e].0, canh[e].1]), hop(&tam[k]))).collect();
        cu.sort_unstable();
        assert_eq!(cu, moi, "băm cũ ≠ mới");
    }
}
