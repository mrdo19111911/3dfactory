//! Tách lưới nhân vật thành mảnh riêng: mắt (cầu + mống mỗi bên), răng trên, răng dưới, lưỡi, lợi + túi miệng, da.
//! Đỉnh: luật chung ở `tach_dinh` (liên thông + nhóm lưới/vật liệu + nhóm trọng số). Tam giác: THUẦN (3 đỉnh cùng
//! mảnh) → `Manh::tam` (chỉ số cục bộ); NỐI (đỉnh ở ≥ 2 mảnh, vd ranh răng–lợi) → `Manh::tam_noi` (chỉ số tam giác
//! gốc). Chủ tam giác nối: có vật liệu → mảnh cùng loại vật liệu với tam giác (nhiều đỉnh nhất trong số đỉnh cùng
//! loại; không đỉnh nào cùng loại mà loại chỉ có một mảnh → mảnh đó); còn lại → mảnh chiếm ≥ 2/3 đỉnh, ba mảnh khác
//! nhau → da. Không thêm/bớt đỉnh, không sửa lưới.
//! Mảnh "loi" chỉ có khi `NhanVat::nhom` có nhóm loại Loi (vật liệu thật); đường lui không vật liệu: túi miệng
//! nằm trong da, lợi mang trọng số răng nằm trong răng.

use crate::kieu::{KetQuaTach, LoaiBe, LoiMat, Manh, NhanVat, NhomTrongSo};
use crate::tach_dinh::{loai_tam, phan_loai, DA, LOI, LUOI, O_MANH};

/// Ghi chú khi lưới không có vật liệu thật (đường lui theo trọng số).
pub const GHI_CHU_LOI: &str =
    "không có nhóm lưới vật liệu: lợi/túi miệng không tách riêng (túi miệng trong da, lợi trong răng)";

/// Mảnh giữ tam giác có ô đỉnh `o`: ≥ 2 đỉnh cùng ô → ô đó; ba ô khác nhau → da.
fn o_tam(o: [u8; 3]) -> u8 {
    if o[0] == o[1] || o[0] == o[2] {
        o[0]
    } else if o[1] == o[2] {
        o[1]
    } else {
        DA
    }
}

/// Chủ tam giác nối khi biết loại vật liệu `l` của nó.
fn o_tam_vat_lieu(o: [u8; 3], l: LoaiBe, co_vat_lieu: bool) -> u8 {
    if co_vat_lieu {
        let cung: Vec<u8> = o.iter().copied().filter(|&s| O_MANH[s as usize].1 == l).collect();
        if let Some(&s) = cung.iter().max_by_key(|&&s| (cung.iter().filter(|&&x| x == s).count(), std::cmp::Reverse(s))) {
            return s;
        }
        match l {
            LoaiBe::Loi => return LOI,
            LoaiBe::Luoi => return LUOI,
            LoaiBe::Da => return DA,
            _ => {}
        }
    }
    o_tam(o)
}

/// Tách `nv` theo `nhom` (nhóm trọng số mặt, tên kiểu rigify). Lỗi: lưới rỗng, tam giác trỏ ngoài,
/// nhóm trọng số/nhóm lưới sai kích thước.
pub fn tach(nv: &NhanVat, nhom: &NhomTrongSo) -> Result<KetQuaTach, LoiMat> {
    let n = nv.dinh.len();
    if n == 0 {
        return Err(LoiMat::ThieuDuLieu("lưới không có đỉnh".into()));
    }
    if let Some(&i) = nv.tam.iter().flatten().find(|&&i| i as usize >= n) {
        return Err(LoiMat::KichThuoc { vat: "tam".into(), can: n, co: i as usize + 1 });
    }
    let lt = loai_tam(nv)?;
    let co_vat_lieu = lt.iter().any(|l| matches!(l, LoaiBe::Rang | LoaiBe::Luoi | LoaiBe::Loi));
    let o = phan_loai(nv, nhom, &lt)?;
    let mut manh: Vec<Manh> = O_MANH
        .iter()
        .map(|&(ten, loai)| Manh { ten: ten.into(), loai, ..Default::default() })
        .collect();
    let mut cuc_bo = vec![0u32; n];
    for (i, &s) in o.iter().enumerate() {
        let m = &mut manh[s as usize];
        cuc_bo[i] = m.dinh_goc.len() as u32;
        m.dinh_goc.push(i as u32);
    }
    for (k, t) in nv.tam.iter().enumerate() {
        let ot = t.map(|i| o[i as usize]);
        if ot[0] == ot[1] && ot[1] == ot[2] {
            let m = &mut manh[ot[0] as usize];
            m.tam.push(t.map(|i| cuc_bo[i as usize]));
            m.tam_goc.push(k as u32);
        } else {
            manh[o_tam_vat_lieu(ot, lt[k], co_vat_lieu) as usize].tam_noi.push(k as u32);
        }
    }
    manh.retain(|m| !m.dinh_goc.is_empty() || !m.tam_noi.is_empty());
    Ok(KetQuaTach { manh, so_dinh_goc: n, so_tam_goc: nv.tam.len() })
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::gia::dau_gia;

    #[test]
    fn tach_dau_gia() {
        let g = dau_gia();
        let k = tach(&g.nv, &g.nhom).unwrap();
        assert_eq!(k.tong_dinh(), g.nv.dinh.len(), "không mất/nhân đỉnh");
        assert_eq!(k.tong_tam(), g.nv.tam.len(), "không mất/nhân tam giác");
        assert_eq!(k.tong_tam_noi(), 0);
        let ten: Vec<&str> = k.manh.iter().map(|m| m.ten.as_str()).collect();
        assert_eq!(ten, ["da", "cau_mat_L", "cau_mat_R"]);
        assert_eq!(k.manh.iter().filter(|m| m.loai == LoaiBe::Mat).count(), 2);
        assert_eq!(k.tim("cau_mat_L").unwrap().dinh_goc, g.khoang[1].clone().collect::<Vec<_>>());
        assert_eq!(k.tim("cau_mat_R").unwrap().dinh_goc.len(), 86);
        assert!(k.anh_xa_nguoc().iter().all(|x| x.is_some()));
        assert!(k.chu_tam().iter().all(|x| x.is_some()));
    }

    #[test]
    fn tam_noi_theo_da_so() {
        assert_eq!(o_tam([5, 6, 6]), 6);
        assert_eq!(o_tam([0, 5, 6]), DA);
        assert_eq!(o_tam_vat_lieu([5, 5, LOI], LoaiBe::Loi, true), LOI);
        assert_eq!(o_tam_vat_lieu([5, 5, DA], LoaiBe::Loi, true), LOI);
        assert_eq!(o_tam_vat_lieu([5, 5, DA], LoaiBe::Loi, false), 5);
    }

    #[test]
    fn vat_lieu_tach_loi() {
        // Đầu giả + một dải "khoang miệng": 2 tam giác vật liệu Loi dùng chung đỉnh với da → mảnh loi có mặt.
        use xuong_kieu::kieu::NhomLuoi;
        let mut g = dau_gia();
        let s = g.nv.tam.len() as u32;
        g.nv.tam.extend([[0, 1, 2], [0, 2, 3]]);
        g.nv.nhom.push(NhomLuoi { tam: s..s + 2, vat_lieu: 2, loai: LoaiBe::Loi });
        let k = tach(&g.nv, &g.nhom).unwrap();
        assert_eq!(k.tim("loi").unwrap().dinh_goc, vec![0, 1, 2, 3]);
        assert_eq!(k.tong_dinh(), g.nv.dinh.len());
        assert_eq!(k.tong_tam(), g.nv.tam.len());
    }

    #[test]
    fn dau_vao_hong() {
        let mut g = dau_gia();
        g.nv.tam.push([0, 1, 99_999]);
        assert!(tach(&g.nv, &g.nhom).is_err());
        assert!(tach(&NhanVat::default(), &g.nhom).is_err());
    }
}
