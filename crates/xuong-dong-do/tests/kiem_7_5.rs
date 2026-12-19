//! Kiểm độc lập DONG-7.5 (agent kiểm): ngưỡng (giá trị + hai phía từng chỉ số + NaN không PASS), `do_tat_ca` trên clip giả (lỗi biết trước → đúng
//! lý do FAIL), bảng báo cáo, SVG người que (XML cân thẻ tự kiểm, < 1 MB, thoát ký tự, không NaN). Ví dụ `do_dong_mau` chạy riêng (xem biên bản).
use xuong_dong::gia::khung_gia;
use xuong_dong_do::bao_cao::{do_tat_ca, ly_do_truot};
use xuong_dong_do::gia::{ra_chim_gia, ra_doi_xung_gia, ra_gai_gia, ra_nghi_gia, ra_truot_gia};
use xuong_dong_do::kieu::*;
use xuong_dong_do::ve_svg::{khung_deu, thoat_xml};

fn tot() -> KetQuaDo {
    KetQuaDo { truot_mm: 0.0, chim_mm: 0.0, lap_ti_so: 1.0, gia_toc_max: 1.0, gai: 1.0, doi_xung_mm: 0.0, doi_xung_do: 0.0, vuot_gioi_han: (0, 0.0), ..Default::default() }
}

#[test]
fn nguong_gia_tri() {
    let t = nguong_thu_tuc();
    assert_eq!((t.truot_mm, t.chim_mm, t.lap_ti_so, t.gai, t.doi_xung_mm, t.doi_xung_do, t.gioi_han_do), (1.0, -0.5, 1.5, 4.0, 1.0, 0.5, 0.5));
    assert!(t.gia_toc_max.is_infinite() && !t.kiem_doi_xung);
    assert_eq!(nguong_nhap().truot_mm, 3.0);
    let (di, ch, th, dn, la) = (nguong_cho("di_bo"), nguong_cho("chay"), nguong_cho("tho"), nguong_cho("dung_nghi"), nguong_cho("la"));
    assert_eq!((di.gia_toc_max, ch.gia_toc_max, th.gia_toc_max, dn.gia_toc_max), (60.0, 250.0, 2.0, 2.0));
    assert!(di.kiem_doi_xung && ch.kiem_doi_xung && !th.kiem_doi_xung && la.gia_toc_max.is_infinite() && !la.kiem_doi_xung);
    assert_eq!(Nguong::default(), nguong_thu_tuc());
}

/// Hai phía ngưỡng từng chỉ số: đúng ngưỡng PASS, vượt chút FAIL, chỉ đúng một lý do; NaN → FAIL.
#[test]
fn hai_phia_nguong_va_nan() {
    let n = Nguong { gia_toc_max: 60.0, kiem_doi_xung: true, ..nguong_thu_tuc() };
    assert!(ly_do_truot(&tot(), &n).is_empty());
    let cac: [(&str, Box<dyn Fn(&mut KetQuaDo, f64)>, f64, f64); 8] = [
        ("truot", Box::new(|k, v| k.truot_mm = v), 1.0, 1.0001),
        ("chim", Box::new(|k, v| k.chim_mm = v), -0.5, -0.5001),
        ("lap", Box::new(|k, v| k.lap_ti_so = v), 1.5, 1.5001),
        ("gia_toc", Box::new(|k, v| k.gia_toc_max = v), 60.0, 60.001),
        ("gai", Box::new(|k, v| k.gai = v), 4.0, 4.0001),
        ("doi_xung_mm", Box::new(|k, v| k.doi_xung_mm = v), 1.0, 1.0001),
        ("doi_xung_do", Box::new(|k, v| k.doi_xung_do = v), 0.5, 0.5001),
        ("gioi_han", Box::new(|k, v| k.vuot_gioi_han = (v as usize, 1.0)), 0.0, 1.0),
    ];
    for (ten, dat, bien, qua) in &cac {
        let (mut a, mut b, mut c) = (tot(), tot(), tot());
        dat(&mut a, *bien);
        dat(&mut b, *qua);
        dat(&mut c, f64::NAN);
        assert!(ly_do_truot(&a, &n).is_empty(), "{ten}: đúng ngưỡng phải PASS");
        assert_eq!(ly_do_truot(&b, &n), vec![*ten], "{ten}: vượt phải FAIL đúng một lý do");
        if *ten != "gioi_han" { assert!(ly_do_truot(&c, &n).contains(ten), "{ten}: NaN phải FAIL"); }
    }
    let mut k = tot();
    k.vuot_gioi_han = (0, f64::NAN);
    assert_eq!(ly_do_truot(&k, &n), vec!["gioi_han"], "độ vượt NaN → FAIL");
    // đối xứng chỉ chấm khi bật
    let mut k = tot();
    k.doi_xung_mm = 9.0;
    assert!(ly_do_truot(&k, &nguong_thu_tuc()).is_empty() && !ly_do_truot(&k, &n).is_empty());
}

#[test]
fn do_tat_ca_tren_clip_gia() {
    let k = khung_gia(0, true, &[]);
    let n = nguong_thu_tuc();
    let (kq, dat) = do_tat_ca(&k, &ra_nghi_gia(&k, 60), &n);
    println!("nghỉ giả: {kq:?} → {dat}");
    assert!(dat);
    for (ten, ra, mong) in [
        ("trượt giả", ra_truot_gia(&k, 31), "truot"),
        ("chìm giả", ra_chim_gia(&k, 30), "chim"),
        ("gai giả", ra_gai_gia(&k, 60), "gai"),
    ] {
        let (kq, dat) = do_tat_ca(&k, &ra, &n);
        let ld = ly_do_truot(&kq, &n);
        println!("{ten}: trượt {:.3} chìm {:.3} gai {:.2} → {} ({ld:?})", kq.truot_mm, kq.chim_mm, kq.gai, if dat { "PASS" } else { "FAIL" });
        assert!(!dat && ld.contains(&mong), "{ten}: phải FAIL ở {mong}");
    }
    // đối xứng lệch 5 mm: chấm khi bật (lech_pha 0 qua meta), PASS khi tắt.
    let mut ra = ra_doi_xung_gia(&k, 20, 0.005);
    ra.cd.meta.insert("lech_pha_doi_xung".into(), "0".into());
    let nb = Nguong { kiem_doi_xung: true, ..n.clone() };
    let (kq, dat) = do_tat_ca(&k, &ra, &nb);
    println!("đối xứng lệch 5 mm: {:.4} mm {:.3}° → {dat}", kq.doi_xung_mm, kq.doi_xung_do);
    assert!(!dat && (kq.doi_xung_mm - 5.0).abs() <= 0.01 && ly_do_truot(&kq, &nb).contains(&"doi_xung_mm"));
    let mut sym = ra_doi_xung_gia(&k, 20, 0.0);
    sym.cd.meta.insert("lech_pha_doi_xung".into(), "0".into());
    assert!(do_tat_ca(&k, &sym, &nb).1, "đối xứng giả đạt");
    // clip NaN không PASS
    let mut nan = ra_nghi_gia(&k, 20);
    nan.cd.xoay[40] = glam::Quat::from_xyzw(f32::NAN, 0.0, 0.0, 1.0);
    assert!(!do_tat_ca(&k, &nan, &n).1, "clip NaN không được PASS");
    // lặp: cắt lệch 1 khung → T-lap FAIL (clip lap với bước nhảy ở mối)
    let mut cat = ra_nghi_gia(&k, 30);
    for f in 0..30 {
        let o = cat.cd.o(f, 0);
        cat.cd.tinh_tien[o] = glam::Vec3::new(0.0, 0.0, 0.01 * f as f32 * if f > 14 { 1.0 } else { 0.3 });
    }
    let lap = do_tat_ca(&k, &cat, &n).0.lap_ti_so;
    println!("clip lặp có nhảy: T-lặp {lap:.2}");
    assert!(lap > 1.5);
}

#[test]
fn bang_bao_cao_dinh_dang() {
    let ds = vec![
        DongBaoCao { ten: "dong_a".into(), ket_qua: tot(), dat: true },
        DongBaoCao { ten: "dong_b".into(), ket_qua: KetQuaDo { truot_mm: f64::NAN, vuot_gioi_han: (4, 5.06), ..tot() }, dat: false },
    ];
    let s = bang_bao_cao(&ds);
    println!("{s}");
    let dong: Vec<&str> = s.lines().collect();
    assert_eq!(dong.len(), 3);
    assert!(dong[0].contains("dong_tac") && dong[0].contains("truot_mm") && dong[0].contains("KQ"));
    assert!(dong[1].starts_with("dong_a") && dong[1].trim_end().ends_with("PASS"));
    assert!(dong[2].starts_with("dong_b") && dong[2].contains("4,5.06") && dong[2].trim_end().ends_with("FAIL") && dong[2].contains("NaN"));
    assert_eq!(bang_bao_cao(&[]).lines().count(), 1);
}

/// Kiểm XML tối thiểu: thẻ mở/đóng cân (bỏ <?...?> và thẻ tự đóng), thuộc tính có nháy kép đóng đủ, `&` chỉ trong thực thể.
fn xml_hop_le(s: &str) -> Result<usize, String> {
    let (mut ngan, mut dem, mut i) = (Vec::<String>::new(), 0usize, 0usize);
    let b = s.as_bytes();
    while i < b.len() {
        if b[i] == b'<' {
            let j = s[i..].find('>').ok_or("thẻ không đóng")? + i;
            let t = &s[i + 1..j];
            if t.matches('"').count() % 2 != 0 { return Err(format!("nháy lẻ: {t}")); }
            if t.starts_with('?') { i = j + 1; continue; }
            if let Some(ten) = t.strip_prefix('/') {
                if ngan.pop().as_deref() != Some(ten.trim()) { return Err(format!("thẻ đóng sai: {t}")); }
            } else if !t.ends_with('/') {
                ngan.push(t.split_whitespace().next().unwrap().to_string());
            }
            dem += 1;
            i = j + 1;
        } else {
            if b[i] == b'&' && !["&amp;", "&lt;", "&gt;", "&quot;", "&apos;"].iter().any(|e| s[i..].starts_with(e)) { return Err("& trần".into()); }
            i += 1;
        }
    }
    if ngan.is_empty() { Ok(dem) } else { Err(format!("thẻ chưa đóng: {ngan:?}")) }
}

#[test]
fn svg_hop_le_nho_va_an_toan() {
    let k = khung_gia(0, true, &[]);
    let ra = ra_truot_gia(&k, 31);
    let ds = khung_deu(31, 8);
    let svg = ve_nguoi_que(&k, &ra.cd, &ds, "đi bộ <test> & \"x\" 'y'");
    let so_thẻ = xml_hop_le(&svg).expect("XML hợp lệ");
    let so_line = svg.matches("<line").count();
    println!("SVG 8 khung × {} xương: {} byte, {so_thẻ} thẻ, {so_line} đoạn", k.so_xuong(), svg.len());
    assert!(svg.len() < 1_000_000 && ds.len() == 8 && svg.starts_with("<?xml") && svg.contains("viewBox") && svg.contains("&lt;test&gt;") && !svg.contains("NaN") && !svg.contains("inf"));
    assert_eq!(so_line, 8 * (k.so_xuong() - 1) + 8, "mỗi khung (xương − 1) đoạn + 1 đường sàn");
    assert_eq!(thoat_xml("<&>\"'"), "&lt;&amp;&gt;&quot;&apos;");
    assert_eq!(khung_deu(0, 8), Vec::<usize>::new());
    assert_eq!(khung_deu(3, 8), vec![0, 1, 2]);
    // ca xấu: clip rỗng, khung ngoài, NaN, lệch xương, 0 khung chọn
    for (c, d) in [(ChuyenDong::nghi(&k, 0, 30.0, "x"), vec![0usize]), (ra.cd.clone(), vec![999]), (ra.cd.clone(), vec![]), (ChuyenDong { so_xuong: 2, ..ra.cd.clone() }, vec![0, 1])] {
        xml_hop_le(&ve_nguoi_que(&k, &c, &d, "x")).expect("XML hợp lệ ở ca xấu");
    }
    let mut nan = ra.cd.clone();
    nan.tinh_tien[5] = glam::Vec3::NAN;
    let s = ve_nguoi_que(&k, &nan, &ds, "nan");
    assert!(xml_hop_le(&s).is_ok() && !s.contains("NaN") && !s.contains("nan\""));
    assert!(xml_hop_le(&ve_nguoi_que(&BoKhung::rong(), &ChuyenDong::nghi(&BoKhung::rong(), 3, 30.0, "x"), &[0], "x")).is_ok());
}

/// DONG-3.3/7.5 (đợt 5): chỉ RIÊNG `thu_bien_do` được miễn chìm; mọi tên khác (kể cả gần giống) vẫn chấm chìm −0,5 mm,
/// và `thu_bien_do` vẫn bị chấm các chỉ số khác (trượt, gai).
#[test]
fn chi_rieng_thu_bien_do_duoc_mien_chim() {
    let k = khung_gia(0, true, &[]);
    let chim = ra_chim_gia(&k, 60); // chìm 5 mm
    for ten in ["di_bo", "chay", "tho", "dung_nghi", "ngoi", "quay_nguoi", "thu_bien_do2", "Thu_Bien_Do", "thu_bien_do ", "", "la"] {
        let n = nguong_cho(ten);
        assert!(n.chim_mm == -0.5, "{ten:?}: ngưỡng chìm {}", n.chim_mm);
        let (kq, dat) = do_tat_ca(&k, &chim, &n);
        assert!(!dat && ly_do_truot(&kq, &n).contains(&"chim"), "{ten:?}: chìm 5 mm phải FAIL 'chim'");
    }
    let n = nguong_cho("thu_bien_do");
    assert!(n.chim_mm == f64::NEG_INFINITY);
    let (kq, _) = do_tat_ca(&k, &chim, &n);
    assert!((kq.chim_mm + 5.0).abs() < 1e-6, "vẫn đo/in số chìm: {}", kq.chim_mm);
    assert!(!ly_do_truot(&kq, &n).contains(&"chim"), "thu_bien_do miễn chìm");
    // Vẫn chấm trượt, gai, NaN chìm.
    let (kt, dat_t) = do_tat_ca(&k, &ra_truot_gia(&k, 60), &n);
    assert!(!dat_t && ly_do_truot(&kt, &n).contains(&"truot"));
    let (kg, dat_g) = do_tat_ca(&k, &ra_gai_gia(&k, 60), &n);
    assert!(!dat_g && ly_do_truot(&kg, &n).contains(&"gai"));
    let mut hong = KetQuaDo { chim_mm: f64::NAN, ..tot() };
    hong.gai = 1.0;
    assert!(ly_do_truot(&hong, &n).contains(&"chim"), "NaN chìm vẫn FAIL kể cả thu_bien_do");
}
