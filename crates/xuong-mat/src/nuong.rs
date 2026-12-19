//! Nướng rig phim (`BoTron`, MAT-7.1) thành rig MỨC GAME (MAT-7.2): 52 nút gạt tên ARKit + xương thật jaw*/eyeLook*.
//!
//! Luật chọn xương thật (chung, không theo tên hay nhân vật): xương mà ở w = 1 của từng núm có tư thế khác đơn vị
//! với ≥ 1 núm trong `NUT_XUONG_THAT` và với KHÔNG núm nào khác (vd xương hàm, hai nhãn cầu; xương mí theo nhìn
//! cũng bị eyeBlink lái nên không vào). Da game = cột da phim của các xương đó; bảng lái = tư thế phim ở w = 1.
//! Nút gạt núm k = phim(e_k) − nen − LBS game(e_k), bỏ đỉnh |Δ| ≤ `NGUONG_THUA` → ở w = 1 rig game trùng rig phim.
//! Núm ngữ cảnh ARKit (mouthClose, tongueOut — `NUT_NGU_CANH`): hình = phim(jawOpen + k) − phim(jawOpen), nên rig
//! game trùng rig phim ở w = (jawOpen = 1, k = 1); một mình k = 1 thì rig phim không dời nhưng game có (quy ước ARKit).
//! Tốc độ: 52 + 12 lần `BoTron::chay` (không cấp phát mỗi lần), mỗi núm một lượt trích thưa O(số đỉnh).

use crate::kieu::{BangLai, LoiMat, NutArkit, TrongNut, KHONG_CHA, SO_NUT};
pub use crate::nuong_game::{chay_game, cong_lbs, la_don_vi, la_nut_xuong, nut_nen, MatGame, NUT_NGU_CANH, NUT_XUONG_THAT};
use crate::tron_bo::BoTron;
use xuong_kieu::kieu::{Da, Hinh, Trs, Vec3};

/// Delta nhỏ hơn ngưỡng này (mét) bị bỏ khỏi hình thưa.
pub const NGUONG_THUA: f32 = 1e-7;

fn mot_nut(i: usize) -> TrongNut {
    let mut w = [0.0; SO_NUT];
    w[i] = 1.0;
    w
}

/// Hình thưa `out − nen − tru` (tru = None: 0), tên `ten`.
fn trich(ten: &str, out: &[Vec3], nen: &[Vec3], tru: Option<&[Vec3]>) -> Hinh {
    let mut h = Hinh { ten: ten.to_string(), ..Default::default() };
    for (k, (a, b)) in out.iter().zip(nen).enumerate() {
        let d = *a - *b - tru.map_or(Vec3::ZERO, |t| t[k]);
        if d.length() > NGUONG_THUA {
            h.chi_so.push(k as u32);
            h.delta.push(d);
        }
    }
    h
}

/// Dò xương: chạy 52 núm ở w = 1; trả (mặt nạ núm lái từng xương toàn cục, tư thế mọi xương ở 12 núm xương thật,
/// 40 nút gạt của các núm còn lại — chỗ của 12 núm xương để trống).
fn do_xuong(bo: &mut BoTron, nen: &[Vec3], so_vung: usize) -> Result<(Vec<u64>, Vec<Vec<Trs>>, Vec<Hinh>), LoiMat> {
    let mut out = vec![Vec3::ZERO; nen.len()];
    let (mut mat_na, mut tu_the, mut hinh) = (Vec::new(), Vec::new(), Vec::with_capacity(SO_NUT));
    for nut in NutArkit::tat_ca() {
        let i = nut.chi_so();
        bo.chay(&mot_nut(i), &mut out)?;
        let tt: Vec<Trs> = (0..so_vung).flat_map(|k| bo.tu_the(k).iter().copied()).collect();
        mat_na.resize(tt.len(), 0u64);
        for (m, t) in mat_na.iter_mut().zip(&tt) {
            if !la_don_vi(t) {
                *m |= 1u64 << i;
            }
        }
        if la_nut_xuong(nut) {
            tu_the.push(tt);
            hinh.push(Hinh { ten: nut.ten().to_string(), ..Default::default() });
        } else {
            hinh.push(trich(nut.ten(), &out, nen, None));
        }
    }
    Ok((mat_na, tu_the, hinh))
}

/// Xương thật + da + bảng lái game từ mặt nạ và tư thế đã dò. `chon[g]` = chỉ số game của xương toàn cục g.
fn dung_xuong(bo: &BoTron, mat_na: &[u64], tu_the: &[Vec<Trs>]) -> MatGame {
    let (_, ra) = bo.nguon();
    let nhom: u64 = NUT_XUONG_THAT.iter().map(|n| 1u64 << n.chi_so()).sum();
    let mut chon = vec![None::<u16>; mat_na.len()];
    let (mut xuong, mut goc) = (Vec::new(), Vec::new());
    let mut g = 0usize;
    for (k, r) in ra.iter().enumerate() {
        for (b, x) in r.xuong.iter().enumerate() {
            let m = mat_na.get(g + b).copied().unwrap_or(0);
            if m & nhom != 0 && m & !nhom == 0 {
                chon[g + b] = Some(xuong.len() as u16);
                xuong.push(x.clone());
                goc.push((k, g, b));
            }
        }
        g += r.xuong.len();
    }
    // Cha: giữ nếu cha cũng là xương thật cùng vùng, không thì gắn dưới head.
    for (x, &(_, g0, _)) in xuong.iter_mut().zip(&goc) {
        x.cha = if x.cha == KHONG_CHA { KHONG_CHA } else { chon.get(g0 + x.cha as usize).copied().flatten().unwrap_or(KHONG_CHA) };
    }
    let n = bo.nen().len();
    let mut da = Da { con_tro: vec![0], ..Default::default() };
    let vung_co: Vec<(usize, usize)> = {
        let mut v: Vec<(usize, usize)> = goc.iter().map(|&(k, g0, _)| (k, g0)).collect();
        v.dedup();
        v
    };
    for i in 0..n {
        for &(k, g0) in &vung_co {
            if i >= ra[k].da.so_dinh() {
                continue;
            }
            let (xs, ws) = ra[k].da.hang(i);
            for (&b, &w) in xs.iter().zip(ws) {
                if let (Some(c), true) = (chon.get(g0 + b as usize).copied().flatten(), w != 0.0) {
                    da.xuong.push(c as u32);
                    da.trong_so.push(w);
                }
            }
        }
        da.con_tro.push(da.xuong.len() as u32);
    }
    let mut bang = BangLai::default();
    for (nut, tt) in NUT_XUONG_THAT.iter().zip(tu_the) {
        for (gg, c) in chon.iter().enumerate() {
            if let (Some(c), Some(t)) = (c, tt.get(gg)) {
                if !la_don_vi(t) {
                    bang.dong.push((*nut, *c, *t));
                }
            }
        }
    }
    MatGame { hinh: Vec::new(), xuong, da, bang }
}

/// Mức khớp mouthClose game: đường chéo ARKit Close = jaw ở 0,25/0,5/0,75/1, trọng số đều (`khop_close`).
pub const MUC_CLOSE_CHEO: [(f32, f32); 4] = [(0.25, 1.0), (0.5, 1.0), (0.75, 1.0), (1.0, 1.0)];
/// Mức khớp cũ: chỉ jaw = 1 (game trùng phim ở jawOpen = 1 + Close = 1; giữa đường chéo hở tới 0,9 mm).
pub const MUC_CLOSE_CU: [(f32, f32); 1] = [(1.0, 1.0)];
/// Mặc định của `nuong`.
pub const MUC_CLOSE_MAC_DINH: &[(f32, f32)] = &MUC_CLOSE_CU;

/// Nướng rig phim đã dựng thành rig game (mouthClose khớp theo `MUC_CLOSE_MAC_DINH`). Lỗi: lỗi chạy `BoTron`, số
/// vùng > 0 nhưng da hỏng.
pub fn nuong(bo: &mut BoTron) -> Result<MatGame, LoiMat> {
    nuong_voi(bo, MUC_CLOSE_MAC_DINH)
}

/// Như `nuong`, mouthClose khớp trên các mức `muc_close` (`MUC_CLOSE_CU`: hình = phim(jaw 1 + Close 1) − phim(jaw 1)).
pub fn nuong_voi(bo: &mut BoTron, muc_close: &[(f32, f32)]) -> Result<MatGame, LoiMat> {
    let nen = bo.nen().to_vec();
    let so_vung = bo.nguon().0.len();
    let (mat_na, tu_the, mut hinh) = do_xuong(bo, &nen, so_vung)?;
    let mut game = dung_xuong(bo, &mat_na, &tu_the);
    crate::nuong_game::kiem_da(&game, nen.len())?;
    let (mut out, mut lbs) = (vec![Vec3::ZERO; nen.len()], vec![Vec3::ZERO; nen.len()]);
    let mut tt = vec![Trs::DON_VI; game.xuong.len()];
    for nut in NUT_XUONG_THAT {
        let w = mot_nut(nut.chi_so());
        bo.chay(&w, &mut out)?;
        tt.fill(Trs::DON_VI);
        crate::tron::lai_theo_bang(&game.bang, &w, &mut tt);
        lbs.fill(Vec3::ZERO);
        cong_lbs(&game, &nen, &tt, &mut lbs);
        hinh[nut.chi_so()] = trich(nut.ten(), &out, &nen, Some(&lbs));
    }
    let mut nen_cu = vec![Vec3::ZERO; nen.len()];
    for (nut, nen_nut) in NUT_NGU_CANH {
        let mut w = mot_nut(nen_nut.chi_so());
        bo.chay(&w, &mut nen_cu)?;
        w[nut.chi_so()] = 1.0;
        bo.chay(&w, &mut out)?;
        hinh[nut.chi_so()] = trich(nut.ten(), &out, &nen_cu, None);
    }
    game.hinh = hinh;
    if muc_close.len() > 1 || muc_close.first().is_some_and(|m| m.0 != 1.0) {
        let h = khop_close(bo, &game, muc_close)?;
        game.hinh[NutArkit::MouthClose.chi_so()] = h;
    }
    Ok(game)
}

/// Hình game mouthClose khớp trên các mức hàm `muc` = (j_k, trọng số w_k) của đường chéo ARKit Close = jaw (MAT-7.2):
/// đích T_k = phim(jawOpen j_k, Close 1) (khép hẳn — Close ≥ jaw kẹp ở khép), nền B_k = game(jawOpen j_k) (xương
/// thật + nút gạt jawOpen); game(j_k, Close j_k) = B_k + j_k·S. Mỗi đỉnh, R_k = T_k − B_k: bình phương nhỏ nhất
/// S = Σ w_k j_k R_k / Σ w_k j_k² (đo 2026-12-12: minimax từng đỉnh bằng Lawson không giảm khe chéo — 0,574 so
/// 0,567 mm — mà xuyên thêm ở jaw 0,75 và 1, nên bỏ). Tuyến tính, không mở rộng định dạng. Chỉ trên vùng phim Close dời (|phim(1, 1) − phim(1, 0)| >
/// `NGUONG_THUA`): lệch nội suy của chính jawOpen ngoài miệng không đẩy vào mouthClose.
pub fn khop_close(bo: &mut BoTron, game: &MatGame, muc: &[(f32, f32)]) -> Result<Hinh, LoiMat> {
    let (nen, n) = (bo.nen().to_vec(), bo.nen().len());
    let (j1, c1) = (NutArkit::JawOpen.chi_so(), NutArkit::MouthClose.chi_so());
    if muc.is_empty() || muc.iter().any(|m| !(m.0 > 0.0 && m.1 > 0.0)) {
        return Err(LoiMat::Khac("khớp mouthClose: cần mức j > 0, trọng số > 0".into()));
    }
    let (mut t, mut b) = (vec![Vec3::ZERO; n], vec![Vec3::ZERO; n]);
    let mut w = mot_nut(j1);
    bo.chay(&w, &mut b)?;
    w[c1] = 1.0;
    bo.chay(&w, &mut t)?;
    let vung: Vec<usize> = (0..n).filter(|&i| t[i].distance(b[i]) > NGUONG_THUA).collect();
    let mut r = vec![Vec::with_capacity(muc.len()); vung.len()];
    for &(j, _) in muc {
        let mut w = mot_nut(j1);
        w[j1] = j;
        chay_game(game, &nen, &w, &mut b)?;
        w[c1] = 1.0;
        bo.chay(&w, &mut t)?;
        r.iter_mut().zip(&vung).for_each(|(ri, &i)| ri.push(t[i] - b[i]));
    }
    let mut s = vec![Vec3::ZERO; n];
    for (ri, &i) in r.iter().zip(&vung) {
        s[i] = khop_dinh(ri, muc);
    }
    Ok(trich(NutArkit::MouthClose.ten(), &s, &vec![Vec3::ZERO; n], None))
}

/// Một đỉnh: S cực tiểu Σ w_k |R_k − j_k S|² = Σ w_k j_k R_k / Σ w_k j_k².
fn khop_dinh(r: &[Vec3], muc: &[(f32, f32)]) -> Vec3 {
    let (tu, mau) = r.iter().zip(muc).fold((Vec3::ZERO, 0.0f32), |(a, m), (rk, &(j, w))| (a + *rk * (w * j), m + w * j * j));
    tu / mau.max(f32::MIN_POSITIVE)
}

#[cfg(test)]
#[path = "nuong_thu.rs"]
mod thu;
