//! Nạp Antonia (dáng gốc) cho test vùng môi: lưới nghỉ `vao.nen[0]` của `vang/mat/vang_mat.npz` (hệ Python →
//! glTF (x, z, −y)), tam giác da (`vang/loi/antonia_fk.npz` lọc theo mảnh da của `vang/nguon/mat_vat_lieu.npz`),
//! khớp + nhóm mặt (`vang/nguon/mat_khop.npz`, `mat_nhom.npz`, đã ở glTF). Thiếu tệp → None (xuong-vang in
//! "BỎ QUA"; hỏng nếu `XUONG_VANG_BAT_BUOC=1`).
//!
//! GỠ CẶP MÔI CÀI SẴN (quyết định người dùng 2026-12-11): đây là điểm nạp lưới nghỉ DÙNG CHUNG của mọi test miền
//! mặt (vùng, khớp, nướng, sống, nếp — nạp qua `#[path]`), nên lưới nghỉ `nv.dinh` trả ra là lưới ĐÃ GỠ
//! (`xuong_mat_vung::go_cai_moi`, vật cản kiểm = răng + lưỡi). Lưới gốc giữ ở `nen_tho` (so golden Python tính trên
//! lưới gốc). `XUONG_KHONG_GO_CAI=1` → không gỡ (chẩn đoán "trước").

#![allow(dead_code)]
use xuong_kieu::kieu::{KhopDinh, NhanVat, Vec3};
use xuong_mat::kieu::{KhopRigify, NhomTrongSo};
use xuong_mat_vung::go_cai::GoCai;
use xuong_mat_vung::dung_mat::chuan_bi_luoi;
use xuong_vang::kieu::Vang;

pub struct DuLieuMoi {
    pub nv: NhanVat,
    pub khop: KhopRigify,
    pub nhom: NhomTrongSo,
    /// Lưới nghỉ GỐC (chưa gỡ cài).
    pub nen_tho: Vec<Vec3>,
    /// Kết quả gỡ cài (delta = `nv.dinh` − `nen_tho`).
    pub go: GoCai,
}

fn nap1(mien: &str, ca: &str) -> Option<Vang> {
    xuong_vang::nap::nap(mien, ca).expect("đọc golden")
}

fn csr(v: &Vang, k: &str) -> Vec<usize> {
    v.i64(k).unwrap().iter().map(|&x| x as usize).collect()
}

/// Có gỡ cài không (mặc định có).
pub fn co_go_cai() -> bool {
    std::env::var("XUONG_KHONG_GO_CAI").map_or(true, |v| v != "1")
}

/// Nạp lưới GỐC (chưa gỡ cài).
pub fn nap_tho() -> Option<DuLieuMoi> {
    let (vm, vfk, vvl, vk, vn) = (nap1("mat", "vang_mat")?, nap1("loi", "antonia_fk")?, nap1("nguon", "mat_vat_lieu")?, nap1("nguon", "mat_khop")?, nap1("nguon", "mat_nhom")?);
    assert_eq!(vm.truc(), "py");
    assert_eq!(vk.truc(), "gltf");
    let so_dang = vm.chuoi("vao.dang.ten").unwrap().len();
    let nen = vm.f64("vao.nen").unwrap();
    let n = nen.len() / 3 / so_dang;
    let dinh: Vec<Vec3> = nen[..n * 3].chunks_exact(3).map(|c| Vec3::new(c[0] as f32, c[2] as f32, -c[1] as f32)).collect();
    let (manh, loai) = (vvl.i64("ra.manh_dinh").unwrap(), vvl.i64("ra.manh.loai").unwrap());
    let la_da: Vec<bool> = manh.iter().map(|&m| loai[m as usize] == 0).collect();
    let tam: Vec<[u32; 3]> = vfk
        .i64("vao.tam")
        .unwrap()
        .chunks_exact(3)
        .map(|c| [c[0] as u32, c[1] as u32, c[2] as u32])
        .filter(|t| t.iter().all(|&i| la_da[i as usize]))
        .collect();
    let mut khop = KhopRigify::default();
    let (ten, ct) = (vk.chuoi("ra.ten").unwrap(), csr(&vk, "ra.con_tro"));
    let (cs, w, lech) = (vk.i64("ra.chi_so").unwrap(), vk.f32("ra.trong_so").unwrap(), vk.f64("ra.lech").unwrap());
    for (i, t) in ten.iter().enumerate() {
        let r = ct[i]..ct[i + 1];
        let lech = Vec3::new(lech[3 * i] as f32, lech[3 * i + 1] as f32, lech[3 * i + 2] as f32);
        khop.them(t, KhopDinh { chi_so: cs[r.clone()].iter().map(|&x| x as u32).collect(), trong_so: w[r].to_vec(), lech });
    }
    let mut nhom = NhomTrongSo::rong();
    let (ten, ct) = (vn.chuoi("ra.ten").unwrap(), csr(&vn, "ra.con_tro"));
    let (cs, w) = (vn.i64("ra.chi_so").unwrap(), vn.f32("ra.trong_so").unwrap());
    let cs: Vec<u32> = cs.iter().map(|&x| x as u32).collect();
    for (i, t) in ten.iter().enumerate() {
        nhom.them(t, &cs[ct[i]..ct[i + 1]], &w[ct[i]..ct[i + 1]]);
    }
    let nen_tho = dinh.clone();
    let nv = NhanVat { ten: "antonia".into(), dinh, tam, ..Default::default() };
    Some(DuLieuMoi { nv, khop, nhom, nen_tho, go: GoCai::default() })
}

/// (tam giác răng trên + dưới, tam giác lưỡi) theo mảnh `rang_tren`, `rang_duoi`, `luoi` của `mat_vat_lieu` (cùng
/// cách `nap_ham`).
pub fn rang_va_luoi() -> Option<(Vec<[u32; 3]>, Vec<[u32; 3]>)> {
    let (vfk, vvl) = (nap1("loi", "antonia_fk")?, nap1("nguon", "mat_vat_lieu")?);
    let ten = vvl.chuoi("ra.manh.ten").unwrap();
    let manh = vvl.i64("ra.manh_dinh").unwrap();
    let o = |t: &str| ten.iter().position(|x| x == t).expect("mảnh") as i64;
    let (mt, md, ml) = (o("rang_tren"), o("rang_duoi"), o("luoi"));
    let tat: Vec<[u32; 3]> = vfk.i64("vao.tam").unwrap().chunks_exact(3).map(|c| [c[0] as u32, c[1] as u32, c[2] as u32]).collect();
    let cua = |t: &[u32; 3], m: &[i64]| t.iter().all(|&i| m.contains(&manh[i as usize]));
    Some((tat.iter().filter(|t| cua(t, &[mt, md])).copied().collect(), tat.iter().filter(|t| cua(t, &[ml])).copied().collect()))
}

/// Tam giác răng + lưỡi — vật cản kiểm của bước gỡ cài.
pub fn tam_rang_luoi() -> Option<Vec<[u32; 3]>> {
    let (mut r, l) = rang_va_luoi()?;
    r.extend(l);
    Some(r)
}

/// Nạp lưới nghỉ ĐÃ GỠ CÀI (mặc định; xem đầu tệp).
pub fn nap() -> Option<DuLieuMoi> {
    let mut du = nap_tho()?;
    if co_go_cai() {
        // Cùng đường dựng mặt của thư viện (`dung_mat::chuan_bi_luoi`): gỡ đúng một lần.
        let ln = chuan_bi_luoi(&du.nv, &du.khop, &tam_rang_luoi()?).expect("gỡ cặp môi cài sẵn");
        du.nv = ln.nv;
        du.go = ln.go;
    }
    Some(du)
}
