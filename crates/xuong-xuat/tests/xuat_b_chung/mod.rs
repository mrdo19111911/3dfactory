//! Phần dùng chung của test `vat_lieu`, `luoi`, `bo_glb`, `khu_hoi` (XUAT-2.6/2.9/2.10/2.11): dựng đầu vào từ golden
//! `xuong/vang/xuat/<ca>.npz`, đường dẫn GLB đáp án, đọc GLB bằng crate `gltf`.
#![allow(dead_code)]

use std::collections::BTreeMap;
use std::path::PathBuf;
use xuong_kieu::kieu::{BoKhung, ChuyenDong, Da, Hinh, LopXuong, NhanVat, Vec3, Xuong};
use xuong_vang::kieu::Vang;
use xuong_vang::nap::{nap, thu_muc_goc};
use xuong_xuat::kieu::{CachGhiHinh, TuyChonXuat};

pub const CA: [&str; 11] = [
    "ng_g1_k4_s4",
    "ng_g3_k8_s4",
    "ng_g1_k8_s8_lat",
    "ng_g3_k12_s0",
    "ng_g1_k12_s8_2cd",
    "ng_g3_k4_s8_lat",
    "ng_g1_b300_k4",
    "ng_g3_b260_k8_s0_2cd",
    "gia",
    "nguoi_k8",
    "nguoi_phu",
];

/// Nạp golden của một ca; thiếu file là lỗi (không bỏ qua im lặng).
pub fn vang(ca: &str) -> Vang {
    nap("xuat", ca).unwrap().unwrap_or_else(|| panic!("thiếu golden xuat/{ca}"))
}

pub fn duong_glb(ca: &str) -> PathBuf {
    thu_muc_goc().join("xuat").join(format!("{ca}.glb"))
}

pub fn byte_glb(ca: &str) -> Vec<u8> {
    std::fs::read(duong_glb(ca)).unwrap_or_else(|e| panic!("không đọc được GLB đáp án {ca}: {e}"))
}

pub fn khung_tu_vang(v: &Vang) -> BoKhung {
    let (ten, cha, nghi, dai) =
        (v.chuoi("vao.khung.ten").unwrap(), v.i64("vao.khung.cha").unwrap(), v.mat4("vao.khung.nghi").unwrap(), v.f64("vao.khung.dai").unwrap());
    let xs = (0..ten.len())
        .map(|i| Xuong { ten: ten[i].clone(), cha: (cha[i] >= 0).then_some(cha[i] as usize), nghi: nghi[i], dai: dai[i] as f32, lop: LopXuong::Chinh })
        .collect();
    BoKhung::moi(xs, Vec::new()).unwrap()
}

pub fn da_tu_vang(v: &Vang) -> Da {
    let u = |k: &str| v.i64(k).unwrap().into_iter().map(|x| x as u32).collect::<Vec<u32>>();
    Da { con_tro: u("vao.da.con_tro"), xuong: u("vao.da.xuong"), trong_so: v.f32("vao.da.trong_so").unwrap() }
}

pub fn hinh_tu_vang(v: &Vang) -> Vec<Hinh> {
    let Ok(ten) = v.chuoi("vao.hinh.ten") else { return Vec::new() };
    ten.into_iter()
        .map(|t| Hinh {
            chi_so: v.i64(&format!("vao.hinh.{t}.chi_so")).unwrap().into_iter().map(|x| x as u32).collect(),
            delta: v.vec3(&format!("vao.hinh.{t}.delta")).unwrap(),
            ten: t,
        })
        .collect()
}

pub fn tam_tu_vang(v: &Vang) -> Vec<[u32; 3]> {
    v.i64("vao.tam").unwrap().chunks_exact(3).map(|c| [c[0] as u32, c[1] as u32, c[2] as u32]).collect()
}

/// NhanVat từ golden (không uv/phap/nhom: một primitive, pháp tuyến tính từ lưới như Python).
pub fn nhan_vat_tu_vang(v: &Vang) -> NhanVat {
    NhanVat {
        ten: "nhan_vat".into(),
        dinh: v.vec3("vao.dinh").unwrap(),
        tam: tam_tu_vang(v),
        khung: khung_tu_vang(v),
        da: Some(da_tu_vang(v)),
        hinh: hinh_tu_vang(v),
        ..Default::default()
    }
}

pub fn cd_tu_vang(v: &Vang, i: usize) -> ChuyenDong {
    let k = |s: &str| format!("vao.cd{i}.{s}");
    let hinh_xoay = v.hinh(&k("xoay")).unwrap();
    let hinh = v
        .chuoi(&k("hinh_ten"))
        .unwrap_or_default()
        .into_iter()
        .map(|t| {
            let g = v.f64(&k(&format!("hinh.{t}"))).unwrap().into_iter().map(|x| x as f32).collect();
            (t, g)
        })
        .collect();
    ChuyenDong {
        ten: v.chuoi(&k("ten")).unwrap()[0].clone(),
        fps: v.f64(&k("fps")).unwrap()[0] as f32,
        so_khung: hinh_xoay[0],
        so_xuong: hinh_xoay[1],
        xoay: v.quat(&k("xoay")).unwrap(),
        tinh_tien: v.vec3(&k("tinh_tien")).unwrap(),
        hinh,
        lap: v.i64(&k("lap")).unwrap()[0] != 0,
        meta: BTreeMap::new(),
    }
}

pub fn chuyen_dong_tu_vang(v: &Vang) -> Vec<ChuyenDong> {
    let so = v.i64("vao.cd.so").unwrap()[0] as usize;
    (0..so).map(|i| cd_tu_vang(v, i)).collect()
}

/// Tuỳ chọn như lúc Python sinh ca: K = `vao.tham_so.so_xuong_moi_dinh`.
pub fn tuy_chon(v: &Vang, hinh: CachGhiHinh) -> TuyChonXuat {
    TuyChonXuat { so_xuong_moi_dinh: v.i64("vao.tham_so.so_xuong_moi_dinh").unwrap()[0] as u8, hinh, ..Default::default() }
}

/// Lưới golden mọi khung của animation `i` (ca bị cắt dùng `ra.luoi_cat`): (số khung, mảng phẳng F·N đỉnh).
pub fn luoi_vang(v: &Vang, i: usize) -> (usize, Vec<Vec3>) {
    let khoa = if v.co(&format!("ra.luoi_cat.ha{i}")) { format!("ra.luoi_cat.ha{i}") } else { format!("ra.luoi.ha{i}") };
    let f = v.hinh(&khoa).unwrap()[0];
    (f, v.vec3(&khoa).unwrap())
}

/// Đọc GLB bằng crate `gltf` (buffer đã nạp).
pub fn doc_gltf(byte: &[u8]) -> (gltf::Document, Vec<gltf::buffer::Data>) {
    let (d, b, _) = gltf::import_slice(byte).expect("gltf crate đọc được GLB");
    (d, b)
}
