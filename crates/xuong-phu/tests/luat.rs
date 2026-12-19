//! DA-2.3 — luật mặc định theo tên VRM: Antonia 8 xoắn, 4 bản lề, 4 khớp cầu như Python (`ra.phu_json`);
//! ngón: 30 bản lề / 2 tay khi có 15 đốt/tay.

mod chung_a;

use chung_a as c;
use xuong_kieu::kieu::BoKhung;
use xuong_phu::kieu::LuatPhu;
use xuong_phu::luat::{luat_khop_mac_dinh, luat_ngon_mac_dinh, luat_sua_mac_dinh, luat_xoan_mac_dinh};

/// (tren, duoi) của luật Rust.
fn cap(ds: &[LuatPhu]) -> Vec<(String, Option<String>)> {
    ds.iter().map(|l| (l.tren.clone(), l.duoi.clone())).collect()
}

/// Luật Python từ phu_json: xoắn (tren, nguon ≠ tren), sửa theo `kieu` (None = bản lề, "cau" = khớp cầu).
fn python(json: &str) -> (Vec<(String, Option<String>)>, Vec<(String, Option<String>)>, Vec<(String, Option<String>)>) {
    let xoan = c::muc_json(json, "xoan").iter().map(|m| {
        let (t, n) = (c::chuoi_json(m, "tren")[0].clone(), c::chuoi_json(m, "nguon")[0].clone());
        let d = (n != t).then_some(n);
        (t, d)
    }).collect();
    let sua: Vec<(bool, (String, Option<String>))> = c::muc_json(json, "sua").iter().map(|m| {
        (m.contains("\"kieu\": \"cau\""), (c::chuoi_json(m, "tren")[0].clone(), Some(c::chuoi_json(m, "duoi")[0].clone())))
    }).collect();
    let ban_le = sua.iter().filter(|s| !s.0).map(|s| s.1.clone()).collect();
    let cau = sua.iter().filter(|s| s.0).map(|s| s.1.clone()).collect();
    (xoan, ban_le, cau)
}

fn loai_dung(ds: &[LuatPhu], loai: &str) -> bool {
    ds.iter().all(|l| l.loai == loai)
}

/// `duoi` của mọi luật là con trực tiếp của `tren`.
fn con_truc_tiep(k: &BoKhung, ds: &[LuatPhu]) -> bool {
    ds.iter().all(|l| {
        let d = k.vi_tri(l.duoi.as_deref().unwrap()).unwrap();
        k.xuong[d].cha == k.vi_tri(&l.tren)
    })
}

#[test]
fn antonia_nhu_python() {
    let v = c::nap("phu_antonia");
    let k = c::khung(&v, "vao.khung");
    let (px, pb, pc) = python(&c::phu_json(&v));
    let (x, b, kc) = (luat_xoan_mac_dinh(&k), luat_sua_mac_dinh(&k), luat_khop_mac_dinh(&k));
    println!("DO luat antonia: xoan {} (py {}), ban_le {} (py {}), khop_cau {} (py {})", x.len(), px.len(), b.len(),
             pb.len(), kc.len(), pc.len());
    assert_eq!((x.len(), b.len(), kc.len()), (8, 4, 4));
    assert_eq!(cap(&x), px);
    assert_eq!(cap(&b), pb);
    assert_eq!(cap(&kc), pc);
    assert!(loai_dung(&x, "xoan") && loai_dung(&b, "ban_le") && loai_dung(&kc, "khop_cau"));
    assert!(con_truc_tiep(&k, &b) && con_truc_tiep(&k, &kc));
    let ng = luat_ngon_mac_dinh(&k);
    println!("DO luat antonia ngon: {}", ng.len());
    assert_eq!(ng.len(), 30);
    assert!(loai_dung(&ng, "ngon") && con_truc_tiep(&k, &ng));
}

#[test]
fn gia_nhu_python() {
    for ca in ["phu_ong", "phu_vai", "phu_hang"] {
        let v = c::nap(ca);
        let k = c::khung(&v, "vao.khung");
        let (px, pb, pc) = python(&c::phu_json(&v));
        println!("DO luat {ca}: xoan {} ban_le {} khop_cau(py, sau loc vung tron) {}", px.len(), pb.len(), pc.len());
        assert_eq!(cap(&luat_xoan_mac_dinh(&k)), px, "{ca}");
        assert_eq!(cap(&luat_sua_mac_dinh(&k)), pb, "{ca}");
        // Python bỏ khớp không có vùng trộn khi THÊM; luật mặc định phải chứa mọi khớp Python đã thêm.
        let kc = cap(&luat_khop_mac_dinh(&k));
        assert!(pc.iter().all(|p| kc.contains(p)), "{ca}: {kc:?} ⊉ {pc:?}");
    }
}

#[test]
fn ngon_ban_tay_gia() {
    let nv = xuong_phu::gia::ban_tay_gia(true);
    let ng = luat_ngon_mac_dinh(&nv.khung);
    assert_eq!(ng.len(), 30);
    assert!(con_truc_tiep(&nv.khung, &ng));
    // Một tay: 15.
    assert_eq!(luat_ngon_mac_dinh(&xuong_phu::gia::ban_tay_gia(false).khung).len(), 15);
    // Không có tên VRM → không luật nào.
    let rong = BoKhung::moi(nv.khung.xuong.clone(), vec![]).unwrap();
    assert!(luat_xoan_mac_dinh(&rong).is_empty() && luat_ngon_mac_dinh(&rong).is_empty());
}
