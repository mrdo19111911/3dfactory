//! Tóc đung đưa (`ung_dung_toc_song.rs`): `--gia`/test mặc định TẮT (hành vi cũ giữ nguyên); `#[ignore]`: Antonia
//! thật + tóc đuôi ngựa, phát `di_bo` ~1 s — đỉnh hữu hạn, gốc tóc bám đầu, ngọn có đung đưa (≤ 30 cm), tắt → LBS.
#[path = "gd_7_chung/mod.rs"]
mod gd_7_chung;

use gd_7_chung::*;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use xuong_app::kieu::*;
use xuong_app::ung_dung::{dung_app_tai, DoiSo, UngDungXuong};
use xuong_kieu::kieu::{TenVrm, Vec3};

#[test]
fn gia_mac_dinh_tat_toc_dung_dua() {
    let goc = std::env::temp_dir().join(format!("xuong_toc_song_{}", std::process::id()));
    let u = dung_app_tai(&DoiSo { gia: true, ..Default::default() }, &goc);
    assert!(!u.toc_song.bat && !u.xem_de_dung().toc_dung_dua);
    let mut u = UngDungXuong::gia(0);
    assert!(!u.toc_song.bat);
    u.xu_ly(&[Lenh::Xem(LenhXem::TocDungDua(true))]);
    assert!(u.toc_song.bat && u.xem_de_dung().toc_dung_dua);
    // kho giả không cấp lưới thô → không dựng, không lỗi
    let mut k = Khung::moi();
    k.on_dinh(&mut u);
    assert!(!u.toc_song.san_sang());
    assert_eq!(u.nhat_ky.so_loi(), 0, "{:?}", u.nhat_ky.xem());
}

/// Một khung như `khung` (phần tóc): tiến giờ, chờ tính, LBS rồi vật lý. Trả (bản LBS, bản đã qua tóc sống).
fn mot_khung(u: &mut UngDungXuong) -> (Vec<Vec3>, Vec<Vec3>) {
    u.buoc_phat(1.0 / 60.0);
    assert!(u.cho_tinh_xong(Duration::from_secs(120)), "{:?}", u.nhat_ky.xem());
    let mut moi = BTreeMap::from([(TangId::Dong, u.kho[&TangId::Dong].clone())]);
    u.tao_dang_toc_vai(&mut moi);
    let lbs = moi[&TangId::Toc].luoi[0].vi_tri.clone();
    u.buoc_toc_song(&mut moi);
    (lbs, moi[&TangId::Toc].luoi[0].vi_tri.clone())
}

#[test]
#[ignore = "cần Antonia + tóc thật"]
fn antonia_duoi_ngua_di_bo_dung_dua() {
    let goc = xuong_app::ghep::goc_du_an();
    let n = xuong_app::ghep::nguon_tu_tep(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let mut u = UngDungXuong::moi_ghep(n, None);
    u.toc_song.bat = true;
    let mut k = Khung::moi();
    u.xu_ly(&[Lenh::ChonToc { cu: None, moi: Some("voluminous_long_ponytail_with_bones".into()) }]);
    assert!(u.cho_tinh_xong(Duration::from_secs(600)), "{:?}", u.nhat_ky.xem());
    u.xu_ly(&[Lenh::ChonClip { cu: None, moi: Some("di_bo".into()) }, Lenh::Phat(true)]);
    let t0 = Instant::now();
    while !u.toc_song.san_sang() {
        assert!(t0.elapsed() < Duration::from_secs(120), "không dựng được TocSong; {:?}", u.nhat_ky.xem());
        mot_khung(&mut u);
        std::thread::sleep(Duration::from_millis(15));
    }
    println!("dựng TocSong (luồng riêng): {:.2} s", t0.elapsed().as_secs_f64());
    let nv = u.kho[&TangId::Xuong].du_lieu.nhan_vat.clone().unwrap();
    let head = nv.khung.dau(nv.khung.vrm_xuong(TenVrm::Head).unwrap());
    let nghi = u.kho[&TangId::Toc].luoi[0].vi_tri.clone();
    // gốc = 10 % đỉnh tóc gần đầu xương Head nhất ở dáng nghỉ
    let mut thu: Vec<usize> = (0..nghi.len()).collect();
    thu.sort_by(|&a, &b| (nghi[a] - head).length().total_cmp(&(nghi[b] - head).length()));
    let goc_toc = &thu[..nghi.len() / 10];
    let (mut lech_max, mut lech_goc, mut ms) = (0.0f32, 0.0f32, Vec::new());
    for _ in 0..60 {
        let (lbs, ra) = mot_khung(&mut u);
        ms.push(u.toc_song.ms as f64);
        assert!(ra.iter().all(|p| p.is_finite()), "đỉnh không hữu hạn");
        lech_max = lech_max.max(lech(&lbs, &ra));
        lech_goc = lech_goc.max(goc_toc.iter().map(|&i| (lbs[i] - ra[i]).length()).fold(0.0, f32::max));
        std::thread::sleep(Duration::from_millis(10));
    }
    ms.sort_by(f64::total_cmp);
    let (l, t) = (&u.kho[&TangId::Toc].luoi[0], Instant::now());
    xuong_kieu::kieu::phap_tuyen(&l.vi_tri, &l.tam, &mut Vec::new());
    println!("{} đỉnh tóc; riêng pháp tuyến {:.2} ms (debug)", l.vi_tri.len(), t.elapsed().as_secs_f64() * 1e3);
    println!("tóc sống: lệch so LBS-Head max {:.1} cm, gốc {:.2} cm; bước+pháp tuyến p50 {:.2} ms, p95 {:.2} ms (debug)", lech_max * 100.0, lech_goc * 100.0, phan_vi(&ms, 0.5), phan_vi(&ms, 0.95));
    assert!(lech_goc < 0.03, "gốc tóc rời đầu {lech_goc} m");
    assert!(lech_max > 0.005 && lech_max < 0.30, "lệch ngọn {lech_max} m");
    u.xu_ly(&[Lenh::Xem(LenhXem::TocDungDua(false))]);
    let (lbs, ra) = mot_khung(&mut u);
    assert_eq!(lbs, ra, "tắt → trùng LBS-Head");
    k.chay(&mut u);
    assert_eq!(u.nhat_ky.so_loi(), 0, "{:?}", u.nhat_ky.xem());
}

/// Chân tóc THẬT (như `dung_toc`): đỉnh cách da ≤ ngưỡng chân, chỉ trong vùng đầu. Trả (chân, kc tới da mọi đỉnh).
fn chan_that(nghi: &[Vec3], nv: &xuong_kieu::kieu::NhanVat) -> (Vec<usize>, Vec<f32>) {
    use xuong_va_cham::kieu::TruongKc;
    let da = xuong_va_cham::kc_hop::KcHop::moi(&nv.dinh, &nv.tam, 1e-6);
    let kc: Vec<f32> = nghi.iter().map(|&p| da.kc(p).0).collect();
    let than = xuong_toc::kieu::ThanToc { dinh: &nv.dinh, tam: &nv.tam, khung: &nv.khung, da: nv.da.as_ref().unwrap(), moc: &[] };
    let nguong = xuong_toc::va_cham_toc::cau_hinh_toc_that().nguong_chan;
    let k = xuong_toc::chan_dau::kc_chan(nghi, &kc, &than, nguong);
    ((0..nghi.len()).filter(|&i| k[i] <= nguong).collect(), kc)
}

/// Đo + chụp lúc đi bộ ở nhịp 60 khung/giây như app (không ngưỡng). `TOC_KIEU` = các id cách nhau dấu phẩy,
/// `TOC_RA` = thư mục ảnh (trống = chỉ đo), `TOC_MAU` = "r,g,b" tuyến tính.
#[test]
#[ignore = "đo + chụp, cần Antonia + GPU"]
fn do_va_chup_di_bo() {
    let bien = |t: &str| std::env::var(t).ok();
    let n = xuong_app::ghep::nguon_tu_tep(&xuong_nguon::doc_ncm::tep_mac_dinh(&xuong_app::ghep::goc_du_an())).expect("nạp Antonia");
    let mut u = UngDungXuong::moi_ghep(n, None);
    u.toc_song.bat = true;
    u.du_an.ngoai_hinh.mau_toc = bien("TOC_MAU").map(|s| s.split(',').map(|x| x.parse().unwrap()).collect::<Vec<f32>>().try_into().unwrap());
    u.xu_ly(&[Lenh::Xem(LenhXem::HienXuong(false)), Lenh::ChonClip { cu: None, moi: Some("di_bo".into()) }, Lenh::Phat(true)]);
    let mut cu = None;
    for id in bien("TOC_KIEU").unwrap_or("voluminous_long_ponytail_with_bones,sinh_dai_thang".into()).split(',') {
        u.xu_ly(&[Lenh::ChonToc { cu: cu.take(), moi: Some(id.into()) }]);
        cu = Some(id.to_string());
        assert!(u.cho_tinh_xong(Duration::from_secs(600)), "{:?}", u.nhat_ky.xem());
        mot_khung(&mut u);
        while !u.toc_song.san_sang() {
            mot_khung(&mut u);
            std::thread::sleep(Duration::from_millis(15));
        }
        let nv = u.kho[&TangId::Xuong].du_lieu.nhan_vat.clone().unwrap();
        let nghi = u.kho[&TangId::Toc].luoi[0].vi_tri.clone();
        let (chan, kc) = chan_that(&nghi, &nv);
        let head = nv.khung.dau(nv.khung.vrm_xuong(TenVrm::Head).unwrap());
        let mut gan: Vec<usize> = (0..nghi.len()).collect();
        gan.sort_by(|&a, &b| (nghi[a] - head).length().total_cmp(&(nghi[b] - head).length()));
        gan.truncate(nghi.len() / 10);
        let mut lech_dinh = vec![0.0f32; nghi.len()];
        // cùng pha bước cho mọi kiểu/mọi bản: về giây 0, đặt lại tóc
        (u.du_an.giay, u.toc_song.can_dat_lai) = (0.0, true);
        // đỉnh trùng vị trí lúc nghỉ (đường may uv của thẻ): khoảng hở giữa chúng khi đi = thẻ bị xé
        let mut dau = std::collections::HashMap::new();
        let cap: Vec<(usize, usize)> = (0..nghi.len()).filter_map(|i| {
            let j = *dau.entry(nghi[i].to_array().map(f32::to_bits)).or_insert(i);
            (j != i).then_some((j, i))
        }).collect();
        let mut ho = 0.0f32;
        let mut luc = Instant::now();
        for _ in 0..128 {
            let (lbs, ra) = mot_khung(&mut u);
            ho = cap.iter().map(|&(i, j)| ra[i].distance(ra[j])).fold(ho, f32::max);
            lech_dinh.iter_mut().zip(lbs.iter().zip(&ra)).for_each(|(m, (a, b))| *m = m.max(a.distance(*b)));
            std::thread::sleep(Duration::from_secs_f64(1.0 / 60.0).saturating_sub(luc.elapsed()));
            luc = Instant::now();
        }
        let do_nhom = |ten: &str, ds: &[usize]| {
            let mut l: Vec<f64> = ds.iter().map(|&i| lech_dinh[i] as f64 * 100.0).collect();
            let mut k: Vec<f64> = ds.iter().map(|&i| kc[i] as f64 * 100.0).collect();
            (l.sort_by(f64::total_cmp), k.sort_by(f64::total_cmp));
            println!("  {ten}: {} đỉnh · lệch LBS p50 {:.2} p95 {:.2} max {:.2} cm · cách da p50 {:.2} max {:.2} cm", l.len(), phan_vi(&l, 0.5), phan_vi(&l, 0.95), phan_vi(&l, 1.0), phan_vi(&k, 0.5), phan_vi(&k, 1.0));
        };
        println!("{id}: {} cặp đỉnh trùng vị trí lúc nghỉ, hở max khi đi {:.2} cm", cap.len(), ho * 100.0);
        do_nhom("\"gốc\" theo bài (10 % gần xương Head)", &gan);
        do_nhom("chân tóc thật (sát da đầu)", &chan);
        do_nhom("mọi đỉnh", &(0..nghi.len()).collect::<Vec<_>>());
        let Some(ra) = bien("TOC_RA") else { continue };
        std::fs::create_dir_all(&ra).unwrap();
        // hai pha đi bộ rồi một lượt đứng yên (bỏ clip)
        for pha in ["0", "1", "dung"] {
            if pha == "dung" {
                u.xu_ly(&[Lenh::ChonClip { cu: Some("di_bo".into()), moi: None }]);
            }
            for _ in 0..32 {
                mot_khung(&mut u);
                std::thread::sleep(Duration::from_millis(16));
            }
            for (ten, do_) in [("truoc", 0.0f32), ("cheo", 40.0), ("ben", 90.0), ("sau", 180.0)] {
                let mut q = xuong_ve::kieu::MayQuay::default();
                q.ti_le = 0.8;
                q.vua_khung((Vec3::new(-0.2, head.y - 0.5, -0.2), Vec3::new(0.2, head.y + 0.22, 0.2)));
                (q.huong, q.khoang_cach) = (do_.to_radians(), q.khoang_cach * 0.8);
                let a = xuong_ve::ve_ngoai(&mut u, 720, 900, &q, 0.0).expect("vẽ");
                std::fs::write(format!("{ra}/{id}_{pha}_{ten}.png"), xuong_anh::png::ghi_png(&a).unwrap()).unwrap();
            }
        }
        u.xu_ly(&[Lenh::ChonClip { cu: None, moi: Some("di_bo".into()) }, Lenh::Phat(true)]);
    }
    assert_eq!(u.nhat_ky.so_loi(), 0, "{:?}", u.nhat_ky.xem());
}

/// Một khung UI đầy đủ ở ~45 khung/s (như kịch bản cửa sổ ẩn); ghi MỖI lần (chữ trạng thái, tầng bẩn trừ Dong/GanDa/Ve,
/// tóc sống sẵn sàng, thế hệ kết quả Toc) đổi. Trả chữ trạng thái.
fn khung_ghi(u: &mut UngDungXuong, k: &mut Khung, t0: Instant, cu: &mut String) -> String {
    let luc = Instant::now();
    k.chay(u);
    let tt = u.xem_de_dung().trang_thai;
    let ban: Vec<_> = u.do_thi.ban().into_iter().filter(|t| !matches!(t, TangId::Dong | TangId::GanDa | TangId::Ve)).collect();
    let toc = u.kho.get(&TangId::Toc).map_or(0, |k| k.the_he);
    let dong = format!("{tt:?} bẩn {ban:?} thế hệ {} (Toc bẩn từ {}, kq Toc {toc}) tóc sống {}", u.do_thi.the_he(), u.do_thi.ban_tu(TangId::Toc), u.toc_song.san_sang());
    if dong != *cu {
        println!("{:6.2} s  {dong}", t0.elapsed().as_secs_f64());
        *cu = dong;
    }
    std::thread::sleep(Duration::from_millis(22).saturating_sub(luc.elapsed()));
    tt
}

/// Đo chữ "Đang đội tóc…" lúc đi bộ: kịch bản `dot6/toc_dep2/_thu/app_toc2.kb.txt` (công sở + dài gợn sóng, đi bộ) chạy
/// không cửa sổ; in dòng thời gian của trạng thái (không ngưỡng).
#[test]
#[ignore = "đo, cần Antonia"]
fn do_chu_trang_thai_di_bo() {
    let n = xuong_app::ghep::nguon_tu_tep(&xuong_nguon::doc_ncm::tep_mac_dinh(&xuong_app::ghep::goc_du_an())).expect("nạp Antonia");
    let mut u = UngDungXuong::moi_ghep(n, None);
    u.toc_song.bat = true;
    let (mut k, t0, mut cu) = (Khung::moi(), Instant::now(), String::new());
    let cho_xong = |u: &mut UngDungXuong, k: &mut Khung, cu: &mut String| {
        while khung_ghi(u, k, t0, cu).starts_with("Đang") || u.xem_de_dung().dang_tinh {
            assert!(t0.elapsed() < Duration::from_secs(300), "{:?}", u.nhat_ky.xem());
        }
    };
    cho_xong(&mut u, &mut k, &mut cu);
    u.xu_ly(&[Lenh::MacDo { id: "bo_cong_so".into(), mac: true }]);
    cho_xong(&mut u, &mut k, &mut cu);
    u.xu_ly(&[Lenh::ChonToc { cu: None, moi: Some("sinh_dai_song".into()) }]);
    cho_xong(&mut u, &mut k, &mut cu);
    println!("{:6.2} s  --- bấm Đi bộ", t0.elapsed().as_secs_f64());
    u.xu_ly(&[Lenh::ChonClip { cu: None, moi: Some("di_bo".into()) }, Lenh::Phat(true)]);
    let t1 = Instant::now();
    let mut doi_toc = Duration::ZERO;
    let mut truoc: Option<(Arc<xuong_toc::kieu::LuoiToc>, Arc<xuong_kieu::kieu::NhanVat>)> = None;
    while t1.elapsed() < Duration::from_secs(15) {
        let l = Instant::now();
        if khung_ghi(&mut u, &mut k, t0, &mut cu).starts_with("Đang đội tóc") {
            doi_toc += l.elapsed();
        }
        // đầu vào của tóc sống đổi: đổi GIÁ TRỊ hay chỉ đổi địa chỉ?
        let Some((toc, nv)) = u.kho.get(&TangId::Toc).and_then(|k| k.du_lieu.toc_tho.clone()) else { continue };
        if let Some((toc0, nv0)) = truoc.as_ref().filter(|(a, b)| !Arc::ptr_eq(a, &toc) || !Arc::ptr_eq(b, &nv)) {
            let (so, max) = nv.dinh.iter().zip(&nv0.dinh).map(|(a, b)| a.distance(*b)).filter(|&d| d > 0.0).fold((0, 0f32), |(n, m), d| (n + 1, m.max(d)));
            let (so_t, max_t) = toc.dinh.iter().zip(&toc0.dinh).map(|(a, b)| a.distance(*b)).filter(|&d| d > 0.0).fold((0, 0f32), |(n, m), d| (n + 1, m.max(d)));
            println!("  toc_tho mới: tóc {so_t} đỉnh đổi (max {:.3} mm) · khung trùng {} · da trùng {} · thân {so} đỉnh đổi (max {:.2} mm) · hình {}→{}", max_t * 1e3, nv.khung == nv0.khung, nv.da == nv0.da, max * 1e3, nv0.hinh.len(), nv.hinh.len());
        }
        truoc = Some((toc, nv));
    }
    println!("15 s đi bộ: chữ \"Đang đội tóc\" hiện tổng {:.2} s", doi_toc.as_secs_f64());
    assert_eq!(u.nhat_ky.so_loi(), 0, "{:?}", u.nhat_ky.xem());
}

/// Thân tính lại ra cùng giá trị lúc đang đi bộ (như khi luồng nền xong 52 hình mặt: `ung_dung_vo` làm bẩn Than, cả
/// chuỗi tầng tính lại, Toc ra Arc mới mà tóc trùng từng đỉnh): tóc đung đưa giữ nguyên, không rơi về tóc cứng theo đầu.
#[test]
#[ignore = "cần Antonia"]
fn tinh_lai_than_giu_toc_song() {
    let n = xuong_app::ghep::nguon_tu_tep(&xuong_nguon::doc_ncm::tep_mac_dinh(&xuong_app::ghep::goc_du_an())).expect("nạp Antonia");
    let mut u = UngDungXuong::moi_ghep(n, None);
    u.toc_song.bat = true;
    u.xu_ly(&[Lenh::ChonToc { cu: None, moi: Some("sinh_dai_song".into()) }]);
    u.xu_ly(&[Lenh::ChonClip { cu: None, moi: Some("di_bo".into()) }, Lenh::Phat(true)]);
    let (mut k, t0) = (Khung::moi(), Instant::now());
    let toc_tho = |u: &UngDungXuong| u.kho.get(&TangId::Toc).and_then(|k| k.du_lieu.toc_tho.clone());
    while !u.toc_song.san_sang() {
        k.chay(&mut u);
        assert!(t0.elapsed() < Duration::from_secs(120), "{:?}", u.nhat_ky.xem());
    }
    for lan in 0..2 {
        let (toc, nv) = toc_tho(&u).expect("Toc có lưới thô");
        u.do_thi.danh_dau_tang(TangId::Than);
        while toc_tho(&u).is_some_and(|(t, n)| Arc::ptr_eq(&t, &toc) && Arc::ptr_eq(&n, &nv)) {
            k.chay(&mut u);
            assert!(t0.elapsed() < Duration::from_secs(240), "lần {lan}: Toc không ra kết quả mới");
        }
        for _ in 0..30 {
            k.chay(&mut u);
            assert!(u.toc_song.san_sang(), "lần {lan}: Toc tính lại cùng giá trị mà tóc đung đưa bị dựng lại");
        }
    }
    assert_eq!(u.nhat_ky.so_loi(), 0, "{:?}", u.nhat_ky.xem());
}
