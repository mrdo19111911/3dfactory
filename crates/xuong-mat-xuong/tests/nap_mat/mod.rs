//! Nạp dữ liệu thật Antonia cho test đường/lớp: 5 dáng của `vang/mat/vang_mat.npz` (hệ Python → glTF), tam giác
//! da (`vang/loi/antonia_fk.npz` lọc theo mảnh da `vang/nguon/mat_vat_lieu.npz`), mốc 48 + ước lượng
//! (`vang/nguon/mat_moc.npz`) + mốc môi từ khớp rigify. Thiếu tệp → None (xuong-vang in "BỎ QUA", hỏng nếu
//! `XUONG_VANG_BAT_BUOC=1`).

#![allow(dead_code)]
use crate::chung::{self, DapAnNguon};
use xuong_kieu::kieu::{Da, Vec3};
use xuong_mat_xuong::bang_duong::moc_tu_khop;
use xuong_vang::kieu::Vang;

pub struct DuLieuThat {
    pub nguon: DapAnNguon,
    pub ten_dang: Vec<String>,
    /// dang[0] = lưới nghỉ.
    pub dang: Vec<Vec<Vec3>>,
    pub tam_da: Vec<[u32; 3]>,
    pub moc: Vec<(String, u32)>,
    /// Da thân nguồn (54 xương, có `neck`, `head`) của `antonia_fk` (`vao.da.*`, `vao.khung.ten`).
    pub da_than: Da,
    pub ten_than: Vec<String>,
    /// Mảnh lưới từng đỉnh (`ra.manh_dinh`), loại mảnh (`ra.manh.loai`: 0 da, 1 mắt, 2 răng, 3 lưỡi), tam giác toàn lưới.
    pub manh: Vec<u32>,
    pub loai_manh: Vec<i64>,
    pub tam: Vec<[u32; 3]>,
}

fn nap1(mien: &str, ca: &str) -> Option<Vang> {
    xuong_vang::nap::nap(mien, ca).expect("đọc golden")
}

pub fn nap() -> Option<DuLieuThat> {
    let (nguon, vm, vmoc, vfk, vvl) = (chung::nap()?, nap1("mat", "vang_mat")?, nap1("nguon", "mat_moc")?, nap1("loi", "antonia_fk")?, nap1("nguon", "mat_vat_lieu")?);
    let ten_dang = vm.chuoi("vao.dang.ten").unwrap();
    let nen = vm.f64("vao.nen").unwrap();
    let n = nen.len() / 3 / ten_dang.len();
    let dang: Vec<Vec<Vec3>> = (0..ten_dang.len())
        .map(|k| nen[k * n * 3..(k + 1) * n * 3].chunks_exact(3).map(|c| Vec3::new(c[0] as f32, c[2] as f32, -c[1] as f32)).collect())
        .collect();
    let (manh, loai) = (vvl.i64("ra.manh_dinh").unwrap(), vvl.i64("ra.manh.loai").unwrap());
    let la_da: Vec<bool> = manh.iter().map(|&m| loai[m as usize] == 0).collect();
    let tam: Vec<[u32; 3]> = vfk.i64("vao.tam").unwrap().chunks_exact(3).map(|c| [c[0] as u32, c[1] as u32, c[2] as u32]).collect();
    let tam_da = tam.iter().copied().filter(|t| t.iter().all(|&i| la_da[i as usize])).collect();
    let mut moc: Vec<(String, u32)> = Vec::new();
    for (kt, kc) in [("ra.ten", "ra.chi_so"), ("ra.uoc.ten", "ra.uoc.chi_so")] {
        moc.extend(vmoc.chuoi(kt).unwrap().into_iter().zip(vmoc.i64(kc).unwrap()).map(|(t, i)| (t, i as u32)));
    }
    moc.extend(moc_tu_khop(&dang[0], &nguon.khop, Some(&la_da)).expect("mốc môi"));
    let u32s = |k: &str| vfk.i64(k).unwrap().iter().map(|&x| x as u32).collect::<Vec<u32>>();
    let da_than = Da { con_tro: u32s("vao.da.con_tro"), xuong: u32s("vao.da.xuong"), trong_so: vfk.f32("vao.da.trong_so").unwrap() };
    let ten_than = vfk.chuoi("vao.khung.ten").unwrap();
    let manh_u = manh.iter().map(|&m| m as u32).collect();
    Some(DuLieuThat { nguon, ten_dang, dang, tam_da, moc, da_than, ten_than, manh: manh_u, loai_manh: loai, tam })
}
