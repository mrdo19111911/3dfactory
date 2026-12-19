//! MỐC B0 (trước khi dời mã đèn): băm văn bản WGSL ĐÃ GHÉP (bản nhúng) của mọi ống vẽ dùng `chung.wgsl`.
//! Sau khi dời, hằng số KHÔNG được đổi. In số mới: `XUONG_IN_MOC=1 cargo test ... -- --nocapture`.
use xuong_ve::bang_vl::{ghep_wgsl, TAT_CA};
use xuong_ve::nen;

/// FNV-1a 64 bit.
fn fnv(s: &str) -> u64 {
    s.bytes().fold(0xcbf29ce484222325, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3))
}

/// (tên, độ dài byte, FNV-1a 64).
const MOC: [(&str, usize, u64); 7] = [
    ("don", 8698, 0xbb7df34cdeb737c1),
    ("da", 15212, 0xd4b2f8b5b3fbe322),
    ("toc_soi", 12514, 0x59550b3adf237797),
    ("toc_the", 15109, 0xa20e3c8384350086),
    ("vai", 10871, 0x3dc6e87b6be8f48a),
    ("mat", 15439, 0xb4e95048b40c7648),
    ("nen", 11711, 0x76265c55c3df78bd),
];

#[test]
fn wgsl_ghep_trung_moc() {
    let mut ds: Vec<(String, String)> = TAT_CA.iter().map(|m| (m.ten.to_string(), ghep_wgsl(m))).collect();
    ds.push(("nen".into(), nen::ghep_wgsl()));
    if std::env::var("XUONG_IN_MOC").is_ok() {
        for (t, s) in &ds {
            println!("    (\"{t}\", {}, 0x{:016x}),", s.len(), fnv(s));
        }
    }
    assert_eq!(ds.len(), MOC.len());
    for (t, s) in &ds {
        let (_, n, h) = *MOC.iter().find(|m| m.0 == t).unwrap_or_else(|| panic!("ống lạ {t}"));
        assert_eq!((s.len(), fnv(s)), (n, h), "ống {t}: văn bản ghép đổi");
    }
}
