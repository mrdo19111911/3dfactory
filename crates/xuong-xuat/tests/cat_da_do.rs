//! XUAT-2.4 (đo, không phải tiêu chuẩn pass): sai số khi đường VRM cắt da mặc định k = 6 về 4 hoặc 5 xương/đỉnh.
//! Nhân vật: Antonia golden `xuong/vang/da/lbs_antonia` + xương phụ MẶC ĐỊNH #14 (`them_mac_dinh`, 206 xương);
//! tư thế: 17 tư thế chuẩn của miền DA (`bo_17`, xương phụ tính bằng `chuoi::mac_dinh`). Lệch = max ‖LBS(da cắt) −
//! LBS(da so)‖ trên mọi đỉnh × tư thế, LBS f64 trên ma trận da f32. Chỉ đọc golden.
//! Chạy: `cargo test --release -p xuong-xuat --test cat_da_do -- --ignored --nocapture`.

use glam::{DMat4, DVec3, Mat4, Vec3};
use xuong_kieu::kieu::{BoKhung, Da, LopXuong, NhanVat, TenVrm, Xuong};
use xuong_xuat::cat_da::dong_goi_luat;

fn antonia() -> NhanVat {
    let g = xuong_vang::nap::nap("da", "lbs_antonia").unwrap().expect("thiếu xuong/vang/da/lbs_antonia");
    let u = |k: &str| g.i64(k).unwrap().into_iter().map(|x| x as u32).collect::<Vec<u32>>();
    let (t, cha, nghi, dai) = (g.chuoi("vao.khung.ten").unwrap(), g.i64("vao.khung.cha").unwrap(), g.mat4("vao.khung.nghi").unwrap(), g.f64("vao.khung.dai").unwrap());
    let xuong = (0..t.len())
        .map(|i| Xuong { ten: t[i].clone(), cha: (cha[i] >= 0).then(|| cha[i] as usize), nghi: nghi[i], dai: dai[i] as f32, lop: LopXuong::Chinh })
        .collect();
    let (vt, vx) = (g.chuoi("vao.khung.vrm_ten").unwrap(), g.i64("vao.khung.vrm_xuong").unwrap());
    let vrm = vt.iter().zip(&vx).map(|(t, &i)| (TenVrm::tu_ten(t).expect("tên VRM"), i as usize)).collect();
    NhanVat {
        ten: "antonia".into(),
        dinh: g.vec3("vao.dinh").unwrap(),
        tam: u("vao.tam").chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect(),
        khung: BoKhung::moi(xuong, vrm).expect("khung"),
        da: Some(Da { con_tro: u("vao.da.con_tro"), xuong: u("vao.da.xuong"), trong_so: g.f32("vao.da.trong_so").unwrap() }),
        ..Default::default()
    }
}

/// LBS f64 của mọi đỉnh.
fn lbs(da: &Da, m: &[DMat4], dinh: &[Vec3], ra: &mut Vec<DVec3>) {
    ra.clear();
    for (i, p) in dinh.iter().enumerate() {
        let (xs, ws) = da.hang(i);
        let p = p.as_dvec3();
        ra.push(xs.iter().zip(ws).fold(DVec3::ZERO, |s, (&b, &w)| s + m[b as usize].transform_point3(p) * w as f64));
    }
}

/// Da từ bảng K đã đóng gói (bỏ ô 0) — để đo đúng cái GLB/VRM sẽ chứa.
fn da_tu_bang(khop: &[u16], w: &[f32], k: usize) -> Da {
    let mut d = Da { con_tro: vec![0], ..Default::default() };
    for (x, w) in khop.chunks_exact(k).zip(w.chunks_exact(k)) {
        for (&b, &v) in x.iter().zip(w).filter(|(_, &v)| v != 0.0) {
            d.xuong.push(b as u32);
            d.trong_so.push(v);
        }
        d.con_tro.push(d.xuong.len() as u32);
    }
    d
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn do_cat_k6_ve_4_5_tren_14() {
    let nv = xuong_phu::cau_hinh::them_mac_dinh(&antonia()).expect("xương phụ #14");
    let khung = &nv.khung;
    let da = nv.da.clone().expect("da");
    println!("#14: {} xương, {} đỉnh, da đủ tối đa {} xương/đỉnh", khung.so_xuong(), nv.dinh.len(), da.nhieu_nhat());
    let mut gan = xuong_da::kieu::tao(xuong_da::kieu::CachGan::Lbs);
    gan.chuan_bi(&nv);
    let phu = xuong_phu::chuoi::mac_dinh();
    let bo = xuong_do_da::tu_the_chuan::bo_17(&nv).expect("17 tư thế");
    let ma: Vec<Vec<DMat4>> = bo
        .iter()
        .map(|t| {
            let (_, _, m): (Vec<Vec3>, Vec<Mat4>, Vec<Mat4>) = xuong_do_da::cong::gan_tu_the(&nv, gan.as_ref(), &phu, t).expect("tư thế");
            m.iter().map(|x| x.as_dmat4()).collect()
        })
        .collect();
    // Da k = 6 của app (luật miền DA), rồi các đường xuất.
    let d6 = dong_goi_luat(&da, khung, 6).unwrap();
    let da6 = da_tu_bang(&d6.khop, &d6.trong_so, 8);
    let mut ung_vien: Vec<(String, Da, f32)> = vec![("k6".into(), da6.clone(), d6.cat_lon_nhat)];
    for k in [4usize, 5] {
        let d = dong_goi_luat(&da6, khung, k).unwrap();
        ung_vien.push((format!("k6_luat_k{k}"), da_tu_bang(&d.khop, &d.trong_so, d.k as usize), d.cat_lon_nhat));
        let (t, bo) = da6.cat_k(k);
        ung_vien.push((format!("k6_cat_thuong_k{k}"), t, bo));
        let d = dong_goi_luat(&da, khung, k).unwrap();
        ung_vien.push((format!("du_luat_k{k}"), da_tu_bang(&d.khop, &d.trong_so, d.k as usize), d.cat_lon_nhat));
        // Ứng viên tham khảo (mục 4): luật miền DA dò quanh ĐỈNH THẬT thay vì điểm ước (`cat_k_voi_dinh`).
        let (t, tk) = xuong_da::cat_k::cat_k_voi_dinh(&da6, khung, k, &xuong_da::cat_k::CauHinh::default(), Some(&nv.dinh));
        ung_vien.push((format!("k6_luat_dinh_k{k}"), t, tk.bo_max));
    }
    let (mut a, mut b, mut c) = (Vec::new(), Vec::new(), Vec::new());
    let mut ket = vec![(0f64, 0f64, String::new()); ung_vien.len()];
    for (ti, m) in ma.iter().enumerate() {
        lbs(&da, m, &nv.dinh, &mut a);
        lbs(&da6, m, &nv.dinh, &mut b);
        for (u, (_, d, _)) in ung_vien.iter().enumerate() {
            lbs(d, m, &nv.dinh, &mut c);
            let du = a.iter().zip(&c).map(|(p, q)| p.distance(*q)).fold(0.0, f64::max) * 1e3;
            let sv6 = b.iter().zip(&c).map(|(p, q)| p.distance(*q)).fold(0.0, f64::max) * 1e3;
            if du > ket[u].0 {
                ket[u].2 = bo[ti].ten.clone();
            }
            ket[u].0 = ket[u].0.max(du);
            ket[u].1 = ket[u].1.max(sv6);
        }
    }
    for ((ten, _, w), (du, sv6, tt)) in ung_vien.iter().zip(&ket) {
        println!("{ten:>20}: lệch so da đủ {du:.3} mm ({tt}), so da k6 {sv6:.3} mm, w bỏ lớn nhất {:.2} %", *w as f64 * 100.0);
    }
    let lay = |t: &str| ket[ung_vien.iter().position(|u| u.0 == t).unwrap()].0;
    println!("DO cat_k4_lech_mm={:.3}", lay("k6_luat_k4"));
    println!("DO cat_k5_lech_mm={:.3}", lay("k6_luat_k5"));
    println!("DO cat_k6_lech_mm={:.3}", lay("k6"));
}
