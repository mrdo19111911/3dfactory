//! DA-3.15: nền cắt k = 6 do PYTHON sinh (`vang_py/_sinh_da_do_nen_luat.py`, chép luật `xuong_da::cat_k`) — trọng số
//! sau cắt của Python (`ra.da_cat.*` trong golden `nen_antonia_phu_k6`) = Rust `cat_k_chi_tiet` tới làm tròn f32.
//! Đầu vào cả hai bên: khung phụ + da phụ golden `phu_antonia_f32` (đúng đầu vào Python đã dùng); thêm: da phụ do Rust
//! `them_chuoi` dựng (đầu vào thật của cổng) cũng cho cùng kết quả cắt.

mod chung_cong;

use xuong_do_da::nen_o::NEN_K;
use xuong_kieu::kieu::*;

/// (con_tro, xuong, trong_so) của da `tien_to` trong golden `g`.
fn da_tu(g: &xuong_vang::kieu::Vang, tien_to: &str) -> Da {
    let u = |k: &str| g.i64(&format!("{tien_to}.{k}")).unwrap().into_iter().map(|x| x as u32).collect::<Vec<u32>>();
    Da { con_tro: u("con_tro"), xuong: u("xuong"), trong_so: g.f32(&format!("{tien_to}.trong_so")).unwrap() }
}

/// Khung phụ 174 xương của golden `phu_antonia_f32`.
fn khung_phu(g: &xuong_vang::kieu::Vang) -> BoKhung {
    let k = "ra.khung_phu";
    let (ten, cha, lop) = (g.chuoi(&format!("{k}.ten")).unwrap(), g.i64(&format!("{k}.cha")).unwrap(), g.chuoi(&format!("{k}.lop")).unwrap());
    let (nghi, dai) = (g.mat4(&format!("{k}.nghi")).unwrap(), g.f64(&format!("{k}.dai")).unwrap());
    let xs = (0..ten.len())
        .map(|i| Xuong { ten: ten[i].clone(), cha: usize::try_from(cha[i]).ok(), nghi: nghi[i], dai: dai[i] as f32, lop: LopXuong::tu_ten(&lop[i]).unwrap() })
        .collect();
    BoKhung::moi(xs, Vec::new()).unwrap()
}

/// (cùng cấu trúc hàng?, |Δw| lớn nhất).
fn so_da(a: &Da, b: &Da) -> (bool, f32) {
    let cung = a.con_tro == b.con_tro && a.xuong == b.xuong;
    let lech = a.trong_so.iter().zip(&b.trong_so).map(|(x, y)| (x - y).abs()).fold(0.0, f32::max);
    (cung, lech)
}

#[test]
fn cat_k6_python_trung_rust() {
    assert_eq!(NEN_K, 6);
    let g = xuong_vang::nap::nap("da", "phu_antonia_f32").unwrap().expect("thiếu golden phu_antonia_f32");
    let n = xuong_vang::nap::nap("da", "nen_antonia_phu_k6").unwrap().expect("thiếu golden nen_antonia_phu_k6");
    let (kh, da) = (khung_phu(&g), da_tu(&g, "ra.da_phu"));
    let py = da_tu(&n, "ra.da_cat");
    let (rs, tk) = xuong_da::cat_k::cat_k_chi_tiet(&da, &kh, NEN_K);
    let (cung, lech) = so_da(&rs, &py);
    let bo_py = n.f64("ra.chung.w_bo_max").unwrap()[0];
    println!("cắt k=6: Rust vs Python cùng cấu trúc hàng = {cung}, |Δw| lớn nhất {lech:.3e}; w bỏ Rust {:.6} Python {bo_py:.6}", tk.bo_max);
    assert!(cung && lech <= 1e-6, "lệch {lech:e}");
    assert!((tk.bo_max as f64 - bo_py).abs() <= 1e-6);
    // Đầu vào thật của cổng: xương phụ Rust dựng trên Antonia
    let nvp = xuong_phu::chuoi::them_chuoi(&chung_cong::antonia(), &xuong_phu::chuoi::mac_dinh()).unwrap();
    let (rs2, _) = xuong_da::cat_k::cat_k_chi_tiet(nvp.da.as_ref().unwrap(), &nvp.khung, NEN_K);
    let (cung2, lech2) = so_da(&rs2, &py);
    let (cung_vao, lech_vao) = so_da(nvp.da.as_ref().unwrap(), &da);
    println!("da phụ Rust them_chuoi vs golden: cùng cấu trúc {cung_vao}, |Δw| {lech_vao:.3e}; cắt: cùng {cung2}, |Δw| {lech2:.3e}");
    assert!(cung2 && lech2 <= 1e-5, "cắt trên da Rust lệch {lech2:e}");
}
