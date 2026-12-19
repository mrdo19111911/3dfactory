//! Ca vàng FK + LBS (LOI-2.1, LOI-2.2, LOI-3.4): dựng NhanVat + ChuyenDong TỪ `vao.*` của golden
//! `loi/gia_fk`, `loi/antonia_fk` (không dùng `gia.rs`) rồi so `ra.*`. Thiếu file → BỎ QUA (pass);
//! `XUONG_VANG_BAT_BUOC=1` → thiếu file là trượt.

mod chung;

use chung::{chuyen_dong, nap_loi, nhan_vat};
use xuong_kieu::chuyen_dong::{ChuyenDong, TuThe};
use xuong_kieu::dong_hoc::{ma_tran_da, nghi_cuc_bo, the_gioi, tu_the_khung};
use xuong_kieu::khung::BoKhung;
use xuong_kieu::lbs::lbs;
use xuong_kieu::luoi::NhanVat;
use xuong_vang::kieu::{BaoCao, Nguong, Vang};
use xuong_vang::{nguong, so};

use glam::{Mat3, Mat4, Quat, Vec3};

/// Kết quả Rust mỗi khung: [the_gioi F·B, ma_tran_da F·B].
fn tinh(nv: &NhanVat, cd: &ChuyenDong) -> [Vec<Mat4>; 2] {
    let (mut tt, mut tg, mut m) = (TuThe::default(), Vec::new(), Vec::new());
    let (mut tat_tg, mut tat_m) = (Vec::new(), Vec::new());
    for f in 0..cd.so_khung {
        tu_the_khung(nv, cd, f, &mut tt);
        the_gioi(&nv.khung, &tt, &mut tg);
        ma_tran_da(&nv.khung, &tg, &mut m);
        tat_tg.extend_from_slice(&tg);
        tat_m.extend_from_slice(&m);
    }
    [tat_tg, tat_m]
}

fn lbs_moi_khung(nv: &NhanVat, cd: &ChuyenDong, co_hinh: bool) -> Vec<Vec3> {
    let (mut tt, mut ra, mut tat) = (TuThe::default(), Vec::new(), Vec::new());
    for f in 0..cd.so_khung {
        tu_the_khung(nv, cd, f, &mut tt);
        if !co_hinh {
            tt.hinh.iter_mut().for_each(|g| *g = 0.0);
        }
        lbs(nv, &tt, &mut ra);
        tat.extend_from_slice(&ra);
    }
    tat
}

/// So ma trận tách vị trí (cột tịnh tiến, m) và góc (phần xoay → quat, rad).
fn so_ma_tran(bc: &mut BaoCao, khoa: &str, thuc: &[Mat4], vang: &[Mat4], vi_tri: f64, goc: f64) {
    let t = |m: &[Mat4]| m.iter().map(|m| m.w_axis.truncate()).collect::<Vec<_>>();
    let q = |m: &[Mat4]| m.iter().map(|m| Quat::from_mat3(&Mat3::from_mat4(*m))).collect::<Vec<_>>();
    bc.them(so::so_vec3(&format!("{khoa} (vị trí)"), &t(thuc), &t(vang), Nguong::tuyet_doi(vi_tri)));
    bc.them(so::so_quat(&format!("{khoa} (góc)"), &q(thuc), &q(vang), goc));
}

/// So nghi_cuc_bo + the_gioi + ma_tran_da; trả (nv, cd) để so tiếp LBS.
fn so_fk(v: &Vang, bc: &mut BaoCao, vi_tri: f64) -> (NhanVat, ChuyenDong) {
    let nv = nhan_vat(v);
    let cd = chuyen_dong(v, nv.khung.so_xuong());
    let n = nghi_cuc_bo(&nv.khung);
    let t: Vec<Vec3> = n.iter().map(|x| x.t).collect();
    let r: Vec<Quat> = n.iter().map(|x| x.r).collect();
    let s: Vec<Vec3> = n.iter().map(|x| x.s).collect();
    bc.them(so::so_vec3("ra.nghi_cuc_bo.t", &t, &v.vec3("ra.nghi_cuc_bo.t").unwrap(), Nguong::tuyet_doi(vi_tri)));
    bc.them(so::so_quat("ra.nghi_cuc_bo.r", &r, &v.quat("ra.nghi_cuc_bo.r").unwrap(), nguong::GOC_RAD));
    bc.them(so::so_vec3("ra.nghi_cuc_bo.s", &s, &v.vec3("ra.nghi_cuc_bo.s").unwrap(), Nguong::tuyet_doi(nguong::F32_DON)));
    let w_am = r.iter().filter(|q| q.w < 0.0).count();
    assert_eq!(w_am, 0, "nghi_cuc_bo.r phải có w ≥ 0");
    let [tg, m] = tinh(&nv, &cd);
    so_ma_tran(bc, "ra.the_gioi", &tg, &v.mat4("ra.the_gioi").unwrap(), vi_tri, nguong::GOC_RAD);
    so_ma_tran(bc, "ra.ma_tran_da", &m, &v.mat4("ra.ma_tran_da").unwrap(), vi_tri, nguong::GOC_RAD);
    (nv, cd)
}

#[test]
fn gia_fk() {
    let Some(v) = nap_loi("gia_fk") else { return };
    let mut bc = BaoCao::moi("loi/gia_fk");
    let (nv, cd) = so_fk(&v, &mut bc, 1e-5);
    let n = Nguong::tuyet_doi(1e-5);
    bc.them(so::so_vec3("ra.dinh", &lbs_moi_khung(&nv, &cd, true), &v.vec3("ra.dinh").unwrap(), n));
    let vang0 = v.vec3("ra.dinh_khong_hinh").unwrap();
    bc.them(so::so_vec3("ra.dinh_khong_hinh", &lbs_moi_khung(&nv, &cd, false), &vang0, n));
    bc.kiem();
}

#[test]
fn antonia_fk() {
    let Some(v) = nap_loi("antonia_fk") else { return };
    let mut bc = BaoCao::moi("loi/antonia_fk");
    let (nv, cd) = so_fk(&v, &mut bc, nguong::VI_TRI_M);
    let n = Nguong::co_rms(2e-5, 5e-6);
    bc.them(so::so_vec3("ra.dinh", &lbs_moi_khung(&nv, &cd, true), &v.vec3("ra.dinh").unwrap(), n));
    bc.kiem();
}

#[test]
#[ignore]
fn do_lbs_antonia() {
    let Some(v) = nap_loi("antonia_fk") else { return };
    let nv = nhan_vat(&v);
    let cd = chuyen_dong(&v, nv.khung.so_xuong());
    let (mut tt, mut ra) = (TuThe::default(), Vec::new());
    tu_the_khung(&nv, &cd, 1, &mut tt);
    lbs(&nv, &tt, &mut ra); // làm nóng bộ nhớ tạm
    let lan = 50;
    let bd = std::time::Instant::now();
    for _ in 0..lan {
        lbs(&nv, std::hint::black_box(&tt), &mut ra);
        std::hint::black_box(&ra);
    }
    let ms = bd.elapsed().as_secs_f64() * 1e3 / lan as f64;
    println!("ĐO lbs Antonia ({} đỉnh, {} xương): {ms:.3} ms/lần (ngưỡng ≤ 15 ms)", nv.dinh.len(), nv.khung.so_xuong());
    assert!(ms <= 15.0, "lbs Antonia {ms:.3} ms > 15 ms");
}

/// (c) `nhan_vat_gia()` / `chuyen_dong_gia()` của Rust trùng `vao.*` của `gia_fk` ≤ 1e-6 (LOI-2.4).
#[test]
fn gia_rust_trung_vao_gia_fk() {
    use xuong_kieu::gia::{chuyen_dong_gia, nhan_vat_gia};
    let Some(v) = nap_loi("gia_fk") else { return };
    let (nv, vang) = (nhan_vat_gia(12, 25), nhan_vat(&v));
    let cd = chuyen_dong_gia(&nv, 16);
    let n = Nguong::tuyet_doi(nguong::F32_DON);
    let i64s = |x: &[u32]| x.iter().map(|&a| a as i64).collect::<Vec<_>>();
    let mut bc = BaoCao::moi("loi/gia_fk (gia.rs)");
    bc.them(so::so_vec3("vao.dinh", &nv.dinh, &vang.dinh, n));
    let tam = |t: &[[u32; 3]]| i64s(&t.concat());
    bc.them(so::so_nguyen("vao.tam", &tam(&nv.tam), &tam(&vang.tam)));
    let (k, kv) = (&nv.khung, &vang.khung);
    let ten = |k: &BoKhung| k.xuong.iter().map(|x| x.ten.clone()).collect::<Vec<_>>();
    bc.them(so::so_chuoi("vao.khung.ten", &ten(k), &ten(kv)));
    let cha = |k: &BoKhung| k.xuong.iter().map(|x| x.cha.map_or(-1, |c| c as i64)).collect::<Vec<_>>();
    bc.them(so::so_nguyen("vao.khung.cha", &cha(k), &cha(kv)));
    let nghi = |k: &BoKhung| k.xuong.iter().map(|x| x.nghi).collect::<Vec<_>>();
    bc.them(so::so_mat4("vao.khung.nghi", &nghi(k), &nghi(kv), n));
    let dai = |k: &BoKhung| k.xuong.iter().map(|x| x.dai).collect::<Vec<_>>();
    bc.them(so::so_f32("vao.khung.dai", &dai(k), &dai(kv), n));
    let vrm = |k: &BoKhung| k.ten_vrm.iter().map(|(t, i)| format!("{}={i}", t.ten())).collect::<Vec<_>>();
    bc.them(so::so_chuoi("vao.khung.vrm", &vrm(k), &vrm(kv)));
    let (d, dv) = (nv.da.as_ref().unwrap(), vang.da.as_ref().unwrap());
    bc.them(so::so_nguyen("vao.da.con_tro", &i64s(&d.con_tro), &i64s(&dv.con_tro)));
    bc.them(so::so_nguyen("vao.da.xuong", &i64s(&d.xuong), &i64s(&dv.xuong)));
    bc.them(so::so_f32("vao.da.trong_so", &d.trong_so, &dv.trong_so, n));
    let (h, hv) = (&nv.hinh[0], &vang.hinh[0]);
    bc.them(so::so_chuoi("vao.hinh (tên)", &[&h.ten], &[&hv.ten]));
    bc.them(so::so_nguyen("vao.hinh.phinh.chi_so", &i64s(&h.chi_so), &i64s(&hv.chi_so)));
    bc.them(so::so_vec3("vao.hinh.phinh.delta", &h.delta, &hv.delta, n));
    let cdv = chuyen_dong(&v, 4);
    bc.them(so::so_quat("vao.cd.xoay", &cd.xoay, &cdv.xoay, nguong::F32_DON));
    bc.them(so::so_vec3("vao.cd.tinh_tien", &cd.tinh_tien, &cdv.tinh_tien, n));
    bc.them(so::so_f32("vao.cd.fps", &[cd.fps], &[cdv.fps], n));
    bc.them(so::so_f32("vao.cd.hinh.phinh", &cd.hinh[0].1, &cdv.hinh[0].1, n));
    bc.kiem();
}
