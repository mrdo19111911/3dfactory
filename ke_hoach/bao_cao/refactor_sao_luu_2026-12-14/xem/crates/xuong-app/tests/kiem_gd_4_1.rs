//! Kiểm độc lập GD-4.1 (`tep.rs`): khứ hồi `==` (kể cả từng bit f32), tệp hỏng/thiếu khoá/sai kiểu → lỗi rõ và
//! giữ dự án cũ, ghi lỗi không hỏng tệp cũ. Phần "tắt ngang" + đa luồng ở `kiem_gd_4_1_b.rs`.

use std::path::PathBuf;
use xuong_app::kieu::*;
use xuong_app::tep::{luu, luu_tep, mo, mo_tep, mo_vao, sang_json, tep_tu_json, tu_json, TepDuAn};

pub fn thu_muc(ten: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_moi/kiem_dot2").join(ten);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn xs(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s
}

/// f32 hữu hạn bất kỳ (lấy ngẫu nhiên theo bit, bỏ NaN/vô cực).
fn f32_bat_ky(s: &mut u64) -> f32 {
    loop {
        let f = f32::from_bits((xs(s) >> 20) as u32);
        if f.is_finite() {
            return f;
        }
    }
}

pub fn du_an_day(hat: u64, so: usize) -> DuAn {
    let mut s = hat.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut d = DuAn::default();
    for i in 0..so {
        d.than.insert(format!("than{i}"), f32_bat_ky(&mut s));
        d.mat.insert(format!("mat{i}"), f32_bat_ky(&mut s));
        d.nut_gat_tay.insert(format!("g{i}"), f32_bat_ky(&mut s));
        d.xoay_tay.insert(format!("x{i}"), Quat::from_xyzw(f32_bat_ky(&mut s), f32_bat_ky(&mut s), f32_bat_ky(&mut s), f32_bat_ky(&mut s)));
        d.do_mac.insert(format!("đồ {i}"));
    }
    d.toc = Some("tóc \"dài\"\n\t\\ 😀".into());
    d.clip = Some(String::new());
    d.giay = f32_bat_ky(&mut s);
    d.may_quay = Some([f32_bat_ky(&mut s), 1.0, -0.0, 3.5, 4.5, 5.5]);
    d.cai_dat = CaiDatTang { cach_gan: CachGanDa::Cor, mo_phong_vai: true };
    d
}

fn bit_giong(a: &DuAn, b: &DuAn) -> bool {
    let m = |x: &std::collections::BTreeMap<String, f32>| x.iter().map(|(k, v)| (k.clone(), v.to_bits())).collect::<Vec<_>>();
    let q = |x: &DuAn| x.xoay_tay.iter().map(|(k, v)| (k.clone(), v.to_array().map(f32::to_bits))).collect::<Vec<_>>();
    m(&a.than) == m(&b.than) && m(&a.mat) == m(&b.mat) && m(&a.nut_gat_tay) == m(&b.nut_gat_tay) && q(a) == q(b) && a.giay.to_bits() == b.giay.to_bits()
}

#[test]
fn khu_hoi_bang_va_tung_bit_f32_ngau_nhien() {
    let d = thu_muc("tep_khu_hoi");
    for hat in 1..=12 {
        let a = du_an_day(hat, 400); // 400×5 số mỗi hạt, tổng 24 000 f32 ngẫu nhiên theo bit
        let p = d.join(format!("h{hat}.xuong.json"));
        luu(&a, &p).unwrap();
        let b = mo(&p).unwrap();
        assert_eq!(a, b, "hạt {hat}: mở != lưu");
        assert!(bit_giong(&a, &b), "hạt {hat}: lệch bit f32 (làm tròn kép khi đọc?)");
    }
    // giá trị biên
    let mut a = DuAn::default();
    for (i, v) in [f32::MAX, f32::MIN, f32::MIN_POSITIVE, 1e-45, -1e-45, 0.0, -0.0, 0.1, 16777217.0, 1.0 / 3.0].into_iter().enumerate() {
        a.than.insert(format!("b{i}"), v);
    }
    let b = tu_json(&sang_json(&a).unwrap()).unwrap();
    assert!(bit_giong(&a, &b), "giá trị biên lệch bit: {:?} vs {:?}", a.than, b.than);
    // mặc định + chuỗi rỗng khác None
    let mut a = DuAn::default();
    assert_eq!(tu_json(&sang_json(&a).unwrap()).unwrap(), a);
    a.toc = Some(String::new());
    assert_eq!(tu_json(&sang_json(&a).unwrap()).unwrap().toc, Some(String::new()));
    // xác định: lưu 2 lần ra cùng byte
    assert_eq!(sang_json(&du_an_day(3, 50)).unwrap(), sang_json(&du_an_day(3, 50)).unwrap());
    // tên mẫu + băm nguồn
    let t = TepDuAn { du_an: du_an_day(5, 5), mau: Some("mẫu 1".into()), bam_nguon: Some("ab12".into()) };
    let p = d.join("co_mau.xuong.json");
    luu_tep(&t, &p).unwrap();
    assert_eq!(mo_tep(&p).unwrap(), t);
    luu(&t.du_an, &p).unwrap();
    assert_eq!((mo_tep(&p).unwrap().mau, mo_tep(&p).unwrap().bam_nguon), (None, None));
    // đường dẫn có dấu + khoảng trắng
    let p = thu_muc("thư mục có dấu").join("dự án 1.xuong.json");
    luu(&t.du_an, &p).unwrap();
    assert_eq!(mo(&p).unwrap(), t.du_an);
}

#[test]
fn cat_cut_tung_byte_moi_tien_to_deu_loi() {
    let a = du_an_day(9, 3);
    let s = sang_json(&a).unwrap();
    let thua = s.trim_end().len();
    let mut ok_som = vec![];
    for n in 0..thua {
        if !s.is_char_boundary(n) {
            continue;
        }
        match tu_json(&s[..n]) {
            Ok(_) => ok_som.push(n),
            Err(e) => assert!(matches!(e, LoiApp::DinhDang(_)), "cắt {n}: lỗi sai loại {e:?}"),
        }
    }
    assert!(ok_som.is_empty(), "tệp bị cắt ở byte {ok_som:?} vẫn mở được (mất dữ liệu im lặng)");
    // cắt ở file → mo_vao giữ dự án cũ
    let d = thu_muc("tep_cat");
    let p = d.join("cat.xuong.json");
    std::fs::write(&p, &s.as_bytes()[..s.len() / 2]).unwrap();
    let mut giu = du_an_day(2, 4);
    let truoc = giu.clone();
    let e = mo_vao(&mut giu, &p).unwrap_err();
    println!("[GD-4.1] tệp cắt nửa → {e}");
    assert_eq!(giu, truoc, "lỗi mở làm đổi dự án đang giữ");
}

#[test]
fn thieu_khoa_sai_kieu_phien_ban_la() {
    let goc: serde_json::Value = serde_json::from_str(&sang_json(&du_an_day(1, 2)).unwrap()).unwrap();
    let khoa: Vec<String> = goc.as_object().unwrap().keys().cloned().collect();
    assert!(khoa.len() >= 10, "{khoa:?}");
    let mut khong_nhac_khoa = vec![];
    let mut lenh_vang: Vec<String> = vec![];
    for k in &khoa {
        if k == "mau" || k == "bam_nguon" {
            continue;
        }
        let mut v = goc.clone();
        v.as_object_mut().unwrap().remove(k);
        let r = tep_tu_json(&v.to_string());
        if ["toc", "clip", "may_quay", "cai_dat"].contains(&k.as_str()) {
            // khoá TUỲ CHỌN: vắng = None / cài đặt mặc định (tệp cũ trước GD-7.3/7.5 không có `cai_dat`)
            let ok = r.expect("khoá tuỳ chọn vắng phải mở được");
            assert!(ok.du_an.toc.is_none() || k != "toc");
            if k == "cai_dat" {
                assert_eq!(ok.du_an.cai_dat, CaiDatTang::default(), "tệp không có cai_dat phải ra cài đặt mặc định");
            }
            lenh_vang.push(k.clone());
            continue;
        }
        match r {
            Err(LoiApp::DinhDang(m)) => {
                if !m.contains(k.as_str()) {
                    khong_nhac_khoa.push((k.clone(), m));
                }
            }
            other => panic!("thiếu khoá {k}: phải Err(DinhDang), được {:?}", other.map(|_| ())),
        }
    }
    println!("[GD-4.1] khoá vắng mà vẫn mở được (Option): {lenh_vang:?}");
    println!("[GD-4.1] thiếu khoá mà thông báo không nêu tên khoá: {khong_nhac_khoa:?}");
    assert!(khong_nhac_khoa.is_empty(), "lỗi không nêu rõ khoá: {khong_nhac_khoa:?}");
    // sai kiểu từng khoá + null ở khoá không-Option
    for k in &khoa {
        if k == "mau" || k == "bam_nguon" {
            continue;
        }
        for sai in [serde_json::json!("x"), serde_json::json!(true), serde_json::json!([1, 2, 3])] {
            let mut v = goc.clone();
            v[k] = sai.clone();
            // `toc`/`clip` là Option<String>: chuỗi hợp lệ
            if (k == "toc" || k == "clip") && sai.is_string() {
                continue;
            }
            assert!(tep_tu_json(&v.to_string()).is_err(), "khoá {k} = {sai} phải lỗi");
        }
    }
    for k in ["than", "giay", "phien_ban", "do_mac", "xoay_tay"] {
        let mut v = goc.clone();
        v[k] = serde_json::Value::Null;
        assert!(tep_tu_json(&v.to_string()).is_err(), "{k}=null phải lỗi");
    }
    // phiên bản
    for pb in ["0", "2", "99", "-1", "1.5", "\"1\"", "4294967296", "null"] {
        let mut v = goc.clone();
        v["phien_ban"] = serde_json::from_str(pb).unwrap();
        assert!(tep_tu_json(&v.to_string()).is_err(), "phien_ban {pb} phải lỗi");
    }
    // số không hữu hạn: 1e39 (tràn f32), 1e400, quaternion
    for (k, chu) in [("giay", "1e39"), ("giay", "-1e999")] {
        let mut v = goc.to_string();
        let doi = format!("\"{k}\":");
        let i = v.find(&doi).unwrap() + doi.len();
        let j = i + v[i..].find(|c| c == ',' || c == '}').unwrap();
        v.replace_range(i..j, chu);
        let r = tep_tu_json(&v);
        assert!(r.is_err() || r.as_ref().unwrap().du_an.giay.is_finite(), "{k}={chu}: DuAn chứa số không hữu hạn");
    }
    let mut v = goc.clone();
    v["than"] = serde_json::json!({"a": 1e39});
    assert!(tep_tu_json(&v.to_string()).is_err(), "than.a = 1e39 phải lỗi");
    v["than"] = serde_json::json!({});
    v["xoay_tay"] = serde_json::json!({"x": [0, 0, 0, 1e39]});
    assert!(tep_tu_json(&v.to_string()).is_err(), "quaternion 1e39 phải lỗi");
    v["xoay_tay"] = serde_json::json!({"x": [0, 0, 1]});
    assert!(tep_tu_json(&v.to_string()).is_err(), "quaternion 3 phần tử phải lỗi");
    // khoá lạ bị bỏ qua (tương thích tiến)
    let mut v = goc.clone();
    v["khoa_la"] = serde_json::json!({"x": 1});
    assert_eq!(tep_tu_json(&v.to_string()).unwrap().du_an, tu_json(&goc.to_string()).unwrap());
}

#[test]
fn goc_la_rac_va_tep_he_thong() {
    for s in ["", " \n ", "null", "[]", "42", "\"x\"", "{}", "{", "}{", "\u{feff}{}", "NaN", "{\"phien_ban\":1,}"] {
        assert!(tu_json(s).is_err(), "{s:?} phải lỗi");
    }
    let sau = "[".repeat(200_000);
    assert!(std::panic::catch_unwind(|| tu_json(&sau)).is_ok(), "lồng sâu làm sập (tràn ngăn xếp?)");
    let d = thu_muc("tep_he_thong");
    // không tồn tại / là thư mục / không phải UTF-8 / rỗng
    assert!(matches!(mo(&d.join("khong_co.xuong.json")), Err(LoiApp::Tep { .. })));
    assert!(mo(&d).is_err());
    let p = d.join("nhi_phan.xuong.json");
    std::fs::write(&p, [0xFFu8, 0xFE, 0x00, 0x80, 0xC3, 0x28]).unwrap();
    assert!(matches!(mo(&p), Err(LoiApp::Tep { .. }) | Err(LoiApp::DinhDang(_))));
    std::fs::write(&p, b"").unwrap();
    assert!(mo(&p).is_err());
    // BOM: ghi nhận (Notepad cũ ghi BOM)
    let bom = format!("\u{feff}{}", sang_json(&DuAn::default()).unwrap());
    std::fs::write(&p, bom).unwrap();
    println!("[GD-4.1] tệp hợp lệ có BOM UTF-8 → {:?}", mo(&p).map(|_| "mở được").map_err(|e| e.to_string()));
    // 3000 đột biến 1 byte ngẫu nhiên: không panic; nếu mở được thì phải hữu hạn
    let goc = sang_json(&du_an_day(4, 3)).unwrap().into_bytes();
    let mut s = 77u64;
    let (mut ok, mut loi) = (0, 0);
    for _ in 0..3000 {
        let mut b = goc.clone();
        let i = (xs(&mut s) % b.len() as u64) as usize;
        b[i] = (xs(&mut s) >> 9) as u8;
        let Ok(chu) = String::from_utf8(b) else { continue };
        match std::panic::catch_unwind(|| tu_json(&chu)) {
            Ok(Ok(d)) => {
                ok += 1;
                assert!(d.giay.is_finite() && d.than.values().all(|v| v.is_finite()), "mở được nhưng chứa số không hữu hạn");
            }
            Ok(Err(_)) => loi += 1,
            Err(_) => panic!("đột biến làm panic: {chu}"),
        }
    }
    println!("[GD-4.1] 3000 đột biến: {ok} mở được, {loi} lỗi, 0 panic");
}

#[test]
fn ghi_loi_khong_hong_tep_cu_va_khong_de_rac() {
    let d = thu_muc("tep_ghi_loi");
    let p = d.join("cu.xuong.json");
    let cu = du_an_day(8, 6);
    luu(&cu, &p).unwrap();
    // 1. thư mục đích không tồn tại
    assert!(matches!(luu(&cu, &d.join("khong_co_dir/x.xuong.json")), Err(LoiApp::Tep { .. })));
    // 2. đích là thư mục
    let thu = d.join("la_thu_muc.xuong.json");
    std::fs::create_dir_all(&thu).unwrap();
    assert!(luu(&cu, &thu).is_err());
    // 3. đích chỉ-đọc: ghi lỗi nhưng tệp cũ còn nguyên, tệp tạm được dọn
    let mut q = std::fs::metadata(&p).unwrap().permissions();
    q.set_readonly(true);
    std::fs::set_permissions(&p, q.clone()).unwrap();
    let moi = du_an_day(99, 6);
    let kq = luu(&moi, &p);
    q.set_readonly(false);
    std::fs::set_permissions(&p, q).unwrap();
    println!("[GD-4.1] ghi đè tệp chỉ-đọc → {:?}", kq.as_ref().map(|_| "ĐÈ ĐƯỢC").map_err(|e| e.to_string()));
    match kq {
        Err(_) => assert_eq!(mo(&p).unwrap(), cu, "ghi lỗi nhưng tệp cũ bị đổi"),
        Ok(()) => assert_eq!(mo(&p).unwrap(), moi),
    }
    // 4. không để lại tệp tạm sau các ca lỗi và sau 100 lần ghi thành công
    for i in 0..100 {
        luu(&du_an_day(i + 1, 2), &p).unwrap();
    }
    let rac: Vec<_> = std::fs::read_dir(&d).unwrap().flatten().map(|e| e.file_name().to_string_lossy().to_string()).filter(|n| n.contains(".tam") && n != "cu.xuong.json.tam1_1").collect(); // tam1_1 = tệp dở do bước 5 của lần chạy trước
    assert!(rac.is_empty(), "còn tệp tạm: {rac:?}");
    assert_eq!(mo(&p).unwrap(), du_an_day(100, 2));
    // 5. tệp tạm dở dang nằm cạnh không ảnh hưởng việc mở tệp chính
    std::fs::write(d.join("cu.xuong.json.tam1_1"), "{ nua chung").unwrap();
    assert_eq!(mo(&p).unwrap(), du_an_day(100, 2));
}

#[test]
fn toc_do_du_an_lon() {
    let a = du_an_day(6, 20_000); // 100 000 khoá số + 20 000 quaternion
    let d = thu_muc("tep_lon");
    let p = d.join("lon.xuong.json");
    let t = std::time::Instant::now();
    luu(&a, &p).unwrap();
    let (ms_luu, kb) = (t.elapsed().as_secs_f64() * 1e3, std::fs::metadata(&p).unwrap().len() / 1024);
    let t = std::time::Instant::now();
    let b = mo(&p).unwrap();
    println!("[GD-4.1] DuAn 120k mục: lưu {ms_luu:.0} ms, mở {:.0} ms, {kb} KB (debug)", t.elapsed().as_secs_f64() * 1e3);
    assert_eq!(a, b);
}
