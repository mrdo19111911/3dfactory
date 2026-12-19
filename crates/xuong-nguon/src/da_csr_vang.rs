//! Golden NGUON-4.4: `vang/nguon/da.npz` — ca antonia (CSR nguồn) và hoa (hoà + doi_chi_so), K ∈ {0, 4, 8}:
//! chi_so bằng tuyệt đối, trọng số f32 ≤ 1e-6, cat_k4/cat_k8/cat ≤ 1e-9. CSR Rust được trải lại thành bảng (N, rộng)
//! đệm (0, 0) như Python để so. Thiếu file → BỎ QUA (trừ khi `XUONG_VANG_BAT_BUOC=1`).

use super::*;
use xuong_vang::kieu::{BaoCao, Nguong, Vang};
use xuong_vang::nap::nap;
use xuong_vang::{nguong, so};

/// Trải CSR thành bảng (N, rong) đệm (0, 0.0).
fn trai(da: &Da, rong: usize) -> (Vec<i64>, Vec<f32>) {
    let n = da.con_tro.len() - 1;
    let (mut cs, mut w) = (vec![0i64; n * rong], vec![0f32; n * rong]);
    for i in 0..n {
        let (x, t) = da.hang(i);
        assert!(x.len() <= rong, "đỉnh {i}: {} ô > rộng {rong}", x.len());
        for j in 0..x.len() {
            cs[i * rong + j] = x[j] as i64;
            w[i * rong + j] = t[j];
        }
    }
    (cs, w)
}

fn chay_ca(bc: &mut BaoCao, v: &Vang, ca: &str) {
    let a = |s: &str| format!("vao.{ca}.{s}");
    let con_tro: Vec<usize> = v.i64(&a("con_tro")).unwrap().iter().map(|&x| x as usize).collect();
    let xuong: Vec<u32> = v.i64(&a("xuong")).unwrap().iter().map(|&x| x as u32).collect();
    let trong_so = v.f64(&a("trong_so")).unwrap();
    let doi: Option<Vec<usize>> = v.co(&a("doi_chi_so")).then(|| v.i64(&a("doi_chi_so")).unwrap().iter().map(|&x| x as usize).collect());
    let so_xuong = doi.as_ref().map_or(54, |d| d.len());
    for k in [0usize, 4, 8] {
        let (da, cat) = da_tu_csr(&con_tro, &xuong, &trong_so, k, doi.as_deref()).unwrap();
        da.kiem(con_tro.len() - 1, so_xuong).unwrap();
        let r = |s: &str| format!("ra.{ca}.k{k}.{s}");
        let hinh = v.hinh(&r("chi_so")).unwrap();
        let (cs, w) = trai(&da, hinh[1]);
        bc.them(so::so_nguyen(&r("chi_so"), &cs, &v.i64(&r("chi_so")).unwrap()));
        bc.them(so::so_f32(&r("trong_so"), &w, &v.f32(&r("trong_so")).unwrap(), Nguong::tuyet_doi(nguong::TRONG_SO)));
        let n = Nguong::tuyet_doi(nguong::F64_CHAT);
        for (ten, gt) in [("cat_k4", cat.k4), ("cat_k8", cat.k8), ("cat", cat.k)] {
            bc.them(so::so_so(&r(ten), &[gt], &v.f64(&r(ten)).unwrap(), n));
        }
    }
}

#[test]
fn vang_da() {
    let Some(v) = nap("nguon", "da").unwrap() else {
        println!("BỎ QUA: thiếu golden nguon/da");
        return;
    };
    let mut bc = BaoCao::moi("nguon/da da_tu_csr");
    for ca in ["antonia", "hoa"] {
        chay_ca(&mut bc, &v, ca);
    }
    bc.kiem();
}

#[test]
fn thu_hoa_on_dinh_va_loi() {
    // Hàng 0: ba ô bằng nhau → giữ thứ tự CSR; hàng 1 rỗng (Σw = 0) → hàng rỗng, không NaN.
    let (da, cat) = da_tu_csr(&[0, 3, 3], &[2, 0, 1], &[1.0, 1.0, 1.0], 2, None).unwrap();
    assert_eq!(da.con_tro, vec![0, 2, 2]);
    assert_eq!(da.xuong, vec![2, 0]);
    assert_eq!(da.trong_so, vec![0.5, 0.5]);
    assert!((cat.k - 1.0 / 3.0).abs() < 1e-15 && cat.k4 == 0.0 && cat.k8 == 0.0);
    // K = 0: không cắt, cat.k = 0; doi_chi_so áp dụng.
    let (da, cat) = da_tu_csr(&[0, 2], &[0, 1], &[0.25, 0.75], 0, Some(&[5, 7])).unwrap();
    assert_eq!((da.xuong, cat.k), (vec![7, 5], 0.0));
    assert!(da_tu_csr(&[0, 2], &[0, 3], &[1.0, 1.0], 4, Some(&[1, 2])).is_err());
    assert!(da_tu_csr(&[0, 3], &[0, 1], &[1.0, 1.0], 4, None).is_err());
    assert!(da_tu_csr(&[], &[], &[], 4, None).is_err());
}

#[test]
fn thu_hang_rong() {
    // Mọi hàng rỗng, K = 0 (số ô lớn nhất = 0) và K = 4: không panic, không chia 0, hàng rỗng giữ nguyên.
    for k in [0, 4] {
        let (da, cat) = da_tu_csr(&[0, 0, 0], &[], &[], k, None).unwrap();
        assert_eq!((da.con_tro, da.xuong.len(), da.trong_so.len()), (vec![0, 0, 0], 0, 0));
        assert_eq!((cat.k, cat.k4, cat.k8), (0.0, 0.0, 0.0));
    }
    // Không đỉnh nào (con_tro = [0]).
    let (da, _) = da_tu_csr(&[0], &[], &[], 0, None).unwrap();
    assert_eq!(da.con_tro, vec![0]);
    // Hàng rỗng xen giữa, hàng toàn trọng số 0, và hàng hỏng có Σ top-K = 0 (trọng số âm) → rỗng, không inf/NaN.
    let (da, _) = da_tu_csr(&[0, 0, 2, 3, 6], &[0, 1, 2, 0, 1, 2], &[0.0, 0.0, 1.0, 1.0, -1.0, -1.0], 2, None).unwrap();
    assert_eq!(da.con_tro, vec![0, 0, 0, 1, 1]);
    assert_eq!((da.xuong, da.trong_so), (vec![2], vec![1.0]));
}
