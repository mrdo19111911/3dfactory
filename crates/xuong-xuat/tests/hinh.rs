//! XUAT-2.7: nút gạt thưa/đặc. So đáp án `xuong/vang/xuat/*.npz` (khoá `vao.hinh.*`, `vao.dinh`, `ra.hinh.<t>.dac`)
//! đủ 11 ca: ghi qua `BoDem` → đóng gói GLB → tách → đọc lại mảng đặc, so golden; đo cỡ phần nút gạt.

use serde_json::json;
use xuong_glb::kieu::{tach, thua_thanh_dac, BoDem};
use xuong_kieu::kieu::{Hinh, Vec3};
use xuong_vang::kieu::Vang;
use xuong_vang::nap::nap;
use xuong_xuat::hinh::{dung, extras, ghi, ten};
use xuong_xuat::kieu::{CachGhiHinh, DuLieuHinh, LoiXuat};

const CA: [&str; 11] = [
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

fn hinh_tu_vang(v: &Vang) -> Vec<Hinh> {
    let Ok(ten) = v.chuoi("vao.hinh.ten") else { return Vec::new() };
    ten.into_iter()
        .map(|t| Hinh {
            chi_so: v.i64(&format!("vao.hinh.{t}.chi_so")).unwrap().into_iter().map(|x| x as u32).collect(),
            delta: v.vec3(&format!("vao.hinh.{t}.delta")).unwrap(),
            ten: t,
        })
        .collect()
}

/// Ghi `hx` theo cách `cach`, đóng gói, đọc lại; trả (mảng đặc từng nút gạt, cỡ BIN phần nút gạt).
fn ghi_doc_lai(h: &[Hinh], n: usize, cach: CachGhiHinh) -> (Vec<Vec<Vec3>>, usize) {
    let hx = dung(h, n, cach).unwrap();
    let mut dem = BoDem::moi();
    let targets = ghi(&mut dem, &hx, n).unwrap();
    let co = dem.co_bin();
    let byte = dem.dong_goi(json!({"asset": {"version": "2.0"}})).unwrap();
    let glb = tach(&byte).unwrap();
    let dac = targets.iter().map(|t| thua_thanh_dac(&glb, t["POSITION"].as_u64().unwrap() as u32).unwrap()).collect();
    (dac, co)
}

fn lech(a: &[Vec3], b: &[f32]) -> f64 {
    assert_eq!(a.len() * 3, b.len());
    a.iter().flat_map(|x| x.to_array()).zip(b).fold(0f64, |m, (x, &y)| m.max((x as f64 - y as f64).abs()))
}

#[test]
fn khop_golden_moi_ca() {
    let mut da_chay = 0;
    for ca in CA {
        let v = nap("xuat", ca).unwrap().unwrap_or_else(|| panic!("thiếu golden xuat/{ca}"));
        let n = v.f64("vao.dinh").unwrap().len() / 3;
        let h = hinh_tu_vang(&v);
        let hx = dung(&h, n, CachGhiHinh::Thua).unwrap();
        let ten_ghi = ten(&hx);
        assert_eq!(ten_ghi, h.iter().map(|x| x.ten.clone()).collect::<Vec<_>>(), "{ca}: thứ tự tên");
        if !h.is_empty() {
            assert_eq!(extras(&ten_ghi).unwrap(), json!({ "targetNames": v.chuoi("vao.hinh.ten").unwrap() }), "{ca}");
        }
        let (thua, co) = ghi_doc_lai(&h, n, CachGhiHinh::Thua);
        let (dac, _) = ghi_doc_lai(&h, n, CachGhiHinh::Dac);
        let (mut l_thua, mut l_dac, mut khac0) = (0f64, 0f64, 0usize);
        for (i, t) in ten_ghi.iter().enumerate() {
            let vang = v.f32(&format!("ra.hinh.{t}.dac")).unwrap();
            khac0 += vang.chunks_exact(3).filter(|c| c.iter().any(|&x| x != 0.0)).count();
            l_thua = l_thua.max(lech(&thua[i], &vang));
            l_dac = l_dac.max(lech(&dac[i], &vang));
            if let DuLieuHinh::Dac(d) = &dung(&h, n, CachGhiHinh::Dac).unwrap()[i].du_lieu {
                assert_eq!(lech(d, &vang), 0.0, "{ca}: Dac phải trùng bit Python");
            }
        }
        let tran = 1.1 * khac0 as f64 * 16.0;
        println!("DO hinh_thua_{ca}={l_thua:.3e}");
        println!("DO hinh_dac_{ca}={l_dac:.3e}");
        println!("DO hinh_co_{ca}={co} (trần {tran:.0} B, {} nút gạt, {khac0} đỉnh khác 0)", h.len());
        assert!(l_thua <= 1e-7 && l_dac == 0.0, "{ca}: thưa {l_thua} đặc {l_dac}");
        assert!(co as f64 <= tran, "{ca}: cỡ {co} > {tran}");
        assert!(dung(&h, n, CachGhiHinh::Bo).unwrap().is_empty());
        da_chay += 1;
    }
    println!("đã chạy {da_chay}/{} ca", CA.len());
    assert_eq!(da_chay, CA.len());
}

fn h(ten: &str, chi_so: &[u32], delta: &[Vec3]) -> Hinh {
    Hinh { ten: ten.into(), chi_so: chi_so.to_vec(), delta: delta.to_vec() }
}

#[test]
fn bo_dinh_0_va_kiem_loi() {
    let d = Vec3::new(0.0, 0.01, 0.0);
    // Đỉnh delta 0 bị bỏ; nút gạt toàn 0 → một phần tử (0, 0).
    let hx = dung(&[h("a", &[1, 3, 5], &[d, Vec3::ZERO, d]), h("b", &[2], &[Vec3::ZERO])], 6, CachGhiHinh::Thua).unwrap();
    assert_eq!(hx[0].du_lieu, DuLieuHinh::Thua { chi_so: vec![1, 5], delta: vec![d, d] });
    assert_eq!(hx[1].du_lieu, DuLieuHinh::Thua { chi_so: vec![0], delta: vec![Vec3::ZERO] });
    let (doc, _) = ghi_doc_lai(&[h("b", &[2], &[Vec3::ZERO])], 6, CachGhiHinh::Thua);
    assert_eq!(doc[0], vec![Vec3::ZERO; 6]);
    let sai = |r: Result<_, LoiXuat>| assert!(matches!(r, Err(LoiXuat::DauVaoSai(_))));
    sai(dung(&[h("a", &[6], &[d])], 6, CachGhiHinh::Thua));
    sai(dung(&[h("a", &[2, 2], &[d, d])], 6, CachGhiHinh::Dac));
    sai(dung(&[h("a", &[1], &[d, d])], 6, CachGhiHinh::Thua));
    sai(dung(&[h("a", &[1], &[d]), h("a", &[2], &[d])], 6, CachGhiHinh::Thua));
    sai(dung(&[h("a", &[1], &[Vec3::NAN])], 6, CachGhiHinh::Thua));
    assert!(matches!(extras(&["x".into(), "x".into()]), Err(LoiXuat::DauVaoSai(_))));
    assert!(dung(&[h("a", &[9], &[d])], 6, CachGhiHinh::Bo).unwrap().is_empty());
}
