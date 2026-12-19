//! Golden NGUON-4.6: `vang/nguon/tu_the_doi.npz` — nhân vật = dung(antonia_e, makima, hạ tay 0, K=0), 5 tư thế.
//! xoay ≤ 1e-4 rad; tinh_tien ≤ 2e-5 m; LBS lõi (`xuong_kieu::lbs`) tại 4000 đỉnh mẫu so `dinh_lbs` và
//! `dinh_dat_tu_the` ≤ 2e-5 m (từng toạ độ, f64); khung/tâm xoay/đỉnh nghỉ mẫu như golden. Thiếu golden → BỎ QUA.

use super::*;
use crate::dung::tu_newcharmorph;
use crate::dung::vang::{antonia_e, phang, tham_so_tep};
use crate::thanh::vang::nap_vang;
use xuong_kieu::kieu::{lbs, tu_the_khung, TuThe, TuyChonDung, Vec3};
use xuong_vang::kieu::{BaoCao, Nguong, Vang};
use xuong_vang::so;

fn lay_mau(ds: &[Vec3], mau: &[usize]) -> Vec<Vec3> {
    mau.iter().map(|&i| ds.get(i).copied().unwrap_or(Vec3::NAN)).collect()
}

fn so_nhan_vat(bc: &mut BaoCao, v: &Vang, kq: &KetQuaDung, mau: &[usize]) {
    let x = &kq.nv.khung.xuong;
    let ten: Vec<&str> = x.iter().map(|x| x.ten.as_str()).collect();
    let cha: Vec<i64> = x.iter().map(|x| x.cha.map_or(-1, |c| c as i64)).collect();
    let nghi: Vec<_> = x.iter().map(|x| x.nghi).collect();
    bc.them(so::so_chuoi("ra.khung.ten", &ten, &v.chuoi("ra.khung.ten").unwrap()));
    bc.them(so::so_nguyen("ra.khung.cha", &cha, &v.i64("ra.khung.cha").unwrap()));
    bc.them(so::so_mat4("ra.khung.nghi", &nghi, &v.mat4("ra.khung.nghi").unwrap(), Nguong::tuyet_doi(1e-5)));
    let co: Vec<i64> = kq.tam_xoay.iter().map(|t| t.is_some() as i64).collect();
    let diem: Vec<Vec3> = kq.tam_xoay.iter().map(|t| t.unwrap_or(Vec3::ZERO)).collect();
    bc.them(so::so_nguyen("ra.tam_xoay.co", &co, &v.i64("ra.tam_xoay.co").unwrap()));
    bc.them(so::so_vec3("ra.tam_xoay.diem", &diem, &v.vec3("ra.tam_xoay.diem").unwrap(), Nguong::tuyet_doi(2e-5)));
    let dm = lay_mau(&kq.nv.dinh, mau);
    bc.them(so::so_so("ra.dinh_nghi_mau", &phang(&dm), &v.f64("ra.dinh_nghi_mau").unwrap(), Nguong::tuyet_doi(2e-5)));
}

/// Tư thế t<i>: ChuyenDong (xoay, tinh_tien) + LBS lõi tại mẫu.
fn so_tu_the(bc: &mut BaoCao, v: &Vang, kq: &KetQuaDung, mau: &[usize], i: usize) {
    let kv = |s: &str| format!("vao.t{i}.{s}");
    let kr = |s: &str| format!("ra.t{i}.{s}");
    let ten = v.chuoi(&kv("ten")).unwrap();
    let goc = v.f64(&kv("goc_py")).unwrap();
    assert_eq!(goc.len(), 3 * ten.len(), "t{i}: độ dài goc_py");
    let tt: BTreeMap<String, [f64; 3]> =
        ten.iter().cloned().zip(goc.as_chunks::<3>().0.iter().copied()).collect();
    let cd = sang_chuyen_dong(kq, &tt).unwrap();
    cd.kiem(&kq.nv.khung).unwrap();
    bc.them(so::so_quat(&kr("xoay"), &cd.xoay, &v.quat(&kr("xoay")).unwrap(), 1e-4));
    bc.them(so::so_vec3(&kr("tinh_tien"), &cd.tinh_tien, &v.vec3(&kr("tinh_tien")).unwrap(), Nguong::tuyet_doi(2e-5)));
    let (mut t, mut ra) = (TuThe::default(), Vec::new());
    tu_the_khung(&kq.nv, &cd, 0, &mut t);
    lbs(&kq.nv, &t, &mut ra);
    let dm = lay_mau(&ra, mau);
    let n = Nguong::tuyet_doi(2e-5);
    bc.them(so::so_so(&kr("dinh_lbs"), &phang(&dm), &v.f64(&kr("dinh_lbs")).unwrap(), n));
    bc.them(so::so_so(&kr("dinh_dat_tu_the"), &phang(&dm), &v.f64(&kr("dinh_dat_tu_the")).unwrap(), n));
}

#[test]
fn vang_tu_the_doi() {
    let Some(v) = nap_vang("tu_the_doi") else { return };
    assert_eq!(v.truc(), "gltf");
    let ps = tham_so_tep(&v.chuoi("vao.tep").unwrap()[0]);
    let tc = TuyChonDung {
        ha_tay_do: v.f64("vao.ha_tay_do").unwrap()[0] as f32,
        so_xuong_moi_dinh: v.i64("vao.so_xuong_moi_dinh").unwrap()[0] as u32,
    };
    let kq = tu_newcharmorph(&antonia_e(), &ps, &tc).unwrap();
    let mau: Vec<usize> = v.i64("vao.mau").unwrap().iter().map(|&i| i as usize).collect();
    let mut bc = BaoCao::moi("nguon/tu_the_doi (tu_the_doi.rs)");
    so_nhan_vat(&mut bc, &v, &kq, &mau);
    let mut so = 0;
    while v.co(&format!("vao.t{so}.ten")) {
        so_tu_the(&mut bc, &v, &kq, &mau, so);
        so += 1;
    }
    assert_eq!(so, 5, "số tư thế trong golden");
    println!("{}", bc.bang());
    bc.kiem();
}
