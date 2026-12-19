//! Gắn rig mặt game (`MatGame`) vào nhân vật cho miền Xem: lưới nghỉ = `nen`, 52 hình ARKit, xương thật (hàm,
//! nhãn cầu) dưới `head`, da game trộn vào da thân; lái xương theo núm ra `TuThe::cuc_bo`.
//!
//! Xương mới có nghỉ = dời tới đầu xương, KHÔNG xoay (trục thế giới), nên TRS lệch thế giới D của `lai_theo_bang`
//! (p' = đầu + r·(s ⊙ (p − đầu)) + t) cho ma trận da M = M_head · D. Da: hàng thân nhân (1 − Σk), thêm (xương game, k)
//! → ở thân nghỉ, `lbs` = p + Σ k·(D p − p) như `cong_lbs`. Khác `chay_game` duy nhất: `lbs` cộng hình TRƯỚC da, nên
//! hình của núm có xương (jaw*, eyeLook*) xoay theo xương (lệch k·(R·S − I)·hình).

use xuong_kieu::kieu::{BoKhung, DMat4, Da, LopXuong, Mat4, NhanVat, TenVrm, Trs, TuThe, Vec3};
use xuong_mat::kieu::{LoiMat, TrongNut, KHONG_CHA};
use xuong_mat::nuong_game::kiem_game;
use xuong_mat::tron::lai_theo_bang;
use xuong_mat::MatGame;
use xuong_phu::trong_so::noi_xuong;

/// Gắn `g` (dựng trên lưới nghỉ `nen` = kết quả thứ hai của `dung_mat_game`) vào `nv`: `nv.dinh = nen`; hình trùng
/// tên trong `nv.hinh` bị THAY, còn lại thêm cuối; `g.xuong` thêm cuối `nv.khung` (lớp Mat, gốc dưới Head); da
/// thân trộn da game. Trả số xương TRƯỚC khi thêm (`so_xuong_goc` cho `lai_xuong_mat`). Lỗi thì `nv` giữ nguyên.
pub fn gan_mat_game(nv: &mut NhanVat, g: &MatGame, nen: &[Vec3]) -> Result<usize, LoiMat> {
    let n = nv.dinh.len();
    if nen.len() != n {
        return Err(LoiMat::KichThuoc { vat: "lưới nghỉ mặt game".into(), can: n, co: nen.len() });
    }
    kiem_game(g, n)?;
    let da = nv.da.as_ref().ok_or_else(|| LoiMat::ThieuDuLieu("da thân (nv.da)".into()))?;
    if da.so_dinh() != n {
        return Err(LoiMat::KichThuoc { vat: "nv.da (số đỉnh)".into(), can: n, co: da.so_dinh() });
    }
    let head = nv.khung.vrm_xuong(TenVrm::Head).ok_or_else(|| LoiMat::ThieuDuLieu("xương Head".into()))?;
    let so = nv.khung.so_xuong();
    let (mut ten, mut cha, mut nghi, mut dai) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (j, x) in g.xuong.iter().enumerate() {
        cha.push(match x.cha {
            KHONG_CHA => head,
            c if (c as usize) < j => so + c as usize,
            c => return Err(LoiMat::Khac(format!("xương mặt {}: cha {c} không đứng trước", x.ten))),
        });
        let dau = x.dau.vi_tri(nen);
        ten.push(x.ten.clone());
        nghi.push(Mat4::from_translation(dau));
        dai.push(x.duoi.vi_tri(nen).distance(dau));
    }
    let khung = noi_xuong(&nv.khung, &ten, &cha, &nghi, &dai, LopXuong::Mat).map_err(|e| LoiMat::Khac(format!("thêm xương mặt: {e}")))?;
    let da = tron_da(da, &g.da, so, head)?;
    nv.dinh = nen.to_vec();
    nv.khung = khung;
    nv.da = Some(da);
    for h in &g.hinh {
        match nv.vi_tri_hinh(&h.ten) {
            Some(i) => nv.hinh[i] = h.clone(),
            None => nv.hinh.push(h.clone()),
        }
    }
    Ok(so)
}

/// Hàng i: thân × (1 − Σk) + (so + xương game, k); hàng thân rỗng thì phần dư về `head`. Xếp giảm dần, bỏ ô 0.
fn tron_da(than: &Da, game: &Da, so: usize, head: usize) -> Result<Da, LoiMat> {
    let mut ra = Da { con_tro: vec![0], ..Default::default() };
    let mut hang: Vec<(u32, f32)> = Vec::new();
    for i in 0..than.so_dinh() {
        let ((xt, wt), (xg, wg)) = (than.hang(i), game.hang(i));
        let tong: f32 = wg.iter().sum();
        if !(0.0..=1.0 + 1e-5).contains(&tong) || wg.iter().any(|&k| k < 0.0) {
            return Err(LoiMat::Khac(format!("da game đỉnh {i}: tổng trọng số {tong} ngoài [0, 1]")));
        }
        let du = (1.0 - tong).max(0.0);
        hang.clear();
        if xt.is_empty() && !xg.is_empty() {
            hang.push((head as u32, du));
        }
        hang.extend(xt.iter().zip(wt).map(|(&b, &w)| (b, w * du)));
        hang.extend(xg.iter().zip(wg).map(|(&b, &k)| (so as u32 + b, k)));
        hang.retain(|c| c.1 > 0.0);
        hang.sort_by(|a, b| b.1.total_cmp(&a.1));
        ra.xuong.extend(hang.iter().map(|c| c.0));
        ra.trong_so.extend(hang.iter().map(|c| c.1));
        ra.con_tro.push(ra.xuong.len() as u32);
    }
    Ok(ra)
}

/// Lái xương mặt theo núm `w` (kẹp [0, 1] như `chay_game`): ghi `tt.cuc_bo[so_xuong_goc + j]` cho mọi xương game
/// (cả xương không lái = nghỉ). `khung` = `nv.khung` SAU `gan_mat_game` (cần nghỉ của Head và xương game).
/// Cục bộ L = nghich_gan_cha · D_cha⁻¹ · D · nghi (D_cha = I nếu cha là xương thân) ⇒ ma trận da = M_head · D.
pub fn lai_xuong_mat(g: &MatGame, khung: &BoKhung, w: &TrongNut, so_xuong_goc: usize, tt: &mut TuThe) -> Result<(), LoiMat> {
    let can = so_xuong_goc + g.xuong.len();
    if khung.so_xuong() != can || tt.cuc_bo.len() != can {
        return Err(LoiMat::KichThuoc { vat: "khung / tt.cuc_bo (số xương sau gắn)".into(), can, co: tt.cuc_bo.len().min(khung.so_xuong()) });
    }
    let w: TrongNut = std::array::from_fn(|i| w[i].clamp(0.0, 1.0));
    let mut lech = vec![Trs::DON_VI; g.xuong.len()];
    lai_theo_bang(&g.bang, &w, &mut lech);
    let d: Vec<DMat4> = lech
        .iter()
        .enumerate()
        .map(|(j, t)| {
            let dau = khung.dau(so_xuong_goc + j).as_dvec3();
            DMat4::from_translation(dau + t.t.as_dvec3())
                * DMat4::from_quat(t.r.as_dquat())
                * DMat4::from_scale(t.s.as_dvec3())
                * DMat4::from_translation(-dau)
        })
        .collect();
    for j in 0..g.xuong.len() {
        let b = so_xuong_goc + j;
        let c = khung.xuong[b].cha.ok_or_else(|| LoiMat::Khac(format!("xương mặt {b} không có cha")))?;
        let d_cha = if c >= so_xuong_goc { d[c - so_xuong_goc].inverse() } else { DMat4::IDENTITY };
        // Nghịch gắn của cha (GLB có thể khác nghi⁻¹) để M = W_cha · ng_cha · D_cha⁻¹ · D = M_head · D.
        let ng = match &khung.nghich_gan {
            Some(v) => v[c].as_dmat4(),
            None => khung.xuong[c].nghi.as_dmat4().inverse(),
        };
        let l = ng * d_cha * d[j] * khung.xuong[b].nghi.as_dmat4();
        tt.cuc_bo[b] = Trs::tu_ma_tran(&l.as_mat4());
    }
    Ok(())
}
