//! Test kho gói lúc chạy (bổ sung `kho.rs`): gói vắng một nhịp chưa mất, hỏng kiểu khác báo lại, che gói nhúng, tệp
//! quá lớn, thư mục loại xuất hiện sau; và luật tên chung `kiem_ten`. Dữ liệu giả `so=<số nguyên>`.
use std::fs;
use std::path::PathBuf;
use xuong_goi::{kiem_ten, Kho, ThayDoi, TEN_TOI_DA, TOI_DA_BYTE};

fn doc_so(_ma: &str, nd: &str) -> Result<i32, String> {
    nd.trim().strip_prefix("so=").and_then(|s| s.parse().ok()).ok_or_else(|| "không phải so=<số>".to_string())
}

/// Thư mục tạm xoá khi xong (kể cả khi test hỏng).
struct Tam(PathBuf);
impl Tam {
    fn moi(ten: &str) -> Tam {
        let d = std::env::temp_dir().join(format!("xuong_goi_chay_{}_{}", std::process::id(), ten));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        Tam(d)
    }
    /// Ghi `<goc>/an/<ma>/goi.toml`.
    fn ghi(&self, ma: &str, nd: impl AsRef<[u8]>) {
        let d = self.0.join("an").join(ma);
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("goi.toml"), nd).unwrap();
    }
    fn xoa(&self, ma: &str) {
        fs::remove_file(self.0.join("an").join(ma).join("goi.toml")).unwrap();
    }
}
impl Drop for Tam {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn mo(t: &Tam, nhung: &[(&str, &str)]) -> Kho<i32> {
    let (k, loi) = Kho::mo("an", nhung, Some(&t.0), doc_so);
    assert!(loi.is_empty(), "{loi:?}");
    k
}

fn so_loi(r: &[ThayDoi]) -> usize {
    r.iter().filter(|t| matches!(t, ThayDoi::Loi { .. })).count()
}

#[test]
fn vang_mot_nhip_chua_mat_hai_nhip_moi_mat() {
    let t = Tam::moi("vang");
    t.ghi("m", "so=4");
    let mut k = mo(&t, &[]);
    // cả thư mục `<goc>/<loai>` mất cũng theo cùng luật
    fs::remove_dir_all(t.0.join("an")).unwrap();
    assert!(k.xem_lai().is_empty(), "vắng nhịp đầu: không thay đổi nào");
    assert_eq!(k.lay("m"), Some(&4), "vắng nhịp đầu: giữ bản đang dùng");
    assert_eq!(k.xem_lai(), vec![ThayDoi::Mat("m".into())]);
    assert_eq!(k.lay("m"), None);
    assert!(k.xem_lai().is_empty());
}

#[test]
fn xoa_roi_tao_lai_truoc_nhip_sau_khong_mat() {
    let t = Tam::moi("tao_lai");
    t.ghi("m", "so=4");
    let mut k = mo(&t, &[]);
    t.xoa("m");
    assert!(k.xem_lai().is_empty());
    t.ghi("m", "so=55");
    assert_eq!(k.xem_lai(), vec![ThayDoi::Sua("m".into())], "có lại với nội dung khác: đọc lại");
    assert_eq!(k.lay("m"), Some(&55));
    // cờ vắng được xoá khi có lại: vắng một nhịp nữa vẫn chưa mất
    t.xoa("m");
    assert!(k.xem_lai().is_empty());
    t.ghi("m", "so=55");
    let r = k.xem_lai();
    assert!(!r.contains(&ThayDoi::Mat("m".into())), "{r:?}");
    assert!(k.xem_lai().is_empty());
    assert_eq!(k.lay("m"), Some(&55));
}

#[test]
fn hong_kieu_khac_bao_lan_hai_dung_mot_lan() {
    let t = Tam::moi("hong_khac");
    t.ghi("a", "so=1");
    let mut k = mo(&t, &[]);
    t.ghi("a", "rac");
    assert!(k.xem_lai().is_empty());
    assert_eq!(so_loi(&k.xem_lai()), 1);
    assert!(k.xem_lai().is_empty());
    t.ghi("a", "hỏng kiểu khác, dài hơn");
    assert!(k.xem_lai().is_empty(), "hỏng mới: chờ một nhịp");
    assert_eq!(so_loi(&k.xem_lai()), 1, "hỏng mới: báo lần hai");
    for _ in 0..3 {
        assert!(k.xem_lai().is_empty(), "báo đúng một lần");
    }
    assert_eq!(k.lay("a"), Some(&1));
}

#[test]
fn dia_che_nhung_hong_luc_chay_giu_ban_dia() {
    let t = Tam::moi("che_nhung");
    t.ghi("a", "so=10");
    let mut k = mo(&t, &[("a", "so=1")]);
    assert_eq!(k.lay("a"), Some(&10));
    t.ghi("a", "rac rac");
    assert!(k.xem_lai().is_empty());
    assert_eq!(so_loi(&k.xem_lai()), 1);
    assert_eq!(k.lay("a"), Some(&10), "giữ bản đĩa tốt, không rơi về bản nhúng");
}

#[test]
fn tep_qua_lon_luc_chay_loi_giu_ban_tot() {
    let t = Tam::moi("qua_lon");
    t.ghi("a", "so=3");
    let mut k = mo(&t, &[]);
    t.ghi("a", vec![b' '; TOI_DA_BYTE as usize + 1]);
    assert!(k.xem_lai().is_empty());
    let r = k.xem_lai();
    assert!(matches!(&r[..], [ThayDoi::Loi { noi_dung, .. }] if noi_dung.contains("lớn")), "{r:?}");
    assert_eq!(k.lay("a"), Some(&3));
}

#[test]
fn vang_mot_nhip_co_lai_hong_giu_ban_tot_bao_mot_lan() {
    let t = Tam::moi("vang_hong");
    t.ghi("a", "so=6");
    let mut k = mo(&t, &[]);
    t.xoa("a");
    assert!(k.xem_lai().is_empty(), "vắng một nhịp: chưa mất");
    t.ghi("a", "rac");
    let r = k.xem_lai();
    assert!(r.is_empty(), "có lại nhưng hỏng: chờ một nhịp, không Mat: {r:?}");
    assert_eq!(k.lay("a"), Some(&6), "giữ bản tốt");
    assert_eq!(so_loi(&k.xem_lai()), 1, "lỗi báo sau một nhịp");
    for _ in 0..3 {
        assert!(k.xem_lai().is_empty(), "báo đúng một lần");
    }
    assert_eq!(k.lay("a"), Some(&6));
}

#[test]
fn ten_thu_muc_sai_loai_vang_mot_nhip_khong_bao_lan_hai() {
    let t = Tam::moi("ten_sai_vang");
    let mut k = mo(&t, &[]);
    fs::create_dir_all(t.0.join("an").join("Sai Ten")).unwrap();
    assert_eq!(so_loi(&k.xem_lai()), 1, "tên sai: báo lần đầu");
    let tam = t.0.join("an_tam");
    fs::rename(t.0.join("an"), &tam).unwrap();
    assert!(k.xem_lai().is_empty(), "`<loai>` vắng một nhịp");
    fs::rename(&tam, t.0.join("an")).unwrap();
    for _ in 0..2 {
        assert!(k.xem_lai().is_empty(), "có lại: không báo lần hai");
    }
}

#[test]
fn thu_muc_loai_xuat_hien_sau() {
    let t = Tam::moi("loai_sau");
    let mut k = mo(&t, &[]);
    assert!(k.xem_lai().is_empty());
    t.ghi("m", "so=8");
    assert_eq!(k.xem_lai(), vec![ThayDoi::Them("m".into())]);
    assert_eq!(k.lay("m"), Some(&8));
}

#[test]
fn kiem_ten_cac_ca() {
    assert!(kiem_ten("Đều").is_ok());
    assert!(kiem_ten(&"ế".repeat(TEN_TOI_DA)).is_ok(), "40 ký tự (không phải byte) được nhận");
    for sai in [String::new(), "   ".into(), "ế".repeat(TEN_TOI_DA + 1), "a\nb".into(), "a\tb".into()] {
        let e = kiem_ten(&sai).expect_err(&format!("{sai:?} phải bị từ chối"));
        assert!(e.contains("`ten`") && !e.contains('\n'), "{e}");
    }
}
