//! Kiểm độc lập GD-4.1, phần 2: "tắt ngang khi ghi" THẬT (giết tiến trình con đang ghi liên tục) và đa luồng.
//! Tiến trình con = chính tệp test này chạy lại với biến `KIEM_TEP_CON=<đường dẫn>` (do test cha đặt, cha giết).

use std::path::PathBuf;
use std::process::{Command, Stdio};

/// Thư mục gói TRỐNG có thật cho exe con (`XUONG_GOI`): không đọc `xuong/goi/` của người dùng.
fn goi_trong() -> std::path::PathBuf {
    let p = std::env::temp_dir().join("xuong_goi_trong_kiem");
    std::fs::create_dir_all(&p).unwrap();
    p
}
use std::time::{Duration, Instant};
use xuong_app::kieu::*;
use xuong_app::tep::{luu, mo};

fn thu_muc(ten: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_moi/kiem_dot2").join(ten);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// DuAn lớn (~vài trăm KB) phân biệt theo `k` qua `giay`.
fn du_an_k(k: u32) -> DuAn {
    let mut d = DuAn::default();
    for i in 0..6000 {
        d.than.insert(format!("thanh_{i}"), (i + k) as f32 * 0.37);
    }
    d.giay = k as f32;
    d
}

/// Chỉ chạy thật khi là tiến trình con.
#[test]
fn con_ghi_lien_tuc() {
    let Ok(p) = std::env::var("KIEM_TEP_CON") else { return };
    let p = PathBuf::from(p);
    let mut k = 0u32;
    loop {
        let _ = luu(&du_an_k(1 + k % 2), &p);
        k += 1;
    }
}

#[test]
fn giet_tien_trinh_khi_dang_ghi_tep_chinh_van_hop_le() {
    let d = thu_muc("tep_giet");
    let p = d.join("chinh.xuong.json");
    luu(&du_an_k(1), &p).unwrap();
    let hop_le = [du_an_k(1), du_an_k(2)];
    let exe = std::env::current_exe().unwrap();
    let mut s = 12345u64;
    let (mut so_lan, mut du_tam) = (0, 0usize);
    for lan in 0..30 {
        let mut con = Command::new(&exe)
            .args(["con_ghi_lien_tuc", "--exact", "--nocapture", "--test-threads=1"])
            .env("KIEM_TEP_CON", &p)
            .env("XUONG_GOI", goi_trong())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("không chạy được tiến trình con");
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        std::thread::sleep(Duration::from_millis(250 + s % 300)); // đủ để con khởi động rồi ghi vài chục lần
        con.kill().ok(); // giết tiến trình do CHÍNH test này mở
        con.wait().ok();
        let m = mo(&p).unwrap_or_else(|e| panic!("lần giết {lan}: tệp chính HỎNG sau khi tắt ngang: {e}"));
        assert!(hop_le.contains(&m), "lần giết {lan}: tệp chính không phải bản nào đã ghi (giay = {})", m.giay);
        so_lan += 1;
        du_tam += std::fs::read_dir(&d).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().contains(".tam")).count();
    }
    println!("[GD-4.1] {so_lan} lần giết tiến trình đang ghi: tệp chính luôn hợp lệ; tệp tạm dư lại (cộng dồn các lần) = {du_tam}");
}

#[test]
fn da_luong_doc_ghi_cung_tep() {
    let d = thu_muc("tep_da_luong");
    let p = d.join("chung.xuong.json");
    luu(&du_an_k(1), &p).unwrap();
    let dung = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let hop_le: Vec<DuAn> = (1..=4).map(du_an_k).collect();
    let viet: Vec<_> = (1..=4u32)
        .map(|k| {
            let (p, dung) = (p.clone(), dung.clone());
            std::thread::spawn(move || {
                let (mut ok, mut loi) = (0u32, 0u32);
                let a = du_an_k(k);
                while !dung.load(std::sync::atomic::Ordering::Relaxed) {
                    if luu(&a, &p).is_ok() {
                        ok += 1;
                    } else {
                        loi += 1;
                    }
                }
                (ok, loi)
            })
        })
        .collect();
    let doc: Vec<_> = (0..2)
        .map(|_| {
            let (p, dung, hop_le) = (p.clone(), dung.clone(), hop_le.clone());
            std::thread::spawn(move || {
                let (mut ok, mut tep, mut hong) = (0u32, 0u32, 0u32);
                while !dung.load(std::sync::atomic::Ordering::Relaxed) {
                    match mo(&p) {
                        Ok(m) if hop_le.contains(&m) => ok += 1,
                        Ok(_) => hong += 1, // đọc được nhưng KHÔNG phải bản nào đã ghi = trộn
                        Err(LoiApp::Tep { .. }) => tep += 1,
                        Err(_) => hong += 1, // đọc dở dang
                    }
                }
                (ok, tep, hong)
            })
        })
        .collect();
    let t = Instant::now();
    std::thread::sleep(Duration::from_secs(4));
    dung.store(true, std::sync::atomic::Ordering::Relaxed);
    let v: Vec<_> = viet.into_iter().map(|h| h.join().unwrap()).collect();
    let r: Vec<_> = doc.into_iter().map(|h| h.join().unwrap()).collect();
    println!("[GD-4.1] {:.1} s, 4 luồng ghi (ok,lỗi) = {v:?}; 2 luồng đọc (ok, lỗi hệ thống, hỏng/dở) = {r:?}", t.elapsed().as_secs_f64());
    assert!(r.iter().all(|x| x.2 == 0), "luồng đọc thấy tệp dở dang/trộn: {r:?}");
    assert!(mo(&p).is_ok());
    assert!(v.iter().map(|x| x.0).sum::<u32>() > 4, "gần như không ghi được");
    let rac = std::fs::read_dir(&d).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().contains(".tam")).count();
    println!("[GD-4.1] tệp tạm còn lại sau đa luồng: {rac}");
}
