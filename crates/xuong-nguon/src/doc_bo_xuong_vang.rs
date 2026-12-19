//! Golden NGUON-2.4: `doc_bo_xuong::{nap_nhan_vat, nap_chuyen_dong}` trên `vang/nguon/bx_nhan_vat.npz`,
//! `bx_chuyen_dong.npz` so `bx_ky_vong.npz` (hệ glTF): số thực ≤ 1e-6, tên/chỉ số/f32 delta & trọng số bằng tuyệt
//! đối. Thiếu file → BỎ QUA (XUONG_VANG_BAT_BUOC=1 → hỏng).

use super::*;
use xuong_vang::kieu::{BaoCao, Nguong};
use xuong_vang::{nap, so};

const NG: f64 = 1e-6;

fn u(v: &[u32]) -> Vec<i64> {
    v.iter().map(|&x| x as i64).collect()
}

#[test]
fn vang_bx_doc_bo_xuong() {
    let Some(kv) = nap::nap("nguon", "bx_ky_vong").unwrap() else { return };
    let thu_muc = nap::thu_muc_goc().join("nguon");
    let nv = nap_nhan_vat(&thu_muc.join("bx_nhan_vat.npz")).unwrap();
    let cd = nap_chuyen_dong(&thu_muc.join("bx_chuyen_dong.npz"), &nv.khung).unwrap();
    let k = &nv.khung;
    let mut bc = BaoCao::moi("nguon/bx (NGUON-2.4)");
    bc.them(so::so_vec3("ra.nv.dinh", &nv.dinh, &kv.vec3("ra.nv.dinh").unwrap(), Nguong::tuyet_doi(NG)));
    let tam: Vec<i64> = nv.tam.iter().flatten().map(|&c| c as i64).collect();
    bc.them(so::so_nguyen("ra.nv.tam", &tam, &kv.i64("ra.nv.tam").unwrap()));
    let ten: Vec<&str> = k.xuong.iter().map(|x| x.ten.as_str()).collect();
    bc.them(so::so_chuoi("ra.nv.khung.ten", &ten, &kv.chuoi("ra.nv.khung.ten").unwrap()));
    let cha: Vec<i64> = k.xuong.iter().map(|x| x.cha.map_or(-1, |c| c as i64)).collect();
    bc.them(so::so_nguyen("ra.nv.khung.cha", &cha, &kv.i64("ra.nv.khung.cha").unwrap()));
    let nghi: Vec<_> = k.xuong.iter().map(|x| x.nghi).collect();
    bc.them(so::so_mat4("ra.nv.khung.nghi", &nghi, &kv.mat4("ra.nv.khung.nghi").unwrap(), Nguong::tuyet_doi(NG)));
    let dai: Vec<f32> = k.xuong.iter().map(|x| x.dai).collect();
    bc.them(so::so_f32("ra.nv.khung.dai", &dai, &kv.f32("ra.nv.khung.dai").unwrap(), Nguong::tuyet_doi(NG)));
    let lop: Vec<&str> = k.xuong.iter().map(|x| x.lop.ten()).collect();
    bc.them(so::so_chuoi("ra.nv.khung.lop", &lop, &kv.chuoi("ra.nv.khung.lop").unwrap()));
    let vrm_ten: Vec<&str> = k.ten_vrm.iter().map(|(v, _)| v.ten()).collect();
    bc.them(so::so_chuoi("ra.nv.khung.vrm_ten", &vrm_ten, &kv.chuoi("ra.nv.khung.vrm_ten").unwrap()));
    let vrm_nguon: Vec<&str> = k.ten_vrm.iter().map(|&(_, i)| ten[i]).collect();
    bc.them(so::so_chuoi("ra.nv.khung.vrm_nguon", &vrm_nguon, &kv.chuoi("ra.nv.khung.vrm_nguon").unwrap()));
    let vrm_xuong: Vec<i64> = k.ten_vrm.iter().map(|&(_, i)| i as i64).collect();
    bc.them(so::so_nguyen("ra.nv.khung.vrm_xuong", &vrm_xuong, &kv.i64("ra.nv.khung.vrm_xuong").unwrap()));
    let da = nv.da.as_ref().unwrap();
    bc.them(so::so_nguyen("ra.nv.da.con_tro", &u(&da.con_tro), &kv.i64("ra.nv.da.con_tro").unwrap()));
    bc.them(so::so_nguyen("ra.nv.da.xuong", &u(&da.xuong), &kv.i64("ra.nv.da.xuong").unwrap()));
    let ts_kv = kv.f32("ra.nv.da.trong_so_csr").unwrap();
    bc.them(so::so_f32("ra.nv.da.trong_so_csr", &da.trong_so, &ts_kv, Nguong::tuyet_doi(0.0)));
    let hinh_ten: Vec<&str> = nv.hinh.iter().map(|h| h.ten.as_str()).collect();
    bc.them(so::so_chuoi("ra.nv.hinh_ten", &hinh_ten, &kv.chuoi("ra.nv.hinh_ten").unwrap()));
    let h = &nv.hinh[0];
    bc.them(so::so_nguyen("ra.nv.hinh.phinh.chi_so", &u(&h.chi_so), &kv.i64("ra.nv.hinh.phinh.chi_so").unwrap()));
    let delta_kv = kv.vec3("ra.nv.hinh.phinh.delta").unwrap();
    bc.them(so::so_vec3("ra.nv.hinh.phinh.delta", &h.delta, &delta_kv, Nguong::tuyet_doi(0.0)));
    let meta = [nv.ghi_chu["meta"].as_str(), nv.ghi_chu["meta_khung"].as_str()];
    let meta_kv = [kv.chuoi("ra.nv.meta").unwrap().remove(0), kv.chuoi("ra.nv.meta_khung").unwrap().remove(0)];
    bc.them(so::so_chuoi("ra.nv.meta|meta_khung", &meta, &meta_kv));
    // Chuyển động.
    bc.them(so::so_chuoi("ra.cd.ten", &[cd.ten.as_str()], &kv.chuoi("ra.cd.ten").unwrap()));
    bc.them(so::so_so("ra.cd.fps", &[cd.fps as f64], &kv.f64("ra.cd.fps").unwrap(), Nguong::tuyet_doi(0.0)));
    bc.them(so::so_nguyen("ra.cd.lap", &[cd.lap as i64], &kv.i64("ra.cd.lap").unwrap()));
    let xoay_kv = kv.f64("ra.cd.xoay").unwrap();
    let xoay: Vec<f64> = cd.xoay.iter().flat_map(|q| q.to_array()).map(f64::from).collect();
    bc.them(so::so_so("ra.cd.xoay (xyzw)", &xoay, &xoay_kv, Nguong::tuyet_doi(NG)));
    bc.them(so::so_vec3("ra.cd.tinh_tien", &cd.tinh_tien, &kv.vec3("ra.cd.tinh_tien").unwrap(), Nguong::tuyet_doi(NG)));
    let (hn, hv) = (&cd.hinh[0].0, &cd.hinh[0].1);
    bc.them(so::so_chuoi("ra.cd.hinh_ten", &[hn.as_str()], &kv.chuoi("ra.cd.hinh_ten").unwrap()));
    let hv64: Vec<f64> = hv.iter().map(|&x| x as f64).collect();
    bc.them(so::so_so("ra.cd.hinh.phinh", &hv64, &kv.f64("ra.cd.hinh.phinh").unwrap(), Nguong::tuyet_doi(NG)));
    let meta_cd: serde_json::Value = serde_json::from_str(&kv.chuoi("ra.cd.meta").unwrap()[0]).unwrap();
    let meta_rs: serde_json::Map<String, serde_json::Value> =
        cd.meta.iter().map(|(k, v)| (k.clone(), serde_json::from_str(v).unwrap())).collect();
    assert_eq!(serde_json::Value::Object(meta_rs), meta_cd, "ra.cd.meta");
    assert_eq!(da.xuong.len(), 408, "bỏ ô w ≤ 0 (12 ô −5,55e-17) → 408 ô");
    bc.kiem();
}

#[test]
fn bx_thieu_file_va_sai_so_xuong() {
    let r = nap_nhan_vat(Path::new("khong_co_file_nay.npz"));
    assert!(matches!(r, Err(LoiNguon::Npz(_))));
    let thu_muc = nap::thu_muc_goc().join("nguon");
    let p = thu_muc.join("bx_chuyen_dong.npz");
    if !p.is_file() {
        assert!(!nap::bat_buoc_tu_moi_truong(), "thiếu {}", p.display());
        println!("BỎ QUA: thiếu {}", p.display());
        return;
    }
    let r = nap_chuyen_dong(&p, &BoKhung::rong());
    assert!(matches!(r, Err(LoiNguon::SaiCo { .. })), "{r:?}");
}
