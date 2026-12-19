//! Golden NGUON-4.5: `vang/nguon/dung.npz` — antonia_e × {makima, nv_giap_tim_canh} × hạ tay {0, 45°} × K {0, 8}.
//! Đỉnh ≤ 2e-5 m; nghi/nghi_py/dai ≤ 1e-5; da chỉ số tuyệt đối, trọng số ≤ 1e-6; tên/cha/vrm bằng; tam_xoay
//! ≤ 2e-5; bao_cao: số nguyên bằng, cat ≤ 1e-9; thanh_da_ap ≤ 1e-12, thanh_da_kep (cờ) bằng.
//! Thiếu golden → BỎ QUA (XUONG_VANG_BAT_BUOC=1 → hỏng). Đo thời gian: `do_dung_antonia` (#[ignore], release).

use super::*;
use crate::thanh::vang::{goc_du_an, nap_vang};
use std::sync::{Arc, OnceLock};
use xuong_kieu::kieu::{Da, Vec3};
use xuong_vang::kieu::{BaoCao, Nguong, Vang};
use xuong_vang::so;

/// Antonia E (`doc_ncm::TEP_MAC_DINH`), nạp một lần (dùng chung cho test `tu_the_doi`).
pub(crate) fn antonia_e() -> Arc<NcmNhanVat> {
    static NV: OnceLock<Arc<NcmNhanVat>> = OnceLock::new();
    NV.get_or_init(|| {
        let p = crate::doc_ncm::tep_mac_dinh(&goc_du_an());
        Arc::new(crate::doc_ncm::nap(&p).unwrap_or_else(|e| panic!("nạp {}: {e}", p.display())))
    })
    .clone()
}

/// ThamSo từ `newcharmorph/du_lieu/<tep>`.
pub(crate) fn tham_so_tep(tep: &str) -> ThamSo {
    let p = goc_du_an().join("newcharmorph").join("du_lieu").join(tep);
    crate::tham_so::nap(&p).unwrap_or_else(|e| panic!("nạp {}: {e}", p.display()))
}

/// Điểm f32 → mảng f64 phẳng (so từng toạ độ với golden f64).
pub(crate) fn phang(ds: &[Vec3]) -> Vec<f64> {
    ds.iter().flat_map(|p| p.to_array().map(f64::from)).collect()
}

/// Da CSR → dày (N, rong), ô đệm (0, 0.0) như Python.
fn da_day(da: &Da, rong: usize) -> (Vec<i64>, Vec<f32>) {
    let n = da.con_tro.len().saturating_sub(1);
    let (mut cs, mut w) = (vec![0i64; n * rong], vec![0f32; n * rong]);
    for i in 0..n {
        let (xs, ws) = da.hang(i);
        for (j, (&x, &t)) in xs.iter().zip(ws).enumerate().take(rong) {
            (cs[i * rong + j], w[i * rong + j]) = (x as i64, t);
        }
    }
    (cs, w)
}

fn so_khung(bc: &mut BaoCao, v: &Vang, kq: &KetQuaDung, k: &dyn Fn(&str) -> String) {
    let x = &kq.nv.khung.xuong;
    let n5 = Nguong::tuyet_doi(1e-5);
    let nghi: Vec<_> = x.iter().map(|x| x.nghi).collect();
    let nghi_py: Vec<_> = nghi.iter().map(|&m| doi_truc::ma_tran_nguoc(m)).collect();
    // So ở f64 (golden f64, Rust f32) để thấy lệch thật, không bị làm tròn f32 cả hai bên.
    let hang = |ds: &[glam::Mat4]| ds.iter().flat_map(xuong_vang::doc::mat4_thanh_hang).collect::<Vec<f64>>();
    bc.them(so::so_so(&k("nghi"), &hang(&nghi), &v.f64(&k("nghi")).unwrap(), n5));
    bc.them(so::so_so(&k("nghi_py"), &hang(&nghi_py), &v.f64(&k("nghi_py")).unwrap(), n5));
    let dai: Vec<f64> = x.iter().map(|x| x.dai as f64).collect();
    bc.them(so::so_so(&k("dai"), &dai, &v.f64(&k("dai")).unwrap(), n5));
    let vrm = &kq.nv.khung.ten_vrm;
    let vt: Vec<&str> = vrm.iter().map(|(t, _)| t.ten()).collect();
    let vn: Vec<&str> = vrm.iter().map(|&(_, i)| x[i].ten.as_str()).collect();
    bc.them(so::so_chuoi(&k("vrm_ten"), &vt, &v.chuoi(&k("vrm_ten")).unwrap()));
    bc.them(so::so_chuoi(&k("vrm_nguon"), &vn, &v.chuoi(&k("vrm_nguon")).unwrap()));
    let co: Vec<i64> = kq.tam_xoay.iter().map(|t| t.is_some() as i64).collect();
    let diem: Vec<Vec3> = kq.tam_xoay.iter().map(|t| t.unwrap_or(Vec3::ZERO)).collect();
    bc.them(so::so_nguyen(&k("tam_xoay.co"), &co, &v.i64(&k("tam_xoay.co")).unwrap()));
    bc.them(so::so_vec3(&k("tam_xoay.diem"), &diem, &v.vec3(&k("tam_xoay.diem")).unwrap(), Nguong::tuyet_doi(2e-5)));
}

fn so_bao_cao(bc: &mut BaoCao, v: &Vang, b: &BaoCaoDung, k: &dyn Fn(&str) -> String) {
    let kb = |s: &str| k(&format!("bao_cao.{s}"));
    let nguyen = [
        ("so_xuong", b.so_xuong as i64),
        ("so_xuong_moi_dinh", b.so_xuong_moi_dinh as i64),
        ("so_xuong_moi_dinh_nguon", b.so_xuong_moi_dinh_nguon as i64),
    ];
    for (t, x) in nguyen {
        bc.them(so::so_nguyen(&kb(t), &[x], &v.i64(&kb(t)).unwrap()));
    }
    for (t, x, ng) in [("ha_tay_do", b.ha_tay_do, 0.0), ("cat_k4", b.cat_k4, 1e-9), ("cat_k8", b.cat_k8, 1e-9), ("cat", b.cat, 1e-9)] {
        bc.them(so::so_so(&kb(t), &[x], &v.f64(&kb(t)).unwrap(), Nguong::tuyet_doi(ng)));
    }
    let thieu: Vec<&str> = b.vrm_thieu_bat_buoc.iter().map(|t| t.ten()).collect();
    bc.them(so::so_chuoi(&kb("vrm_thieu_bat_buoc"), &thieu, &v.chuoi(&kb("vrm_thieu_bat_buoc")).unwrap()));
    bc.them(so::so_chuoi(&kb("vrm_sai_cay"), &b.vrm_sai_cay, &v.chuoi(&kb("vrm_sai_cay")).unwrap()));
}

/// Một tham số `p`: thanh_da_ap/kep + 4 tổ hợp (hạ tay × K).
fn so_tham_so(bc: &mut BaoCao, v: &Vang, nv: &NcmNhanVat, p: &str) {
    let ps = tham_so_tep(&v.chuoi(&format!("vao.{p}.tep")).unwrap()[0]);
    let ten = v.chuoi(&format!("vao.{p}.thanh_ten")).unwrap();
    let json = v.f64(&format!("vao.{p}.thanh_gia_tri")).unwrap();
    assert_eq!(ten.len(), json.len(), "{p}: độ dài thanh_ten/thanh_gia_tri");
    let gt: Vec<f64> = ten.iter().map(|t| ps.gia_tri[t]).collect();
    bc.them(so::so_so(&format!("vao.{p}.thanh_gia_tri (json Rust)"), &gt, &json, Nguong::tuyet_doi(0.0)));
    for h in [0u32, 45] {
        for kk in [0u32, 8] {
            let kq = tu_newcharmorph(nv, &ps, &TuyChonDung { ha_tay_do: h as f32, so_xuong_moi_dinh: kk }).unwrap();
            if (h, kk) == (0, 0) {
                let ap: Vec<f64> = ten.iter().map(|t| kq.bao_cao.thanh_da_kep[t]).collect();
                let kep: Vec<i64> = ap.iter().zip(&json).map(|(a, j)| (a != j) as i64).collect();
                bc.them(so::so_so(&format!("ra.{p}.thanh_da_ap"), &ap, &v.f64(&format!("ra.{p}.thanh_da_ap")).unwrap(), Nguong::tuyet_doi(1e-12)));
                bc.them(so::so_nguyen(&format!("ra.{p}.thanh_da_kep"), &kep, &v.i64(&format!("ra.{p}.thanh_da_kep")).unwrap()));
                let ten_x: Vec<&str> = kq.nv.khung.xuong.iter().map(|x| x.ten.as_str()).collect();
                let cha: Vec<i64> = kq.nv.khung.xuong.iter().map(|x| x.cha.map_or(-1, |c| c as i64)).collect();
                bc.them(so::so_chuoi("ra.khung.ten", &ten_x, &v.chuoi("ra.khung.ten").unwrap()));
                bc.them(so::so_nguyen("ra.khung.cha", &cha, &v.i64("ra.khung.cha").unwrap()));
            }
            if kk == 0 {
                let kd = format!("ra.{p}.h{h}.dinh");
                bc.them(so::so_so(&kd, &phang(&kq.nv.dinh), &v.f64(&kd).unwrap(), Nguong::tuyet_doi(2e-5)));
            }
            let kda = |s: &str| format!("ra.da.k{kk}.{s}");
            let hinh = v.hinh(&kda("chi_so")).unwrap();
            let rong = hinh.get(1).copied().unwrap_or(0);
            let (cs, w) = da_day(kq.nv.da.as_ref().unwrap(), rong);
            bc.them(so::so_nguyen(&format!("{} [{p} h{h}]", kda("chi_so")), &cs, &v.i64(&kda("chi_so")).unwrap()));
            bc.them(so::so_f32(&format!("{} [{p} h{h}]", kda("trong_so")), &w, &v.f32(&kda("trong_so")).unwrap(), Nguong::tuyet_doi(1e-6)));
            let k = |s: &str| format!("ra.{p}.h{h}.k{kk}.{s}");
            so_khung(bc, v, &kq, &k);
            so_bao_cao(bc, v, &kq.bao_cao, &k);
        }
    }
}

#[test]
fn vang_dung() {
    let Some(v) = nap_vang("dung") else { return };
    assert_eq!(v.truc(), "gltf");
    let nv = antonia_e();
    let mut bc = BaoCao::moi("nguon/dung (dung.rs)");
    for p in ["makima", "nv_giap_tim_canh"] {
        so_tham_so(&mut bc, &v, &nv, p);
    }
    println!("{}", bc.bang());
    println!("hàng da rỗng (antonia_e): {}", dem_hang_da_rong(nv.xuong.as_ref().unwrap()));
    bc.kiem();
}

/// Đo `tu_newcharmorph` Antonia E + makima (release): `cargo test --release -p xuong-nguon --lib -- --ignored do_dung`.
#[test]
#[ignore]
fn do_dung_antonia() {
    let nv = antonia_e();
    let ps = tham_so_tep("tham_so_makima.json");
    for (h, k) in [(0.0f32, 0u32), (45.0, 8)] {
        let tc = TuyChonDung { ha_tay_do: h, so_xuong_moi_dinh: k };
        let _ = tu_newcharmorph(&nv, &ps, &tc).unwrap();
        let mut t: Vec<f64> = (0..7)
            .map(|_| {
                let t0 = std::time::Instant::now();
                std::hint::black_box(tu_newcharmorph(&nv, &ps, &tc).unwrap());
                t0.elapsed().as_secs_f64() * 1e3
            })
            .collect();
        t.sort_by(f64::total_cmp);
        println!("dung antonia_e makima h{h} K{k}: trung vị {:.1} ms (min {:.1}, max {:.1}) — trần 150 ms", t[3], t[0], t[6]);
        assert!(t[3] <= 150.0, "dung chậm: {:.1} ms > 150 ms", t[3]);
    }
}
