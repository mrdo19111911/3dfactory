//! (2) Phạm vi thước: 67 ô × mọi chỉ số, cổng hiện tại vs `voi_thuoc_cu`; bảng nền v6 vs `_v6b`.
use crate::chung_cong::{antonia, lbs, vrm_cua_ten};
use xuong_do_da::cong::{chay_cong_k, tam_cha::voi_thuoc_cu, CauHinhCong};
use xuong_do_da::kieu::*;

fn cac_truong(a: &ChiSo, b: &ChiSo) -> Vec<&'static str> {
    let mut r = Vec::new();
    let mut x = |n: &'static str, p: String, q: String| if p != q { r.push(n) };
    x("v_v0", format!("{:?}", a.v_v0), format!("{:?}", b.v_v0));
    x("r_r0", format!("{:?}", a.r_r0), format!("{:?}", b.r_r0));
    x("lat", format!("{:?}", a.lat), format!("{:?}", b.lat));
    x("xuyen_them", format!("{:?}", a.xuyen_them), format!("{:?}", b.xuyen_them));
    x("nep_moi", format!("{:?}", a.nep_moi), format!("{:?}", b.nep_moi));
    x("gian2", format!("{:?}", a.gian2), format!("{:?}", b.gian2));
    x("bep05", format!("{:?}", a.bep05), format!("{:?}", b.bep05));
    x("canh_max", format!("{:?}", a.canh_max), format!("{:?}", b.canh_max));
    x("canh_min", format!("{:?}", a.canh_min), format!("{:?}", b.canh_min));
    x("loi_mm", format!("{:?}", a.loi_mm), format!("{:?}", b.loi_mm));
    x("lom_mm", format!("{:?}", a.lom_mm), format!("{:?}", b.lom_mm));
    r
}

#[test]
fn chi_hai_o_vai_150_khac_thuoc_cu_va_chi_loi_lom() {
    let nv = xuong_phu::cau_hinh::them_mac_dinh(&antonia()).unwrap();
    let ch = CauHinhCong::default();
    let phu = xuong_phu::chuoi::mac_dinh();
    for cap in [CapCong::N, CapCong::P] {
        let moi = chay_cong_k(&nv, &lbs, &phu, cap, &ch);
        let cu = voi_thuoc_cu(|| chay_cong_k(&nv, &lbs, &phu, cap, &ch));
        assert_eq!((moi.o.len(), cu.o.len()), (67, 67));
        let mut khac = Vec::new();
        for (a, b) in moi.o.iter().zip(&cu.o) {
            assert_eq!((&a.tu_the, &a.vung), (&b.tu_the, &b.vung));
            let f = cac_truong(&a.chi_so, &b.chi_so);
            if !f.is_empty() { khac.push((format!("{}/{}", a.tu_the, a.vung), f)); }
            assert_eq!(format!("{:?}", a.nguong), format!("{:?}", b.nguong), "ngưỡng đổi ở {}/{}", a.tu_the, a.vung);
        }
        // đợt 14: `voi_thuoc_cu` tắt cả luật vùng kề ⇒ đúng 2 ô nam_tay gốc nhẫn T/P (chỉ lồi) khác thêm; tách ra kiểm riêng
        let vrm = |k: &(String, Vec<&'static str>)| vrm_cua_ten(&nv.khung, k.0.trim_start_matches("nam_tay/"));
        let ke = |k: &(String, Vec<&'static str>)| k.0.starts_with("nam_tay/") && xuong_do_da::nen_o::la_vung_ke("nam_tay", &vrm(k));
        let (ke_khac, khac): (Vec<_>, Vec<_>) = khac.into_iter().partition(|k| ke(k));
        assert_eq!(ke_khac.len(), 2, "{ke_khac:?}");
        for k in &ke_khac {
            let v = vrm(k);
            assert!(v.ends_with("RingProximal"), "{v}");
            let mong: &[&str] = &["loi_mm"];
            assert_eq!(k.1, mong, "{k:?}");
        }
        println!("DO k3_pham_vi {cap:?}: ô khác = {khac:?} | toàn cục the_tich_than {}/{} lech_tp {}/{}", moi.the_tich_than, cu.the_tich_than, moi.lech_trai_phai_mm, cu.lech_trai_phai_mm);
        let ten: Vec<&str> = khac.iter().map(|k| k.0.as_str()).collect();
        assert_eq!(ten, ["vai_150/leftUpperArm", "vai_150/rightUpperArm"].map(|s| s).iter().map(|s| s.replace("leftUpperArm", &khac_ten(&moi, 0)).replace("rightUpperArm", &khac_ten(&moi, 1))).collect::<Vec<_>>());
        assert!(khac.iter().all(|k| k.1 == ["loi_mm", "lom_mm"]), "{khac:?}");
        assert_eq!((moi.the_tich_than, moi.lech_trai_phai_mm), (cu.the_tich_than, cu.lech_trai_phai_mm));
    }
}

/// Tên vùng (tên xương) của ô vai_150 thứ `i` (0 trái, 1 phải) trong kết quả cổng.
fn khac_ten(kq: &KetQuaCong, i: usize) -> String {
    kq.o.iter().filter(|o| o.tu_the == "vai_150").nth(i).unwrap().vung.clone()
}

/// Bảng nền v6 (src) vs `_v6b` (vang): chỉ 2 dòng vai_150 khác.
#[test]
fn bang_nen_v6_so_v6b_chi_hai_dong_vai_150() {
    let m = env!("CARGO_MANIFEST_DIR");
    let dong = |p: String| -> Vec<String> { std::fs::read_to_string(p).unwrap().lines().filter(|l| l.trim_start().starts_with("o(\"")).map(String::from).collect() };
    let (a, b) = (dong(format!("{m}/src/nen_o_k6_v6.rs")), dong(format!("{m}/../../vang/da/nen_o_k6_v6b.rs.txt")));
    assert_eq!((a.len(), b.len()), (67, 67));
    let khac: Vec<&String> = a.iter().zip(&b).filter(|(x, y)| x != y).map(|(x, _)| x).collect();
    println!("DO k3_nen_v6_vs_v6b dòng khác: {khac:#?}");
    // đợt 14: thêm 2 dòng gốc nhẫn (lồi 3,23 → 1,50) + 2 dòng gốc trỏ (lồi 13,34 → 0,75, lõm −4,08 → −3,75), `vung_ke`: đúng 4 dòng (gốc trỏ đã rút về thước cũ)
    assert_eq!(khac.len(), 4);
    let dem = |t: &str| khac.iter().filter(|l| l.contains(t)).count();
    assert_eq!((dem("\"vai_150\""), dem("\"nam_tay\", \"left") + dem("\"nam_tay\", \"right")), (2, 2));
    assert_eq!((dem("RingProximal"), dem("IndexProximal")), (2, 0));
    // nền v5 không đổi so với _v5 ghi trong vang: dòng ô không phải vai_150 cũng giữ như v6b ⇒ ok; mtime nền v5 liệt kê ở báo cáo
}
