//! Bảng đường xương trên mặt (MAT-4.2): 7 đường mỗi bên + 2 đường viền môi, mỗi đường là chuỗi mốc NGUỒN
//! (48 mốc mặt + 8 mốc ước lượng mày/má + 2 mốc môi suy từ khớp rigify) phải đi qua. Đuôi tên mốc `_t` = trái
//! nhân vật (+x) → đường `.L`; `_p` = phải (−x) → `.R`.

use crate::be_mat::BeMat;
use crate::duong::noi_moc;
use crate::duong_muot::lam_muot;
use crate::khe::{dinh_trong_khe, tam_ho};
use crate::kieu::{DacTaDuong, DuongBeMat, KhopRigify, LoiMat, Vec3};

/// 7 đường mỗi bên: (tên, chuỗi gốc tên mốc). Mốc `dau_may`, `duoi_may`, `ma_tren`, `ma_duoi` là mốc ƯỚC LƯỢNG.
pub const DUONG_MOI_BEN: [(&str, &[&str]); 7] = [
    ("bo_mi_tren", &["khoe_mat_trong", "mi_tren_giua", "khoe_mat_ngoai"]),
    ("bo_mi_duoi", &["khoe_mat_trong", "mi_duoi_giua", "khoe_mat_ngoai"]),
    ("nep_mi_tren", &["khoe_mat_trong", "nep_mi_tren", "khoe_mat_ngoai"]),
    ("cung_may", &["dau_may", "duoi_may"]),
    ("ranh_mui_ma", &["canh_mui", "khoe_mieng"]),
    ("go_ma", &["ma_tren", "ma_duoi"]),
    ("vien_ham", &["cam_ben", "day_tai"]),
];

/// Mốc gờ môi không có trong 48 mốc: đỉnh da gần khớp rigify nhất (xương lip.T/lip.B nằm dọc gờ môi; đầu = giữa
/// môi, đuôi = ~11 mm hai bên). Thiếu mốc ¼ môi thì đoạn khoé → giữa môi dưới có hai đường gần bằng nhau (qua mặt
/// môi hoặc men khe môi) và đường thô có thể chọn men khe.
pub const MOC_TU_KHOP: [(&str, &str); 6] = [
    ("moi_tren_giua", "joint_lip.T.L_head"),
    ("moi_tren_t", "joint_lip.T.L_tail"),
    ("moi_tren_p", "joint_lip.T.R_tail"),
    ("moi_duoi_giua", "joint_lip.B.L_head"),
    ("moi_duoi_t", "joint_lip.B.L_tail"),
    ("moi_duoi_p", "joint_lip.B.R_tail"),
];

/// Bảng 16 đường: 7 × (L, R) rồi `vien_moi_ngoai` (vòng kín qua 2 khoé + 6 mốc gờ môi) và `vien_moi_trong`
/// (khe môi khi ngậm: khoé trái → stomion → khoé phải; môi khép nên viền trong trên/dưới trùng một đường).
pub fn bang_duong() -> Vec<DacTaDuong> {
    let mut ra = Vec::new();
    for (ten, moc) in DUONG_MOI_BEN {
        for (ben, duoi) in [("L", "_t"), ("R", "_p")] {
            let moc = moc.iter().map(|m| format!("{m}{duoi}")).collect();
            ra.push(DacTaDuong { ten: format!("{ten}.{ben}"), moc, kin: false });
        }
    }
    let ds = |v: &[&str]| v.iter().map(|s| s.to_string()).collect();
    ra.push(DacTaDuong {
        ten: "vien_moi_ngoai".into(),
        moc: ds(&[
            "khoe_mieng_t", "moi_tren_t", "moi_tren_giua", "moi_tren_p", "khoe_mieng_p", "moi_duoi_p", "moi_duoi_giua", "moi_duoi_t",
        ]),
        kin: true,
    });
    ra.push(DacTaDuong { ten: "vien_moi_trong".into(), moc: ds(&["khoe_mieng_t", "stomion", "khoe_mieng_p"]), kin: false });
    ra
}

/// Đỉnh gần `p` nhất trong các đỉnh `chon` cho phép (None = mọi đỉnh).
pub fn dinh_gan_nhat(dinh: &[Vec3], p: Vec3, chon: Option<&[bool]>) -> Option<u32> {
    let ok = |i: usize| chon.map_or(true, |c| c.get(i).copied().unwrap_or(false));
    (0..dinh.len()).filter(|&i| ok(i)).min_by(|&a, &b| dinh[a].distance_squared(p).total_cmp(&dinh[b].distance_squared(p))).map(|i| i as u32)
}

/// Mốc môi giữa (`MOC_TU_KHOP`) = đỉnh da gần khớp nhất. `da` = mặt nạ đỉnh da (None = mọi đỉnh).
pub fn moc_tu_khop(dinh: &[Vec3], khop: &KhopRigify, da: Option<&[bool]>) -> Result<Vec<(String, u32)>, LoiMat> {
    MOC_TU_KHOP
        .iter()
        .map(|(ten, k)| {
            let kd = khop.tim(k).ok_or_else(|| LoiMat::ThieuDuLieu((*k).into()))?;
            kd.kiem(dinh.len()).map_err(LoiMat::Kieu)?;
            let v = dinh_gan_nhat(dinh, kd.vi_tri(dinh), da).ok_or_else(|| LoiMat::ThieuDuLieu(format!("đỉnh da cho {ten}")))?;
            Ok((ten.to_string(), v))
        })
        .collect()
}

/// Dựng một đường: tra mốc theo tên → nối trắc địa qua mốc → làm mượt trên da.
pub fn dung_duong(be: &BeMat, dt: &DacTaDuong, moc: &[(String, u32)]) -> Result<DuongBeMat, LoiMat> {
    let tra = |m: &String| {
        moc.iter().find(|(t, _)| t == m).map(|x| x.1).ok_or_else(|| LoiMat::ThieuDuLieu(format!("{}: mốc {m}", dt.ten)))
    };
    let dinh_moc = dt.moc.iter().map(tra).collect::<Result<Vec<u32>, LoiMat>>()?;
    let (tho, ghim) = noi_moc(&dt.ten, be.dinh, &be.ke, &dinh_moc, dt.kin)?;
    let m = lam_muot(be, &tho, &ghim)?;
    Ok(DuongBeMat {
        ten: dt.ten.clone(),
        diem: m.diem.iter().map(|d| d.khop(be.tam)).collect(),
        kin: dt.kin,
        moc: dt.moc.iter().cloned().zip(m.ghim).collect(),
        tho,
    })
}

/// Dựng cả bảng `bang_duong()` trên da `be` với mốc có tên `moc` (48 + ước lượng + `moc_tu_khop`).
///
/// Luật chung: đường nằm trên da HỞ — dựng trên `khe::tam_ho` (bỏ tam giác có đỉnh trong lòng khe, vd hai mặt
/// môi ép nhau khi ngậm), nên không đường nào chui xuống đáy khe rồi quay lên. Mốc rơi vào lòng khe được dời tới
/// đỉnh da hở gần nhất (`moc_tren_da_ho`; dữ liệu Antonia: không mốc nào phải dời).
pub fn dung_duong_mat(be: &BeMat, moc: &[(String, u32)]) -> Result<Vec<DuongBeMat>, LoiMat> {
    let tam = tam_ho(be.tam, &dinh_trong_khe(be.dinh, be.tam));
    let ho = BeMat::moi(be.dinh, &tam)?;
    let moc = moc_tren_da_ho(&ho, moc);
    bang_duong().iter().map(|dt| dung_duong(&ho, dt, &moc)).collect()
}

/// Mốc không thuộc tam giác nào của `ho` → đỉnh gần nhất có tam giác (giữ tên).
pub fn moc_tren_da_ho(ho: &BeMat, moc: &[(String, u32)]) -> Vec<(String, u32)> {
    let co: Vec<bool> = (0..ho.dinh.len() as u32).map(|v| !ho.tam_quanh(v).is_empty()).collect();
    moc.iter()
        .map(|(t, v)| match co.get(*v as usize) {
            Some(false) => (t.clone(), ho.dinh.get(*v as usize).and_then(|&p| dinh_gan_nhat(ho.dinh, p, Some(&co))).unwrap_or(*v)),
            _ => (t.clone(), *v),
        })
        .collect()
}

#[cfg(test)]
mod thu {
    use super::*;
    use xuong_mat_hinh::gia::cau;

    #[test]
    fn bang_du_16_duong() {
        let b = bang_duong();
        assert_eq!(b.len(), 16);
        assert_eq!(b.iter().filter(|d| d.ten.ends_with(".L")).count(), 7);
        assert_eq!(b[0].moc, ["khoe_mat_trong_t", "mi_tren_giua_t", "khoe_mat_ngoai_t"]);
        assert!(b.iter().filter(|d| d.kin).count() == 1);
    }

    #[test]
    fn dung_tren_cau_gia() {
        let (dinh, tam) = cau(Vec3::ZERO, 0.08, 32, 64);
        let be = BeMat::moi(&dinh, &tam).unwrap();
        let v = |i: u32, j: u32| 1 + (i - 1) * 64 + j;
        let moc: Vec<(String, u32)> = [("a", v(8, 2)), ("b", v(16, 6)), ("c", v(20, 12))].iter().map(|(t, i)| (t.to_string(), *i)).collect();
        let dt = DacTaDuong { ten: "x".into(), moc: vec!["a".into(), "b".into(), "c".into()], kin: false };
        let d = dung_duong(&be, &dt, &moc).unwrap();
        assert_eq!(d.moc.len(), 3);
        for ((_, i), (_, v)) in d.moc.iter().zip(&moc) {
            assert!(d.diem[*i].vi_tri(&dinh).distance(dinh[*v as usize]) < 1e-7);
        }
        let thieu = DacTaDuong { moc: vec!["a".into(), "z".into()], ..dt };
        assert!(matches!(dung_duong(&be, &thieu, &moc), Err(LoiMat::ThieuDuLieu(_))));
        assert_eq!(dinh_gan_nhat(&dinh, dinh[7] * 1.01, None), Some(7));
    }

    #[test]
    fn moc_trong_khe_doi_ra_da_ho() {
        let (dinh, tam) = xuong_mat_hinh::gia::mang_phang(5, 0.001);
        // Bỏ mọi tam giác quanh đỉnh 12 (giữa lưới) như thể 12 nằm trong lòng khe.
        let ho: Vec<[u32; 3]> = tam.iter().copied().filter(|t| !t.contains(&12)).collect();
        let be = BeMat::moi(&dinh, &ho).unwrap();
        let moc = moc_tren_da_ho(&be, &[("a".into(), 12), ("b".into(), 3)]);
        assert_eq!(moc[1], ("b".to_string(), 3));
        assert!(moc[0].1 != 12 && dinh[moc[0].1 as usize].distance(dinh[12]) < 1.5e-3, "{moc:?}");
    }
}
