//! Rig mặt MỨC GAME (đầu ra của nướng MAT-7.2) và cách phát lại nó.
//! Rig game = lưới nghỉ + LBS lệch của vài xương thật (hàm, hai nhãn cầu — lái bởi jaw*/eyeLook*) + Σ w · nút gạt.
//! Cùng phép tính với rig phim (`tron`): đỉnh p dời Σ k·(đầu + r·(s ⊙ (p − đầu)) + t − p); xương thật lái bằng
//! `lai_theo_bang` (cộng log-quat), nên ở w = 1 của một núm rig game trùng rig phim.

use crate::kieu::{BangLai, LoiMat, NutArkit, TrongNut, XuongMat, SO_NUT};
use crate::tron::lai_theo_bang;
use xuong_kieu::kieu::{Da, Hinh, Mat3, Trs, Vec3};

/// 12 núm giữ bằng xương thật ở mức game (thứ tự ARKit): jaw* (4) và eyeLook* (8).
pub const NUT_XUONG_THAT: [NutArkit; 12] = {
    use NutArkit::*;
    [
        EyeLookDownLeft, EyeLookInLeft, EyeLookOutLeft, EyeLookUpLeft, EyeLookDownRight, EyeLookInRight, EyeLookOutRight,
        EyeLookUpRight, JawForward, JawLeft, JawRight, JawOpen,
    ]
};

/// Núm ngữ cảnh theo quy ước ARKit: hình của núm được định nghĩa TRÊN dáng núm nền = 1 (mouthClose khép môi khi
/// đang há; lưỡi thè ra qua miệng đang há). Nướng: hình = phim(nền + núm) − phim(nền).
pub const NUT_NGU_CANH: [(NutArkit, NutArkit); 2] = [(NutArkit::MouthClose, NutArkit::JawOpen), (NutArkit::TongueOut, NutArkit::JawOpen)];

/// Núm nền của núm ngữ cảnh (None: núm thường, nướng trên lưới nghỉ).
pub fn nut_nen(n: NutArkit) -> Option<NutArkit> {
    NUT_NGU_CANH.iter().find(|x| x.0 == n).map(|x| x.1)
}

/// Núm có giữ xương thật ở mức game không.
pub fn la_nut_xuong(n: NutArkit) -> bool {
    NUT_XUONG_THAT.contains(&n)
}

/// Rig mặt mức game.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MatGame {
    /// 52 nút gạt thưa, tên đúng ARKit, thứ tự `NutArkit`. Với jaw*/eyeLook*: phần dư sau khi trừ LBS xương thật.
    pub hinh: Vec<Hinh>,
    /// Xương thật (cha = chỉ số trong danh sách này, hoặc `KHONG_CHA` = gắn dưới `head`).
    pub xuong: Vec<XuongMat>,
    /// Da CSR của xương thật (chỉ số = vị trí trong `xuong`); phần trọng số còn lại của đỉnh thuộc `head`.
    pub da: Da,
    /// Bảng lái xương thật: chỉ các núm trong `NUT_XUONG_THAT`, TRS lệch ở w = 1.
    pub bang: BangLai,
}

/// Tư thế coi như đơn vị (không lái).
pub fn la_don_vi(t: &Trs) -> bool {
    t.t.length() <= 1e-9 && Vec3::new(t.r.x, t.r.y, t.r.z).length() <= 1e-7 && (t.s - Vec3::ONE).abs().max_element() <= 1e-7
}

/// `out[i] += Σ k·(đầu + r·(s ⊙ (p − đầu)) + t − p)` theo da game ở tư thế `tu_the` (một mục mỗi xương thật).
pub fn cong_lbs(g: &MatGame, nen: &[Vec3], tu_the: &[Trs], out: &mut [Vec3]) {
    let mat: Vec<(Mat3, Vec3, Vec3)> = g
        .xuong
        .iter()
        .zip(tu_the)
        .map(|(x, t)| (Mat3::from_quat(t.r) * Mat3::from_diagonal(t.s) - Mat3::IDENTITY, t.t, x.dau.vi_tri(nen)))
        .collect();
    for i in 0..g.da.so_dinh().min(nen.len()).min(out.len()) {
        let (xs, ws) = g.da.hang(i);
        for (&b, &k) in xs.iter().zip(ws) {
            if let Some((m, t, dau)) = mat.get(b as usize) {
                out[i] += (*m * (nen[i] - *dau) + *t) * k;
            }
        }
    }
}

/// Kiểm cỡ da game (không dùng `Da::kiem`: da game chỉ là PHẦN của đỉnh, Σ trọng số < 1 là đúng, phần còn lại
/// thuộc `head`): đủ `n + 1` con trỏ, chỉ số xương hợp lệ, trọng số hữu hạn.
pub fn kiem_da(g: &MatGame, n: usize) -> Result<(), LoiMat> {
    let d = &g.da;
    if d.con_tro.len() != n + 1 || d.xuong.len() != d.trong_so.len() || d.con_tro.last().map(|&c| c as usize) != Some(d.xuong.len()) {
        return Err(LoiMat::KichThuoc { vat: "MatGame.da.con_tro (số đỉnh + 1)".into(), can: n + 1, co: d.con_tro.len() });
    }
    if let Some(&b) = d.xuong.iter().find(|&&b| b as usize >= g.xuong.len()) {
        return Err(LoiMat::KichThuoc { vat: "MatGame.da.xuong".into(), can: g.xuong.len(), co: b as usize + 1 });
    }
    if d.trong_so.iter().any(|w| !w.is_finite()) {
        return Err(LoiMat::Khac("MatGame.da: trọng số không hữu hạn".into()));
    }
    Ok(())
}

/// Kiểm bảng lái xương thật: chỉ số xương nằm trong `g.xuong`, TRS (t, r, s) hữu hạn.
pub fn kiem_bang(g: &MatGame) -> Result<(), LoiMat> {
    for (nut, x, t) in &g.bang.dong {
        if *x as usize >= g.xuong.len() {
            return Err(LoiMat::KichThuoc { vat: format!("MatGame.bang[{}].xuong", nut.ten()), can: g.xuong.len(), co: *x as usize + 1 });
        }
        if !(t.t.is_finite() && t.r.is_finite() && t.s.is_finite()) {
            return Err(LoiMat::Khac(format!("MatGame.bang[{}]: TRS không hữu hạn", nut.ten())));
        }
    }
    Ok(())
}

/// Kiểm toàn rig game trên lưới `n` đỉnh: 52 hình, chỉ số đỉnh < n, chỉ số/delta cùng độ dài và hữu hạn, da và
/// bảng lái hợp lệ.
pub fn kiem_game(g: &MatGame, n: usize) -> Result<(), LoiMat> {
    if g.hinh.len() != SO_NUT {
        return Err(LoiMat::KichThuoc { vat: "MatGame.hinh".into(), can: SO_NUT, co: g.hinh.len() });
    }
    for h in &g.hinh {
        if h.chi_so.len() != h.delta.len() {
            return Err(LoiMat::KichThuoc { vat: format!("{}.delta", h.ten), can: h.chi_so.len(), co: h.delta.len() });
        }
        if let Some(&i) = h.chi_so.iter().find(|&&i| i as usize >= n) {
            return Err(LoiMat::KichThuoc { vat: format!("{}.chi_so", h.ten), can: n, co: i as usize + 1 });
        }
        if h.delta.iter().any(|d| !d.is_finite()) {
            return Err(LoiMat::Khac(format!("{}: delta không hữu hạn", h.ten)));
        }
    }
    kiem_da(g, n)?;
    kiem_bang(g)
}

/// Phát lại rig game ở trọng số `w`: `out` = nen + LBS xương thật + Σ w · nút gạt.
/// Hợp đồng: `w` phải hữu hạn (NaN/±inf → Err, không ghi `out`), được KẸP về [0, 1] như rig phim; `nen` phải hữu
/// hạn (Err nếu không); rig hỏng (chỉ số vượt, delta NaN…) → Err, không bỏ lặng đỉnh nào.
pub fn chay_game(g: &MatGame, nen: &[Vec3], w: &TrongNut, out: &mut [Vec3]) -> Result<(), LoiMat> {
    if out.len() != nen.len() {
        return Err(LoiMat::KichThuoc { vat: "out".into(), can: nen.len(), co: out.len() });
    }
    if let Some(i) = w.iter().position(|k| !k.is_finite()) {
        return Err(LoiMat::Khac(format!("trọng số núm {i} không hữu hạn")));
    }
    if nen.iter().any(|p| !p.is_finite()) {
        return Err(LoiMat::Khac("lưới nghỉ có đỉnh không hữu hạn".into()));
    }
    kiem_game(g, nen.len())?;
    let w: TrongNut = std::array::from_fn(|i| w[i].clamp(0.0, 1.0));
    out.copy_from_slice(nen);
    let mut tt = vec![Trs::DON_VI; g.xuong.len()];
    lai_theo_bang(&g.bang, &w, &mut tt);
    cong_lbs(g, nen, &tt, out);
    for (h, &k) in g.hinh.iter().zip(w.iter()) {
        if k != 0.0 {
            for (&i, d) in h.chi_so.iter().zip(&h.delta) {
                out[i as usize] += *d * k;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod thu {
    use super::*;

    fn rig(n: usize) -> MatGame {
        let hinh = (0..SO_NUT).map(|i| Hinh { ten: format!("h{i}"), chi_so: vec![], delta: vec![] }).collect();
        let x = XuongMat { ten: "jaw".into(), cha: crate::kieu::KHONG_CHA, dau: xuong_kieu::kieu::KhopDinh::co_dinh(Vec3::ZERO), duoi: xuong_kieu::kieu::KhopDinh::co_dinh(Vec3::Y) };
        let da = Da { con_tro: vec![0; n + 1], ..Default::default() };
        MatGame { hinh, xuong: vec![x], da, bang: BangLai { dong: vec![(NutArkit::JawOpen, 0, Trs::DON_VI)] } }
    }

    #[test]
    fn bang_lai_hong_la_loi() {
        assert!(kiem_game(&rig(4), 4).is_ok());
        for xau in [f32::NAN, f32::INFINITY] {
            let mut g = rig(4);
            g.bang.dong[0].2.t = Vec3::new(0.0, xau, 0.0);
            assert!(kiem_game(&g, 4).is_err(), "t = {xau}");
            let mut g = rig(4);
            g.bang.dong[0].2.s = Vec3::splat(xau);
            assert!(kiem_game(&g, 4).is_err(), "s = {xau}");
        }
        let mut g = rig(4);
        g.bang.dong[0].2.r = xuong_kieu::kieu::Quat::from_xyzw(f32::NAN, 0.0, 0.0, 1.0);
        assert!(kiem_game(&g, 4).is_err(), "r NaN");
        let mut g = rig(4);
        g.bang.dong[0].1 = 7;
        assert!(kiem_game(&g, 4).is_err(), "chỉ số xương ngoài");
        let mut out = vec![Vec3::ZERO; 4];
        g.bang.dong[0].1 = 0;
        g.bang.dong[0].2.t = Vec3::NAN;
        assert!(chay_game(&g, &[Vec3::ZERO; 4], &[0.0; 52], &mut out).is_err());
    }
}
