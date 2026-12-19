//! (1) Bảng ngưỡng P mức A: đúng 22 ô / 32 giá trị đổi; mọi giá trị khác trùng bảng cũ (cũng so với bản sao `.txt`).
use xuong_do_da::kieu::{CapCong, Nguong};
use xuong_do_da::nen_o::{nen_o, nguong_o, BANG};
use xuong_do_da::nguong::{nguong_n, nguong_p_o, BangP};

/// Các trường của một ngưỡng dạng (tên, Option<f64>) để so từng trường.
fn truong(n: &Nguong) -> Vec<(&'static str, Option<f64>)> {
    let u = |x: Option<u32>| x.map(|v| v as f64);
    let f = |x: Option<f32>| x.map(|v| v as f64);
    vec![("v_min", f(n.v_min)), ("v_max", f(n.v_max)), ("r_min", f(n.r_min)), ("lat", u(n.lat_max)), ("xuyen", u(n.xuyen_max)), ("nep", u(n.nep_max)),
         ("gian2", u(n.gian2_max)), ("bep05", u(n.bep05_max)), ("canh_max", f(n.canh_max_max)), ("canh_min", f(n.canh_min_min)),
         ("loi", f(n.loi_max_mm)), ("lom", f(n.lom_min_mm))]
}

/// Đổi mong đợi (viết tay từ đề bài): (trường, cũ, mới).
fn mong(t: &str, v: &str) -> Vec<(&'static str, Option<f64>, Option<f64>)> {
    let ngon_dai = ["Index", "Middle", "Ring", "Little"].iter().any(|g| v.ends_with(&format!("{g}Proximal")));
    match t {
        "nam_tay" if ngon_dai => vec![("lat", Some(0.0), Some(4.0))],
        "nam_tay" if v.ends_with("ThumbMetacarpal") => vec![("lat", Some(0.0), Some(1.0))],
        "nam_tay" if v.ends_with("ThumbProximal") => vec![("v_max", Some(1.05), Some(1.25)), ("loi", Some(2.0), Some(4.0))],
        "khuyu_120" if v.ends_with("LowerArm") => vec![("lat", Some(5.0), Some(2.0)), ("xuyen", Some(10.0), Some(4.0))],
        "khuyu_140" if v.ends_with("LowerArm") => vec![("lat", Some(10.0), Some(2.0)), ("xuyen", Some(20.0), Some(4.0))],
        "vai_90" | "vai_150" if v.ends_with("UpperArm") => vec![("lat", None, Some(0.0))],
        "goi_120" if v.ends_with("LowerLeg") => vec![("xuyen", None, Some(2.0)), ("loi", None, Some(7.0)), ("lom", None, Some(-4.0))],
        _ => vec![],
    }
}

fn gan(a: Option<f64>, b: Option<f64>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(x), Some(y)) => (x - y).abs() < 1e-6,
        _ => false,
    }
}

#[test]
fn k1_hai_muoi_hai_o() {
    let (mut o_doi, mut tr_doi) = (Vec::new(), 0);
    for o in BANG.iter() {
        let (cu, moi) = (truong(&nguong_p_o(BangP::Cu, o.tu_the, o.vung)), truong(&nguong_p_o(BangP::Moi, o.tu_the, o.vung)));
        let mg = mong(o.tu_the, o.vung);
        let mut thuc = Vec::new();
        for ((ten, a), (_, b)) in cu.iter().zip(&moi) {
            if !gan(*a, *b) {
                thuc.push((*ten, *a, *b));
            }
        }
        assert_eq!(thuc.len(), mg.len(), "{} {}: đổi {thuc:?} mong {mg:?}", o.tu_the, o.vung);
        for (t, m) in thuc.iter().zip(&mg) {
            assert!(t.0 == m.0 && gan(t.1, m.1) && gan(t.2, m.2), "{} {}: thực {t:?} mong {m:?}", o.tu_the, o.vung);
        }
        if !thuc.is_empty() {
            o_doi.push(format!("{}/{}", o.tu_the, o.vung));
            tr_doi += thuc.len();
        }
        assert_eq!(truong(&nguong_o(o.tu_the, o.vung, CapCong::P)).iter().map(|x| x.1.map(f64::to_bits)).collect::<Vec<_>>(),
                   moi.iter().map(|x| x.1.map(f64::to_bits)).collect::<Vec<_>>(), "mặc định cổng phải là bảng Moi");
        // N không đổi
        assert_eq!(nguong_o(o.tu_the, o.vung, CapCong::N), nguong_n(&nen_o(o.tu_the, o.vung).unwrap()));
    }
    println!("DO k1 số ô đổi = {} ; số giá trị đổi = {tr_doi}\nDO k1 ô: {o_doi:?}", o_doi.len());
    assert_eq!((o_doi.len(), tr_doi), (22, 32));
    // bản sao bảng cũ trùng bang_p.rs byte-by-byte (bảng cũ chưa bị sửa)
    let m = env!("CARGO_MANIFEST_DIR");
    let a = std::fs::read_to_string(format!("{m}/src/nguong/bang_p.rs")).unwrap();
    let b = std::fs::read_to_string(format!("{m}/src/nguong/bang_p_cu_2026-12-12.rs.txt")).unwrap();
    assert_eq!(a.replace("\r\n", "\n"), b.replace("\r\n", "\n"), "bang_p.rs ≠ bản sao bảng cũ");
}
