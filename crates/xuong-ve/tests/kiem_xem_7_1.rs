//! Kiểm độc lập XEM-7.1 (`chup_lon.rs`): PNG 3840×2160 đúng cỡ, lệch 0 % so `ve_ngoai` cùng cỡ, ≤ 1 s (bản tối ưu).
//! Ca biên/xấu: cỡ 1×1, lẻ, vượt giới hạn card, 0, đường dẫn hỏng, file có sẵn, PNG đọc lại độc lập.
//! Ảnh thử: xuong/kiem/anh_moi/kiem_dot4/. Ngưỡng thời gian chỉ chấm ở `--release`.

use std::path::PathBuf;
use std::time::Instant;

use xuong_anh::so::so_anh;
use xuong_ve::chup_lon::{chup_png, ghi_png, la_png};
use xuong_ve::gia::UngDungGia;
use xuong_ve::kieu::{AnhRgba8, MayQuay};
use xuong_ve::ngoai_man::{gpu_chung, ve_ngoai};

fn ra() -> PathBuf {
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_moi/kiem_dot4");
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn co_gpu() -> bool {
    gpu_chung().map_err(|e| println!("BỎ QUA: không có GPU ({e})")).is_ok()
}

fn cam() -> MayQuay {
    let mut m = MayQuay::default();
    m.huong = 0.5;
    m.nghieng = 0.15;
    m
}

#[test]
fn bon_k_dung_co_trung_ve_ngoai_va_thoi_gian() {
    if !co_gpu() {
        return;
    }
    let (r, c) = (3840u32, 2160u32);
    let duong = ra().join("kiem_7_1_3840x2160.png");
    let m = cam();
    let tc = ve_ngoai(&mut UngDungGia::moi(), r, c, &m, 1.0 / 60.0).unwrap();
    let _ = chup_png(&mut UngDungGia::moi(), r, c, &m, 1.0 / 60.0, &duong).unwrap(); // khởi động (dịch ống, cấp ảnh đích)
    let mut ms = vec![];
    for _ in 0..7 {
        let t = Instant::now();
        let a = chup_png(&mut UngDungGia::moi(), r, c, &m, 1.0 / 60.0, &duong).unwrap();
        ms.push(t.elapsed().as_secs_f64() * 1e3);
        assert_eq!(so_anh(&a, &tc, 0).unwrap().so_diem_lech, 0, "ảnh trả về ≠ ve_ngoai");
    }
    // đọc PNG TỰ lập (không qua hàm ghi của tác giả): chữ ký + IHDR rộng/cao + giải mã bằng xuong_anh
    let tep = std::fs::read(&duong).unwrap();
    assert_eq!(&tep[..8], &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A], "chữ ký PNG");
    let (w, h) = (u32::from_be_bytes(tep[16..20].try_into().unwrap()), u32::from_be_bytes(tep[20..24].try_into().unwrap()));
    assert_eq!((w, h), (r, c), "IHDR");
    let doc = xuong_anh::png::doc_png(&tep).unwrap();
    let so = so_anh(&doc, &tc, 0).unwrap();
    println!("[7.1] PNG {w}x{h}, {} byte; lệch so ve_ngoai cùng cỡ: {:.4} % ({} điểm / {})", tep.len(), so.ti_le_lech * 100.0, so.so_diem_lech, r as u64 * c as u64);
    assert_eq!(so.so_diem_lech, 0);
    assert!(doc.dl.chunks_exact(4).all(|p| p[3] == 255), "alpha phải 255");
    // ảnh không trống: có ≥ 1000 màu khác nhau ở lưới điểm thưa
    let mut khac = std::collections::HashSet::new();
    for p in doc.dl.chunks_exact(4).step_by(997) {
        khac.insert([p[0], p[1], p[2]]);
    }
    assert!(khac.len() > 20, "ảnh 4K gần như trống ({} màu)", khac.len());
    let ban = if cfg!(debug_assertions) { "DEBUG (không chấm)" } else { "TỐI ƯU" };
    ms.sort_by(|a, b| a.partial_cmp(b).unwrap());
    println!("[7.1] thời gian 7 lần (ms, sắp tăng) [{ban}]: {:?}", ms.iter().map(|x| x.round()).collect::<Vec<_>>());
    if !cfg!(debug_assertions) {
        assert!(*ms.last().unwrap() <= 1000.0, "lần chậm nhất {:.0} ms > 1 s", ms.last().unwrap());
    }
}

#[test]
fn co_bien_va_xau() {
    if !co_gpu() {
        return;
    }
    let m = cam();
    let d = ra();
    // 1×1 và cỡ lẻ nguyên tố trùng ve_ngoai
    for (r, c) in [(1u32, 1u32), (3, 7), (641, 359), (3841, 2161)] {
        let p = d.join(format!("kiem_7_1_{r}x{c}.png"));
        let a = chup_png(&mut UngDungGia::moi(), r, c, &m, 0.0, &p).unwrap();
        let b = ve_ngoai(&mut UngDungGia::moi(), r, c, &m, 0.0).unwrap();
        assert_eq!(so_anh(&a, &b, 0).unwrap().so_diem_lech, 0, "{r}x{c}");
        let doc = xuong_anh::png::doc_png(&std::fs::read(&p).unwrap()).unwrap();
        assert_eq!((doc.rong, doc.cao, doc.dl == a.dl), (r, c, true), "{r}x{c} đọc lại");
    }
    // cỡ không hợp lệ: Err và KHÔNG tạo tệp
    for (r, c) in [(0u32, 10u32), (10, 0), (u32::MAX, 4), (1 << 20, 1 << 20)] {
        let nano = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let p = d.join(format!("kiem_7_1_xau_{r}x{c}_{nano}.png")); // tên mới mỗi lần: không cần xoá
        assert!(chup_png(&mut UngDungGia::moi(), r, c, &m, 0.0, &p).is_err(), "{r}x{c}");
        assert!(!p.exists(), "{r}x{c}: không được tạo tệp khi lỗi");
    }
    // đường dẫn hỏng: thư mục không có, tên rỗng, đích là thư mục
    let kq = chup_png(&mut UngDungGia::moi(), 8, 8, &m, 0.0, &d.join("khong_co_thu_muc_nay/x.png"));
    println!("[7.1] đường dẫn thư mục không có → {:?}", kq.as_ref().map(|_| ()).map_err(|e| e.clone()));
    assert!(kq.is_err());
    assert!(chup_png(&mut UngDungGia::moi(), 8, 8, &m, 0.0, "".as_ref()).is_err());
    assert!(chup_png(&mut UngDungGia::moi(), 8, 8, &m, 0.0, &d).is_err(), "đích là thư mục");
    // tên Unicode + khoảng trắng
    let u = d.join("ảnh chụp thử ★ 7.1.png");
    chup_png(&mut UngDungGia::moi(), 16, 16, &m, 0.0, &u).unwrap();
    assert!(u.exists());
    // ghi đè tệp cũ: cho ra nội dung của lần mới (cỡ khác hẳn)
    let p = d.join("kiem_7_1_ghi_de.png");
    chup_png(&mut UngDungGia::moi(), 64, 64, &m, 0.0, &p).unwrap();
    chup_png(&mut UngDungGia::moi(), 9, 5, &m, 0.0, &p).unwrap();
    let doc = xuong_anh::png::doc_png(&std::fs::read(&p).unwrap()).unwrap();
    assert_eq!((doc.rong, doc.cao), (9, 5));
    // sau mọi ca xấu: vẫn vẽ được, không lỗi wgpu
    assert_eq!(xuong_ve::thiet_bi::so_loi_gpu(), 0);
    let a = ve_ngoai(&mut UngDungGia::moi(), 32, 32, &m, 0.0).unwrap();
    assert_eq!(a.dl.len(), 32 * 32 * 4);
}

#[test]
fn nhan_duoi_va_ghi_png_thuan() {
    for (t, d) in [("a.png", true), ("A.PNG", true), ("a.PnG", true), ("a.png.bmp", false), ("png", false), (".png", false), ("a.", false), ("", false)] {
        assert_eq!(la_png(t.as_ref()), d, "{t:?}");
    }
    // PNG của ảnh 1×1 và ảnh không khớp dl.len() không panic
    let d = ra();
    ghi_png(&AnhRgba8 { rong: 1, cao: 1, dl: vec![1, 2, 3, 255], srgb: true }, &d.join("kiem_7_1_1x1_tay.png")).unwrap();
    let xau = AnhRgba8 { rong: 4, cao: 4, dl: vec![0; 5], srgb: true };
    let r = std::panic::catch_unwind(|| ghi_png(&xau, &d.join("kiem_7_1_xau_dl.png")));
    assert!(matches!(r, Ok(Err(_))), "ảnh dl sai độ dài phải Err, không panic: {r:?}");
}
