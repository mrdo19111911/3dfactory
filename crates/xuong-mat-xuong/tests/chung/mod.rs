//! Nạp đáp án NGUỒN cho test MAT-4.1: `vang/nguon/mat_khop.npz`, `mat_nhom.npz` (đã ở hệ glTF) và lưới nghỉ
//! `vao.nen[0]` (dáng gốc) của `vang/mat/vang_mat.npz` (hệ Python → đổi trục (x, y, z) → (x, z, −y)).

use xuong_kieu::kieu::{DVec3, KhopDinh, Vec3};
use xuong_mat::kieu::{KhopRigify, NhomTrongSo};
use xuong_vang::kieu::Vang;

pub struct DapAnNguon {
    pub khop: KhopRigify,
    pub nhom: NhomTrongSo,
    /// `ra.vi_tri` (glTF, f64), cùng thứ tự `ra.ten` (= `khop.ten`).
    pub vi_tri: Vec<DVec3>,
    /// `ra.ds_xuong.*`.
    pub ds_ten: Vec<String>,
    pub ds_khop_dau: Vec<i64>,
    pub ds_khop_duoi: Vec<i64>,
    pub ds_dau_suy: Vec<i64>,
    /// Lưới nghỉ glTF: f64 và f32.
    pub nen64: Vec<DVec3>,
    pub nen: Vec<Vec3>,
}

fn nap1(mien: &str, ca: &str) -> Option<Vang> {
    xuong_vang::nap::nap(mien, ca).expect("đọc golden")
}

fn diem(v: &[f64]) -> Vec<DVec3> {
    v.chunks_exact(3).map(|c| DVec3::new(c[0], c[1], c[2])).collect()
}

fn csr(v: &Vang, k: &str) -> Vec<usize> {
    v.i64(k).unwrap().iter().map(|&x| x as usize).collect()
}

fn nap_khop(v: &Vang) -> KhopRigify {
    let (ten, ct) = (v.chuoi("ra.ten").unwrap(), csr(v, "ra.con_tro"));
    let (cs, w, lech) = (v.i64("ra.chi_so").unwrap(), v.f32("ra.trong_so").unwrap(), diem(&v.f64("ra.lech").unwrap()));
    let mut k = KhopRigify::default();
    for (i, t) in ten.iter().enumerate() {
        let r = ct[i]..ct[i + 1];
        let chi_so = cs[r.clone()].iter().map(|&x| x as u32).collect();
        k.them(t, KhopDinh { chi_so, trong_so: w[r].to_vec(), lech: lech[i].as_vec3() });
    }
    k
}

fn nap_nhom(v: &Vang) -> NhomTrongSo {
    let (ten, ct) = (v.chuoi("ra.ten").unwrap(), csr(v, "ra.con_tro"));
    let (cs, w) = (v.i64("ra.chi_so").unwrap(), v.f32("ra.trong_so").unwrap());
    let cs: Vec<u32> = cs.iter().map(|&x| x as u32).collect();
    let mut g = NhomTrongSo::rong();
    for (i, t) in ten.iter().enumerate() {
        g.them(t, &cs[ct[i]..ct[i + 1]], &w[ct[i]..ct[i + 1]]);
    }
    g
}

/// Nạp đủ ba tệp; thiếu tệp nào → None (xuong-vang đã in "BỎ QUA").
pub fn nap() -> Option<DapAnNguon> {
    let (vk, vn, vm) = (nap1("nguon", "mat_khop")?, nap1("nguon", "mat_nhom")?, nap1("mat", "vang_mat")?);
    assert_eq!(vk.truc(), "gltf");
    assert_eq!(vm.truc(), "py");
    let so_dang = vm.chuoi("vao.dang.ten").unwrap().len();
    let nen_py = vm.f64("vao.nen").unwrap();
    let n = nen_py.len() / 3 / so_dang;
    let nen64: Vec<DVec3> = nen_py[..n * 3].chunks_exact(3).map(|c| DVec3::new(c[0], c[2], -c[1])).collect();
    Some(DapAnNguon {
        khop: nap_khop(&vk),
        nhom: nap_nhom(&vn),
        vi_tri: diem(&vk.f64("ra.vi_tri").unwrap()),
        ds_ten: vk.chuoi("ra.ds_xuong.ten").unwrap(),
        ds_khop_dau: vk.i64("ra.ds_xuong.khop_dau").unwrap(),
        ds_khop_duoi: vk.i64("ra.ds_xuong.khop_duoi").unwrap(),
        ds_dau_suy: vk.i64("ra.ds_xuong.dau_suy").unwrap(),
        nen: nen64.iter().map(|p| p.as_vec3()).collect(),
        nen64,
    })
}
