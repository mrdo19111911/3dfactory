//! N-6 (d): `XUONG_NHAT_KY=0` → `mo` trả None, không tạo tệp (tiến trình riêng nên đặt biến môi trường không đua bài khác).
#[test]
fn tat_bang_bien_moi_truong() {
    let thu_muc = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("nhat_ky_tat_{}", std::process::id()));
    std::env::set_var("XUONG_NHAT_KY", "0");
    assert_eq!(xuong_nhat_ky::mo(&thu_muc), None);
    xuong_nhat_ky::buoc!("lenh", "không được ghi {}", 1);
    assert!(!thu_muc.exists(), "không được tạo thư mục / tệp");
    assert_eq!(xuong_nhat_ky::duong(), None);
}
