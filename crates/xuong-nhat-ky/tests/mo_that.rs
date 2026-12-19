//! `mo` thật (tiến trình riêng): tạo đúng tệp, dòng đầu có giờ UTC, `buoc!` ghi được, 10 000 dòng < 0,5 s.
use std::time::Instant;

#[test]
fn mo_va_ghi_10000_dong() {
    let thu_muc = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("nhat_ky_mo_{}", std::process::id()));
    assert!(xuong_nhat_ky::duong().is_none());
    let p = xuong_nhat_ky::mo(&thu_muc).expect("phải mở được");
    let ten = p.file_name().unwrap().to_str().unwrap().to_string();
    assert!(ten.starts_with("buoc_") && ten.ends_with(&format!("_{}.log", std::process::id())), "{ten}");
    assert_eq!(xuong_nhat_ky::mo(&thu_muc), Some(p.clone()), "gọi lại không mở tệp mới");
    let t = Instant::now();
    for i in 0..10_000 {
        xuong_nhat_ky::buoc!("lenh", "DatTach cu={:?} moi={:?} i={}", false, true, i);
    }
    let s = t.elapsed().as_secs_f64();
    println!("ghi 10000 dòng: {s:.3} s");
    assert!(s < 0.5, "ghi 10 000 dòng mất {s:.3} s");
    let nd = std::fs::read_to_string(&p).unwrap();
    let dong: Vec<&str> = nd.lines().collect();
    assert_eq!(dong.len(), 10_001);
    assert!(dong[0].contains("[nhat_ky] mở nhật ký") && dong[0].contains("(UTC 20"), "{}", dong[0]);
    assert!(dong[10_000].ends_with("[lenh] DatTach cu=false moi=true i=9999"));
}
