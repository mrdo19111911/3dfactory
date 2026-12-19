//! DÀN ĐỈNH THEO TIẾP TUYẾN trên mặt mức cho vừa dáng mảnh ôm (VAI-2.6, `thiet_ke_vong_cuoi.md` §1). Chạy sau
//! `co_no_cu`, trước bước chốt. Vì sao: co/nở theo pháp tuyến để mỗi đỉnh tự đi về điểm da gần nhất của nó → ở chỗ
//! da lồi còn tam giác giãn ×5–9 bắc dây cung qua da. Ở đây đỉnh TRƯỢT trên mặt mức (kc giữ nguyên) để san đều độ
//! giãn, rút ngắn dây cung mà không ép áo co lại.
//!
//! Luật chung, lặp `vong` lần:
//! 1. s_i = trung bình tỉ số dài/gốc các cạnh quanh đỉnh i, làm trơn `vong_tron_s` lượt Jacobi. Đích cạnh (a, b) =
//!    l0 · max(1, ½(s_a + s_b)); chỉ cạnh DÀI hơn đích bị rút (một phía: đo 2026-12-14 bản hai phía kéo dài cạnh
//!    ngắn cạnh chỗ giãn → cạnh max tăng ×1,3–5,6).
//! 2. Chiếu cạnh Jacobi (hai đầu chia đều, trung bình theo số cạnh) ra Δ; gộp theo nhóm đỉnh trùng (đường may) để hai
//!    bản sao đi cùng nhau. Bỏ thành phần pháp tuyến: Δ_t = Δ − n(n·Δ), n = hướng thoát của trường kc. x += he_so·Δ_t.
//! 3. Đưa đỉnh về kc lúc đầu: x += n·(d_đầu − kc(x)), một bước. Bộ nhớ lần hỏi gần nhất: đỉnh đi chưa quá `DOI_HOI`
//!    kể từ lần hỏi dùng xấp xỉ bậc một d ≈ d0 + n0·(x − p0) (đi tiếp tuyến nên sai số bậc hai), khỏi hỏi trường.
//! 4. Đỉnh mép (cạnh thuộc đúng một tam giác, sau gộp đỉnh trùng) và vòng kề đầu tiên KHÔNG dời: chống mép trượt làm
//!    rộng khe cổ/gấu. Đỉnh có kc > `kc_om_max` (dải, nơ thõng) hoặc kc không hữu hạn không dời.
//! Không đổi topology. Tuần tự, thứ tự cố định, không HashMap → lặp lại bit.

use crate::kieu::{TruongKc, Vec3};
use crate::vua_dang_canh::ds_canh;
use crate::vua_dang_chon::cap_trung;
use crate::vua_dang_so::ti_canh;
use crate::vua_dang_tron::KeDinh;

/// Đỉnh đi quá quãng này (m) kể từ lần hỏi trường gần nhất thì hỏi lại.
const DOI_HOI: f32 = 2e-4;

/// Tham số dàn tiếp tuyến.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSoTiepTuyen {
    pub vong: u32,
    pub he_so: f32,
    pub vong_tron_s: u32,
}

impl Default for ThamSoTiepTuyen {
    fn default() -> Self {
        ThamSoTiepTuyen { vong: 24, he_so: 0.5, vong_tron_s: 2 }
    }
}

/// Số đo: tỉ số cạnh max (sau / gốc) trước và sau, số đỉnh đã dời > 0,1 mm.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SoDoTiepTuyen {
    pub canh_max_truoc: f32,
    pub canh_max_sau: f32,
    pub so_dinh_doi: u32,
}

/// Đại diện nhóm đỉnh trùng (chỉ số nhỏ nhất) theo vị trí gốc.
fn dai_dien(goc: &[Vec3]) -> Vec<u32> {
    let mut r: Vec<u32> = (0..goc.len() as u32).collect();
    fn goc_cua(r: &mut [u32], mut x: u32) -> u32 {
        while r[x as usize] != x {
            r[x as usize] = r[r[x as usize] as usize];
            x = r[x as usize];
        }
        x
    }
    for (a, b) in cap_trung(goc) {
        let (ra, rb) = (goc_cua(&mut r, a), goc_cua(&mut r, b));
        r[ra.max(rb) as usize] = ra.min(rb);
    }
    for i in 0..r.len() as u32 {
        r[i as usize] = goc_cua(&mut r, i);
    }
    r
}

/// Đỉnh được dời: không mép (theo đại diện), không thuộc vòng kề đầu tiên của mép.
fn dinh_tu_do(n: usize, tam: &[[u32; 3]], ke: &KeDinh, dd: &[u32]) -> Vec<bool> {
    let mut c: Vec<(u32, u32)> = Vec::with_capacity(tam.len() * 3);
    for t in tam {
        for k in 0..3 {
            let (a, b) = (dd[t[k] as usize], dd[t[(k + 1) % 3] as usize]);
            if a != b {
                c.push((a.min(b), a.max(b)));
            }
        }
    }
    c.sort_unstable();
    let mut mep = vec![false; n];
    let mut i = 0;
    while i < c.len() {
        let j = i + c[i..].iter().take_while(|&&x| x == c[i]).count();
        if j - i == 1 {
            mep[c[i].0 as usize] = true;
            mep[c[i].1 as usize] = true;
        }
        i = j;
    }
    let mep: Vec<bool> = (0..n).map(|i| mep[dd[i] as usize]).collect();
    let mut cam = mep.clone();
    for i in (0..n).filter(|&i| mep[i]) {
        ke.cua(i).iter().for_each(|&j| cam[j as usize] = true);
    }
    // Vòng kề cũng lan qua đỉnh trùng.
    let mut cam_dd = vec![false; n];
    for i in 0..n {
        cam_dd[dd[i] as usize] |= cam[i];
    }
    (0..n).map(|i| !cam_dd[dd[i] as usize]).collect()
}

/// Tỉ số dài/gốc trung bình mỗi đỉnh, làm trơn `luot` lượt Jacobi (đỉnh + láng giềng, trọng số đều).
fn ti_dinh(dinh: &[Vec3], canh: &[(u32, u32, f32)], ke: &KeDinh, luot: u32, s: &mut Vec<f32>, dem: &mut [u32]) {
    let n = dinh.len();
    (s.clear(), s.resize(n, 0.0), dem.fill(0));
    for &(a, b, l0) in canh {
        let l = dinh[a as usize].distance(dinh[b as usize]);
        if l0 >= 1e-7 && l.is_finite() {
            let t = l / l0;
            for v in [a as usize, b as usize] {
                s[v] += t;
                dem[v] += 1;
            }
        }
    }
    for i in 0..n {
        s[i] = if dem[i] > 0 { s[i] / dem[i] as f32 } else { 1.0 };
    }
    for _ in 0..luot {
        let cu = s.clone();
        for i in 0..n {
            let ke_i = ke.cua(i);
            let tong: f32 = ke_i.iter().map(|&j| cu[j as usize]).sum::<f32>() + cu[i];
            s[i] = tong / (ke_i.len() + 1) as f32;
        }
    }
}

/// Dàn tiếp tuyến một mảnh ôm (luật ở đầu tệp). `goc` = vị trí gốc (dài cạnh nghỉ).
pub fn dan_tiep_tuyen(dinh: &mut [Vec3], goc: &[Vec3], tam: &[[u32; 3]], ke: &KeDinh, kc: &dyn TruongKc,
                      kc_om_max: f32, ts: &ThamSoTiepTuyen) -> SoDoTiepTuyen {
    let n = dinh.len();
    let canh_max_truoc = ti_canh(dinh, goc, tam).1;
    let dd = dai_dien(goc);
    let tu_do = dinh_tu_do(n, tam, ke, &dd);
    // Bộ nhớ (p0, d0, n0) và kc đích (kc lúc đầu) mỗi đỉnh dời được.
    let mut nho: Vec<Option<(Vec3, f32, Vec3)>> = vec![None; n];
    let mut dich = vec![0.0f32; n];
    for i in 0..n {
        if !tu_do[i] || !dinh[i].is_finite() {
            continue;
        }
        let (d, h) = kc.kc(dinh[i]);
        if d.is_finite() && h.is_finite() && d <= kc_om_max {
            nho[i] = Some((dinh[i], d, h));
            dich[i] = d;
        }
    }
    let dau = dinh.to_vec();
    let canh = ds_canh(goc, ke);
    let (mut s, mut dem) = (Vec::new(), vec![0u32; n]);
    let (mut del, mut so) = (vec![Vec3::ZERO; n], vec![0u32; n]);
    for _ in 0..ts.vong {
        ti_dinh(dinh, &canh, ke, ts.vong_tron_s, &mut s, &mut dem);
        (del.fill(Vec3::ZERO), so.fill(0));
        for &(a, b, l0) in &canh {
            let (a, b) = (a as usize, b as usize);
            let v = dinh[b] - dinh[a];
            let l = v.length();
            if !(l > 1e-9) || !v.is_finite() {
                continue;
            }
            // Một phía: chỉ rút cạnh dài hơn đích (và hơn gốc); không kéo dài cạnh ngắn (lần 1 hai phía làm cạnh max tăng).
            let dich_l = l0 * (0.5 * (s[a] + s[b])).max(1.0);
            if l <= dich_l {
                continue;
            }
            let sua = v * ((l - dich_l) / l * 0.5);
            let (ra, rb) = (dd[a] as usize, dd[b] as usize);
            (del[ra] += sua, del[rb] -= sua, so[ra] += 1, so[rb] += 1);
        }
        for i in 0..n {
            let Some((p0, d0, n0)) = nho[i] else { continue };
            let r = dd[i] as usize;
            if so[r] == 0 {
                continue;
            }
            let dl = del[r] / so[r] as f32;
            let (mut p0, mut d0, mut n0) = (p0, d0, n0);
            if (dinh[i] - p0).length() > DOI_HOI {
                let (d, h) = kc.kc(dinh[i]);
                if !(d.is_finite() && h.is_finite()) {
                    continue;
                }
                (p0, d0, n0) = (dinh[i], d, h);
            }
            let x = dinh[i] + ts.he_so * (dl - n0 * n0.dot(dl));
            let (d, h) = if (x - p0).length() > DOI_HOI {
                let (d, h) = kc.kc(x);
                if !(d.is_finite() && h.is_finite()) {
                    continue;
                }
                (p0, d0, n0) = (x, d, h);
                (d, h)
            } else {
                (d0 + n0.dot(x - p0), n0)
            };
            dinh[i] = x + h * (dich[i] - d);
            nho[i] = Some((p0, d0, n0));
        }
    }
    let so_dinh_doi = (0..n).filter(|&i| (dinh[i] - dau[i]).length() > 1e-4).count() as u32;
    SoDoTiepTuyen { canh_max_truoc, canh_max_sau: ti_canh(dinh, goc, tam).1, so_dinh_doi }
}
