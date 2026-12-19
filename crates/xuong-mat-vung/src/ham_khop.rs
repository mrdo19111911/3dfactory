//! Bản lề hàm (lồi cầu) từ khớp rigify, luật chung (quy tắc "trục bản lề tuỳ ý" của Weinberg: 11 mm trước đỉnh
//! trên bình tai, 5 mm dưới — đổi ra phần của quãng tai–khoé mắt nên co giãn theo cỡ đầu):
//!   lồi cầu_B = E + `bl_truoc`·(C − E) − `bl_xuong`·|C − E|·ŷ,  E = `joint_ear.{B}_head` (gốc trên tai),
//!   C = `joint_lid.T.{B}_head` (khoé mắt ngoài). Bản lề = trung điểm hai lồi cầu.
//! Kết quả là `KhopDinh` (tổ hợp đỉnh + lệch) nên đi theo dáng mặt khi kéo thanh hình dáng.

use crate::ham_kieu::{MatNaHam, ThamSoHam};
use crate::kieu::{LoiMat, Vec3};
use xuong_mat::kieu::{KhopDinh, KhopRigify};

/// Tên khớp gốc tai và khoé mắt ngoài; `{B}` = L/R.
pub const KHOP_TAI: &str = "joint_ear.{B}_head";
pub const KHOP_KHOE_MAT: &str = "joint_lid.T.{B}_head";

fn lay<'a>(khop: &'a KhopRigify, mau: &str, ben: &str, n: usize) -> Result<&'a KhopDinh, LoiMat> {
    let ten = mau.replace("{B}", ben);
    let k = khop.tim(&ten).ok_or_else(|| LoiMat::ThieuDuLieu(format!("khớp {ten}")))?;
    k.kiem(n)?;
    Ok(k)
}

/// Tổ hợp a·k1 + b·k2 (+ lệch thêm) thành một `KhopDinh`.
fn to_hop(k1: &KhopDinh, a: f32, k2: &KhopDinh, b: f32, them: Vec3) -> KhopDinh {
    let mut k = KhopDinh { chi_so: k1.chi_so.clone(), trong_so: k1.trong_so.iter().map(|w| w * a).collect(), lech: k1.lech * a + k2.lech * b + them };
    k.chi_so.extend_from_slice(&k2.chi_so);
    k.trong_so.extend(k2.trong_so.iter().map(|w| w * b));
    k
}

/// Lồi cầu một bên dạng khớp đỉnh, trên lưới `dinh`.
pub fn loi_cau(khop: &KhopRigify, dinh: &[Vec3], ben: &str, ts: &ThamSoHam) -> Result<KhopDinh, LoiMat> {
    let (e, c) = (lay(khop, KHOP_TAI, ben, dinh.len())?, lay(khop, KHOP_KHOE_MAT, ben, dinh.len())?);
    let (pe, pc) = (e.vi_tri(dinh), c.vi_tri(dinh));
    let dai = pe.distance(pc);
    if !(dai.is_finite() && dai > 1e-6) {
        return Err(LoiMat::Khac(format!("quãng tai–khoé mắt {ben} suy biến ({dai})")));
    }
    Ok(to_hop(e, 1.0 - ts.bl_truoc, c, ts.bl_truoc, -Vec3::Y * (ts.bl_xuong * dai)))
}

/// Mặt nạ da của vùng hàm (xem `ThamSoHam::mn_sau`): gốc tai trung bình hai bên làm mốc z, bản lề làm mốc y.
pub fn mat_na(khop: &KhopRigify, dinh: &[Vec3], ts: &ThamSoHam) -> Result<MatNaHam, LoiMat> {
    let mut e = Vec3::ZERO;
    let mut dai = 0.0;
    for ben in ["L", "R"] {
        let (pe, pc) = (lay(khop, KHOP_TAI, ben, dinh.len())?.vi_tri(dinh), lay(khop, KHOP_KHOE_MAT, ben, dinh.len())?.vi_tri(dinh));
        e += 0.5 * pe;
        dai += 0.5 * pe.distance(pc);
    }
    let (_, [l, r]) = ban_le(khop, dinh, ts)?;
    let y = 0.5 * (l.y + r.y);
    Ok(MatNaHam { z_truoc: e.z, z_sau: e.z - ts.mn_sau * dai, y_duoi: y, y_tren: y + ts.mn_tren * dai })
}

/// Bản lề giữa (đầu xương `ham`) và hai lồi cầu [L, R] (vị trí trên `dinh`).
pub fn ban_le(khop: &KhopRigify, dinh: &[Vec3], ts: &ThamSoHam) -> Result<(KhopDinh, [Vec3; 2]), LoiMat> {
    let (l, r) = (loi_cau(khop, dinh, "L", ts)?, loi_cau(khop, dinh, "R", ts)?);
    let pl = [l.vi_tri(dinh), r.vi_tri(dinh)];
    let giua = to_hop(&l, 0.5, &r, 0.5, Vec3::ZERO);
    if !giua.vi_tri(dinh).is_finite() {
        return Err(LoiMat::Khac("bản lề hàm không hữu hạn".into()));
    }
    Ok((giua, pl))
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn ban_le_giua_doi_xung_va_dung_quy_tac() {
        let g = crate::ham_gia::dau_gia_ham();
        let ts = ThamSoHam::default();
        let (k, [l, r]) = ban_le(&g.khop, &g.nv.dinh, &ts).unwrap();
        let p = k.vi_tri(&g.nv.dinh);
        assert!(p.x.abs() < 1e-6 && (l.x + r.x).abs() < 1e-6 && (p - 0.5 * (l + r)).length() < 1e-6);
        let e = g.khop.tim("joint_ear.L_head").unwrap().vi_tri(&g.nv.dinh);
        let c = g.khop.tim("joint_lid.T.L_head").unwrap().vi_tri(&g.nv.dinh);
        let mong = e + (c - e) * ts.bl_truoc - Vec3::Y * ts.bl_xuong * e.distance(c);
        assert!(l.distance(mong) < 1e-6, "{l} {mong}");
        assert!(ban_le(&xuong_mat::gia::dau_gia().khop, &g.nv.dinh, &ts).is_err(), "thiếu khớp tai");
    }
}
