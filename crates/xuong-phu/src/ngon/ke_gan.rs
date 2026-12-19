//! Gán trọng số cho XƯƠNG KẼ NGÓN (DA-2.10 vòng 6; interface + tính theo tư thế ở `ke.rs`). Luật chung theo cấu trúc:
//! 1. Chuỗi chủ của mỗi xương (`chu_chuoi`): đi ngược cha tới con trực tiếp của bàn (`nhan::chuoi_ngon`); xương sửa
//!    nằm thẳng dưới bàn (khớp gốc) thuộc chuỗi của `duoi` trong ghi của nó. Đại diện (xương chính): xương chính là
//!    chính nó; xương sửa phần f của khớp (trên, dưới) chia (1 − f) cho trên, f cho dưới (trên là bàn → trọn dưới);
//!    xương phụ khác → cha.
//! 2. Phần chuỗi của đỉnh: a_i = Σ trọng số trên xương thuộc chuỗi i. Khối kẽ (i, j) = Σ_đỉnh min(a_i, a_j).
//!    Cặp KỀ = một chuỗi có đầu đốt 1 gần đầu đốt 1 của chuỗi kia nhất; mỗi bàn lấy `so_ke` cặp kề có khối > 0, góc
//!    giữa hai đốt 1 LỚN trước (kẽ cái–trỏ trước, rồi các kẽ còn lại). Xếp theo khối thì kẽ gốc trỏ–giữa đứng đầu
//!    (khối 55 so với cái–trỏ 12 trên #14) mà không phải chỗ lật.
//! 3. Mỗi đỉnh có a, b > 0: lấy m = `tron` · min(a, b) từ MỖI bên (chia theo tỉ lệ trong bên), gán 2m cho xương kẽ;
//!    kẽ có `so_nut` xương ở t = (k + 1)/(n + 1), 2m chia cho hai nút kề theo s = b/(a + b) (một nút nếu vượt `k_max`).
//!    `tron` = 1 → bên nhỏ hơn rời hẳn; `tron` < 1 mà vượt `k_max` thì đỉnh đó lấy m = min.
//! 4. Đại diện chuỗi của kẽ = xương chính nhận nhiều khối bị lấy nhất ở bên đó; tâm kẽ = trọng tâm (theo 2m) đỉnh kẽ.
//! Hàng không đổi giữ NGUYÊN từng bit (không chuẩn hoá lại); hàng đổi xếp giảm dần, chia tổng.

use std::collections::{BTreeMap, HashMap};

use glam::DVec3;
use xuong_kieu::kieu::{BoKhung, Da, LopXuong, Mat4, NhanVat};

use super::ke::KHOA_KE;
use super::nhan::chuoi_ngon;
use crate::kieu::{GhiPhu, LoiPhu};

type Hang = Vec<Vec<(u32, f64)>>;
/// (bàn, chỉ số chuỗi, hai xương chính đại diện kèm phần).
type Chu = (usize, usize, [(usize, f64); 2]);

/// Mỗi xương: `Chu`; None = ngoài ngón.
fn chu_chuoi(kh: &BoKhung, ghi: &[GhiPhu]) -> Vec<Option<Chu>> {
    let mut dau: HashMap<usize, (usize, usize)> = HashMap::new();
    for b in 0..kh.so_xuong() {
        for (i, c) in chuoi_ngon(kh, b).iter().enumerate() {
            dau.insert(c[0], (b, i));
        }
    }
    let khop: HashMap<&str, (usize, usize, f64)> = ghi.iter().filter(|g| g.loai == "ngon" && !super::ke::la_ke(g))
        .flat_map(|g| g.ten.iter().enumerate().filter_map(move |(n, t)| {
            let f = g.he_so.get(n).map_or(0.5, |&f| f as f64);
            Some((t.as_str(), (kh.vi_tri(&g.tren)?, kh.vi_tri(g.duoi.as_deref()?)?, f)))
        })).collect();
    let la_ban = |c: usize| dau.values().any(|&(b, _)| b == c);
    (0..kh.so_xuong()).map(|x| {
        let mut r = x;
        loop {
            match kh.xuong[r].cha {
                Some(c) if la_ban(c) => break,
                Some(c) => r = c,
                None => return None,
            }
        }
        let dd = match khop.get(kh.xuong[x].ten.as_str()) {
            _ if kh.xuong[x].lop == LopXuong::Chinh => [(x, 1.0), (x, 0.0)],
            Some(&(t, d, _)) if la_ban(t) => [(d, 1.0), (d, 0.0)],
            Some(&(t, d, f)) => [(t, 1.0 - f), (d, f)],
            None => [(kh.xuong[x].cha.unwrap_or(x), 1.0), (x, 0.0)],
        };
        let goc = if dau.contains_key(&r) { r } else { dd[0].0 };
        dau.get(&goc).map(|&(b, i)| (b, i, dd))
    }).collect()
}

/// Phần chuỗi `i`, `j` (của bàn `ban`) của một hàng.
fn phan(r: &[(u32, f64)], chu: &[Option<Chu>], ban: usize, i: usize, j: usize) -> (f64, f64) {
    r.iter().fold((0.0, 0.0), |(a, b), &(c, g)| match chu.get(c as usize).copied().flatten() {
        Some((bb, k, _)) if bb == ban && k == i => (a + g, b),
        Some((bb, k, _)) if bb == ban && k == j => (a, b + g),
        _ => (a, b),
    })
}

/// Cặp chuỗi KỀ (i < j; j là chuỗi có đầu đốt 1 gần đầu đốt 1 của i nhất, hoặc ngược lại) của bàn có da chung
/// (khối > 0), xếp theo góc giữa hai đốt 1 GIẢM DẦN (hai chuỗi càng khác hướng, trộn tuyến tính càng sai); lấy `so_ke`.
fn chon_cap(hang: &Hang, chu: &[Option<Chu>], kh: &BoKhung, ban: usize, chuoi: &[Vec<usize>], so_ke: usize)
            -> Vec<(usize, usize)> {
    let so_chuoi = chuoi.len();
    let mut khoi = vec![0.0; so_chuoi * so_chuoi];
    let mut a = vec![0.0; so_chuoi];
    for r in hang {
        a.iter_mut().for_each(|x| *x = 0.0);
        for &(c, g) in r {
            if let Some((b, k, _)) = chu.get(c as usize).copied().flatten() {
                if b == ban {
                    a[k] += g;
                }
            }
        }
        for i in 0..so_chuoi {
            for j in i + 1..so_chuoi {
                khoi[i * so_chuoi + j] += a[i].min(a[j]);
            }
        }
    }
    let dau = |i: usize| kh.dau(chuoi[i][0]);
    let gan = |i: usize| (0..so_chuoi).filter(|&j| j != i)
        .min_by(|&x, &y| dau(x).distance(dau(i)).total_cmp(&dau(y).distance(dau(i))));
    let huong = |i: usize| kh.xuong[chuoi[i][0]].nghi.y_axis.truncate();
    let mut cap: Vec<(f32, usize, usize)> = (0..so_chuoi).flat_map(|i| (i + 1..so_chuoi).map(move |j| (i, j)))
        .filter(|&(i, j)| khoi[i * so_chuoi + j] > 1e-9 && (gan(i) == Some(j) || gan(j) == Some(i)))
        .map(|(i, j)| (huong(i).angle_between(huong(j)), i, j)).collect();
    cap.sort_by(|x, y| y.0.total_cmp(&x.0));
    cap.into_iter().take(so_ke).map(|(_, i, j)| (i, j)).collect()
}

/// Kết quả gán một kẽ: đại diện A, B; tâm (thế giới).
struct KeGan {
    a: usize,
    b: usize,
    tam: DVec3,
}

/// Phần t của nút k trong `n` nút: (k + 1)/(n + 1).
fn t_nut(k: usize, n: usize) -> f64 {
    (k + 1) as f64 / (n + 1) as f64
}

/// Chia khối kẽ `w` của đỉnh có tỉ lệ s = b/(a + b) cho `n` nút (hàm mũ tam giác theo t); `mot` → trọn nút gần nhất.
fn chia_nut(s: f64, n: usize, w: f64, mot: bool) -> [(usize, f64); 2] {
    let x = (s * (n + 1) as f64 - 1.0).clamp(0.0, (n - 1) as f64);
    let k0 = (x.floor() as usize).min(n.saturating_sub(2));
    let f = if n > 1 { x - k0 as f64 } else { 0.0 };
    if mot || n == 1 {
        let k = if f >= 0.5 { k0 + 1 } else { k0 };
        return [(k.min(n - 1), w), (k.min(n - 1), 0.0)];
    }
    [(k0, w * (1.0 - f)), (k0 + 1, w * f)]
}

/// Luật 3–4 (đầu file) cho cặp (i, j) của bàn; xương kẽ = `cot` .. `cot + so_nut`. Không đỉnh nào → None.
#[allow(clippy::too_many_arguments)]
fn gan_cap(hang: &mut Hang, doi: &mut [bool], chu: &[Option<Chu>], dinh: &[glam::Vec3], ban: usize,
           [i, j, so_nut]: [usize; 3], cot: u32, [tron, k_max]: [f64; 2]) -> Option<KeGan> {
    let (mut khoi_a, mut khoi_b) = (BTreeMap::<usize, f64>::new(), BTreeMap::<usize, f64>::new());
    let (mut tam, mut tong) = (DVec3::ZERO, 0.0);
    for (v, r) in hang.iter_mut().enumerate() {
        let (a, b) = phan(r, chu, ban, i, j);
        if a <= 0.0 || b <= 0.0 {
            continue;
        }
        let mn = a.min(b);
        let m = if tron >= 1.0 || (r.len() + 1) as f64 > k_max { mn } else { tron * mn };
        for e in r.iter_mut() {
            let Some((bb, k, dd)) = chu.get(e.0 as usize).copied().flatten() else { continue };
            let (s, khoi) = match (bb == ban, k) {
                (true, k) if k == i => (a, &mut khoi_a),
                (true, k) if k == j => (b, &mut khoi_b),
                _ => continue,
            };
            let lay = e.1 * m / s;
            dd.iter().for_each(|&(x, f)| *khoi.entry(x).or_default() += lay * f);
            e.1 = if m >= s { 0.0 } else { e.1 - lay };
        }
        r.retain(|e| e.1 > 0.0);
        let mot = (r.len() + 2) as f64 > k_max;
        for (k, w) in chia_nut(b / (a + b), so_nut, 2.0 * m, mot) {
            if w > 0.0 {
                r.push((cot + k as u32, w));
            }
        }
        doi[v] = true;
        tam += 2.0 * m * dinh[v].as_dvec3();
        tong += 2.0 * m;
    }
    let lon = |k: &BTreeMap<usize, f64>| k.iter().max_by(|x, y| x.1.total_cmp(y.1)).map(|x| *x.0);
    (tong > 0.0).then(|| Some(KeGan { a: lon(&khoi_a)?, b: lon(&khoi_b)?, tam: tam / tong })).flatten()
}

/// `Da` mới: hàng không đổi chép nguyên; hàng đổi xếp giảm dần, chia tổng.
fn lam_da(da: &Da, hang: &Hang, doi: &[bool]) -> Da {
    let mut ra = Da { con_tro: vec![0], xuong: Vec::new(), trong_so: Vec::new() };
    for (v, r) in hang.iter().enumerate() {
        if doi[v] {
            let mut r = r.clone();
            r.sort_by(|x, y| y.1.total_cmp(&x.1));
            let s: f64 = r.iter().map(|x| x.1).sum();
            for (c, g) in r {
                ra.xuong.push(c);
                ra.trong_so.push((g / s) as f32);
            }
        } else {
            let (x, w) = da.hang(v);
            ra.xuong.extend_from_slice(x);
            ra.trong_so.extend_from_slice(w);
        }
        ra.con_tro.push(ra.xuong.len() as u32);
    }
    ra
}

/// Thêm xương kẽ cho mọi bàn của `nv` (`ghi` = mọi ghi đã có, kể cả ghi ngón mới), mỗi kẽ `so_nut` (≥ 1) xương ở
/// t = (k + 1)/(so_nut + 1). `so_ke` = 0 → y nguyên.
pub(super) fn them_ke(nv: &NhanVat, ghi: &[GhiPhu], [so_ke, so_nut]: [usize; 2], tron: f64, k_max: usize)
                      -> Result<(NhanVat, Vec<GhiPhu>), LoiPhu> {
    let so_nut = so_nut.max(1);
    let (kh, da) = (&nv.khung, nv.da.as_ref().ok_or(LoiPhu::ThieuDa)?);
    if so_ke == 0 {
        return Ok((nv.clone(), Vec::new()));
    }
    if let Some(g) = ghi.iter().find(|g| super::ke::la_ke(g)) {
        return Err(LoiPhu::DaCoXuongPhu(g.tren.clone()));
    }
    let chu = chu_chuoi(kh, ghi);
    let mut hang: Hang = (0..nv.dinh.len()).map(|v| {
        let (x, w) = da.hang(v);
        x.iter().zip(w).map(|(&c, &g)| (c, g as f64)).collect()
    }).collect();
    let mut doi = vec![false; nv.dinh.len()];
    let (mut ten, mut cha, mut nghi, mut dai, mut moi) = (vec![], vec![], vec![], vec![], vec![]);
    for ban in (0..kh.so_xuong()).filter(|&b| kh.xuong[b].lop == LopXuong::Chinh) {
        let chuoi = chuoi_ngon(kh, ban);
        for (i, j) in chon_cap(&hang, &chu, kh, ban, &chuoi, so_ke) {
            let cot = (kh.so_xuong() + ten.len()) as u32;
            let Some(k) = gan_cap(&mut hang, &mut doi, &chu, &nv.dinh, ban, [i, j, so_nut], cot,
                                  [tron, k_max as f64]) else { continue };
            let (ta, tb) = (&kh.xuong[k.a].ten, &kh.xuong[k.b].ten);
            let ten_k: Vec<String> = (1..=so_nut).map(|n| format!("{ta}_ke{n}_{tb}")).collect();
            if let Some(x) = ten_k.iter().find(|x| kh.vi_tri(x).is_some()) {
                return Err(LoiPhu::DaCoXuongPhu(x.clone()));
            }
            let mut m = kh.xuong[ban].nghi;
            m.w_axis = k.tam.as_vec3().extend(1.0);
            ten.extend(ten_k.iter().cloned());
            cha.extend(std::iter::repeat_n(ban, so_nut));
            nghi.extend(std::iter::repeat_n(m as Mat4, so_nut));
            dai.extend(std::iter::repeat_n((0.5 * kh.dau(k.a).distance(kh.dau(k.b))).max(1e-3), so_nut));
            moi.push(GhiPhu { loai: "ngon".into(), tren: kh.xuong[ban].ten.clone(), duoi: Some(ta.clone()), ten: ten_k,
                              he_so: (0..so_nut).map(|n| t_nut(n, so_nut) as f32).collect(),
                              bo_sung: [(KHOA_KE.to_string(), tb.clone())].into(), ..Default::default() });
        }
    }
    if ten.is_empty() {
        return Ok((nv.clone(), Vec::new()));
    }
    let khung = crate::trong_so::noi_xuong(kh, &ten, &cha, &nghi, &dai, LopXuong::Sua)?;
    Ok((NhanVat { khung, da: Some(lam_da(da, &hang, &doi)), ..nv.clone() }, moi))
}

/// Thêm xương kẽ vào `nv` (đã có hoặc chưa có xương phụ), ghi mới nối vào `ghi_chu`. `so_ke` = 0 hoặc không có kẽ
/// nào → bản sao y nguyên. Số xương/đỉnh không tăng khi `tron` = 1 (`k_max` chỉ dùng khi `tron` < 1).
pub fn them_ke_vao(nv: &NhanVat, [so_ke, so_nut]: [usize; 2], tron: f64, k_max: usize) -> Result<NhanVat, LoiPhu> {
    let mut ghi = GhiPhu::doc_tu(nv)?;
    let (mut ra, moi) = them_ke(nv, &ghi, [so_ke, so_nut], tron, k_max)?;
    if !moi.is_empty() {
        ghi.extend(moi);
        GhiPhu::ghi_vao(&ghi, &mut ra);
    }
    Ok(ra)
}

