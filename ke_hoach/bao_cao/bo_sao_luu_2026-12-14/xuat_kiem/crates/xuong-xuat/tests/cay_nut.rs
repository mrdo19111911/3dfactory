//! XUAT-2.2: cây nút xương. So đáp án `xuong/vang/xuat/*.npz` (khoá `vao.khung.*`, `ra.nut.*`) đủ 11 ca:
//! tên + children + scene giống hệt Python, TRS lệch ≤ 1e-6 (q ≡ −q), JSON `nodes` đúng dạng.

use xuong_kieu::kieu::{BoKhung, LopXuong, Mat4, TenVrm, Xuong};
use xuong_vang::kieu::Vang;
use xuong_vang::nap::nap;
use xuong_xuat::cay_nut::{dung, sang_json};
use xuong_xuat::kieu::{BangTen, LoiXuat};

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

#[test]
fn khop_golden_moi_ca() {
    let mut da_chay = 0;
    for ca in CA {
        let v = nap("xuat", ca).unwrap().unwrap_or_else(|| panic!("thiếu golden xuat/{ca}"));
        let khung = khung_tu_vang(&v);
        let cay = dung(&khung, BangTen::Vrm).unwrap();
        let nn = cay.nut.len();
        // Golden có thêm nút lưới ở cuối.
        let ten = v.chuoi("ra.nut.ten").unwrap();
        assert_eq!(ten.len(), nn + 1, "{ca}: số nút");
        for (i, n) in cay.nut.iter().enumerate() {
            assert_eq!(n.ten, ten[i], "{ca}: tên nút {i}");
        }
        let (con_tro, con) = (v.i64("ra.nut.con_tro").unwrap(), v.i64("ra.nut.con").unwrap());
        for (i, n) in cay.nut.iter().enumerate() {
            let vang: Vec<u32> = con[con_tro[i] as usize..con_tro[i + 1] as usize].iter().map(|&x| x as u32).collect();
            assert_eq!(n.con, vang, "{ca}: children nút {i}");
        }
        let luoi = v.i64("ra.nut.luoi").unwrap()[0] as u32;
        let mut scene = cay.goc_scene.clone();
        scene.push(luoi);
        let scene_vang: Vec<u32> = v.i64("ra.nut.goc_scene").unwrap().iter().map(|&x| x as u32).collect();
        assert_eq!(scene, scene_vang, "{ca}: scene");
        assert_eq!(cay.goc_chung.is_some(), v.i64("ra.nut.goc_chung").unwrap()[0] != 0, "{ca}: goc_chung");
        assert_eq!(cay.skeleton(), Some(cay.goc_scene[0]), "{ca}: skeleton");
        let (t, r) = (v.f64("ra.nut.t").unwrap(), v.f64("ra.nut.r").unwrap());
        let (mut lt, mut lr) = (0f64, 0f64);
        for (i, n) in cay.nut.iter().enumerate() {
            let a = n.trs.t.to_array();
            let q = n.trs.r.to_array();
            let dau = if (0..4).map(|j| q[j] as f64 * r[4 * i + j]).sum::<f64>() < 0.0 { -1.0 } else { 1.0 };
            for j in 0..3 {
                lt = lt.max((a[j] as f64 - t[3 * i + j]).abs());
            }
            for j in 0..4 {
                lr = lr.max((dau * q[j] as f64 - r[4 * i + j]).abs());
            }
            assert!(n.trs.s == glam::Vec3::ONE, "{ca}: scale nút {i}");
        }
        println!("DO cay_nut_t_{ca}={lt:.3e}");
        println!("DO cay_nut_r_{ca}={lr:.3e}");
        assert!(lt <= 1e-6 && lr <= 1e-6, "{ca}: TRS lệch t {lt} r {lr}");
        // JSON: tên, children, không scale; goc_chung chỉ name + children.
        let js = sang_json(&cay).unwrap();
        assert_eq!(js.len(), nn);
        for (i, j) in js.iter().enumerate() {
            assert_eq!(j["name"], ten[i].as_str());
            assert!(j.get("scale").is_none());
            let ds = cay.nut[i].con.clone();
            if ds.is_empty() {
                assert!(j.get("children").is_none(), "{ca}: children rỗng không ghi");
            } else {
                assert_eq!(j["children"], serde_json::json!(ds));
            }
            assert_eq!(j.get("translation").is_none(), cay.goc_chung == Some(i as u32), "{ca}: nút {i}");
        }
        da_chay += 1;
    }
    println!("đã chạy {da_chay}/{} ca", CA.len());
    assert_eq!(da_chay, CA.len());
}

fn xuong(ten: &str, cha: Option<usize>, y: f32) -> Xuong {
    Xuong { ten: ten.into(), cha, nghi: Mat4::from_translation(glam::Vec3::new(0.0, y, 0.0)), dai: 0.1, lop: LopXuong::Chinh }
}

#[test]
fn khung_rong_va_bang_unity() {
    assert!(matches!(dung(&BoKhung::rong(), BangTen::Vrm), Err(LoiXuat::DauVaoSai(_))));
    let k = BoKhung::moi(vec![xuong("a", None, 1.0), xuong("b", Some(0), 1.2), xuong("c", Some(0), 1.5)], vec![(TenVrm::Hips, 0), (TenVrm::Spine, 1)]).unwrap();
    let vrm = dung(&k, BangTen::Vrm).unwrap();
    assert_eq!(vrm.nut[0].ten, "a");
    assert_eq!(vrm.nut[0].con, vec![1, 2]);
    assert!((vrm.nut[1].trs.t.y - 0.2).abs() < 1e-6);
    let u = dung(&k, BangTen::Unity).unwrap();
    assert_eq!((u.nut[0].ten.as_str(), u.nut[1].ten.as_str(), u.nut[2].ten.as_str()), ("Hips", "Spine", "c"));
    // Hai gốc → goc_chung ở chỉ số B.
    let k2 = BoKhung::moi(vec![xuong("a", None, 0.0), xuong("b", None, 1.0)], vec![]).unwrap();
    let c2 = dung(&k2, BangTen::Vrm).unwrap();
    assert_eq!((c2.goc_chung, c2.goc_scene.clone(), c2.nut[2].con.clone()), (Some(2), vec![2], vec![0, 1]));
    assert_eq!(sang_json(&c2).unwrap()[2], serde_json::json!({"name": "goc_chung", "children": [0, 1]}));
}
