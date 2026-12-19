//! N-6 (e): chưa `mo` → `buoc!` không ghi gì, `duong()` = None.
#[test]
fn chua_mo_khong_ghi() {
    xuong_nhat_ky::buoc!("lenh", "không ai nghe {}", 42);
    xuong_nhat_ky::xa_lap();
    assert_eq!(xuong_nhat_ky::duong(), None);
}
