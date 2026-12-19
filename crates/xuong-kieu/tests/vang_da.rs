//! Ca vàng LOI-1.4: `Da::cat_k` so với `xuong/vang/loi/da_cat.npz` (Python `bo_xuong.tu_ncm.da_tu_csr`).
//! Ngưỡng (01_loi_nguon.md): chỉ số bằng tuyệt đối, trọng số ≤ 1e-6, phần cắt ≤ 1e-6.

use xuong_kieu::da::Da;
use xuong_vang::kieu::{BaoCao, Nguong, Vang};
use xuong_vang::nap::nap;
use xuong_vang::{nguong, so};

/// Phần cắt: ≤ 1e-6 (bằng `nguong::TRONG_SO`).
const NGUONG_CAT: f64 = 1e-6;

fn u32s(v: &Vang, k: &str) -> Vec<u32> {
    v.i64(k).unwrap().into_iter().map(|x| x as u32).collect()
}

/// CSR → bảng (N, rong) như Python: ô thừa chỉ số 0, trọng số 0.
fn sang_bang(d: &Da, rong: usize) -> (Vec<i64>, Vec<f32>) {
    let n = d.so_dinh();
    let (mut c, mut w) = (vec![0i64; n * rong], vec![0f32; n * rong]);
    for i in 0..n {
        let (x, t) = d.hang(i);
        for j in 0..x.len().min(rong) {
            c[i * rong + j] = x[j] as i64;
            w[i * rong + j] = t[j];
        }
    }
    (c, w)
}

#[test]
fn vang_da_cat() {
    let Some(v) = nap("loi", "da_cat").unwrap() else {
        println!("BỎ QUA: thiếu golden loi/da_cat");
        return;
    };
    let da = Da { con_tro: u32s(&v, "vao.con_tro"), xuong: u32s(&v, "vao.xuong"), trong_so: v.f32("vao.trong_so").unwrap() };
    let so_xuong = v.i64("vao.so_xuong").unwrap()[0] as usize;
    da.kiem(da.so_dinh(), so_xuong).expect("đầu vào golden phải đúng bất biến Da");
    let mut bc = BaoCao::moi("loi/da_cat");
    for k in [4usize, 8, 0] {
        let goc = format!("ra.k{k}");
        let rong = v.hinh(&format!("{goc}.chi_so")).unwrap()[1];
        let (ra, cat) = da.cat_k(k);
        ra.kiem(da.so_dinh(), so_xuong).expect("da sau cắt phải đúng bất biến");
        assert!(ra.nhieu_nhat() <= rong);
        let (c, w) = sang_bang(&ra, rong);
        bc.them(so::so_nguyen(&format!("{goc}.chi_so"), &c, &v.i64(&format!("{goc}.chi_so")).unwrap()));
        let w_vang = v.f32(&format!("{goc}.trong_so")).unwrap();
        bc.them(so::so_f32(&format!("{goc}.trong_so"), &w, &w_vang, Nguong::tuyet_doi(nguong::TRONG_SO)));
        let cat_vang = v.f64(&format!("{goc}.cat")).unwrap();
        bc.them(so::so_so(&format!("{goc}.cat"), &[cat as f64], &cat_vang, Nguong::tuyet_doi(NGUONG_CAT)));
        // Khứ hồi: bảng K của Python → CSR phải trùng chỉ số/con trỏ của Rust.
        let tu_vang = Da::tu_bang_k(&u32s(&v, &format!("{goc}.chi_so")), &w_vang, rong).unwrap();
        let i64s = |x: &[u32]| x.iter().map(|&a| a as i64).collect::<Vec<_>>();
        bc.them(so::so_nguyen(&format!("{goc} khứ hồi con_tro"), &i64s(&ra.con_tro), &i64s(&tu_vang.con_tro)));
    }
    let cat8 = da.cat_k(8).1 as f64;
    bc.them(so::so_so("ra.k4.cat_k8", &[cat8], &v.f64("ra.k4.cat_k8").unwrap(), Nguong::tuyet_doi(NGUONG_CAT)));
    bc.kiem();
}
