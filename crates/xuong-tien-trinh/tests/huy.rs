//! Cờ huỷ: giết tiến trình giữa chừng, cờ bật sẵn, cờ không bật.

mod chung;

use std::fs;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use chung::{nhap, plugin, yeu_cau};
use xuong_loi::{Loi, Plugin};
use xuong_tien_trinh::DA_HUY;

fn toml(ma: &str) -> String {
    format!("ten = \"thu\"\nchuong_trinh = \"python\"\n[[lenh]]\nten = \"chay\"\ndoi_so = [\"-c\", '{ma}']\n")
}

#[test]
fn bat_co_giua_chung_thi_giet_ca_tien_trinh() {
    let d = nhap("huy giua");
    let nhip = d.join("nhip.txt");
    // con ghi thêm một byte mỗi 50 ms vào file nhịp; còn sống thì file còn lớn dần
    let ma = format!(
        r#"import time; [(open(r"{}", "a").write("x"), time.sleep(0.05)) for _ in range(100000)]"#,
        nhip.display()
    );
    let p = plugin(&d, &toml(&ma));
    let huy = AtomicBool::new(false);
    let t0 = Instant::now();
    let kq = thread::scope(|s| {
        s.spawn(|| {
            thread::sleep(Duration::from_millis(200));
            huy.store(true, Ordering::Relaxed);
        });
        p.chay_huy("chay", &yeu_cau(&d), &huy)
    });
    assert!(t0.elapsed() < Duration::from_secs(3), "phải dừng sớm: {:?}", t0.elapsed());
    match kq {
        Err(Loi::ChayLoi(t)) => assert_eq!(t, DA_HUY),
        khac => panic!("muốn ChayLoi(DA_HUY), được {khac:?}"),
    }
    let sau_huy = fs::metadata(&nhip).map(|m| m.len()).unwrap_or(0);
    assert!(sau_huy > 0, "tiến trình con phải đã chạy");
    thread::sleep(Duration::from_millis(600));
    assert_eq!(fs::metadata(&nhip).unwrap().len(), sau_huy, "tiến trình con vẫn còn sống");
}

#[test]
fn co_bat_san_thi_khong_chay() {
    let d = nhap("huy san");
    let dau = d.join("da_chay.txt");
    let ma = format!(r#"open(r"{}", "w").write("x")"#, dau.display());
    let p = plugin(&d, &toml(&ma));
    let huy = AtomicBool::new(true);
    match p.chay_huy("chay", &yeu_cau(&d), &huy) {
        Err(Loi::ChayLoi(t)) => assert_eq!(t, DA_HUY),
        khac => panic!("muốn ChayLoi(DA_HUY), được {khac:?}"),
    }
    thread::sleep(Duration::from_millis(500));
    assert!(!dau.exists(), "cờ bật sẵn thì không được khởi động tiến trình");
}

#[test]
fn co_khong_bat_thi_nhu_chay() {
    let d = nhap("huy khong");
    let p = plugin(&d, &toml(r#"print("xong")"#));
    let huy = AtomicBool::new(false);
    let a = p.chay_huy("chay", &yeu_cau(&d), &huy).unwrap();
    let b = p.chay("chay", &yeu_cau(&d)).unwrap();
    assert_eq!(a.van_ban.trim(), "xong");
    assert_eq!(a.van_ban, b.van_ban);
    assert_eq!(a.ra, b.ra);
}
