//! Nhật ký từng bước (`ke_hoach/bao_cao/dot_1812d/GIAO_DIEN_NHAT_KY.md` N-6 b, c): đọc một tệp log dựng lại được cả
//! chuỗi bước (mở app → nguồn → lệnh / kéo → tầng gửi / nhận → hoàn tác → lưu / mở / xuất → thoát); lỗi tầng lặp chỉ
//! ra một dòng + một dòng đếm. Bộ ghi là toàn cục một tiến trình → MỘT hàm test làm hai phần nối nhau.
//! Dữ liệu giả: `nhan_vat_a()` (có da) + kho tóc thử (b: mũ nửa cầu; c: luôn lỗi). Không cần GPU.
use std::path::{Path, PathBuf};
use std::time::Duration;
use xuong_app::gia_ghep::MayNguoiCoDinh;
use xuong_app::kieu::{Lenh, LuoiVe};
use xuong_app::kieu_ghep::{KhoToc, NguonGhep};
use xuong_app::ung_dung::UngDungXuong;
use xuong_bang::kieu::DangXuat;
use xuong_kieu::kieu::{NhanVat, TenVrm};

const TOC: &str = "toc_thu";
const LOI_TOC: &str = "tóc hỏng (thử nhật ký)";

/// Kho tóc thử: `hong` = luôn lỗi (như ca "nhân vật không có da" lặp mỗi khung).
struct KhoThu {
    hong: bool,
}

impl KhoToc for KhoThu {
    fn danh_muc(&self) -> Vec<xuong_bang::kieu::KieuTocXem> {
        vec![xuong_bang::kieu::KieuTocXem { id: TOC.into(), ten: "Tóc thử".into(), anh_nho: None }]
    }
    fn dung(&mut self, _id: &str, nv: &NhanVat) -> Result<Vec<LuoiVe>, String> {
        if self.hong {
            return Err(LOI_TOC.into());
        }
        let h = nv.khung.vrm_xuong(TenVrm::Head).ok_or("không có Head")?;
        Ok(vec![xuong_app::gia_ghep::chom_cau(nv.khung.dau(h), 0.13, 24, 12)])
    }
}

fn app(hong: bool) -> UngDungXuong {
    let mut n = NguonGhep::gia_voi(Box::new(MayNguoiCoDinh(xuong_vrm::gia::nhan_vat_a())), "giả: nhân vật A (thử nhật ký)");
    n.toc = Box::new(KhoThu { hong });
    let mut u = UngDungXuong::moi_ghep(n, None);
    cho(&mut u);
    u
}

fn cho(u: &mut UngDungXuong) {
    assert!(u.cho_tinh_xong(Duration::from_secs(60)), "{:?}", u.nhat_ky.xem());
}

fn doc(p: &Path) -> Vec<String> {
    std::fs::read_to_string(p).unwrap().lines().map(String::from).collect()
}

/// Dòng có nhóm `[nhom]` và chứa `chu`.
fn co(dong: &[String], nhom: &str, chu: &str) -> usize {
    dong.iter().filter(|d| d.contains(&format!("[{nhom}]")) && d.contains(chu)).count()
}

fn phan_b(tm: &Path) {
    let mut u = app(false);
    u.thu_muc_xuat = Some(tm.join("xuat"));
    u.xu_ly(&[Lenh::ChonToc { cu: None, moi: Some(TOC.into()) }]);
    cho(&mut u);
    u.xu_ly(&[Lenh::BatDauKeo]);
    for i in 1..=30 {
        u.xu_ly(&[Lenh::DatNangToc { cu: u.du_an.toc_nang_mm, moi: i as f32 * 0.5 }]);
    }
    u.xu_ly(&[Lenh::KetThucKeo]);
    cho(&mut u);
    assert!(u.hoan_tac());
    cho(&mut u);
    let tep = tm.join("du_an.xuong.json");
    u.luu(&tep).unwrap();
    u.mo(&tep).unwrap();
    cho(&mut u);
    u.xuat_dang(DangXuat::Glb).unwrap();
    drop(u); // dong_app
}

fn phan_c() {
    let mut u = app(true);
    u.xu_ly(&[Lenh::ChonToc { cu: None, moi: Some(TOC.into()) }]);
    cho(&mut u);
    u.xu_ly(&[Lenh::BatDauKeo]);
    for i in 1..=50 {
        // mỗi lệnh làm tầng Toc tính lại (và gửi lại vì đang lỗi) → cùng một lỗi 50 lần
        u.xu_ly(&[Lenh::DatNangToc { cu: u.du_an.toc_nang_mm, moi: i as f32 * 0.25 }]);
        cho(&mut u);
    }
    u.xu_ly(&[Lenh::KetThucKeo]);
    cho(&mut u);
    assert!(u.nhat_ky.xem().loi.iter().any(|d| d.noi_dung.contains(LOI_TOC)), "lỗi tầng vào bảng lỗi như cũ");
}

#[test]
fn nhat_ky_ca_chuoi_va_loi_lap() {
    let tm = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("nhat_ky_app_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tm);
    std::env::set_var(xuong_app::nhat_ky_app::BIEN_THU_MUC, tm.join("log"));
    std::env::remove_var("XUONG_NHAT_KY");
    xuong_app::nhat_ky_app::mo_app(&tm.join("xuong.log"));
    let p = xuong_nhat_ky::duong().expect("đã mở nhật ký");
    assert!(p.starts_with(tm.join("log")), "{}", p.display());

    // (b) cả chuỗi bước
    phan_b(&tm);
    xuong_nhat_ky::xa_lap();
    let b = doc(&p);
    let can = [
        ("mo_app", "pid="),
        ("nguon", "máy người GIẢ"),
        ("nguon", "0 thanh"),
        ("nguon", "bảng gắn da: CÓ"),
        ("lenh", "ChonToc"),
        ("lenh", "BatDauKeo"),
        ("lenh", "lần nữa như trên, lần cuối: DatNangToc"),
        ("lenh", "KetThucKeo"),
        ("lenh", "Hoàn tác: toc_nang_mm"),
        ("tang", "gửi thế hệ"),
        ("tang", "lý do: lệnh ChonToc"),
        ("tang", "nhận Toc thế hệ"),
        ("tang", "pha Toc toc_thu"),
        ("tep", "lưu dự án →"),
        ("tep", "mở dự án"),
        ("tep", "xuất glb →"),
        ("dong_app", "lý do thoát"),
    ];
    let thieu: Vec<_> = can.iter().filter(|(n, c)| co(&b, n, c) == 0).collect();
    assert!(thieu.is_empty(), "thiếu {thieu:?}\n{}", b.join("\n"));
    assert!(co(&b, "lenh", "DatNangToc") <= 3, "kéo 30 lần gọn thành ≤ 3 dòng:\n{}", b.join("\n"));

    // (c) lỗi tầng lặp: 1 dòng + 1 dòng đếm (nhóm loi), dòng nhận lỗi cũng gọn
    phan_c();
    xuong_nhat_ky::xa_lap();
    let tat_ca = doc(&p);
    let c = &tat_ca[b.len()..];
    let loi: Vec<&String> = c.iter().filter(|d| d.contains("[loi]")).collect();
    assert_eq!(loi.len(), 2, "{loi:#?}");
    assert!(loi[0].contains(LOI_TOC) && loi[1].contains("lần nữa như trên"), "{loi:#?}");
    let nhan_loi = c.iter().filter(|d| d.contains("nhận Toc") && d.contains("LỖI")).count();
    assert!(nhan_loi <= 3, "dòng nhận lỗi Toc gọn: {nhan_loi}\n{}", c.join("\n"));
    assert!(c.len() < 60, "50 lần lỗi mà {} dòng:\n{}", c.len(), c.join("\n"));
    assert!(c.iter().any(|d| d.contains("gửi lại vì đang lỗi [Toc]")), "ghi lý do gửi lại:\n{}", c.join("\n"));
    if std::env::var_os("IN_NHAT_KY").is_some() {
        eprintln!("{}", tat_ca.join("\n"));
    }
    let _ = std::fs::remove_dir_all(&tm);
}
