//! Thẻ Công cụ (C2 §7): nạp plugin GIẢ (`python -c`) trong thư mục tạm, lọc D27, chạy / lỗi / huỷ / hỏi rồi thay nhân vật.
//! Không dùng exe thật trong `plugins/`; chỉ giết tiến trình con do chính test sinh ra (qua `HuyCongCu`).
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};
use xuong_app::cong_cu::{CongCu, DA_DOI_NHAN_VAT};
use xuong_app::kieu::{Lenh, LenhXem};
use xuong_app::ung_dung::UngDungXuong;

const HAN: Duration = Duration::from_secs(120);

/// Thư mục tạm riêng: `<d>/plugins/thu/plugin.toml` (+ `<d>/ra`). Dọn khi `Nhap` rơi.
struct Nhap(PathBuf);
impl Drop for Nhap {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn nhap(ten: &str) -> Nhap {
    static DEM: AtomicU32 = AtomicU32::new(0);
    let d = std::env::temp_dir().join(format!("xuong cong cu {}_{}_{ten}", std::process::id(), DEM.fetch_add(1, Ordering::Relaxed)));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("plugins")).unwrap();
    Nhap(d)
}

/// Ghi plugin `ten` gồm các khối `[[lenh]]` cho sẵn.
fn plugin(d: &Path, ten: &str, lenh: &str) {
    let tm = d.join("plugins").join(ten);
    std::fs::create_dir_all(&tm).unwrap();
    let toml = format!("ten = \"{ten}\"\nchuong_trinh = \"python\"\nqua_gio_giay = 60\n[moi_truong]\nPYTHONIOENCODING = \"utf-8\"\n{lenh}");
    std::fs::write(tm.join("plugin.toml"), toml).unwrap();
}

/// Một khối lệnh `python -c <ma> <them...>`.
fn lenh(ten: &str, ma: &str, them: &str, vao: &str, ra: &str, khac: &str) -> String {
    format!("[[lenh]]\nten = \"{ten}\"\nmo_ta = \"thử {ten}\"\ndoi_so = [\"-c\", '{ma}'{them}]\nvao = {vao}\nra = {ra}\n{khac}\n")
}

const VAO_GLB: &str = r#"[{ ten = "nguoi", loai = "glb" }]"#;

fn cong_cu(d: &Path) -> CongCu {
    CongCu::mo_tai(&d.join("plugins"), d.join("ra"))
}

/// App nguồn giả đã tính xong, có một bước hoàn tác, công cụ nạp từ `d`.
fn app(d: &Path) -> UngDungXuong {
    let mut u = UngDungXuong::moi(None);
    u.cong_cu = cong_cu(d);
    assert!(u.cho_tinh_xong(HAN), "{:?}", u.nhat_ky.xem());
    u.xu_ly(&[Lenh::DatThamSo { khoa: "thu/thu/x".into(), cu: None, moi: Some(1.0) }]);
    assert_eq!(u.lich_su.so_buoc_lui(), 1);
    u.cho_cong_cu_xong(HAN); // lần nhận đầu: ghi lỗi nạp (nếu có)
    u
}

fn chay(u: &mut UngDungXuong, dung: &str, ts: &[(&str, &str)]) {
    let tham_so = ts.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    u.xu_ly_xem(&LenhXem::ChayCongCu { dung: dung.into(), tham_so });
}

fn ket_qua(u: &UngDungXuong) -> xuong_bang::kieu::KetQuaCongCuXem {
    u.xem.cong_cu.ket_qua.clone().expect("phải có kết quả")
}

#[test]
fn loc_d27_va_ra_luoi() {
    let d = nhap("loc");
    let txt = r#"{ ten = "phu", loai = "txt" }"#;
    let tuy = r#"{ ten = "phu", loai = "txt", tuy_chon = true }"#;
    let ra_glb = r#"[{ ten = "luoi", loai = "glb" }]"#;
    let mut ds = String::new();
    ds += &lenh("khong_glb", "pass", "", &format!("[{txt}]"), "[]", "");
    ds += &lenh("khong_vao", "pass", "", "[]", "[]", "");
    ds += &lenh("hai_bat_buoc", "pass", "", &format!("[{{ ten = \"nguoi\", loai = \"glb\" }}, {txt}]"), "[]", "");
    ds += &lenh("glb_tuy_chon", "pass", "", &format!("[{{ ten = \"nguoi\", loai = \"glb\" }}, {tuy}]"), "[]", "[lenh.tham_so]\nb = \"2\"\na = \"\"");
    ds += &lenh("a_luoi", "pass", "", VAO_GLB, ra_glb, "");
    plugin(&d.0, "thu", &ds);
    let cc = cong_cu(&d.0);
    let mut u = UngDungXuong::moi(None);
    u.cong_cu = cc;
    u.cho_cong_cu_xong(HAN);
    let ds = &u.xem.cong_cu.ds;
    let ten: Vec<&str> = ds.iter().map(|c| c.dung.as_str()).collect();
    assert_eq!(ten, ["thu.a_luoi", "thu.glb_tuy_chon"]);
    assert!(ds[0].ra_luoi && !ds[1].ra_luoi);
    assert_eq!(ds[1].mo_ta, "thử glb_tuy_chon");
    assert_eq!(ds[1].tham_so, vec![("a".to_string(), String::new()), ("b".to_string(), "2".to_string())]);
}

#[test]
fn thu_muc_khong_co_va_plugin_hong() {
    let d = nhap("hong");
    let mut u = UngDungXuong::moi(None);
    u.cong_cu = CongCu::mo_tai(&d.0.join("khong_co"), d.0.join("ra"));
    let n0 = u.nhat_ky.so_loi();
    u.cho_cong_cu_xong(HAN);
    assert!(u.xem.cong_cu.ds.is_empty());
    assert_eq!(u.nhat_ky.so_loi(), n0, "không có thư mục ⇒ không lỗi");

    plugin(&d.0, "tot", &lenh("chay", "pass", "", VAO_GLB, "[]", ""));
    let hong = d.0.join("plugins").join("hong");
    std::fs::create_dir_all(&hong).unwrap();
    std::fs::write(hong.join("plugin.toml"), "ten = [[[ hỏng").unwrap();
    // [1] tên cổng / loai có thể thoát khỏi thư mục ra ⇒ không nạp; tệp mồi ngoài thư mục còn nguyên
    let moi = d.0.join("moi.txt");
    std::fs::write(&moi, "giu").unwrap();
    let ra = [r"x\..\..\moi", "../moi", "a/b", "c:d"].map(|t| format!("[{{ ten = '{t}', loai = 'txt' }}]"));
    let loai = ["t/../../moi", ".."].map(|l| format!("[{{ ten = 'm', loai = '{l}' }}]"));
    for (i, r) in ra.iter().chain(&loai).enumerate() {
        plugin(&d.0, &format!("p{i}"), &lenh("l", "pass", "", VAO_GLB, r, ""));
    }
    // trùng `ten` với `tot` (thư mục xếp sau) ⇒ bỏ, giữ plugin đầu
    plugin(&d.0, "tot", &lenh("khac", "pass", "", VAO_GLB, "[]", ""));
    std::fs::rename(d.0.join("plugins").join("tot"), d.0.join("plugins").join("z_trung")).unwrap();
    plugin(&d.0, "tot", &lenh("chay", "pass", "", VAO_GLB, "[]", ""));
    u.cong_cu = cong_cu(&d.0);
    let n0 = u.nhat_ky.so_loi();
    u.cho_cong_cu_xong(HAN);
    u.cho_cong_cu_xong(HAN);
    assert_eq!(u.xem.cong_cu.ds.iter().map(|c| c.dung.as_str()).collect::<Vec<_>>(), ["tot.chay"], "chỉ plugin tốt đầu tiên nạp");
    assert_eq!(u.nhat_ky.so_loi(), n0 + 1, "đúng một dòng lỗi: {:?}", u.nhat_ky.xem());
    let loi = format!("{:?}", u.nhat_ky.xem());
    assert!(loi.contains("không nạp được 8 plugin") && loi.contains("trùng tên"), "{loi}");
    chay(&mut u, "p0.l", &[]);
    assert!(ket_qua(&u).loi.is_some_and(|t| t.contains("không tìm thấy")));
    assert_eq!(std::fs::read_to_string(&moi).unwrap(), "giu");
}

#[test]
fn chay_ra_chu_khong_doi_nhan_vat() {
    let d = nhap("chu");
    let ma = r#"import sys, os; print("so do: 42 " + str(os.path.getsize(sys.argv[1]) > 0))"#;
    let khac = "van_ban_ra = \"bao_cao\"";
    plugin(&d.0, "thu", &lenh("do", ma, ", \"${vao.nguoi}\"", VAO_GLB, r#"[{ ten = "bao_cao", loai = "txt" }]"#, khac));
    let mut u = app(&d.0);
    let (tep0, n0) = (u.xem.thong_tin.tep.clone(), u.nhat_ky.so_loi());
    chay(&mut u, "thu.do", &[]);
    assert_eq!(u.xem.cong_cu.dang_chay.as_deref(), Some("thu.do"));
    assert!(u.cho_cong_cu_xong(HAN));
    let kq = ket_qua(&u);
    assert_eq!(kq.loi, None, "{kq:?}");
    assert_eq!(kq.van_ban.trim(), "so do: 42 True");
    assert_eq!(kq.tep, vec![d.0.join("ra").join("thu_do_bao_cao.txt").display().to_string()]);
    assert!(d.0.join("ra").join("_nhap").join("thu_do").join("vao.glb").is_file());
    assert!(u.xem.cong_cu.dang_chay.is_none());
    assert_eq!(u.lich_su.so_buoc_lui(), 1, "hoàn tác còn nguyên");
    assert_eq!(u.xem.thong_tin.tep, tep0, "nhân vật không đổi");
    assert_eq!(u.nhat_ky.so_loi(), n0);
}

/// Plugin `thu` lệnh `sao`: chép glb vào sang glb ra (ra lưới).
fn plugin_sao(d: &Path) {
    let ma = "import shutil, sys; shutil.copy(sys.argv[1], sys.argv[2])";
    let them = ", \"${vao.nguoi}\", \"${ra.luoi}\"";
    plugin(d, "thu", &lenh("sao", ma, them, VAO_GLB, r#"[{ ten = "luoi", loai = "glb" }]"#, ""));
}

fn co_tep(p: &Path) -> u64 {
    std::fs::metadata(p).map(|m| m.len()).unwrap_or(0)
}

/// Đổi 18/12 (T-1): lưới về thành thẻ chờ quyết, bấm `Thay nhân vật` mới `doi_nguon` (trước: thay ngay khi xong).
#[test]
fn chay_ra_luoi_thay_nhan_vat() {
    let d = nhap("luoi");
    plugin_sao(&d.0);
    let mut u = app(&d.0);
    let g0 = u.do_thi.the_he();
    chay(&mut u, "thu.sao", &[]);
    assert!(u.cho_cong_cu_xong(HAN));
    let kq = ket_qua(&u);
    assert!(kq.loi.is_none() && kq.the.as_ref().is_some_and(|t| t.so_lieu.starts_with("thu_sao_luoi.glb: ")), "{kq:?} {:?}", u.nhat_ky.xem());
    assert_eq!((u.do_thi.the_he(), u.lich_su.so_buoc_lui()), (g0, 1), "chưa bấm Thay ⇒ chưa đổi gì");
    u.xu_ly_xem(&LenhXem::ThayNhanVat { sinh_xuong: false });
    assert!(u.cho_thay_xong(HAN) && u.cho_tinh_xong(HAN), "{:?}", u.nhat_ky.xem());
    assert!(u.do_thi.the_he() > g0 && u.lich_su.so_buoc_lui() == 0, "doi_nguon phải chạy, lịch sử nhân vật mới trống");
    u.dong_bo_xem();
    assert!(u.xem.thong_tin.so_buoc_lui == 1 && u.xem.thong_tin.tep.contains("thu_sao_luoi.glb") && u.nhan_vat_hien_tai().is_some_and(|nv| !nv.dinh.is_empty()));
    let kq = ket_qua(&u);
    assert_eq!((u.xem.cong_cu.ds.len(), kq.dung.as_str(), kq.the.is_none()), (1, "thu.sao", true), "danh sách công cụ còn; thẻ bỏ");
}

#[test]
fn lenh_loi_co_mot_dong_nhat_ky() {
    let d = nhap("loi");
    plugin(&d.0, "thu", &lenh("hong", r#"import sys; sys.stderr.write("hỏng rồi"); sys.exit(3)"#, "", VAO_GLB, "[]", ""));
    let mut u = app(&d.0);
    let n0 = u.nhat_ky.so_loi();
    chay(&mut u, "thu.hong", &[]);
    assert!(u.cho_cong_cu_xong(HAN));
    let loi = ket_qua(&u).loi.expect("phải có lỗi");
    assert!(loi.contains("mã 3") && loi.contains("hỏng rồi"), "{loi}");
    assert_eq!(u.nhat_ky.so_loi(), n0 + 1);
    assert_eq!(u.lich_su.so_buoc_lui(), 1);
}

#[test]
fn thieu_tham_so_khong_khoi_dong() {
    let d = nhap("thieu");
    let dau = d.0.join("da_chay.txt");
    let ma = format!(r#"open(r"{}", "w").write("x")"#, dau.display());
    plugin(&d.0, "thu", &lenh("can", &ma, "", VAO_GLB, "[]", "[lenh.tham_so]\nbang = \"\""));
    let mut u = app(&d.0);
    chay(&mut u, "thu.can", &[("bang", "  ")]);
    assert!(u.xem.cong_cu.dang_chay.is_none());
    let loi = ket_qua(&u).loi.expect("thiếu tham số ⇒ lỗi");
    assert!(loi.contains("bang"), "{loi}");
    chay(&mut u, "thu.khong_co", &[]);
    assert!(ket_qua(&u).loi.is_some_and(|t| t.contains("khong_co")));
    std::thread::sleep(Duration::from_millis(300));
    assert!(!dau.exists(), "không được khởi động tiến trình");
    // đủ tham số thì chạy được
    chay(&mut u, "thu.can", &[("bang", "x")]);
    assert!(u.cho_cong_cu_xong(HAN));
    assert_eq!(ket_qua(&u).loi, None);
    assert!(dau.exists());
}

/// [2] Bấm Huỷ khi plugin đã thoát mã 0 nhưng app chưa nhận ⇒ "đã huỷ", không thay, không nhật ký lỗi.
/// [3] Lưới về khi nguồn đã đổi / dự án đã sửa ⇒ không tự thay (tệp vẫn liệt kê) và kèm dòng báo đã đổi; đối chứng:
/// không đổi gì ⇒ cũng KHÔNG tự thay (đổi 18/12, T-1: mọi lưới về đều chờ người dùng quyết), không có dòng báo.
#[test]
fn huy_hoac_nhan_vat_doi_thi_luoi_ve_khong_thay() {
    let d = nhap("muon");
    plugin_sao(&d.0);
    for ca in ["huy", "nguon doi", "du an doi", "doi chung"] {
        let _ = std::fs::remove_file(d.0.join("ra").join("thu_sao_luoi.glb"));
        let mut u = app(&d.0);
        let n0 = u.nhat_ky.so_loi();
        chay(&mut u, "thu.sao", &[]);
        match ca {
            "huy" => {
                let t0 = Instant::now();
                while co_tep(&d.0.join("ra").join("thu_sao_luoi.glb")) == 0 && t0.elapsed() < HAN {
                    std::thread::sleep(Duration::from_millis(20));
                }
                std::thread::sleep(Duration::from_secs(1)); // plugin đã thoát mã 0
                u.xu_ly_xem(&LenhXem::HuyCongCu);
            }
            "nguon doi" => u.cong_cu.nguon_da_doi(),
            "du an doi" => u.xu_ly(&[Lenh::DatThamSo { khoa: "thu/thu/x".into(), cu: Some(1.0), moi: Some(2.0) }]),
            _ => {}
        }
        let b0 = u.lich_su.so_buoc_lui();
        assert!(u.cho_cong_cu_xong(HAN));
        let kq = ket_qua(&u);
        let doi = ca != "doi chung";
        assert_eq!(u.lich_su.so_buoc_lui(), b0, "{ca}: không tự thay");
        assert_eq!(u.nhat_ky.so_loi(), n0, "{ca}: {:?}", u.nhat_ky.xem());
        if ca == "huy" {
            assert_eq!(kq.loi.as_deref(), Some("đã huỷ"));
            continue;
        }
        assert_eq!((kq.loi.as_deref(), kq.tep.len()), (None, 1), "{ca}: {kq:?}");
        assert_eq!((kq.van_ban.starts_with(DA_DOI_NHAN_VAT), kq.the.is_some()), (doi, true), "{ca}: {}", kq.van_ban);
    }
}

/// Nút Huỷ, bỏ `CongCu` ([4]) và `thoat` ([4]) khi công cụ đang chạy ⇒ tiến trình con chết trong < 4 s; bấm lần hai bị bỏ qua.
#[test]
fn huy_bo_hoac_thoat_giet_tien_trinh_con() {
    let d = nhap("huy");
    let nhip = d.0.join("nhip.txt");
    let ma = format!(r#"import time; [(open(r"{}", "a").write("x"), time.sleep(0.05)) for _ in range(100000)]"#, nhip.display());
    plugin(&d.0, "thu", &(lenh("lau", &ma, "", VAO_GLB, "[]", "") + &lenh("khac", "pass", "", VAO_GLB, "[]", "")));
    let mut u = app(&d.0);
    let n0 = u.nhat_ky.so_loi();
    for cach in ["huy", "bo", "thoat"] {
        let _ = std::fs::remove_file(&nhip);
        chay(&mut u, "thu.lau", &[]);
        let t0 = Instant::now();
        while co_tep(&nhip) == 0 && t0.elapsed() < HAN {
            std::thread::sleep(Duration::from_millis(20));
        }
        chay(&mut u, "thu.khac", &[]);
        assert_eq!(u.xem.cong_cu.dang_chay.as_deref(), Some("thu.lau"), "lần bấm hai bị bỏ qua");
        assert!(u.xem.cong_cu.ket_qua.is_none());
        let t0 = Instant::now();
        match cach {
            "huy" => {
                u.xu_ly_xem(&LenhXem::HuyCongCu);
                assert!(u.cho_cong_cu_xong(Duration::from_secs(3)), "huỷ phải xong < 3 s");
                let kq = ket_qua(&u);
                assert_eq!((kq.dung.as_str(), kq.loi.as_deref()), ("thu.lau", Some("đã huỷ")));
                assert_eq!((u.nhat_ky.so_loi(), u.lich_su.so_buoc_lui()), (n0, 1), "huỷ không ghi nhật ký lỗi");
            }
            "bo" => drop(std::mem::take(&mut u.cong_cu)),
            _ => {
                u.thoat();
            }
        }
        assert!(t0.elapsed() < Duration::from_secs(4), "{cach}: {:?}", t0.elapsed());
        let sau = co_tep(&nhip);
        std::thread::sleep(Duration::from_millis(600));
        assert!(sau > 0 && co_tep(&nhip) == sau, "{cach}: tiến trình con vẫn còn sống");
        u.cong_cu = cong_cu(&d.0);
    }
}
