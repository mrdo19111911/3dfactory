//! Tóc đung đưa sau khi đổi đồ rồi đi bộ (lỗi "lọn tóc chìa ra trước trán"): đo lệch đỉnh tóc sống so với bản LBS theo đầu.
#[path = "gd_7_chung/mod.rs"]
mod gd_7_chung;

use gd_7_chung::*;
use std::collections::BTreeMap;
use std::time::Duration;
use xuong_app::kieu::*;
use xuong_app::ung_dung::UngDungXuong;

fn xong(u: &mut UngDungXuong, k: &mut Khung) {
    assert!(u.cho_tinh_xong(Duration::from_secs(900)), "{:?}", u.nhat_ky.xem());
    for _ in 0..12 {
        k.chay(u);
        std::thread::sleep(Duration::from_millis(16));
    }
}

fn doi_do(u: &mut UngDungXuong, k: &mut Khung, cu: &str, moi: &str) {
    u.xu_ly(&[Lenh::MacDo { id: cu.into(), mac: false }, Lenh::MacDo { id: moi.into(), mac: true }]);
    xong(u, k);
}

/// Chờ tóc sống dựng xong.
fn cho_toc(u: &mut UngDungXuong, k: &mut Khung) {
    for _ in 0..6000 {
        if u.toc_song.san_sang() {
            return;
        }
        k.chay(u);
        std::thread::sleep(Duration::from_millis(16));
    }
    panic!("không dựng được tóc sống {:?}", u.nhat_ky.xem());
}

/// (lệch lớn nhất, chỉ số đỉnh) của tóc sống so với LBS khung này; None nếu tóc sống chưa khớp lưới hiện hành.
fn lech_khung(u: &UngDungXuong) -> Option<(f32, usize)> {
    let mut moi = BTreeMap::from([(TangId::Dong, u.kho[&TangId::Dong].clone())]);
    u.tao_dang_toc_vai(&mut moi);
    let lbs = &moi[&TangId::Toc].luoi[0].vi_tri;
    let ra = u.toc_song.ra().filter(|r| r.len() == lbs.len())?;
    Some((0..ra.len()).map(|i| ((lbs[i] - ra[i]).length(), i)).fold((0.0, 0), |a, b| if b.0 > a.0 { b } else { a }))
}

fn di(u: &mut UngDungXuong, k: &mut Khung, n: usize, kq: &mut Vec<(f32, usize)>) {
    for _ in 0..n {
        k.chay(u);
        kq.extend(lech_khung(u));
        std::thread::sleep(Duration::from_millis(16));
    }
}

/// Giữa lúc đi: đổi kiểu tóc / đổi động tác / tắt áo.
#[derive(Clone, Copy, PartialEq)]
enum Giua { Khong, DoiToc, DoiDongTac }

/// Chạy chuỗi đổi đồ (cặp cũ → mới; "" = mặc thêm, "~" = đi bộ rồi Đứng), bật/tắt áo, đi bộ; trả lệch mỗi khung.
fn chay_chuoi(toc: &str, chuoi: &[(&str, &str)], ao: bool, giua: Giua) -> Vec<(f32, usize)> {
    let goc = xuong_app::ghep::goc_du_an();
    let nguon = xuong_app::ghep::nguon_tu_tep(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let mut u = UngDungXuong::moi_ghep(nguon, None);
    u.toc_song.bat = true;
    let mut k = Khung::moi();
    u.xu_ly(&[Lenh::ChonToc { cu: None, moi: Some(toc.into()) }, Lenh::ChonClip { cu: None, moi: Some("dung_nghi".into()) }, Lenh::Phat(true)]);
    xong(&mut u, &mut k);
    cho_toc(&mut u, &mut k);
    for &(cu, moi) in chuoi {
        if cu == "~" {
            u.xu_ly(&[Lenh::ChonClip { cu: None, moi: Some("di_bo".into()) }]);
            di(&mut u, &mut k, 40, &mut Vec::new());
            u.xu_ly(&[Lenh::ChonClip { cu: None, moi: Some("dung_nghi".into()) }]);
            xong(&mut u, &mut k);
        } else if cu.is_empty() {
            u.xu_ly(&[Lenh::MacDo { id: moi.into(), mac: true }]);
            xong(&mut u, &mut k);
        } else {
            doi_do(&mut u, &mut k, cu, moi);
        }
    }
    u.xu_ly(&[Lenh::Xem(LenhXem::AoDungDua(ao))]);
    xong(&mut u, &mut k);
    u.xu_ly(&[Lenh::ChonClip { cu: None, moi: Some("di_bo".into()) }, Lenh::Phat(true)]);
    let mut kq = Vec::new();
    di(&mut u, &mut k, 150, &mut kq);
    match giua {
        Giua::DoiToc => {
            u.xu_ly(&[Lenh::ChonToc { cu: Some(toc.into()), moi: Some("sinh_dai_thang".into()) }]);
            xong(&mut u, &mut k);
            cho_toc(&mut u, &mut k);
            di(&mut u, &mut k, 150, &mut kq);
        }
        Giua::DoiDongTac => {
            for clip in ["dung_nghi", "di_bo"] {
                u.xu_ly(&[Lenh::ChonClip { cu: None, moi: Some(clip.into()) }]);
                di(&mut u, &mut k, 100, &mut kq);
            }
        }
        Giua::Khong => {}
    }
    kq
}

const CS: &str = "bo_cong_so";
const CH: &str = "do_chien";
/// Tóc đi bộ lệch khỏi LBS-Head tối đa (m): bình thường ≤ 0,1; lọn văng 0,7–0,8.
const LECH_TOI_DA: f32 = 0.30;

#[test]
#[ignore = "cần Antonia + đồ thật"]
fn toc_khong_chia_ra_sau_doi_do() {
    let song = "sinh_dai_song";
    let ngua = "voluminous_long_ponytail_with_bones";
    let cac: Vec<(&str, &str, Vec<(&str, &str)>, bool, Giua)> = vec![
        ("mot_lan", song, vec![("", CS)], true, Giua::Khong),
        ("cs_ch_cs", song, vec![("", CS), (CS, CH), ("~", ""), (CH, CS)], true, Giua::Khong),
        ("cs_ch_cs_ao_tat", song, vec![("", CS), (CS, CH), ("~", ""), (CH, CS)], false, Giua::Khong),
        ("ch_cs_ch", song, vec![("", CH), (CH, CS), ("~", ""), (CS, CH)], true, Giua::Khong),
        ("ngua_cs_ch_cs", ngua, vec![("", CS), (CS, CH), ("~", ""), (CH, CS)], true, Giua::Khong),
        ("doi_toc_luc_di", song, vec![("", CS), (CS, CH), (CH, CS)], true, Giua::DoiToc),
        ("doi_dong_tac", song, vec![("", CS), (CS, CH), (CH, CS)], true, Giua::DoiDongTac),
    ];
    let mut xau = Vec::new();
    for (ten, toc, chuoi, ao, giua) in cac {
        let kq = chay_chuoi(toc, &chuoi, ao, giua);
        let (max, i) = kq.iter().copied().fold((0.0, 0), |a, b| if b.0 > a.0 { b } else { a });
        let dau: Vec<String> = kq.iter().take(12).map(|x| format!("{:.0}", x.0 * 100.0)).collect();
        println!("[{ten}] {} khung, lệch max {:.1} cm (đỉnh {i}); 12 khung đầu cm: {}", kq.len(), max * 100.0, dau.join(" "));
        if max > LECH_TOI_DA || kq.is_empty() {
            xau.push(ten);
        }
    }
    assert!(xau.is_empty(), "lọn tóc chìa/văng ở: {xau:?}");
}

/// Chi phí thêm mỗi bước của phép đo nhảy chỗ (= một lần FK thân) so với ms của cả bước tóc sống.
#[test]
#[ignore = "cần Antonia"]
fn chi_phi_do_nhay() {
    let goc = xuong_app::ghep::goc_du_an();
    let nguon = xuong_app::ghep::nguon_tu_tep(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let mut u = UngDungXuong::moi_ghep(nguon, None);
    u.xu_ly(&[Lenh::ChonClip { cu: None, moi: Some("di_bo".into()) }]);
    assert!(u.cho_tinh_xong(Duration::from_secs(900)));
    let nv = u.kho[&TangId::Xuong].du_lieu.nhan_vat.clone().unwrap();
    let tt = u.kho[&TangId::Dong].du_lieu.tu_the.clone().unwrap();
    let (mut mt, t) = (Vec::new(), std::time::Instant::now());
    for _ in 0..20000 {
        xuong_kieu::kieu::the_gioi(&nv.khung, &tt, &mut mt);
    }
    println!("FK thân {} xương: {:.2} us/lần", nv.khung.so_xuong(), t.elapsed().as_secs_f64() * 1e6 / 20000.0);
}

/// Chạy / Quay người / Đi bộ ở Tốc độ 2: tóc vẫn đung đưa (lệch > 1 cm) và không bị đặt lại ngoài lúc đổi clip.
/// Quay người: tóc dài văng ra theo lực ly tâm (đo 69 cm) là vật lý thật, nên không đặt trần lệch.
#[test]
#[ignore = "cần Antonia + đồ thật"]
fn toc_toc_do_2_khong_dat_lai() {
    let goc = xuong_app::ghep::goc_du_an();
    let nguon = xuong_app::ghep::nguon_tu_tep(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let mut u = UngDungXuong::moi_ghep(nguon, None);
    u.toc_song.bat = true;
    u.toc_do = 2.0;
    let mut k = Khung::moi();
    u.xu_ly(&[Lenh::ChonToc { cu: None, moi: Some("sinh_dai_song".into()) }, Lenh::ChonClip { cu: None, moi: Some("dung_nghi".into()) }, Lenh::Phat(true)]);
    xong(&mut u, &mut k);
    cho_toc(&mut u, &mut k);
    let mut xau = Vec::new();
    for clip in ["chay", "quay_nguoi", "di_bo"] {
        u.xu_ly(&[Lenh::ChonClip { cu: None, moi: Some(clip.into()) }]);
        di(&mut u, &mut k, 60, &mut Vec::new()); // chờ tư thế clip mới về (đặt lại một lần)
        let (d0, mut kq) = (u.toc_song.so_dat_lai, Vec::new());
        di(&mut u, &mut k, 200, &mut kq);
        let (dat, max) = (u.toc_song.so_dat_lai - d0, kq.iter().map(|x| x.0).fold(0.0, f32::max));
        println!("[{clip} x2] đặt lại ngoài lúc đổi: {dat}; lệch max {:.1} cm", max * 100.0);
        if dat != 0 || max < 0.01 || (clip != "quay_nguoi" && max > LECH_TOI_DA) {
            xau.push(clip);
        }
    }
    assert!(xau.is_empty(), "sai ở {xau:?}");
}
