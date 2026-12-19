//! GD-5.1: thư viện mẫu — quét 100 mẫu ≤ 50 ms (đo ở `--release`), mẫu hỏng bị bỏ + có dòng nhật ký,
//! áp mẫu rồi hoàn tác 1 lần → `DuAn` == trước, lưu mẫu mới, ảnh nhỏ chụp bằng `ve_ngoai` + nạp lười.
//! Chỉ ghi vào thư mục tạm hệ thống; mỗi test xoá thư mục riêng của nó khi xong.
use std::path::{Path, PathBuf};
use std::time::Instant;
use xuong_app::kieu::{DuAn, Lenh};
use xuong_bang::kieu::AnhRgba8;
use xuong_app::lich_su::LichSu;
use xuong_app::loi::NhatKy;
use xuong_app::thu_vien::{self, LOAI};
use xuong_app::thu_vien_anh::{self, KhoAnhNho};

/// Thư mục tạm riêng của một test; tự xoá khi ra khỏi tầm.
struct ThuMucTam(PathBuf);

impl ThuMucTam {
    fn moi(ten: &str) -> Self {
        let p = std::env::temp_dir().join(format!("xuong_thu_vien_{ten}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        ThuMucTam(p)
    }
}

impl Drop for ThuMucTam {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Dự án mẫu thứ `k`: có đủ thân, mặt, tóc, đồ, clip.
fn du_an_thu(k: usize) -> DuAn {
    let mut d = DuAn::default();
    for i in 0..60 {
        d.than.insert(format!("than_{i:02}"), (k * 60 + i) as f32 / 1000.0);
    }
    for i in 0..52 {
        d.mat.insert(format!("mat_{i:02}"), (k + i) as f32 / 100.0);
    }
    d.toc = Some(format!("toc_{k}"));
    d.do_mac.insert(format!("do_{k}"));
    d.clip = Some(format!("clip_{k}"));
    d
}

/// 100 mẫu: 20 mỗi loại.
fn tao_100(goc: &Path) {
    for k in 0..100 {
        let loai = LOAI[k % 5];
        thu_vien::luu_mau(goc, loai, &format!("Mẫu {k}"), &du_an_thu(k)).unwrap();
    }
}

#[test]
fn quet_100_mau_nhanh() {
    let tm = ThuMucTam::moi("quet100");
    tao_100(&tm.0);
    let t = Instant::now();
    let (mau, loi) = thu_vien::quet(&tm.0);
    let lan_dau = t.elapsed().as_secs_f64() * 1e3;
    assert_eq!((mau.len(), loi.len()), (100, 0), "{loi:?}");
    let mut tot = f64::MAX;
    for _ in 0..10 {
        let t = Instant::now();
        let (m, _) = thu_vien::quet(&tm.0);
        tot = tot.min(t.elapsed().as_secs_f64() * 1e3);
        assert_eq!(m.len(), 100);
    }
    let che_do = if cfg!(debug_assertions) { "debug" } else { "release" };
    println!("SO_DO quét 100 mẫu ({che_do}): lần đầu {lan_dau:.2} ms, tốt nhất 10 lần {tot:.2} ms");
    if !cfg!(debug_assertions) {
        assert!(lan_dau <= 50.0 && tot <= 50.0, "quét 100 mẫu: {lan_dau:.2} / {tot:.2} ms > 50 ms");
    }
    // thứ tự cố định theo LOAI rồi tên tệp; nội dung đúng phần
    assert!(mau[..20].iter().all(|m| m.loai == "than" && m.noi_dung.than.is_some() && m.noi_dung.mat.is_none()));
    assert!(mau[80..].iter().all(|m| m.loai == "dong" && m.noi_dung.clip.is_some() && m.noi_dung.toc.is_none()));
    assert!(mau.windows(2).all(|w| w[0].loai != w[1].loai || w[0].id < w[1].id));
}

#[test]
fn mau_hong_bi_bo_va_ghi_nhat_ky() {
    let tm = ThuMucTam::moi("hong");
    let goc = &tm.0;
    let tot = thu_vien::luu_mau(goc, "toc", "Tóc tốt", &du_an_thu(1)).unwrap();
    LOAI.iter().for_each(|l| std::fs::create_dir_all(goc.join(l)).unwrap());
    std::fs::write(goc.join("toc/hong_cu_phap.json"), "{ khong phai json").unwrap();
    std::fs::write(goc.join("toc/thieu_khoa.json"), r#"{"phien_ban": 1}"#).unwrap();
    std::fs::write(goc.join("mat/mang.json"), "[1, 2, 3]").unwrap();
    std::fs::write(goc.join("do/rong.json"), "").unwrap();
    std::fs::write(goc.join("dong/lon.json"), vec![b' '; (thu_vien::TOI_DA_BYTE + 1) as usize]).unwrap();
    std::fs::create_dir_all(goc.join("than/thu_muc.json")).unwrap(); // thư mục mang đuôi .json: bỏ qua
    std::fs::write(goc.join("than/ghi_chu.txt"), "không phải mẫu").unwrap();
    let mut nk = NhatKy::moi(Some(goc.join("xuong.log")));
    let mau = thu_vien::quet_ghi(goc, &mut nk);
    assert_eq!(mau.len(), 1, "{mau:?}");
    assert_eq!(mau[0].id, tot.id);
    assert_eq!(mau[0].ten, "Tóc tốt");
    assert_eq!(nk.so_loi(), 5, "{:?}", nk.xem());
    let log = std::fs::read_to_string(goc.join("xuong.log")).unwrap();
    assert_eq!(log.lines().count(), 5, "{log}");
    assert!(log.contains("hong_cu_phap.json") && log.contains("quá lớn"), "{log}");
    // gốc không tồn tại: rỗng, không lỗi
    let (m, l) = thu_vien::quet(&goc.join("khong_co"));
    assert!(m.is_empty() && l.is_empty());
}

#[test]
fn ap_mau_mot_buoc_hoan_tac() {
    let tm = ThuMucTam::moi("ap");
    tao_100(&tm.0);
    let (mau, _) = thu_vien::quet(&tm.0);
    let mut d = du_an_thu(7);
    d.giay = 0.4;
    for m in &mau[..] {
        let truoc = d.clone();
        let mut ls = LichSu::moi();
        thu_vien::ap(m, &mut d, &mut ls);
        assert_ne!(d, truoc, "mẫu {} phải đổi dự án", m.id);
        assert_eq!(ls.so_buoc_lui(), 1, "áp mẫu = đúng 1 bước");
        assert!(ls.hoan_tac(&mut d));
        assert_eq!(d, truoc, "hoàn tác 1 lần phải về đúng trước khi áp ({})", m.id);
        assert!(ls.lam_lai(&mut d));
        assert_eq!(d.giay, 0.4, "mẫu không đụng phần khác");
    }
    // lệnh áp mang cu = phần hiện tại
    let l = thu_vien::lenh_ap(&mau[40], &d);
    let Lenh::ApMau { cu, .. } = l else { panic!() };
    assert_eq!(cu.toc, Some(d.toc.clone()));
    assert!(cu.than.is_none());
}

#[test]
fn luu_mau_va_xem() {
    let tm = ThuMucTam::moi("luu");
    let d = du_an_thu(3);
    let a = thu_vien::luu_mau(&tm.0, "than", "Thân cao", &d).unwrap();
    let b = thu_vien::luu_mau(&tm.0, "than", "Thân cao", &d).unwrap();
    assert_ne!(a.duong, b.duong, "không ghi đè mẫu cũ");
    assert!(thu_vien::luu_mau(&tm.0, "la", "x", &d).is_err());
    let (mau, loi) = thu_vien::quet(&tm.0);
    assert!(loi.is_empty());
    assert_eq!(mau, vec![a, b]);
    let x = thu_vien::xem(&mau, &DuAn::default());
    assert_eq!(x.mau.len(), 2);
    assert_eq!(x.mau[0].noi_dung.than.as_ref(), Some(&d.than));
    assert_eq!(x.hien_tai.toc, Some(None));
    // không còn tệp tạm nào
    let ten: Vec<_> = std::fs::read_dir(tm.0.join("than")).unwrap().flatten().map(|e| e.file_name()).collect();
    assert_eq!(ten.len(), 2, "{ten:?}");
}

#[test]
fn anh_nho_chup_va_nap_luoi() {
    let tm = ThuMucTam::moi("anh");
    let mut m = thu_vien::luu_mau(&tm.0, "toc", "Tóc", &du_an_thu(2)).unwrap();
    let mut u = xuong_ve::gia::UngDungGia::moi();
    let anh = thu_vien_anh::chup_anh_nho(&mut u, &mut m, 64).expect("ve_ngoai cần GPU");
    assert_eq!((anh.rong, anh.cao), (64, 64));
    let png = std::fs::read(m.anh.as_ref().unwrap()).unwrap();
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
    // quét nhận ra ảnh cạnh mẫu, KHÔNG giải mã
    let (mau, _) = thu_vien::quet(&tm.0);
    assert_eq!(mau[0].anh, m.anh);
    // nạp lười: bộ giải mã giả, chỉ gọi 1 lần cho 2 lần xem
    let giai_ma = |b: &[u8]| -> Result<AnhRgba8, String> {
        if b.starts_with(b"\x89PNG") { Ok(AnhRgba8 { rong: 1, cao: 1, dl: vec![9; 4], srgb: true }) } else { Err("không phải PNG".into()) }
    };
    let (mut kho, mut nk) = (KhoAnhNho::default(), NhatKy::moi(None));
    for _ in 0..2 {
        let x = thu_vien_anh::xem_kem_anh(&mau, &DuAn::default(), &mut kho, &giai_ma, &mut nk);
        assert_eq!(x.mau[0].anh_nho.as_ref().map(|a| a.dl.clone()), Some(vec![9; 4]));
    }
    assert_eq!((kho.so_lan_giai_ma, nk.so_loi()), (1, 0));
    // ảnh hỏng: ghi nhật ký một lần, không panic
    std::fs::write(m.anh.as_ref().unwrap(), b"hong").unwrap();
    kho.quen(m.anh.as_ref().unwrap());
    for _ in 0..2 {
        let x = thu_vien_anh::xem_kem_anh(&mau, &DuAn::default(), &mut kho, &giai_ma, &mut nk);
        assert!(x.mau[0].anh_nho.is_none());
    }
    assert_eq!(nk.so_loi(), 1);
}
