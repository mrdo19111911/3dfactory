//! Kiểm độc lập GD-6.1 (loi.rs): tầng giả panic 100 lần liên tiếp → luồng nền vẫn chạy, đúng 100 dòng nhật ký, khung UI p99 ≤ 20 ms.
//! Hook panic là CHUNG tiến trình → mọi test giữ KHOA, dùng tệp log riêng trong kiem/anh_moi/kiem_dot3/ (không xoá).
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use xuong_app::gia::{tang_gia, tang_gia_cho};
use xuong_app::kieu::*;
use xuong_app::loi::{cai_hook_panic, chay_an_toan, NhatKy};
use xuong_app::tho::Tho;

static KHOA: Mutex<()> = Mutex::new(());

fn log(ten: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_moi/kiem_dot3");
    std::fs::create_dir_all(&d).unwrap();
    d.join(format!("app_loi_{ten}_{}.log", std::process::id()))
}

fn dong(p: &Path) -> Vec<String> {
    std::fs::read_to_string(p).unwrap_or_default().lines().map(String::from).collect()
}

fn p99(v: &mut Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v[v.len() * 99 / 100]
}

/// Chờ tới khi `f` đúng (tối đa 10 s).
fn cho(mut f: impl FnMut() -> bool) {
    let t = Instant::now();
    while !f() {
        assert!(t.elapsed() < Duration::from_secs(10), "chờ quá lâu: luồng nền chết?");
        std::thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn panic_100_lan_lien_tiep_tang_chay_nhanh_va_khung_ui() {
    let _k = KHOA.lock().unwrap_or_else(|e| e.into_inner());
    let lp = log("100");
    let dau = dong(&lp).len(); // tệp có thể đã có (không xoá): đếm phần tăng thêm
    cai_hook_panic(&lp);
    let gia = tang_gia(0); // ngủ 0 ms: 100 panic dồn dập
    let mut tho = Tho::moi(vec![Box::new(gia.clone())]);
    let mut nk = NhatKy::moi(Some(log("100_nk")));
    let mut ms = vec![];
    let mut khung = |tho: &mut Tho, nk: &mut NhatKy, gui: bool| {
        let t = Instant::now();
        if gui {
            tho.gui(DuAn::default(), vec![TangId::Than]);
        }
        let kq = tho.nhan();
        let loi = tho.lay_loi();
        loi.iter().for_each(|l| nk.ghi(l));
        ms.push(t.elapsed().as_secs_f64() * 1e3);
        (kq.len(), loi.len())
    };
    gia.dat_panic(true);
    // 100 lần: gửi → chờ lỗi → gửi lại, mỗi vòng UI chạy nhiều khung rỗng
    let mut so_loi = 0;
    for _ in 0..100 {
        let mut gui = true;
        cho(&mut || {
            let (kq, n) = khung(&mut tho, &mut nk, std::mem::take(&mut gui));
            assert_eq!(kq, 0);
            so_loi += n;
            n > 0
        });
    }
    assert_eq!((so_loi, nk.so_loi(), gia.so_lan()), (100, 100, 100));
    // luồng nền còn sống
    gia.dat_panic(false);
    let mut gui = true;
    let mut co = false;
    cho(&mut || {
        co |= khung(&mut tho, &mut nk, std::mem::take(&mut gui)).0 > 0;
        co
    });
    let moi = dong(&lp);
    let them = moi.len() - dau;
    println!("[GD-6.1] 100 panic liên tiếp: {them} dòng nhật ký mới, khung UI p99 {:.4} ms (max {:.4}), luồng sống: {co}", p99(&mut ms.clone()), ms.iter().cloned().fold(0.0, f64::max));
    assert_eq!(them, 100, "số dòng nhật ký");
    assert!(moi[dau..].iter().all(|d| d.contains("PANIC") && d.contains("xuong-tho-tang")), "{:?}", &moi[dau..dau + 1]);
    assert!(p99(&mut ms) <= 20.0);
}

#[test]
fn panic_xen_ke_thanh_cong_va_nhieu_tang_va_nhieu_tho() {
    let _k = KHOA.lock().unwrap_or_else(|e| e.into_inner());
    let lp = log("xen");
    let dau = dong(&lp).len();
    cai_hook_panic(&lp);
    // 4 thợ độc lập (4 luồng nền) mỗi thợ 25 panic → 100 dòng, không xen nhau; mỗi thợ có 3 tầng (Than ok, Xuong panic, Da ok sau nó bị bỏ)
    let mut ds: Vec<_> = (0..4)
        .map(|_| {
            let than = tang_gia_cho(TangId::Than, 0);
            let xuong = tang_gia_cho(TangId::Xuong, 0);
            let da = tang_gia_cho(TangId::Da, 0);
            xuong.dat_panic(true);
            (Tho::moi(vec![Box::new(than), Box::new(xuong.clone()), Box::new(da.clone())]), xuong, da)
        })
        .collect();
    let mut loi_tong = 0;
    for vong in 0..25 {
        for (t, _, _) in ds.iter_mut() {
            t.gui(DuAn::default(), vec![TangId::Than, TangId::Xuong, TangId::Da]);
        }
        // chờ đủ lỗi của vòng này
        cho(&mut || {
            for (t, _, _) in ds.iter_mut() {
                t.nhan();
                loi_tong += t.lay_loi().len();
            }
            loi_tong >= (vong + 1) * 4
        });
    }
    let them = dong(&lp).len() - dau;
    println!("[GD-6.1] 4 thợ × 25 panic (tầng giữa panic, tầng sau bị bỏ): {them} dòng nhật ký, {loi_tong} lỗi nhận");
    assert_eq!(them, 100);
    assert!(ds.iter().all(|(_, x, d)| x.so_lan() == 25 && d.so_lan() == 0), "tầng sau tầng panic không được chạy");
    // mỗi dòng nguyên vẹn (không xen): đều có đủ mốc thời gian + loại + nội dung
    for d in &dong(&lp)[dau..] {
        assert!(d.split_whitespace().nth(1) == Some("PANIC") && d.contains("tầng giả Xuong panic"), "dòng hỏng: {d}");
    }
    // tắt panic: cả bộ tầng chạy lại bình thường
    for (t, x, _) in ds.iter_mut() {
        x.dat_panic(false);
        t.gui(DuAn::default(), vec![TangId::Than, TangId::Xuong, TangId::Da]);
    }
    let mut co = vec![0usize; 4];
    cho(&mut || {
        for (i, (t, _, _)) in ds.iter_mut().enumerate() {
            co[i] += t.nhan().len();
        }
        co.iter().all(|c| *c >= 3)
    });
}

#[test]
fn panic_du_kieu_thong_diep_va_hook_xau() {
    let _k = KHOA.lock().unwrap_or_else(|e| e.into_inner());
    let lp = log("kieu");
    let dau = dong(&lp).len();
    cai_hook_panic(&lp);
    let khung = "A".repeat(1_000_000);
    let r1 = chay_an_toan::<()>(TangId::Da, || panic!("{}", khung));
    let r2 = chay_an_toan::<()>(TangId::Da, || std::panic::panic_any(vec![1, 2, 3]));
    let r3 = chay_an_toan::<()>(TangId::Da, || panic!("dòng\n\r\n\0nul 😀 \u{2028}"));
    let r4 = chay_an_toan::<()>(TangId::Da, || {
        let _ = chay_an_toan::<()>(TangId::Mat, || panic!("trong"));
        panic!("ngoài") // panic lồng nhau (bắt trong rồi panic ngoài)
    });
    assert!(matches!(&r1, Err(LoiApp::Panic { noi_dung, .. }) if noi_dung.len() == 1_000_000));
    assert!(matches!(&r2, Err(LoiApp::Panic { .. })));
    assert!(matches!(&r3, Err(LoiApp::Panic { .. })) && matches!(&r4, Err(LoiApp::Panic { noi_dung, .. }) if noi_dung == "ngoài"));
    let moi = dong(&lp);
    println!("[GD-6.1] 5 panic lạ kiểu (1 MB, vec, xuống dòng/NUL, lồng nhau): {} dòng", moi.len() - dau);
    assert_eq!(moi.len() - dau, 5, "mỗi panic đúng 1 dòng (lồng nhau: 2 panic = 2 dòng)");
    // hook trỏ vào thư mục không tồn tại / là một thư mục: panic vẫn bắt được, không panic thứ hai
    cai_hook_panic(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_moi/kiem_dot3/khong_co_thu_muc_nay/x.log"));
    assert!(chay_an_toan::<()>(TangId::Ve, || panic!("log hỏng")).is_err());
    cai_hook_panic(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_moi/kiem_dot3"));
    assert!(chay_an_toan::<()>(TangId::Ve, || panic!("log là thư mục")).is_err());
    cai_hook_panic(&lp);
}

#[test]
fn nhat_ky_100_loi_panic_khung_ui_va_gioi_han() {
    let _k = KHOA.lock().unwrap_or_else(|e| e.into_inner());
    let lp = log("nk");
    cai_hook_panic(&lp);
    let dau = dong(&lp).len();
    let mut nk = NhatKy::moi(Some(log("nk_loi")));
    let mut ms = vec![];
    for i in 0..100 {
        let t = Instant::now();
        let loi = chay_an_toan::<()>(TangId::Toc, || panic!("lỗi tầng giả {}", i % 3)).unwrap_err();
        nk.ghi(&loi);
        let x = nk.xem();
        assert!(!x.loi.is_empty());
        ms.push(t.elapsed().as_secs_f64() * 1e3);
    }
    let x = nk.xem();
    assert_eq!(nk.so_loi(), 100);
    assert_eq!(x.loi.iter().map(|d| d.lan).sum::<u32>(), 100, "gộp nhưng không mất lần nào");
    assert_eq!(dong(&lp).len() - dau, 100);
    println!("[GD-6.1] NhatKy 100 panic: {} dòng bảng lỗi, p99 {:.3} ms mỗi (panic + ghi + xem)", x.loi.len(), p99(&mut ms));
    assert!(p99(&mut ms) <= 20.0);
}
