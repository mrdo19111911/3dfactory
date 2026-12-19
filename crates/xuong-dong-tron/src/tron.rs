//! Trộn N clip theo trọng số; `dong_bo_pha` = co giãn thời gian theo chu kỳ để các pha chân trùng nhau (DONG-5.2).
//!
//! QUYẾT ĐỊNH:
//! - Trọng số: NaN/âm → 0, chuẩn hoá tổng 1; tổng 0 → chia đều. Clip 0 khung hoặc fps ≤ 0 bị bỏ. Chỉ còn MỘT clip
//!   có trọng số > 0 → trả BẢN SAO y nguyên clip đó (w = 0/1 giữ từng bit).
//! - Clip gốc = trọng số lớn nhất (hoà → clip đứng trước): kết quả mang fps, số xương, `meta` của nó.
//! - Không đồng bộ pha: số khung, `lap` theo clip gốc; khung k lấy mẫu mọi clip tại giây k/fps.
//! - Đồng bộ pha: chu kỳ T = Σ wᵢ·Tᵢ (Tᵢ = `thoi_luong`); lặp kín → F' = round(T·fps) khung, pha p = k/F';
//!   không lặp (có clip không lặp) → F' = round(T·fps) + 1, p = k/(F'−1). Clip i lấy mẫu ở pha p + `lech_pha`ᵢ
//!   (meta số, phần chu kỳ; thiếu = 0). Meta ra: `quang_duong_chu_ky` = Σ wᵢ·dᵢ (khi mọi clip có), `toc_do` = d/thời
//!   lượng ra, bỏ `lech_pha`.
//! - Xoay: slerp tích luỹ bắt đầu từ clip gốc (2 clip = đúng slerp(q₀, q₁, w₁)); tịnh tiến, nút gạt: tổng có trọng số
//!   (thiếu kênh nút gạt = 0; thiếu xương → chuẩn hoá lại trên các clip có xương đó).
//! - DỊCH CHU KỲ: clip lặp đi tới (meta `tai_cho` = false, có `quang_duong_chu_ky` = d) mà xương có
//!   (t[F−1] − t[0])·TRUOC > d/2 (thực tế: xương gốc "dat") thì mỗi vòng lặp cộng TRUOC·d vào tịnh tiến xương đó —
//!   nội suy giữa khung cuối và khung đầu vòng sau không giật lùi, và trộn tịnh tiến cùng pha triệt tiêu đúng.
//! Tính f64 bên trong, ép f32 ở đầu ra; không cấp phát trong vòng khung × xương.

use crate::kieu::{ChuyenDong, Q, TRUOC, V3};
use crate::noi_suy::{slerp_ban_cau, thoi_luong, NGUONG_KHUNG};

/// Khoá meta (số JSON, phần chu kỳ) dời pha của clip khi đồng bộ pha.
pub const KHOA_LECH_PHA: &str = "lech_pha";

/// Đọc một số từ meta JSON (bỏ nháy); không có / không phải số hữu hạn → None.
pub fn meta_so(cd: &ChuyenDong, khoa: &str) -> Option<f64> {
    cd.meta.get(khoa).and_then(|s| s.trim().trim_matches('"').parse::<f64>().ok()).filter(|v| v.is_finite())
}

/// Clip dùng được: có khung, fps hữu hạn > 0.
pub fn hop_le(cd: &ChuyenDong) -> bool {
    cd.so_khung > 0 && cd.fps.is_finite() && cd.fps > 0.0 && cd.xoay.len() >= cd.so_khung * cd.so_xuong
        && cd.tinh_tien.len() >= cd.so_khung * cd.so_xuong
}

/// Dịch tịnh tiến mỗi vòng lặp của từng xương (dài = số xương) — xem "DỊCH CHU KỲ" ở đầu file.
pub fn dich_chu_ky_xuong(cd: &ChuyenDong) -> Vec<V3> {
    let mut ra = vec![V3::ZERO; cd.so_xuong];
    let tai_cho = cd.meta.get("tai_cho").map(|s| s.trim().trim_matches('"').to_ascii_lowercase());
    let di_toi = matches!(tai_cho.as_deref(), Some("false") | Some("0") | Some("0.0"));
    let Some(d) = meta_so(cd, "quang_duong_chu_ky") else { return ra };
    if !cd.lap || !di_toi || d == 0.0 || !hop_le(cd) {
        return ra;
    }
    for (b, x) in ra.iter_mut().enumerate() {
        let di = cd.tinh_tien[cd.o(cd.so_khung - 1, b)] - cd.tinh_tien[cd.o(0, b)];
        if di.as_dvec3().dot(TRUOC) * d.signum() > d.abs() * 0.5 {
            *x = TRUOC * d;
        }
    }
    ra
}

/// Vị trí lấy mẫu: hai khung kề i, j, phần lẻ a, số vòng lặp đã qua của mỗi khung (nhân với dịch chu kỳ).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ViTri {
    pub i: usize,
    pub j: usize,
    pub a: f64,
    pub vong_i: f64,
    pub vong_j: f64,
}

/// Vị trí tại u (đơn vị khung, KHÔNG quấn): lặp → tách số vòng; không lặp → kẹp [0, F−1]. Clip phải `hop_le`.
pub fn vi_tri(cd: &ChuyenDong, u: f64) -> ViTri {
    let f = cd.so_khung;
    let fm = f as f64;
    let u = if u.is_finite() { u } else { 0.0 };
    let (mut n, mut r) = if cd.lap { ((u / fm).floor(), u - (u / fm).floor() * fm) } else { (0.0, u.clamp(0.0, fm - 1.0)) };
    if (r - r.round()).abs() <= NGUONG_KHUNG {
        r = r.round();
    }
    if cd.lap && r >= fm {
        r -= fm;
        n += 1.0;
    }
    let i = (r.floor() as usize).min(f - 1);
    let a = r - i as f64;
    if a == 0.0 || f == 1 {
        return ViTri { i, j: i, a: 0.0, vong_i: n, vong_j: n };
    }
    let (j, vong_j) = if i + 1 < f { (i + 1, n) } else if cd.lap { (0, n + 1.0) } else { (i, n) };
    ViTri { i, j, a, vong_i: n, vong_j }
}

/// Xoay (f64) của xương b tại vị trí v: khung nguyên → y dữ liệu; không thì slerp chọn bán cầu.
pub fn xoay_tai(cd: &ChuyenDong, v: &ViTri, b: usize) -> Q {
    let qi = cd.xoay[cd.o(v.i, b)].as_dquat();
    if v.a == 0.0 {
        return qi;
    }
    slerp_ban_cau(qi, cd.xoay[cd.o(v.j, b)].as_dquat(), v.a)
}

/// Tịnh tiến (f64) của xương b tại v, cộng dịch chu kỳ `dich` theo số vòng.
pub fn tinh_tien_tai(cd: &ChuyenDong, v: &ViTri, b: usize, dich: V3) -> V3 {
    let ti = cd.tinh_tien[cd.o(v.i, b)].as_dvec3() + dich * v.vong_i;
    if v.a == 0.0 {
        return ti;
    }
    ti.lerp(cd.tinh_tien[cd.o(v.j, b)].as_dvec3() + dich * v.vong_j, v.a)
}

/// Giá trị nút gạt (kênh `x` dài F) tại v; kênh ngắn hơn F → 0.
pub fn hinh_tai(x: &[f32], v: &ViTri) -> f64 {
    let (Some(&hi), Some(&hj)) = (x.get(v.i), x.get(v.j)) else { return 0.0 };
    if v.a == 0.0 { hi as f64 } else { hi as f64 * (1.0 - v.a) + hj as f64 * v.a }
}

/// Hợp tên kênh nút gạt (thứ tự: clip đầu, rồi tên mới của clip sau) + chỉ số kênh của từng clip theo từng tên.
pub fn kenh_hinh_hop(ds: &[&ChuyenDong]) -> (Vec<String>, Vec<Vec<Option<usize>>>) {
    let mut ten: Vec<String> = Vec::new();
    for c in ds {
        for (t, _) in &c.hinh {
            if !ten.contains(t) {
                ten.push(t.clone());
            }
        }
    }
    let chi_so = ds.iter().map(|c| ten.iter().map(|t| c.hinh.iter().position(|(x, _)| x == t)).collect()).collect();
    (ten, chi_so)
}

/// Danh sách (clip, trọng số đã chuẩn hoá) hợp lệ, clip gốc đứng đầu — xem quyết định ở đầu file.
fn chuan_hoa<'a>(ds: &[(&'a ChuyenDong, f64)]) -> Vec<(&'a ChuyenDong, f64)> {
    let hop: Vec<(&ChuyenDong, f64)> = ds
        .iter()
        .filter(|(c, _)| hop_le(c))
        .map(|&(c, w)| (c, if w.is_finite() && w > 0.0 { w } else { 0.0 }))
        .collect();
    let tong: f64 = hop.iter().map(|x| x.1).sum();
    let mut ra: Vec<(&ChuyenDong, f64)> = if tong > 0.0 {
        hop.into_iter().filter(|x| x.1 > 0.0).map(|(c, w)| (c, w / tong)).collect()
    } else {
        let n = hop.len() as f64;
        hop.into_iter().map(|(c, _)| (c, 1.0 / n)).collect()
    };
    let goc = (0..ra.len()).fold(0, |m, i| if ra[i].1 > ra[m].1 { i } else { m });
    if goc > 0 {
        let x = ra.remove(goc);
        ra.insert(0, x);
    }
    ra
}

/// Kế hoạch thời gian: (số khung ra, lặp, mẫu số pha — pha p = k / mẫu; 0 khi không đồng bộ hoặc 1 khung).
fn ke_hoach(ds: &[(&ChuyenDong, f64)], dong_bo_pha: bool) -> (usize, bool, f64) {
    let goc = ds[0].0;
    if !dong_bo_pha {
        return (goc.so_khung, goc.lap, 0.0);
    }
    let lap = ds.iter().all(|(c, _)| c.lap);
    let t: f64 = ds.iter().map(|(c, w)| w * thoi_luong(c)).sum();
    let n = (t * goc.fps as f64).round() as usize;
    if lap {
        let f = n.max(1);
        (f, true, f as f64)
    } else {
        let f = n + 1;
        (f, false, (f - 1) as f64)
    }
}

/// Trộn các (clip, trọng số) (trọng số được chuẩn hoá tổng 1). Danh sách rỗng → ChuyenDong rỗng.
pub fn tron(ds: &[(&ChuyenDong, f64)], dong_bo_pha: bool) -> ChuyenDong {
    let ds = chuan_hoa(ds);
    if ds.len() <= 1 {
        return ds.first().map(|(c, _)| (*c).clone()).unwrap_or_default();
    }
    let goc = ds[0].0;
    let (so_khung, lap, mau_pha) = ke_hoach(&ds, dong_bo_pha);
    let fps = goc.fps as f64;
    let nb = goc.so_xuong;
    let clip: Vec<&ChuyenDong> = ds.iter().map(|x| x.0).collect();
    let dich: Vec<Vec<V3>> = clip.iter().map(|c| dich_chu_ky_xuong(c)).collect();
    let lech: Vec<f64> = clip.iter().map(|c| meta_so(c, KHOA_LECH_PHA).unwrap_or(0.0)).collect();
    let (ten_hinh, kenh) = kenh_hinh_hop(&clip);
    let mut ra = ChuyenDong { ten: format!("tron({})", clip.iter().map(|c| c.ten.as_str()).collect::<Vec<_>>().join("+")), fps: goc.fps, so_khung, so_xuong: nb, lap, meta: goc.meta.clone(), ..Default::default() };
    ra.xoay.reserve(so_khung * nb);
    ra.tinh_tien.reserve(so_khung * nb);
    ra.hinh = ten_hinh.into_iter().map(|t| (t, Vec::with_capacity(so_khung))).collect();
    let mut vt = vec![ViTri::default(); clip.len()];
    for k in 0..so_khung {
        for (x, c) in clip.iter().enumerate() {
            let u = if dong_bo_pha {
                let p = if mau_pha > 0.0 { k as f64 / mau_pha } else { 0.0 } + lech[x];
                p * if c.lap { c.so_khung } else { c.so_khung - 1 } as f64
            } else {
                k as f64 / fps * c.fps as f64
            };
            vt[x] = vi_tri(c, u);
        }
        tron_khung(&ds, &vt, &dich, nb, &mut ra);
        for (h, (_, v)) in ra.hinh.iter_mut().enumerate() {
            let s: f64 = (0..clip.len()).map(|x| kenh[x][h].map_or(0.0, |c| ds[x].1 * hinh_tai(&clip[x].hinh[c].1, &vt[x]))).sum();
            v.push(s as f32);
        }
    }
    if dong_bo_pha {
        cap_nhat_meta(&ds, &mut ra);
    }
    ra
}

/// Trộn xoay + tịnh tiến một khung (đẩy vào `ra`).
fn tron_khung(ds: &[(&ChuyenDong, f64)], vt: &[ViTri], dich: &[Vec<V3>], nb: usize, ra: &mut ChuyenDong) {
    for b in 0..nb {
        let (c0, w0) = ds[0];
        let mut q = xoay_tai(c0, &vt[0], b);
        let mut t = tinh_tien_tai(c0, &vt[0], b, dich[0][b]) * w0;
        let mut tong = w0;
        for (x, &(c, w)) in ds.iter().enumerate().skip(1) {
            if b >= c.so_xuong {
                continue;
            }
            tong += w;
            q = slerp_ban_cau(q, xoay_tai(c, &vt[x], b), w / tong);
            t += tinh_tien_tai(c, &vt[x], b, dich[x][b]) * w;
        }
        ra.xoay.push(q.normalize().as_quat());
        ra.tinh_tien.push((t / tong).as_vec3());
    }
}

/// Meta sau đồng bộ pha: quãng đường chu kỳ trộn, tốc độ theo thời lượng ra, bỏ lệch pha.
fn cap_nhat_meta(ds: &[(&ChuyenDong, f64)], ra: &mut ChuyenDong) {
    ra.meta.remove(KHOA_LECH_PHA);
    let d: Option<f64> = ds.iter().map(|(c, w)| meta_so(c, "quang_duong_chu_ky").map(|d| d * w)).sum();
    let Some(d) = d else { return };
    ra.meta.insert("quang_duong_chu_ky".into(), format!("{d}"));
    let t = thoi_luong(ra);
    if t > 0.0 {
        ra.meta.insert("toc_do".into(), format!("{}", d / t));
    }
}
