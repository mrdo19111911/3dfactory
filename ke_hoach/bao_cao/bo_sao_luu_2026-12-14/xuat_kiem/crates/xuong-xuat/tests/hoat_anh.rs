//! XUAT-2.8: hoạt ảnh. So đáp án `xuong/vang/xuat/*.npz` (khoá `vao.cd<i>.*`, `vao.khung.*`, `ra.ha<i>.*`) đủ 11 ca:
//! số kênh, xương có kênh, giá trị ≤ 1e-6 (q ≡ −q cả kênh), cùng bán cầu, một trục thời gian, thứ tự kênh JSON.

use serde_json::json;
use std::collections::BTreeMap;
use xuong_glb::kieu::BoDem;
use xuong_kieu::kieu::{BoKhung, ChuyenDong, LopXuong, Quat, Xuong};
use xuong_vang::kieu::Vang;
use xuong_vang::nap::nap;
use xuong_xuat::hoat_anh::{cung_ban_cau, dung, ghi};
use xuong_xuat::kieu::{HoatAnhXuat, LoiXuat};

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

fn khung_tu_vang(v: &Vang) -> BoKhung {
    let (ten, cha, nghi, dai) =
        (v.chuoi("vao.khung.ten").unwrap(), v.i64("vao.khung.cha").unwrap(), v.mat4("vao.khung.nghi").unwrap(), v.f64("vao.khung.dai").unwrap());
    let xs = (0..ten.len())
        .map(|i| Xuong { ten: ten[i].clone(), cha: (cha[i] >= 0).then_some(cha[i] as usize), nghi: nghi[i], dai: dai[i] as f32, lop: LopXuong::Chinh })
        .collect();
    BoKhung::moi(xs, Vec::new()).unwrap()
}

fn cd_tu_vang(v: &Vang, i: usize) -> ChuyenDong {
    let k = |s: &str| format!("vao.cd{i}.{s}");
    let hinh_xoay = v.hinh(&k("xoay")).unwrap();
    let hinh = v.chuoi(&k("hinh_ten")).unwrap_or_default().into_iter()
        .map(|t| { let g = v.f64(&k(&format!("hinh.{t}"))).unwrap().into_iter().map(|x| x as f32).collect(); (t, g) })
        .collect();
    ChuyenDong {
        ten: v.chuoi(&k("ten")).unwrap()[0].clone(),
        fps: v.f64(&k("fps")).unwrap()[0] as f32,
        so_khung: hinh_xoay[0],
        so_xuong: hinh_xoay[1],
        xoay: v.quat(&k("xoay")).unwrap(),
        tinh_tien: v.vec3(&k("tinh_tien")).unwrap(),
        hinh,
        lap: v.i64(&k("lap")).unwrap()[0] != 0,
        meta: BTreeMap::new(),
    }
}

/// So một animation với golden; trả (lệch xoay, lệch tịnh tiến, lệch weights).
fn so_mot(v: &Vang, i: usize, ha: &HoatAnhXuat, ca: &str) -> (f64, f64, f64) {
    let k = |s: &str| format!("ra.ha{i}.{s}");
    let so = |s: &str| v.i64(&k(s)).unwrap()[0] as u32;
    let tk = &ha.thong_ke;
    assert_eq!((tk.kenh_xoay, tk.kenh_tinh_tien, tk.kenh_hinh), (so("so_kenh_xoay"), so("so_kenh_tinh_tien"), so("so_kenh_hinh")), "{ca} ha{i}: số kênh");
    assert_eq!(ha.ten, v.chuoi(&k("ten")).unwrap()[0], "{ca} ha{i}: tên");
    assert_eq!(ha.thoi_gian, v.f32(&k("t")).unwrap(), "{ca} ha{i}: trục thời gian");
    let xuong = |s: &str| v.i64(&k(s)).unwrap().into_iter().map(|x| x as u32).collect::<Vec<_>>();
    assert_eq!(ha.xoay.iter().map(|x| x.0).collect::<Vec<_>>(), xuong("xoay.xuong"), "{ca} ha{i}: xương xoay");
    assert_eq!(ha.tinh_tien.iter().map(|x| x.0).collect::<Vec<_>>(), xuong("tinh_tien.xuong"), "{ca} ha{i}: xương tịnh tiến");
    let f = ha.thoi_gian.len();
    let (gx, gt) = (v.f64(&k("xoay.gia_tri")).unwrap(), v.f64(&k("tinh_tien.gia_tri")).unwrap());
    let (mut lx, mut lt, mut lw) = (0f64, 0f64, 0f64);
    for (c, (_, q)) in ha.xoay.iter().enumerate() {
        let g = &gx[c * f * 4..(c + 1) * f * 4];
        let dau = if (0..4).map(|j| q[0].to_array()[j] as f64 * g[j]).sum::<f64>() < 0.0 { -1.0 } else { 1.0 };
        for (fi, qq) in q.iter().enumerate() {
            for (j, x) in qq.to_array().into_iter().enumerate() {
                lx = lx.max((dau * x as f64 - g[fi * 4 + j]).abs());
            }
            if fi > 0 {
                assert!(qq.dot(q[fi - 1]) >= 0.0, "{ca} ha{i}: kênh {c} lật bán cầu ở khung {fi}");
            }
        }
    }
    for (c, (_, t)) in ha.tinh_tien.iter().enumerate() {
        for (fi, tt) in t.iter().enumerate() {
            for (j, x) in tt.to_array().into_iter().enumerate() {
                lt = lt.max((x as f64 - gt[(c * f + fi) * 3 + j]).abs());
            }
        }
    }
    if let Some(w) = &ha.hinh {
        let g = v.f64(&k("hinh.gia_tri")).unwrap();
        assert_eq!(w.len(), g.len(), "{ca} ha{i}: cỡ weights");
        lw = w.iter().zip(&g).fold(0f64, |m, (&a, &b)| m.max((a as f64 - b).abs()));
    }
    (lx, lt, lw)
}

/// Ghi JSON, kiểm thứ tự kênh (loại + nút) như GLB Python và mọi sampler chung một accessor thời gian.
fn so_json(v: &Vang, i: usize, ha: &HoatAnhXuat, ca: &str) {
    let nut_luoi = v.i64("ra.nut.luoi").unwrap()[0] as u32;
    let mut dem = BoDem::moi();
    let j = ghi(&mut dem, ha, nut_luoi).unwrap();
    let ch = j["channels"].as_array().unwrap();
    let loai: Vec<&str> = ch.iter().map(|c| c["target"]["path"].as_str().unwrap()).collect();
    let nut: Vec<i64> = ch.iter().map(|c| c["target"]["node"].as_i64().unwrap()).collect();
    assert_eq!(loai, v.chuoi(&format!("ra.ha{i}.kenh.loai")).unwrap(), "{ca} ha{i}: loại kênh");
    assert_eq!(nut, v.i64(&format!("ra.ha{i}.kenh.nut")).unwrap(), "{ca} ha{i}: nút kênh");
    let vao: Vec<&serde_json::Value> = j["samplers"].as_array().unwrap().iter().map(|s| &s["input"]).collect();
    assert!(vao.iter().all(|x| *x == vao[0]), "{ca} ha{i}: hơn một trục thời gian");
    assert!(j["samplers"].as_array().unwrap().iter().all(|s| s["interpolation"] == "LINEAR"));
}

#[test]
fn khop_golden_moi_ca() {
    let (mut da_chay, mut so_ha) = (0, 0);
    for ca in CA {
        let v = nap("xuat", ca).unwrap().unwrap_or_else(|| panic!("thiếu golden xuat/{ca}"));
        let khung = khung_tu_vang(&v);
        let ten_hinh = v.chuoi("vao.hinh.ten").unwrap_or_default();
        for i in 0..v.i64("vao.cd.so").unwrap()[0] as usize {
            let cd = cd_tu_vang(&v, i);
            let ha = dung(&khung, &cd, &ten_hinh).unwrap();
            let (lx, lt, lw) = so_mot(&v, i, &ha, ca);
            so_json(&v, i, &ha, ca);
            println!("DO hoat_anh_xoay_{ca}_ha{i}={lx:.3e}");
            println!("DO hoat_anh_tinh_tien_{ca}_ha{i}={lt:.3e}");
            println!("DO hoat_anh_hinh_{ca}_ha{i}={lw:.3e}");
            assert!(lx <= 1e-6 && lt <= 1e-6 && lw <= 1e-6, "{ca} ha{i}: lệch {lx} {lt} {lw}");
            so_ha += 1;
        }
        da_chay += 1;
    }
    println!("đã chạy {da_chay}/{} ca, {so_ha} animation", CA.len());
    assert_eq!(da_chay, CA.len());
}

fn khung_2() -> BoKhung {
    let x = |t: &str, cha| Xuong { ten: t.into(), cha, nghi: glam::Mat4::IDENTITY, dai: 0.1, lop: LopXuong::Chinh };
    BoKhung::moi(vec![x("a", None), x("b", Some(0))], vec![]).unwrap()
}

#[test]
fn ban_cau_rong_va_loi() {
    let q = Quat::from_rotation_y(0.3);
    let mut v = vec![q, q, -q, q, q, -q];
    cung_ban_cau(&mut v, 2);
    assert!(v.chunks(2).collect::<Vec<_>>().windows(2).all(|w| w[0][0].dot(w[1][0]) >= 0.0 && w[0][1].dot(w[1][1]) >= 0.0));
    let k = khung_2();
    let mut cd = ChuyenDong::nghi(&k, 3, 30.0, "dung");
    cd.hinh.push(("la".into(), vec![1.0; 3]));
    let ha = dung(&k, &cd, &["x".into()]).unwrap();
    assert_eq!((ha.xoay.len(), ha.xoay[0].0, ha.tinh_tien.len(), ha.hinh.is_none()), (1, 0, 0, true));
    assert_eq!(ha.thong_ke.hinh_bo_qua, vec!["la".to_string()]);
    let mut dem = BoDem::moi();
    assert_eq!(ghi(&mut dem, &ha, 2).unwrap()["channels"], json!([{"sampler": 0, "target": {"node": 0, "path": "rotation"}}]));
    let sai = |r: Result<HoatAnhXuat, LoiXuat>| assert!(matches!(r, Err(LoiXuat::DauVaoSai(_))));
    let mut c = cd.clone();
    c.fps = 0.0;
    sai(dung(&k, &c, &[]));
    let mut c = cd.clone();
    c.so_khung = 0;
    sai(dung(&k, &c, &[]));
    let mut c = cd.clone();
    c.xoay.pop();
    sai(dung(&k, &c, &[]));
    let mut c = cd.clone();
    c.hinh[0].1.pop();
    sai(dung(&k, &c, &["la".into()]));
    sai(dung(&BoKhung::rong(), &cd, &[]));
}
