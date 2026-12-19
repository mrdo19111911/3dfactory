//! Dùng chung cho test XUAT-3.7/3.8: số đo lưới (nghỉ T, mọi khung hoạt ảnh) và nạp NGƯỜI THẬT từ golden
//! `xuong/vang/xuat/<ca>.npz` (cách dựng như `xuong-xuat/tests/xuat_b_chung`). Golden thiếu → panic (không bỏ
//! qua im lặng); với `XUONG_VANG_BAT_BUOC=1` thì `nap` tự báo lỗi.
#![allow(dead_code)]

use glam::{DVec3, Vec3};
use std::collections::BTreeMap;
use xuong_kieu::dong_hoc::{nghi_cuc_bo, tu_the_khung};
use xuong_kieu::kieu::{lbs, BoKhung, ChuyenDong, Da, LopXuong, NhanVat, TenVrm, TuThe, Xuong};
use xuong_vang::kieu::Vang;
use xuong_vang::nap::nap;

pub fn lech_max(a: &[Vec3], b: &[Vec3]) -> f32 {
    assert_eq!(a.len(), b.len(), "số đỉnh khác nhau");
    a.iter().zip(b).map(|(x, y)| x.distance(*y)).fold(0.0, f32::max)
}

/// Lưới của `nv` ở khung `f` của `cd` (LBS của lõi, gồm nút gạt).
pub fn luoi_khung(nv: &NhanVat, cd: &ChuyenDong, f: usize) -> Vec<Vec3> {
    let (mut tt, mut ra) = (TuThe::default(), Vec::new());
    tu_the_khung(nv, cd, f, &mut tt);
    lbs(nv, &tt, &mut ra);
    ra
}

/// Lệch lớn nhất (mm) giữa lưới (cũ, chuyển động cũ) và lưới (mới, chuyển động mới) qua MỌI khung mọi chuyển động.
pub fn lech_hoat_anh_mm(cu: &NhanVat, cd_cu: &[ChuyenDong], moi: &NhanVat, cd_moi: &[ChuyenDong]) -> f32 {
    let mut lon = 0f32;
    for (a, b) in cd_cu.iter().zip(cd_moi) {
        for f in 0..a.so_khung {
            lon = lon.max(lech_max(&luoi_khung(cu, a, f), &luoi_khung(moi, b, f)));
        }
    }
    lon * 1e3
}

/// Lệch (mm): lưới hiển thị của `moi` ở nghỉ (nút gạt = `hinh`) so với LBS của lưới CŨ đặt ở tư thế nghỉ mới.
pub fn lech_luoi_nghi_mm(cu: &NhanVat, moi: &NhanVat, hinh: f32) -> f32 {
    let tt = TuThe { cuc_bo: nghi_cuc_bo(&moi.khung), hinh: vec![hinh; moi.hinh.len()] };
    let (mut a, mut b) = (Vec::new(), Vec::new());
    lbs(cu, &tt, &mut a);
    lbs(moi, &tt, &mut b);
    lech_max(&a, &b) * 1e3
}

/// Góc (độ) giữa hướng đầu `a` → đầu `b` và `truc`.
pub fn goc_doan(k: &BoKhung, a: TenVrm, b: TenVrm, truc: DVec3) -> f64 {
    let (i, j) = (k.vrm_xuong(a).unwrap(), k.vrm_xuong(b).unwrap());
    let d = (k.dau(j).as_dvec3() - k.dau(i).as_dvec3()).normalize();
    d.dot(truc).clamp(-1.0, 1.0).acos().to_degrees()
}

/// Góc lớn nhất (độ) của các đoạn chân upperLeg→lowerLeg→foot (hai bên) so với −Y.
pub fn goc_chan_do(k: &BoKhung) -> f64 {
    use TenVrm::*;
    [(LeftUpperLeg, LeftLowerLeg), (LeftLowerLeg, LeftFoot), (RightUpperLeg, RightLowerLeg), (RightLowerLeg, RightFoot)]
        .into_iter()
        .map(|(a, b)| goc_doan(k, a, b, DVec3::NEG_Y))
        .fold(0.0, f64::max)
}

/// Hai ca người thật trong golden XUAT.
pub const NGUOI: [&str; 2] = ["nguoi_k8", "nguoi_phu"];

pub fn vang(ca: &str) -> Vang {
    nap("xuat", ca).unwrap().unwrap_or_else(|| panic!("thiếu golden xuat/{ca} (người thật bắt buộc cho XUAT-3.7/3.8)"))
}

/// Khung từ golden + tên VRM: "goc" = hips, còn lại qua bảng tên `xuong_dong_nhap::ten_xuong::anh_xa_ten`.
fn khung(v: &Vang) -> BoKhung {
    let (ten, cha, nghi, dai) =
        (v.chuoi("vao.khung.ten").unwrap(), v.i64("vao.khung.cha").unwrap(), v.mat4("vao.khung.nghi").unwrap(), v.f64("vao.khung.dai").unwrap());
    let xs = (0..ten.len())
        .map(|i| Xuong { ten: ten[i].clone(), cha: (cha[i] >= 0).then_some(cha[i] as usize), nghi: nghi[i], dai: dai[i] as f32, lop: LopXuong::Chinh })
        .collect();
    let mut ds = ten.clone();
    if let Some(p) = ds.iter().position(|t| t == "goc") {
        ds[p] = "hips".into();
    }
    let (map, _) = xuong_dong_nhap::ten_xuong::anh_xa_ten(&ds);
    let mut tv: Vec<(TenVrm, usize)> = map.into_iter().collect();
    tv.sort_by_key(|(t, _)| t.chi_so());
    BoKhung::moi(xs, tv).unwrap()
}

pub mod ghi_phu;

/// Người thật (đỉnh, tam giác, da, nút gạt của golden). `nguoi_phu` mang thêm ghi luật xương phụ (`ghi_phu`) như
/// nhân vật app dựng qua `xuong_phu` — golden npz không có ghi này.
pub fn nguoi(v: &Vang, ten: &str) -> NhanVat {
    let mut nv = nguoi_tho(v, ten);
    if ten == "nguoi_phu" {
        nv.ghi_chu.insert(xuong_phu::kieu::KHOA_GHI_CHU.into(), ghi_phu::ghi_nguoi_phu().to_string());
    }
    nv
}

/// Người thật đúng như golden (không ghi luật xương phụ).
pub fn nguoi_tho(v: &Vang, ten: &str) -> NhanVat {
    let u = |k: &str| v.i64(k).unwrap().into_iter().map(|x| x as u32).collect::<Vec<u32>>();
    let da = Da { con_tro: u("vao.da.con_tro"), xuong: u("vao.da.xuong"), trong_so: v.f32("vao.da.trong_so").unwrap() };
    let tam = v.i64("vao.tam").unwrap().chunks_exact(3).map(|c| [c[0] as u32, c[1] as u32, c[2] as u32]).collect();
    let hinh = match v.chuoi("vao.hinh.ten") {
        Ok(ds) => ds
            .into_iter()
            .map(|t| xuong_kieu::kieu::Hinh {
                chi_so: v.i64(&format!("vao.hinh.{t}.chi_so")).unwrap().into_iter().map(|x| x as u32).collect(),
                delta: v.vec3(&format!("vao.hinh.{t}.delta")).unwrap(),
                ten: t,
            })
            .collect(),
        Err(_) => Vec::new(),
    };
    NhanVat { ten: ten.into(), dinh: v.vec3("vao.dinh").unwrap(), tam, khung: khung(v), da: Some(da), hinh, ..Default::default() }
}

/// Mọi chuyển động của golden.
pub fn chuyen_dong(v: &Vang) -> Vec<ChuyenDong> {
    let so = v.i64("vao.cd.so").unwrap()[0] as usize;
    (0..so)
        .map(|i| {
            let k = |s: &str| format!("vao.cd{i}.{s}");
            let hx = v.hinh(&k("xoay")).unwrap();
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
                so_khung: hx[0],
                so_xuong: hx[1],
                xoay: v.quat(&k("xoay")).unwrap(),
                tinh_tien: v.vec3(&k("tinh_tien")).unwrap(),
                hinh,
                lap: v.i64(&k("lap")).unwrap()[0] != 0,
                meta: BTreeMap::new(),
            }
        })
        .collect()
}

/// K (số xương mỗi đỉnh) như lúc Python sinh ca.
pub fn so_xuong_moi_dinh(v: &Vang) -> u8 {
    v.i64("vao.tham_so.so_xuong_moi_dinh").unwrap()[0] as u8
}
