//! ÁP NGƯỠNG MỨC P — MỨC A (2026-12-12): A3 (gốc 4 ngón dài lật ≤ 4; thumb.01 lật ≤ 1), A4, A5, A6, A7. A1, A2, mức B KHÔNG áp.
//! - `bang_doi_dung` (nhẹ): từng ngưỡng đổi đúng giá trị, mọi ngưỡng khác trùng bảng cũ (`BangP::Cu`), 67 ô.
//! - `p_cu_moi` (nặng): trong MỘT lần chạy, P /67 bảng cũ vs mới cho APP, APP_E, APP_E_CAI + ô đổi trạng thái; N + toàn cục không đổi.
//! - `pha_thu_moi` (nặng): phá thử lưới thật, bảng mới phải bắt.
//! Chạy: `cargo test -p xuong-do-da --release --test nguong_a -- --ignored --nocapture --test-threads=1` (+ `bang_doi_dung` không cần --ignored).
#![allow(dead_code)]

mod chung_cong;
#[path = "kiem_nguong/bang.rs"]
mod bang;
#[path = "kiem_nguong/ctx.rs"]
mod ctx;
#[path = "kiem_nguong/pha.rs"]
mod pha;
#[path = "kiem_nguong/pha_xuyen.rs"]
mod pha_xuyen;
#[path = "nguong_a/pha_a.rs"]
mod pha_a;

use chung_cong::{antonia, lbs};
use std::fmt::Write;
use xuong_do_da::cong::{ban_kinh_vung::ti_le_co, cat::cat_nhan_vat, chay_cong_k, CauHinhCong};
use xuong_do_da::kieu::*;
use xuong_do_da::nen_o::{nen_o, nguong_chung_o, nguong_o, BANG};
use xuong_do_da::nguong::{kiem, nguong, nguong_chung, nguong_n, nguong_p_o, nhan_mm, BangP};
use xuong_kieu::kieu::*;
use xuong_phu::kieu::XuongPhu;

fn app_ngon(app: &NhanVat, cai: bool) -> NhanVat {
    use xuong_phu::ngon::{CauHinhNgon, CauHinhNgon2};
    use xuong_phu::ngon_cai::{them_vao, CauHinhNgonCai};
    let co_so = CauHinhNgon2 { ngon: CauHinhNgon::GOC_GON, ..Default::default() };
    let ch = if cai { CauHinhNgonCai { co_so, ..CauHinhNgonCai::DE_XUAT_CAI } } else { CauHinhNgonCai { co_so, ..Default::default() } };
    them_vao(app, &ch).expect("ngón")
}

/// Ngưỡng MONG ĐỢI của ô sau mức A: bảng cũ + đúng các thay đổi A3–A7 (viết tay, độc lập với `ap_a.rs`).
fn mong(t: &str, v: &str, cu: &Nguong) -> Nguong {
    let mut n = cu.clone();
    let ngon_dai = ["Index", "Middle", "Ring", "Little"].iter().any(|g| v.ends_with(&format!("{g}Proximal")));
    match (t, v) {
        ("nam_tay", _) if ngon_dai => n.lat_max = Some(4),
        ("nam_tay", "leftThumbMetacarpal" | "rightThumbMetacarpal") => n.lat_max = Some(1),
        ("nam_tay", "leftThumbProximal" | "rightThumbProximal") => (n.v_max, n.loi_max_mm) = (Some(1.25), Some(4.0)),
        ("khuyu_120" | "khuyu_140", "leftLowerArm" | "rightLowerArm") => (n.lat_max, n.xuyen_max) = (Some(2), Some(4)),
        ("vai_90" | "vai_150", "leftUpperArm" | "rightUpperArm") => n.lat_max = Some(0),
        ("goi_120", "leftLowerLeg" | "rightLowerLeg") => (n.xuyen_max, n.loi_max_mm, n.lom_min_mm) = (Some(2), Some(7.0), Some(-4.0)),
        _ => {}
    }
    n
}

#[test]
fn bang_doi_dung() {
    let (mut doi, mut tong) = (0, 0);
    for o in BANG.iter() {
        let cu = nguong_p_o(BangP::Cu, o.tu_the, o.vung);
        assert_eq!(cu, nguong(o.tu_the, CapCong::P), "{} {}: bảng cũ ≠ nguong(P) theo tư thế", o.tu_the, o.vung);
        let moi = nguong_p_o(BangP::Moi, o.tu_the, o.vung);
        assert_eq!(moi, mong(o.tu_the, o.vung, &cu), "{} {}", o.tu_the, o.vung);
        assert_eq!(nguong_o(o.tu_the, o.vung, CapCong::P), moi, "mặc định của cổng phải là bảng mới");
        tong += 1;
        doi += (moi != cu) as u32;
    }
    assert_eq!(tong, 67);
    // 8 gốc ngón dài + 2 thumb.01 + 2 thumb.02 + 4 khuỷu + 4 vai + 2 gối = 22 ô đổi
    assert_eq!(doi, 22);
    // A1, A2 giữ cũ
    let g = nguong_p_o(BangP::Moi, "ngoi_xom", "leftUpperLeg");
    assert_eq!((g.bep05_max, g.lat_max, g.xuyen_max), (Some(60), Some(20), Some(30)));
    let v = nguong_p_o(BangP::Moi, "vai_150", "leftUpperArm");
    assert_eq!((v.bep05_max, v.canh_min_min, v.canh_max_max), (Some(37), Some(0.43), Some(3.0)));
}

fn mot(ma: &str, nv: &NhanVat, phu: &[Box<dyn XuongPhu>], md: &mut String) {
    let ch = CauHinhCong::default();
    let nvk = cat_nhan_vat(nv, ch.k);
    let s = ti_le_co(&nvk.dinh);
    // cổng ghi tên XƯƠNG của vùng; ngưỡng tra theo tên VRM
    let vrm = |x: &str| nvk.khung.xuong.iter().position(|b| b.ten == x).and_then(|i| nvk.khung.vrm_cua(i)).map(|t| t.ten().to_string()).expect("vrm");
    let cong = chay_cong_k(nv, &lbs, phu, CapCong::P, &ch);
    let (mut cu_ok, mut moi_ok) = (0, 0);
    let _ = writeln!(md, "\n### {ma}\n\n| ô | trượt CŨ | trượt MỚI |\n|---|---|---|");
    for o in &cong.o {
        let v = vrm(&o.vung);
        let cu = kiem(&o.chi_so, &nhan_mm(&nguong_p_o(BangP::Cu, &o.tu_the, &v), s));
        let moi = kiem(&o.chi_so, &nhan_mm(&nguong_p_o(BangP::Moi, &o.tu_the, &v), s));
        assert_eq!(moi, o.truot, "{ma} {} {}: bảng mới ≠ cổng", o.tu_the, o.vung);
        cu_ok += cu.is_empty() as u32;
        moi_ok += moi.is_empty() as u32;
        if cu.is_empty() != moi.is_empty() {
            let _ = writeln!(md, "| {}/{} | {:?} | {:?} |", o.tu_the, o.vung, cu, moi);
        }
    }
    let _ = writeln!(md, "\n**{ma}: P cũ {cu_ok}/67 → mới {moi_ok}/67**; toàn cục trượt {:?}", cong.chung.truot);
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture --test-threads=1"]
fn p_cu_moi() {
    let goc = antonia();
    let phu = xuong_phu::chuoi::mac_dinh();
    let app = xuong_phu::cau_hinh::them_mac_dinh(&goc).expect("mặc định");
    let mut md = String::from("## P /67 bảng cũ vs mới (cùng một lần chạy)\n");
    mot("APP", &app, &phu, &mut md);
    mot("APP_E", &app_ngon(&app, false), &phu, &mut md);
    mot("APP_E_CAI", &app_ngon(&app, true), &phu, &mut md);
    // N + toàn cục không đổi: ngưỡng N = luật N trên nền (không phụ thuộc bảng P), toàn cục P giữ hằng số cũ
    for o in BANG.iter() {
        assert_eq!(nguong_o(o.tu_the, o.vung, CapCong::N), nguong_n(&nen_o(o.tu_the, o.vung).unwrap()), "N {} {}", o.tu_the, o.vung);
    }
    assert_eq!(nguong_chung_o(CapCong::P).the_tich_than, nguong_chung(CapCong::P).the_tich_than);
    let g = nguong_chung(CapCong::P);
    assert_eq!((g.lech_trai_phai_mm, g.the_tich_than, g.cat_k_w_max, g.cat_k_lech_mm), (Some(0.05), Some(0.02), Some(0.05), Some(1.0)));
    let n = chay_cong_k(&app, &lbs, &phu, CapCong::N, &CauHinhCong::default());
    let _ = writeln!(md, "\nN /67 (APP, ngưỡng không đổi): {}/67; toàn cục N trượt {:?}", n.o.iter().filter(|o| o.truot.is_empty()).count(), n.chung.truot);
    println!("{md}");
    if let Ok(p) = std::env::var("NA_MD") {
        std::fs::write(p, md).expect("ghi");
    }
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture --test-threads=1"]
fn pha_thu_moi() {
    let goc = antonia();
    let phu = xuong_phu::chuoi::mac_dinh();
    let app = xuong_phu::cau_hinh::them_mac_dinh(&goc).expect("mặc định");
    let cx = ctx::Ctx::moi(&app_ngon(&app, false), &lbs, &phu);
    let cai = ctx::Ctx::moi(&app_ngon(&app, true), &lbs, &phu);
    let mut s = String::from("## Phá thử bảng mới (BẮT = chỉ số vừa đạt → trượt)\n\n| phép | số vị trí | bảng CŨ | bảng MỚI | ghi chú |\n|---|---|---|---|---|\n");
    // (b) lật 5 tam giác
    for (c, t, v, n) in [(&cx, "khuyu_140", "leftLowerArm", 5), (&cx, "khuyu_140", "rightLowerArm", 5), (&cx, "vai_150", "leftUpperArm", 5), (&cx, "vai_150", "rightUpperArm", 5),
        (&cx, "vai_90", "leftUpperArm", 5), (&cx, "khuyu_120", "leftLowerArm", 5)] {
        let (d, so, g) = pha_a::lat(c, t, v, n, 6);
        assert_eq!(d.moi[2], 0, "{t} {v}: lật {n} lọt bảng mới");
        pha_a::dong(&mut s, &format!("lật {n} tam giác {t}/{v}"), d, so, &format!("lật nền {g}"));
    }
    for v in ["leftIndexProximal", "leftMiddleProximal", "leftRingProximal", "leftLittleProximal", "rightIndexProximal"] {
        let (d, so, g) = pha_a::lat(&cai, "nam_tay", v, 5, 4);
        pha_a::dong(&mut s, &format!("lật 5 tam giác nam_tay/{v} (gốc ngón dài ≤ 4)"), d, so, &format!("lật nền {g}"));
    }
    for n in [20, 40] {
        for v in ["leftThumbMetacarpal", "rightThumbMetacarpal"] {
            let (d, so, g) = pha_a::lat(&cai, "nam_tay", v, n, 4);
            assert_eq!(d.moi[2], 0, "thumb.01 lật {n} lọt");
            pha_a::dong(&mut s, &format!("lật {n} tam giác nam_tay/{v} (thumb.01 ≤ 1)"), d, so, &format!("lật nền {g}"));
        }
    }
    // (c) cẳng xuyên đùi gối 120
    for (n, dep) in [(5, 10.0), (10, 5.0), (20, 20.0)] {
        let (d, so) = pha_a::xuyen(&cx, "goi_120", "leftLowerLeg", n, dep, 4);
        pha_a::dong(&mut s, &format!("cẳng xuyên đùi: mảng {n}, sâu {dep} mm, goi_120/leftLowerLeg"), d, so, "");
    }
    // (d) phồng 8 mm / lõm 6 mm ở gối 120 (12 tâm, 2 bên); lõm ≥ −4 chưa ai kiểm — báo trung thực
    for v in ["leftLowerLeg", "rightLowerLeg"] {
        for (a, p, ten) in [(8.0, "loi", "phồng 8 mm"), (6.0, "loi", "phồng 6 mm"), (-6.0, "lom", "lõm 6 mm"), (-9.0, "lom", "lõm 9 mm")] {
            let (d, so, cuc) = pha_a::phong(&cx, "goi_120", v, a, 12, p);
            if a == 8.0 {
                assert!(d.moi[2] <= d.cu[2], "phồng 8 mm: bảng mới tệ hơn cũ");
            }
            pha_a::dong(&mut s, &format!("{ten} goi_120/{v}"), d, so, &format!("cực trị đo {cuc:.2} mm"));
        }
    }
    // thumb.02: phồng làm V > 1,25
    for a in [2.0, 3.0, 5.0, 8.0] {
        let (d, so, cuc) = pha_a::phong(&cai, "nam_tay", "leftThumbProximal", a, 8, "v_");
        pha_a::dong(&mut s, &format!("phồng {a} mm thumb.02 (V max 1,25)"), d, so, &format!("V cực đại {cuc:.3}"));
    }
    println!("{s}");
    if let Ok(p) = std::env::var("NA_PHA_MD") {
        std::fs::write(p, s).expect("ghi");
    }
}
