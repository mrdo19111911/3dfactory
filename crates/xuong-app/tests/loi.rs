//! Test GD-6.1 (không sập). Hook panic là CHUNG cả tiến trình → các test có panic giữ `KHOA` và dùng tệp log
//! riêng trong thư mục tạm hệ thống (dọn khi xong). Thời gian khung chỉ đo phần việc UI (không tính lúc chờ).
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};
use xuong_app::gia::tang_gia;
use xuong_app::kieu::*;
use xuong_app::loi::{cai_hook_panic, chay_an_toan, NhatKy, TOI_DA_DONG};
use xuong_app::tho::Tho;

static KHOA: Mutex<()> = Mutex::new(());

/// Tệp log riêng của một test + khoá hook; tự dọn.
struct Log {
    duong: PathBuf,
    _k: MutexGuard<'static, ()>,
}
impl Log {
    fn moi(ten: &str) -> Self {
        let k = KHOA.lock().unwrap_or_else(|e| e.into_inner());
        let duong = std::env::temp_dir().join(format!("xuong_app_loi_{ten}_{}.log", std::process::id()));
        let _ = std::fs::remove_file(&duong);
        cai_hook_panic(&duong);
        Log { duong, _k: k }
    }
    fn dong(&self) -> Vec<String> {
        std::fs::read_to_string(&self.duong).unwrap_or_default().lines().map(String::from).collect()
    }
}
impl Drop for Log {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.duong);
    }
}

#[test]
fn tang_panic_100_lan_app_van_chay() {
    let log = Log::moi("tram_lan");
    let gia = tang_gia(1);
    let mut tho = Tho::moi(vec![Box::new(gia.clone())]);
    let mut nk = NhatKy::moi(None);
    let mut khung_ms = Vec::new();
    // Khung UI: gửi (nếu cần) + nhận + gom lỗi. Trả kết quả + số lỗi mới.
    let mut khung = |tho: &mut Tho, nk: &mut NhatKy, gui: bool| {
        let t0 = Instant::now();
        if gui {
            tho.gui(DuAn::default(), vec![TangId::Than]);
        }
        let kq = tho.nhan();
        let loi = tho.lay_loi();
        loi.iter().for_each(|l| nk.ghi(l));
        khung_ms.push(t0.elapsed().as_secs_f64() * 1e3);
        (kq, loi.len())
    };
    let cho = |f: &mut dyn FnMut(bool) -> bool| {
        let dau = Instant::now();
        let mut gui = true;
        while !f(std::mem::take(&mut gui)) {
            assert!(dau.elapsed() < Duration::from_secs(10), "chờ quá lâu: luồng nền đã chết?");
            std::thread::sleep(Duration::from_millis(1));
        }
    };
    // kết quả tốt đầu tiên → đang hiện
    let mut hien = None;
    cho(&mut |g| {
        let (kq, _) = khung(&mut tho, &mut nk, g);
        hien = kq.into_iter().last().or(hien.take());
        hien.is_some()
    });
    let hien_truoc = hien.clone().unwrap();
    gia.dat_panic(true);
    let mut so_loi = 0;
    for _ in 0..100 {
        cho(&mut |g| {
            let (kq, n) = khung(&mut tho, &mut nk, g);
            assert!(kq.is_empty(), "tầng panic không được gửi kết quả");
            so_loi += n;
            n > 0
        });
    }
    // giữ kết quả cũ: UI không nhận gì mới, `hien` vẫn là bản trước
    assert_eq!(hien.as_ref(), Some(&hien_truoc));
    assert_eq!((so_loi, nk.so_loi(), gia.so_lan()), (100, 100, 101));
    let xem = nk.xem();
    assert_eq!(xem.loi.len(), 1, "100 lỗi trùng gộp 1 dòng");
    assert_eq!((xem.loi[0].tang, xem.loi[0].lan), (Some(TangId::Than), 100));
    assert!(xem.loi[0].noi_dung.contains("panic (thử GD-6.1)"), "{}", xem.loi[0].noi_dung);
    // luồng nền vẫn sống: tắt panic → có kết quả mới
    gia.dat_panic(false);
    cho(&mut |g| !khung(&mut tho, &mut nk, g).0.is_empty());
    // đúng 100 dòng nhật ký, mỗi dòng một panic của luồng thợ, giữ thông điệp
    let dong = log.dong();
    assert_eq!(dong.len(), 100, "số dòng nhật ký");
    assert!(dong.iter().all(|d| d.contains("PANIC") && d.contains("xuong-tho-tang") && d.contains("thử GD-6.1")), "{:?}", dong[0]);
    khung_ms.sort_by(f64::total_cmp);
    let p99 = khung_ms[khung_ms.len() * 99 / 100];
    println!("[GD-6.1] {} khung UI: p50 {:.4} ms, p99 {p99:.4} ms, max {:.4} ms", khung_ms.len(), khung_ms[khung_ms.len() / 2], khung_ms.last().unwrap());
    assert!(p99 <= 20.0, "p99 khung UI {p99:.3} ms > 20 ms");
}

#[test]
fn chay_an_toan_bat_panic_giu_thong_diep() {
    let log = Log::moi("thong_diep");
    assert_eq!(chay_an_toan(TangId::Da, || Ok::<_, LoiApp>(7)), Ok(7));
    assert_eq!(chay_an_toan::<u8>(TangId::Da, || Err(LoiApp::Huy)), Err(LoiApp::Huy));
    let a = chay_an_toan::<()>(TangId::Mat, || panic!("chữ tĩnh"));
    assert_eq!(a, Err(LoiApp::Panic { tang: TangId::Mat, noi_dung: "chữ tĩnh".into() }));
    let b = chay_an_toan::<()>(TangId::Toc, || panic!("định dạng {}\ndòng hai", 42));
    assert_eq!(b, Err(LoiApp::Panic { tang: TangId::Toc, noi_dung: "định dạng 42\ndòng hai".into() }));
    let c = chay_an_toan::<()>(TangId::Vai, || std::panic::panic_any(5u8));
    assert!(matches!(c, Err(LoiApp::Panic { tang: TangId::Vai, .. })), "{c:?}");
    let dong = log.dong();
    assert_eq!(dong.len(), 3, "mỗi panic đúng 1 dòng (kể cả thông điệp nhiều dòng): {dong:?}");
    assert!(dong[0].contains("chữ tĩnh") && dong[1].contains("định dạng 42 ⏎ dòng hai"), "{dong:?}");
}

#[test]
fn hook_cai_mot_lan_an_toan_da_luong() {
    let log = Log::moi("da_luong");
    let duong = log.duong.clone();
    std::thread::scope(|s| {
        for i in 0..8 {
            let duong = &duong;
            s.spawn(move || {
                cai_hook_panic(duong); // gọi lại nhiều lần, nhiều luồng: vẫn một hook
                for k in 0..25 {
                    let r = chay_an_toan::<()>(TangId::Da, || panic!("luồng {i} lần {k} {}", "x".repeat(300)));
                    assert!(r.is_err());
                }
            });
        }
    });
    let dong = log.dong();
    assert_eq!(dong.len(), 200, "8 luồng × 25 panic = 200 dòng (hook cài 2 lần sẽ ra 400)");
    for d in &dong {
        assert!(d.contains("PANIC") && d.ends_with(&"x".repeat(300)), "dòng bị xen/cắt: {d}");
    }
}

#[test]
fn nhat_ky_gop_loi_va_ghi_tep() {
    let p = std::env::temp_dir().join(format!("xuong_app_loi_nhat_ky_{}.log", std::process::id()));
    let _ = std::fs::remove_file(&p);
    let mut nk = NhatKy::moi(Some(p.clone()));
    let tang = |n: &str| LoiApp::Tang { tang: TangId::Xuong, noi_dung: n.into() };
    nk.ghi(&tang("a"));
    nk.ghi(&LoiApp::Tep { duong: "x.json".into(), noi_dung: "không có".into() });
    nk.ghi(&tang("a"));
    nk.ghi(&LoiApp::Panic { tang: TangId::Da, noi_dung: "p".into() });
    let xem = nk.xem();
    let tom: Vec<_> = xem.loi.iter().map(|d| (d.tang, d.lan)).collect();
    assert_eq!(tom, [(None, 1), (Some(TangId::Xuong), 2), (Some(TangId::Da), 1)], "lỗi lặp gộp + xuống cuối");
    assert_eq!(nk.so_loi(), 4);
    let tep = std::fs::read_to_string(&p).unwrap();
    assert_eq!(tep.lines().count(), 3, "panic không ghi lần hai (hook đã ghi)");
    for i in 0..(TOI_DA_DONG + 50) {
        nk.ghi(&tang(&i.to_string()));
    }
    assert_eq!(nk.xem().loi.len(), TOI_DA_DONG);
    nk.xoa();
    assert_eq!((nk.so_loi(), nk.xem().loi.len()), (0, 0));
    let _ = std::fs::remove_file(&p);
}
