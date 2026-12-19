//! Kiểm độc lập GD-5.1 (thư viện mẫu): quét 100 mẫu ≤ 50 ms (--release), mẫu hỏng bị bỏ + nhật ký, áp mẫu = 1 bước
//! hoàn tác, ca xấu (thư mục không có, tên lạ/Unicode/tên thiết bị Windows/quá dài, trùng tên, tệp bị khoá).
//! Mọi tệp thử nằm trong xuong/kiem/anh_moi/kiem_dot4/gd51_<nano>_*/ (không xoá).

#[path = "kiem_gd_5_1/tro_giup.rs"]
mod tro_giup;
#[path = "kiem_gd_5_1/bai.rs"]
mod bai;
use tro_giup::*;

use std::path::Path;
use std::time::Instant;

use xuong_app::kieu::Lenh;
use xuong_app::lich_su::LichSu;
use xuong_app::loi::NhatKy;
use xuong_app::thu_vien;
use xuong_bang::chay_thu::{bam, chay_khung};
use xuong_bang::thu_vien::BangThuVien;

#[test]
fn quet_100_mau_thoi_gian() {
    let g = goc("100");
    tao(&g, 100);
    // kèm ảnh png cạnh mỗi mẫu (nhận ra, KHÔNG giải mã)
    for m in thu_vien::quet(&g).0 {
        std::fs::write(m.duong.with_extension("png"), b"\x89PNG\r\n\x1a\n-khong-giai-ma").unwrap();
    }
    let mut ms = vec![];
    for _ in 0..30 {
        let t = Instant::now();
        let (m, l) = thu_vien::quet(&g);
        ms.push(t.elapsed().as_secs_f64() * 1e3);
        assert_eq!((m.len(), l.len()), (100, 0));
        assert!(m.iter().all(|x| x.anh.is_some()));
    }
    let (min, giua, max) = thong_ke(ms.clone());
    // một thư mục đủ 100 mẫu (không chia loại): cùng ngưỡng
    let g2 = goc("100_mot_loai");
    for k in 0..100 {
        thu_vien::luu_mau(&g2, "than", &format!("T {k}"), &du_an(k)).unwrap();
    }
    let t = Instant::now();
    let (m2, _) = thu_vien::quet(&g2);
    let mot = t.elapsed().as_secs_f64() * 1e3;
    assert_eq!(m2.len(), 100);
    // 1000 mẫu (tỉ lệ)
    let g3 = goc("1000");
    tao(&g3, 1000);
    let t = Instant::now();
    assert_eq!(thu_vien::quet(&g3).0.len(), 1000);
    let nghin = t.elapsed().as_secs_f64() * 1e3;
    let ban = if cfg!(debug_assertions) { "DEBUG (không chấm)" } else { "TỐI ƯU" };
    println!("[5.1] quét 100 mẫu [{ban}] 30 lần: nhỏ nhất {min:.2} / giữa {giua:.2} / lớn nhất {max:.2} ms; lần đầu {:.2} ms; 100 mẫu một loại {mot:.2} ms; 1000 mẫu {nghin:.1} ms", ms[0]);
    if !cfg!(debug_assertions) {
        assert!(max <= 50.0, "lần chậm nhất {max:.2} ms > 50 ms");
    }
}

#[test]
fn thu_muc_khong_ton_tai_va_dau_vao_la() {
    let g = goc("la");
    let (m, l) = thu_vien::quet(&g.join("khong_co"));
    assert!((m.len(), l.len()) == (0, 0));
    // gốc là tệp
    std::fs::write(g.join("tep"), b"x").unwrap();
    assert!(thu_vien::quet(&g.join("tep")).0.is_empty());
    // thư mục loại là tệp, hoặc loại vắng một nửa
    std::fs::write(g.join("than"), b"x").unwrap();
    std::fs::create_dir_all(g.join("toc")).unwrap();
    thu_vien::luu_mau(&g, "toc", "A", &du_an(1)).unwrap();
    let (m, l) = thu_vien::quet(&g);
    assert_eq!((m.len(), l.len()), (1, 0));
    // luu_mau vào gốc không tạo được (thư mục loại là tệp) → Err không panic
    assert!(thu_vien::luu_mau(&g, "than", "B", &du_an(2)).is_err());
    assert!(thu_vien::luu_mau(&g.join("tep").join("con"), "mat", "C", &du_an(2)).is_err());
    assert!(thu_vien::luu_mau(&g, "../thoat", "D", &du_an(2)).is_err(), "loại có ../ phải bị chặn");
    // đường dẫn rỗng
    let _ = thu_vien::quet(Path::new(""));
}

#[test]
fn ten_la_unicode_trung_ten_va_ten_thiet_bi() {
    bai::ten_la_unicode_trung_ten_va_ten_thiet_bi()
}

#[test]
fn ten_thiet_bi_windows_va_ten_qua_dai_khong_treo_khong_panic() {
    let g = goc("thietbi");
    let dai = "a".repeat(300);
    for ten in ["CON", "nul", "aux", "com1", "LPT1", "prn", "con.", "  ", "", &dai, "a/b\\c:d*e?f\"g<h>i|j", "a\0b"] {
        let g2 = g.clone();
        let ten = ten.to_string();
        let ten_msg = ten.chars().take(12).collect::<String>();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let kq = std::panic::catch_unwind(|| thu_vien::luu_mau(&g2, "toc", &ten, &du_an(1)).map(|m| m.duong));
            tx.send(kq.map_err(|_| "panic".to_string())).ok();
        });
        let kq = rx.recv_timeout(std::time::Duration::from_secs(20)).unwrap_or_else(|_| panic!("TREO với tên {ten_msg:?}"));
        let kq = kq.unwrap_or_else(|e| panic!("{e} với tên {ten_msg:?}"));
        let dau = ten_msg;
        match &kq {
            Ok(d) => {
                let doc = thu_vien::quet(&g).0;
                println!("[5.1] tên {dau:?} → ghi {:?}; quét lại thấy {} mẫu toc", d.file_name().unwrap(), doc.len());
                assert!(d.exists(), "luu_mau báo Ok nhưng tệp {d:?} không có");
            }
            Err(e) => println!("[5.1] tên {dau:?} → Err({e})"),
        }
    }
    // sau mọi ca, không để rác tệp tạm
    let rac: Vec<_> = std::fs::read_dir(g.join("toc")).map(|r| r.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| n.contains(".tam")).collect()).unwrap_or_default();
    assert!(rac.is_empty(), "rác tệp tạm: {rac:?}");
}

#[cfg(windows)]
#[test]
fn tep_bi_khoa_bi_bo_va_ghi_nhat_ky() {
    use std::os::windows::fs::OpenOptionsExt;
    let g = goc("khoa");
    tao(&g, 10);
    let (mau, _) = thu_vien::quet(&g);
    let bi_khoa = mau[3].duong.clone();
    let khoa = std::fs::OpenOptions::new().read(true).write(true).share_mode(0).open(&bi_khoa).unwrap();
    let mut nk = NhatKy::moi(Some(g.join("xuong.log")));
    let t = Instant::now();
    let m = thu_vien::quet_ghi(&g, &mut nk);
    println!("[5.1] 1 tệp bị khoá: quét {} mẫu, {} lỗi, {:.1} ms", m.len(), nk.so_loi(), t.elapsed().as_secs_f64() * 1e3);
    assert_eq!(m.len(), 9, "9 mẫu còn lại phải đọc được");
    assert!(m.iter().all(|x| x.duong != bi_khoa));
    assert_eq!(nk.so_loi(), 1);
    let log = std::fs::read_to_string(g.join("xuong.log")).unwrap();
    assert!(log.lines().count() == 1 && log.contains(&*bi_khoa.file_name().unwrap().to_string_lossy()), "{log}");
    // lưu mẫu trùng tên với tệp đang bị khoá: không ghi đè, ra tệp khác
    let moi = thu_vien::luu_mau(&g, mau[3].loai.as_str(), &mau[3].ten, &du_an(99)).unwrap();
    assert_ne!(moi.duong, bi_khoa);
    drop(khoa);
    assert_eq!(thu_vien::quet(&g).0.len(), 11, "thả khoá thì đọc được lại + mẫu mới");
}

#[test]
fn mau_hong_nhieu_kieu_bi_bo_dung_so_dong_nhat_ky() {
    let g = goc("hong");
    let tot = thu_vien::luu_mau(&g, "do", "Tốt", &du_an(1)).unwrap();
    let hop_le = std::fs::read_to_string(&tot.duong).unwrap();
    let d = g.join("do");
    let mut hong: Vec<(&str, Vec<u8>)> = vec![
        ("bom", [b"\xEF\xBB\xBF".as_slice(), hop_le.as_bytes()].concat()),
        ("cut", hop_le.as_bytes()[..hop_le.len() / 2].to_vec()),
        ("nhi_phan", (0u8..=255).collect()),
        ("utf16", hop_le.encode_utf16().flat_map(|c| c.to_le_bytes()).collect()),
        ("rong", vec![]),
        ("null", b"null".to_vec()),
        ("so_lon", hop_le.replacen("0.0", "1e999", 1).into_bytes()),
        ("long_sau", [vec![b'['; 100_000], vec![b']'; 100_000]].concat()),
        ("kieu_sai", br#"{"phien_ban":"1","than":3}"#.to_vec()),
    ];
    hong.push(("sai_phien_ban", hop_le.replacen("\"phien_ban\": 1", "\"phien_ban\": 999", 1).into_bytes()));
    let n = hong.len();
    for (t, nd) in &hong {
        std::fs::write(d.join(format!("{t}.json")), nd).unwrap();
    }
    let mut nk = NhatKy::moi(Some(g.join("xuong.log")));
    let m = thu_vien::quet_ghi(&g, &mut nk);
    let log = std::fs::read_to_string(g.join("xuong.log")).unwrap_or_default();
    let doc_duoc: Vec<_> = m.iter().map(|x| x.id.clone()).collect();
    println!("[5.1] {n} mẫu hỏng → đọc được {doc_duoc:?}; {} lỗi, {} dòng nhật ký", nk.so_loi(), log.lines().count());
    // BOM có thể chấp nhận hoặc từ chối; còn lại bắt buộc bị bỏ
    let chap_nhan_bom = doc_duoc.iter().any(|i| i == "do/bom");
    let ky_vong_loi = n - usize::from(chap_nhan_bom);
    assert!(doc_duoc.contains(&tot.id));
    assert_eq!(nk.so_loi(), ky_vong_loi, "mỗi mẫu hỏng đúng 1 lỗi; đọc được: {doc_duoc:?}");
    assert_eq!(log.lines().count(), ky_vong_loi, "{log}");
    for (t, _) in &hong {
        if *t != "bom" {
            assert!(!doc_duoc.contains(&format!("do/{t}")), "mẫu hỏng {t} lọt vào thư viện");
            assert!(log.contains(&format!("{t}.json")), "nhật ký thiếu tên tệp {t}.json");
        }
    }
}

#[test]
fn ap_mau_mot_buoc_va_ca_bien() {
    bai::ap_mau_mot_buoc_va_ca_bien()
}

#[test]
fn bang_bam_o_phat_dung_mot_ap_mau() {
    let g = goc("bang");
    tao(&g, 20);
    let (mau, _) = thu_vien::quet(&g);
    let d = du_an(50);
    let xem = thu_vien::xem(&mau, &d);
    let mut bang = BangThuVien::default();
    let kq = chay_khung(&mut bang, &xem, vec![vec![]]);
    assert!(kq[0].lenh.is_empty());
    let (the0, k0) = (0usize, mau.iter().position(|m| m.loai == "than").unwrap());
    assert_eq!(bang.the, the0);
    let o = bang.o[k0];
    assert!(o.is_positive(), "ô mẫu đầu thẻ Thân không có vị trí: {o:?}");
    let kq = chay_khung(&mut bang, &xem, bam(o.center()).into_iter().map(|v| v).collect());
    let lenh: Vec<&Lenh> = kq.iter().flat_map(|k| k.lenh.iter()).collect();
    assert_eq!(lenh.len(), 1, "bấm 1 ô phải đúng 1 lệnh: {lenh:?}");
    let Lenh::ApMau { cu, moi } = lenh[0] else { panic!("không phải ApMau: {:?}", lenh[0]) };
    assert_eq!(**moi, mau[k0].noi_dung);
    assert_eq!(**cu, d.tom_tat(&mau[k0].noi_dung));
    // đưa qua lịch sử: 1 bước hoàn tác, hoàn tác về đúng dự án
    let (mut dd, mut ls) = (d.clone(), LichSu::moi());
    ls.thuc_hien(&mut dd, lenh[0]);
    assert_eq!(ls.so_buoc_lui(), 1);
    assert!(ls.hoan_tac(&mut dd));
    assert_eq!(dd, d);
    // danh sách mẫu rỗng và mẫu tên rất dài: vẽ không panic
    let _ = chay_khung(&mut BangThuVien::default(), &thu_vien::xem(&[], &d), vec![vec![], vec![]]);
}
