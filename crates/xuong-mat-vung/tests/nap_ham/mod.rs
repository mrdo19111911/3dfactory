//! Nạp Antonia cho test vùng hàm: dùng lại `nap_moi` (lưới nghỉ, tam giác da, khớp, nhóm) rồi thêm tam giác
//! răng trên/dưới (`LoaiBe::Rang`) và lưỡi (`LoaiBe::Luoi`) theo mảnh của `vang/nguon/mat_vat_lieu`, cùng tập đỉnh
//! từng mảnh và mốc mặt 48 điểm (`vang/nguon/mat_moc`, glTF) — mốc chỉ dùng cho phép đo, KHÔNG đưa vào vùng.

use crate::nap_moi::{nap as nap_goc, DuLieuMoi};
use xuong_kieu::kieu::{LoaiBe, NhomLuoi, Vec3};

pub struct DuLieuHam {
    pub du: DuLieuMoi,
    /// Đỉnh mảnh răng trên, răng dưới, lưỡi (theo mảnh nguồn, độc lập với phân loại của vùng).
    pub tren: Vec<u32>,
    pub duoi: Vec<u32>,
    pub luoi: Vec<u32>,
    /// Số tam giác da (tam giác đầu của `du.nv.tam`).
    pub so_da: usize,
    /// (tên mốc, vị trí glTF m).
    pub moc: Vec<(String, Vec3)>,
}

impl DuLieuHam {
    pub fn moc(&self, ten: &str) -> Vec3 {
        self.moc.iter().find(|m| m.0 == ten).unwrap_or_else(|| panic!("thiếu mốc {ten}")).1
    }
}

fn mo(mien: &str, ca: &str) -> Option<xuong_vang::kieu::Vang> {
    xuong_vang::nap::nap(mien, ca).expect("đọc golden")
}

pub fn nap() -> Option<DuLieuHam> {
    let mut du = nap_goc()?;
    let (vfk, vvl, vmoc) = (mo("loi", "antonia_fk")?, mo("nguon", "mat_vat_lieu")?, mo("nguon", "mat_moc")?);
    let ten = vvl.chuoi("ra.manh.ten").unwrap();
    let manh = vvl.i64("ra.manh_dinh").unwrap();
    let o = |t: &str| ten.iter().position(|x| x == t).expect("mảnh") as i64;
    let (mt, md, ml) = (o("rang_tren"), o("rang_duoi"), o("luoi"));
    let dinh_cua = |m: i64| (0..manh.len() as u32).filter(|&i| manh[i as usize] == m).collect::<Vec<u32>>();
    let tat: Vec<[u32; 3]> = vfk.i64("vao.tam").unwrap().as_chunks::<3>().0.iter().map(|c| c.map(|x| x as u32)).collect();
    let cua = |t: &[u32; 3], m: &[i64]| t.iter().all(|&i| m.contains(&manh[i as usize]));
    let rang: Vec<[u32; 3]> = tat.iter().filter(|t| cua(t, &[mt, md])).copied().collect();
    let luoi: Vec<[u32; 3]> = tat.iter().filter(|t| cua(t, &[ml])).copied().collect();
    let so_da = du.nv.tam.len();
    du.nv.tam.extend(rang);
    let so_rang = du.nv.tam.len();
    du.nv.tam.extend(luoi);
    du.nv.nhom = vec![
        NhomLuoi { tam: 0..so_da as u32, vat_lieu: 0, loai: LoaiBe::Da },
        NhomLuoi { tam: so_da as u32..so_rang as u32, vat_lieu: 1, loai: LoaiBe::Rang },
        NhomLuoi { tam: so_rang as u32..du.nv.tam.len() as u32, vat_lieu: 1, loai: LoaiBe::Luoi },
    ];
    let mten = vmoc.chuoi("ra.ten").unwrap();
    let mvt = vmoc.f64("ra.vi_tri").unwrap();
    let moc = mten.iter().enumerate().map(|(k, t)| (t.clone(), Vec3::new(mvt[3 * k] as f32, mvt[3 * k + 1] as f32, mvt[3 * k + 2] as f32))).collect();
    Some(DuLieuHam { du, tren: dinh_cua(mt), duoi: dinh_cua(md), luoi: dinh_cua(ml), so_da, moc })
}
