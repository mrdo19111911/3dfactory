//! Golden NGUON-5.1: `vang/nguon/bx_nhan_vat.npz`, `bx_chuyen_dong.npz` (hệ Python, do `bo_xuong.kieu.luu_*`)
//! → `doi_truc` → so `bx_ky_vong.npz` (`ra.nv.*`, `ra.cd.*`, `ra.fk.*`, hệ glTF). Thiếu file → BỎ QUA
//! (trừ khi `XUONG_VANG_BAT_BUOC=1`). Dựng NhanVat/ChuyenDong bằng tay ở đây (doc_bo_xuong chưa có).

use super::super::*;
use std::path::PathBuf;
use xuong_kieu::kieu::{lbs, the_gioi_chuyen_dong, tu_the_khung, Da, Hinh, LopXuong, TuThe, Xuong};
use xuong_npz::npz::Npz;

fn mo(ten: &str) -> Option<Npz> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../vang/nguon").join(ten);
    match Npz::mo(&p) {
        Ok(z) => Some(z),
        Err(e) if std::env::var("XUONG_VANG_BAT_BUOC").as_deref() != Ok("1") => {
            eprintln!("BỎ QUA golden {}: {e}", p.display());
            None
        }
        Err(e) => panic!("thiếu golden bắt buộc {}: {e}", p.display()),
    }
}

fn f(z: &mut Npz, k: &str) -> Vec<f64> {
    z.doc(k).and_then(|m| m.f64()).unwrap_or_else(|e| panic!("{k}: {e}"))
}

fn mat4(v: &[f64]) -> Vec<DMat4> {
    v.chunks(16).map(|c| DMat4::from_cols_slice(c).transpose()).collect()
}

fn v3(v: &[f64]) -> Vec<Vec3> {
    v.chunks(3).map(|c| DVec3::from_slice(c).as_vec3()).collect()
}

/// Lệch tuyệt đối lớn nhất; hai mảng phải cùng độ dài (zip một mình sẽ bỏ qua phần thừa).
fn lech(a: impl Iterator<Item = f64>, b: &[f64]) -> f64 {
    let a: Vec<f64> = a.collect();
    assert_eq!(a.len(), b.len(), "lech: độ dài khác nhau");
    a.iter().zip(b).map(|(x, y)| (x - y).abs()).fold(0.0, f64::max)
}

/// NhanVat hệ Python từ bx_nhan_vat.npz.
fn nhan_vat_py(z: &mut Npz) -> NhanVat {
    let j: serde_json::Value = serde_json::from_str(&z.doc("json").unwrap().mot_chuoi().unwrap()).unwrap();
    let ten: Vec<String> = j["ten"].as_array().unwrap().iter().map(|t| t.as_str().unwrap().to_string()).collect();
    let (cha, dai, nghi) = (f(z, "cha"), f(z, "dai"), mat4(&f(z, "nghi")));
    let xuong = (0..ten.len())
        .map(|b| Xuong {
            ten: ten[b].clone(),
            cha: (cha[b] >= 0.0).then_some(cha[b] as usize),
            nghi: nghi[b].as_mat4(),
            dai: dai[b] as f32,
            lop: LopXuong::Chinh,
        })
        .collect();
    let cs: Vec<u32> = f(z, "da_chi_so").iter().map(|&x| x as u32).collect();
    let ts: Vec<f32> = f(z, "da_trong_so").iter().map(|&x| x as f32).collect();
    let hinh = Hinh {
        ten: "phinh".into(),
        chi_so: f(z, "hinh_0_chi_so").iter().map(|&x| x as u32).collect(),
        delta: v3(&f(z, "hinh_0_delta")),
    };
    NhanVat {
        ten: "gia".into(),
        dinh: v3(&f(z, "dinh")),
        tam: f(z, "tam").chunks(3).map(|c| [c[0] as u32, c[1] as u32, c[2] as u32]).collect(),
        khung: BoKhung::moi(xuong, Vec::new()).unwrap(),
        da: Some(Da::tu_bang_k(&cs, &ts, 4).unwrap()),
        hinh: vec![hinh],
        ..Default::default()
    }
}

/// ChuyenDong hệ Python từ bx_chuyen_dong.npz.
fn chuyen_dong_py(z: &mut Npz, b: usize) -> ChuyenDong {
    let xoay: Vec<Quat> = f(z, "xoay").chunks(4).map(|c| Quat::from_xyzw(c[0] as f32, c[1] as f32, c[2] as f32, c[3] as f32)).collect();
    let so_khung = xoay.len() / b;
    ChuyenDong {
        ten: "gia".into(),
        fps: 30.0,
        so_khung,
        so_xuong: b,
        xoay,
        tinh_tien: v3(&f(z, "tinh_tien")),
        hinh: vec![("phinh".into(), f(z, "hinh_0").iter().map(|&x| x as f32).collect())],
        lap: true,
        ..Default::default()
    }
}

#[test]
fn vang_bx_ky_vong() {
    let (Some(mut zn), Some(mut zc), Some(mut kv)) =
        (mo("bx_nhan_vat.npz"), mo("bx_chuyen_dong.npz"), mo("bx_ky_vong.npz"))
    else {
        return;
    };
    let nv_py = nhan_vat_py(&mut zn);
    let cd_py = chuyen_dong_py(&mut zc, nv_py.khung.so_xuong());
    let (nv, cd) = (nhan_vat(&nv_py), chuyen_dong(&cd_py, &nv_py.khung));
    let dinh = lech(nv.dinh.iter().flat_map(|p| p.to_array()).map(f64::from), &f(&mut kv, "ra.nv.dinh"));
    let nghi_kv = mat4(&f(&mut kv, "ra.nv.khung.nghi"));
    assert_eq!(nv.khung.xuong.len(), nghi_kv.len(), "số ma trận nghỉ khác golden");
    let nghi = nv.khung.xuong.iter().zip(&nghi_kv).map(|(x, m)| (x.nghi.as_dmat4() - *m).abs().to_cols_array().into_iter().fold(0.0, f64::max)).fold(0.0, f64::max);
    let delta = lech(nv.hinh[0].delta.iter().flat_map(|p| p.to_array()).map(f64::from), &f(&mut kv, "ra.nv.hinh.phinh.delta"));
    let tt = lech(cd.tinh_tien.iter().flat_map(|p| p.to_array()).map(f64::from), &f(&mut kv, "ra.cd.tinh_tien"));
    let xoay = lech(cd.xoay.iter().flat_map(|q| q.to_array()).map(f64::from), &f(&mut kv, "ra.cd.xoay"));
    let mut w = Vec::new();
    the_gioi_chuyen_dong(&nv.khung, &cd, &mut w);
    let fk = lech(w.iter().flat_map(|m| m.transpose().to_cols_array()).map(f64::from), &f(&mut kv, "ra.fk.the_gioi"));
    let (mut t, mut d, mut ds) = (TuThe::default(), Vec::new(), Vec::new());
    for k in 0..cd.so_khung {
        tu_the_khung(&nv, &cd, k, &mut t);
        lbs(&nv, &t, &mut d);
        ds.extend(d.iter().flat_map(|p| p.to_array()).map(f64::from));
    }
    let lbs_lech = lech(ds.into_iter(), &f(&mut kv, "ra.fk.dinh"));
    eprintln!("bx: dinh {dinh:.2e} nghi {nghi:.2e} delta {delta:.2e} tinh_tien {tt:.2e} xoay {xoay:.2e} fk {fk:.2e} lbs {lbs_lech:.2e}");
    assert!(dinh <= 1e-6 && nghi <= 1e-6 && tt <= 1e-6 && xoay <= 1e-6, "đổi trục lệch golden");
    assert_eq!(delta, 0.0, "delta nút gạt phải đúng từng bit");
    assert!(fk <= 1e-5 && lbs_lech <= 1e-5, "FK/LBS sau đổi trục lệch golden");
}
