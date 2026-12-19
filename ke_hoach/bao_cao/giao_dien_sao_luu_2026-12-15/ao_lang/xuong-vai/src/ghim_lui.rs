//! Chọn ghim KHÔNG panic cho mảnh rộng thật (VAI-3.5/3.6). `ghim_than::thu_chon_ghim` đòi một vòng ôm thân
//! trong ngưỡng cố định; mảnh thật hay trượt luật đó: (a) váy gốc lệch eo thân đích > ngưỡng (mảnh Rong chỉ nở,
//! không bóp) → vòng eo cách thân 1–4 cm; (b) mảnh KHÔNG có vòng ôm thân: áo choàng, dây, phụ kiện, mảnh thân bị
//! xếp Rong. Thứ tự phương án (luật chung, không theo tên):
//! 1. `Vong`: như `thu_chon_ghim` ở ngưỡng gốc.
//! 2. `VongNoi(t)`: ngưỡng THÍCH NGHI theo khoảng hở thật của mảnh = |kc| nhỏ nhất t ∈ (ngưỡng, `NGUONG_NOI_MAX`]
//!    mà {|kc| ≤ t} có vòng ôm trục thân (tìm nhị phân trên các |kc| đã sắp; mỗi lần thử O(E α)).
//! 3. `Dai(t)`: không có vòng nào → ghim DẢI gần thân nhất: |kc| ≤ min|kc| + ngưỡng (áo choàng treo ở vai, dây
//!    ở chỗ buộc, mảnh thân sát da thì gần như ghim cả mảnh = da cứng).
//! Mọi phương án bỏ đỉnh sát da chi (`ghim_chi`: ghim ở đùi xé váy khi ngồi xổm, giãn 870–1017 %).
//! Lỗi chỉ khi đầu vào hỏng (đỉnh/kc không hữu hạn, chỉ số sai, thân suy biến). Tất định.

// Mô-đun con (không sửa `lib.rs` — tệp dùng chung): loại ghim ở da chi.
#[path = "ghim_chi.rs"]
pub mod ghim_chi;

use ghim_chi::{trong_so_chi, CHI_TOI_DA};
use crate::ghim_than::{bam_chon, chon_vong, chuan_bi, co_vong_kin, truc_than};
use crate::ke_tam::ds_canh;
use crate::kieu::{GhimThan, Manh, ThanMac, TruongKc, Vec3};

/// Ngưỡng thích nghi tối đa (m): vòng xa thân hơn thế không coi là vòng eo/vai.
pub const NGUONG_NOI_MAX: f32 = 0.05;

/// Phương án ghim đã dùng (kèm ngưỡng thực dùng, m).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PhuongAnGhim {
    Vong,
    VongNoi(f32),
    Dai(f32),
}

/// Cạnh mảnh (`ds_canh`) + cạnh hàn nối các đỉnh trùng vị trí (khoá bit như `don_luoi`, nối liên tiếp trong nhóm).
pub fn canh_han(dinh: &[Vec3], tam: &[[u32; 3]]) -> Vec<(u32, u32)> {
    let mut canh = ds_canh(tam);
    let khoa = |p: Vec3| p.to_array().map(|v| if v == 0.0 { 0 } else { v.to_bits() });
    let mut thu: Vec<([u32; 3], u32)> = dinh.iter().enumerate().map(|(i, &p)| (khoa(p), i as u32)).collect();
    thu.sort_unstable();
    canh.extend(thu.windows(2).filter(|w| w[0].0 == w[1].0).map(|w| (w[0].1, w[1].1)));
    canh
}

/// Chọn ghim theo thứ tự phương án ở đầu tệp.
/// Đỉnh sát da CHI (`ghim_chi`, trọng số chi > `CHI_TOI_DA`) không bao giờ được ghim (kc coi như ∞).
/// (`ghim_thanh_phan` cho vỏ rời chưa nối — xem chú thích trong thân hàm.)
pub fn chon_ghim_lui(m: &Manh, than: &ThanMac, than_kc: &dyn TruongKc, nguong: f32) -> Result<(GhimThan, PhuongAnGhim), String> {
    let (tho, canh) = chuan_bi(m, than_kc)?;
    let chi = trong_so_chi(than, &m.dinh);
    let kc: Vec<f32> = tho.iter().zip(&chi).map(|(&d, &c)| if c > CHI_TOI_DA { f32::INFINITY } else { d }).collect();
    let (chon, pa) = chon_tap(m, than, &kc, &canh, nguong)?;
    // `ghim_vong::chi_vong_cao` (chỉ giữ vòng ghim cao nhất) CHƯA NỐI: đo vòng 5 làm dáng đứng tệ hơn, xem doc của nó.
    // `ghim_thanh_phan` (ghim vỏ rời gần thân) CHƯA NỐI: đo 2026-12-12 làm giãn dáng đứng tăng (vay 258 → 768 %), xem doc của nó.
    Ok((bo_ghim_xap_xi(m, than, bam_chon(m, than, &chon)?), pa))
}

/// Ghim mà đích ở thân NGHỈ lệch vị trí nghỉ > mức này (m) bị bỏ (bám Newton không hội tụ, rơi về xấp xỉ).
pub const LECH_GHIM_MAX: f32 = 5e-5;

/// Bỏ ghim dựng lại sai ở tư thế nghỉ (vòng 3): ở khe mông/đáy chậu bám thân chỉ xấp xỉ, đích lệch tới 1,06 mm
/// → cạnh 0,75 mm nối hai ghim giãn 141 % NGAY LÚC NGHỈ (ghim cứng, không vòng lặp nào sửa). Giữ thứ tự tăng dần.
pub fn bo_ghim_xap_xi(m: &Manh, than: &ThanMac, g: GhimThan) -> GhimThan {
    let dich = crate::ghim_than::cap_nhat_ghim(&g, than.dinh, than.tam, 0.0);
    let giu: Vec<bool> = dich.iter().map(|q| q.dich.distance(m.dinh[q.dinh as usize]) <= LECH_GHIM_MAX).collect();
    if giu.iter().all(|&b| b) || !giu.iter().any(|&b| b) {
        return g;
    }
    let mut ra = GhimThan::default();
    for (k, _) in giu.iter().enumerate().filter(|x| *x.1) {
        ra.dinh.push(g.dinh[k]);
        (ra.bam.tam_than.push(g.bam.tam_than[k]), ra.bam.bary.push(g.bam.bary[k]), ra.bam.cao.push(g.bam.cao[k]));
    }
    ra
}

/// THÀNH PHẦN KHÔNG GHIM (đo 2026-12-12): lưới GLB thật gồm nhiều vỏ rời (bèo, cổ áo, lớp phủ: váy `vay_xanh_mu` có
/// 31 thành phần, 20 không có ghim, cách vỏ khác 1,5–42 mm) → vỏ không ghim rơi tự do (kc tới thân 31 → 330 mm
/// trong 38 khung), giãn ở dáng đứng. Luật: thành phần (qua `canh`, gồm cạnh hàn) chưa có ghim nào → ghim các
/// đỉnh có kc ≤ min kc của nó + `nguong` (kc đã loại da chi/đầu; cả thành phần chỉ sát chi/đầu → dùng kc thô).
pub fn ghim_thanh_phan(chon: &mut [bool], kc: &[f32], tho: &[f32], canh: &[(u32, u32)], nguong: f32) {
    let n = chon.len();
    let mut cha: Vec<u32> = (0..n as u32).collect();
    fn goc(c: &mut [u32], mut x: u32) -> u32 {
        while c[x as usize] != x {
            c[x as usize] = c[c[x as usize] as usize];
            x = c[x as usize];
        }
        x
    }
    for &(a, b) in canh {
        let (ra, rb) = (goc(&mut cha, a), goc(&mut cha, b));
        cha[ra.max(rb) as usize] = ra.min(rb);
    }
    let ma: Vec<u32> = (0..n as u32).map(|i| goc(&mut cha, i)).collect();
    let (mut co, mut lo, mut lo_tho) = (vec![false; n], vec![f32::INFINITY; n], vec![f32::INFINITY; n]);
    for i in 0..n {
        let r = ma[i] as usize;
        co[r] |= chon[i];
        lo[r] = lo[r].min(kc[i]);
        lo_tho[r] = lo_tho[r].min(tho[i]);
    }
    for i in 0..n {
        let r = ma[i] as usize;
        // Thành phần xa thân > NGUONG_NOI_MAX: không ghim (đích ghim xa thân bám sai, cạnh hai ghim giãn 386 % ngay
        // lúc nghỉ) — `vai_rong` khâu nó vào thành phần gần nhất.
        if !co[r] {
            chon[i] = if lo[r].is_finite() { lo[r] <= NGUONG_NOI_MAX && kc[i] <= lo[r] + nguong } else { lo_tho[r] <= NGUONG_NOI_MAX && tho[i] <= lo_tho[r] + nguong };
        }
    }
}

/// Tập ghim theo thứ tự phương án ở đầu tệp (trên kc đã loại da chi/đầu).
fn chon_tap(m: &Manh, than: &ThanMac, kc: &[f32], canh: &[(u32, u32)], nguong: f32) -> Result<(Vec<bool>, PhuongAnGhim), String> {
    if let Some(c) = chon_vong(m, than, kc, canh, nguong)? {
        return Ok((c, PhuongAnGhim::Vong));
    }
    let thu = |t: f32| -> Result<Option<Vec<bool>>, String> {
        let chon: Vec<bool> = kc.iter().map(|&d| d <= t).collect();
        let truc = truc_than(than.dinh, &m.dinh, &chon, t)?;
        Ok(co_vong_kin(&m.dinh, canh, &chon, truc).then_some(chon))
    };
    let mut mau: Vec<f32> = kc.iter().copied().filter(|&d| d > nguong && d <= NGUONG_NOI_MAX).collect();
    mau.sort_by(f32::total_cmp);
    mau.dedup();
    if let Some(&cuoi) = mau.last() {
        if let Some(mut tot) = thu(cuoi)? {
            // Bất biến: mau[hi] có vòng (tot là tập của nó).
            let (mut lo, mut hi) = (0usize, mau.len() - 1);
            while lo < hi {
                let giua = (lo + hi) / 2;
                match thu(mau[giua])? {
                    Some(c) => (hi, tot) = (giua, c),
                    None => lo = giua + 1,
                }
            }
            return Ok((tot, PhuongAnGhim::VongNoi(mau[hi])));
        }
    }
    let t = kc.iter().copied().fold(f32::INFINITY, f32::min) + nguong.max(0.0);
    // Mọi đỉnh sát chi/đầu (t = ∞) → để trống, `ghim_thanh_phan` ghim theo kc thô.
    Ok((kc.iter().map(|&d| t.is_finite() && d <= t).collect(), PhuongAnGhim::Dai(t)))
}
