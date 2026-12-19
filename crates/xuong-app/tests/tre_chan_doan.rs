//! Đo NHỊP từng phần khi kéo "Chân dài" trên Antonia thật: thân, áo (kèm đồ lót), tóc đổi mấy lần, cách nhau bao lâu.
//! Không dùng tên "Chiều cao": Antonia không có thanh thân tên đó (thanh Chiều cao của app chỉ phóng cỡ người) → thân đứng yên,
//! áo lấy lại bản đã nhớ, số đo đẹp giả. `keo` kiểm thân có đổi thật.
//! 4 ca × 3 lần. Không cửa sổ, bộ vẽ giả. `#[ignore]`: cần Antonia thật. Thời gian chỉ IN, không chấm (chạy lúc máy rảnh);
//! CHẤM hình cuối: phải trùng từng đỉnh với app thứ hai tính MỘT lần ở giá trị cuối.
//! `XUONG_DO_KHUNG=1` in thêm ms từng tầng nền mỗi 2 s.
use std::time::{Duration, Instant};
use xuong_app::kieu::*;
use xuong_app::tre::DoTre;
use xuong_app::ung_dung::UngDungXuong;
use xuong_bang::chay_thu::{ctx_moi, dau_vao};
use xuong_ve::gia::BoVeGia;
use xuong_ve::kieu::UngDung;

const KHUNG: Duration = Duration::from_nanos(16_666_667);
const SO_KHUNG: u32 = 90;
const HAN: Duration = Duration::from_secs(900);
/// Thân, áo + đồ lót, tóc.
const DO: [TangId; 3] = [TangId::GanDa, TangId::Vai, TangId::Toc];

/// "Chân dài" ở khung `k` của lần kéo `lan` (mỗi lần một đoạn khác để không trúng thân đã nhớ).
fn chan_dai(lan: u32, k: u32) -> Vec<Lenh> {
    let v = 0.1 * lan as f32 + 0.5 * (k as f32 / SO_KHUNG as f32);
    ["MR dai dui L", "MR dai dui R", "MR dai cang chan L", "MR dai cang chan R"].map(|t| Lenh::DatThanh { tang: TangId::Than, ten: t.into(), cu: None, moi: Some(v) }).into()
}

fn diem(u: &UngDungXuong, t: TangId) -> Vec<xuong_kieu::kieu::Vec3> {
    u.kho.get(&t).iter().flat_map(|k| &k.luoi).flat_map(|l| l.vi_tri.iter().copied()).collect()
}

/// Lệch lớn nhất (mm).
fn lech_mm(a: &[xuong_kieu::kieu::Vec3], b: &[xuong_kieu::kieu::Vec3]) -> f32 {
    assert_eq!(a.len(), b.len(), "số đỉnh");
    a.iter().zip(b).map(|(p, q)| p.distance(*q)).fold(0.0, f32::max) * 1e3
}

fn ms(a: Instant, b: Instant) -> f64 {
    (b - a).as_secs_f64() * 1e3
}

fn pv(v: &[f64], q: f64) -> f64 {
    let mut v = v.to_vec();
    v.sort_by(f64::total_cmp);
    v.get(((v.len() as f64 * q).ceil() as usize).max(1) - 1).copied().unwrap_or(f64::NAN)
}

fn mo_app() -> UngDungXuong {
    let n = xuong_app::ghep::nguon_tu_tep(&xuong_nguon::doc_ncm::tep_mac_dinh(&xuong_app::ghep::goc_du_an())).expect("nạp Antonia");
    let mut u = UngDungXuong::moi_ghep(n, None);
    cho_xong(&mut u);
    u
}

fn cho_xong(u: &mut UngDungXuong) {
    assert!(u.cho_tinh_xong(HAN), "{:?}", u.nhat_ky.xem());
}

fn chon(u: &mut UngDungXuong, ao: Option<&str>, toc: bool) {
    let mut lenh: Vec<Lenh> = u.du_an.do_mac.iter().map(|id| Lenh::MacDo { id: id.clone(), mac: false }).collect();
    lenh.extend(ao.map(|id| Lenh::MacDo { id: id.into(), mac: true }));
    lenh.push(Lenh::ChonToc { cu: u.du_an.toc.clone(), moi: toc.then(|| u.xem.chon_toc.kieu[0].id.clone()) });
    u.xu_ly(&lenh);
    cho_xong(u);
}

fn keo(u: &mut UngDungXuong, ten: &str, lan: u32) {
    let (ctx, mut bv) = (ctx_moi(), BoVeGia::default());
    let mut chay = |u: &mut UngDungXuong, lenh: &[Lenh], k: u32| {
        let t = Instant::now();
        ctx.run_pass(dau_vao(1280.0, 800.0, Vec::new(), k as f64 / 60.0), |c| u.giao_dien(c)).drop_without_applying_deltas();
        u.xu_ly(lenh);
        let _ = u.khung(1.0 / 60.0, &mut bv);
        xuong_ve::do_khung::het_khung();
        ms(t, Instant::now())
    };
    u.xu_ly(&chan_dai(lan, 0));
    cho_xong(u);
    chay(u, &[], 0);
    let than_dau = diem(u, TangId::GanDa);
    u.tre = DoTre::moi();
    u.xu_ly(&[Lenh::BatDauKeo]);
    let dau = Instant::now();
    let mut cu = DO.map(|t| u.canh.the_he_tang(t));
    let mut luc = [vec![dau], vec![dau], vec![dau]];
    let (mut ui, mut lech, mut tre_toi_da) = (Vec::new(), 0, 0);
    for k in 1..=SO_KHUNG {
        if let Some(con) = (dau + KHUNG * (k - 1)).checked_duration_since(Instant::now()) {
            std::thread::sleep(con);
        }
        ui.push(chay(u, &chan_dai(lan, k), k));
        let nay = DO.map(|t| u.canh.the_he_tang(t));
        for i in 0..3 {
            if nay[i] != cu[i] {
                luc[i].push(Instant::now());
            }
        }
        lech += (nay[1] != nay[0]) as u32;
        tre_toi_da = tre_toi_da.max(nay[0].unwrap_or(0).abs_diff(nay[1].unwrap_or(0)));
        cu = nay;
    }
    let tha = Instant::now();
    u.xu_ly(&[Lenh::KetThucKeo]);
    let (mut k, mut than_dung) = (SO_KHUNG, None);
    while !u.do_thi.ban().is_empty() {
        assert!(tha.elapsed() < Duration::from_secs(60), "thả tay 60 s chưa xong: {:?}", u.do_thi.ban());
        std::thread::sleep(KHUNG);
        k += 1;
        chay(u, &[], k);
        if !u.do_thi.la_ban(TangId::GanDa) {
            than_dung.get_or_insert(ms(tha, Instant::now()));
        }
    }
    let het = ms(tha, Instant::now());
    assert!(lech_mm(&than_dau, &diem(u, TangId::GanDa)) > 10.0, "kéo mà thân không đổi: số đo vô nghĩa");
    let cach: Vec<f64> = luc[0].windows(2).skip(1).map(|w| ms(w[0], w[1])).collect();
    luc[0].push(tha);
    let dung = luc[0].windows(2).map(|w| ms(w[0], w[1])).fold(0.0, f64::max);
    println!("[NHIP {ten} {lan}] thân đổi {} lần: p50 {:.0} p95 {:.0} đứng dài nhất {dung:.0} ms | áo+lót đổi {} lần, tóc {} lần | {lech}/{SO_KHUNG} khung thân ≠ áo+lót (xa nhất {tre_toi_da} lượt) | thả: thân đúng {:.0}, tất cả {het:.0} ms | khung UI p99 {:.1} ms | trễ lệnh p50 {:.0} p95 {:.0} ms",
        luc[0].len() - 2, pv(&cach, 0.5), pv(&cach, 0.95), luc[1].len() - 1, luc[2].len() - 1, than_dung.unwrap_or(0.0), pv(&ui, 0.99),
        u.tre.p50_ms().unwrap_or(0.0), u.tre.p95_ms().unwrap_or(0.0));
}

/// Ngay sau khi thả: cảnh đang giữ kết quả mới nhất, và nó trùng từng đỉnh với app tính MỘT lần ở giá trị cuối. Chỉ cho lệch
/// các đỉnh môi của thân (≤ 400 đỉnh, ≤ 0,6 mm): luồng nền dựng 52 hình mặt xê môi, hai app xong lúc khác nhau.
fn so_hinh_cuoi(u: &UngDungXuong, mot: &UngDungXuong, ten: &str) {
    for t in DO {
        let (a, b) = (diem(u, t), diem(mot, t));
        let xa = lech_mm(&a, &b);
        let so = a.iter().zip(&b).filter(|(p, q)| p.distance(**q) > 1e-6).count();
        println!("[CUOI {ten}] {t:?}: {so}/{} đỉnh lệch, xa nhất {xa:.4} mm so với tính một lần", a.len());
        assert_eq!(u.canh.the_he_tang(t), u.kho.get(&t).map(|k| k.the_he), "{ten} {t:?}: cảnh chưa giữ bản cuối");
        assert!(u.kho[&t].the_he >= u.do_thi.ban_tu(t), "{ten} {t:?}: kho chưa có lượt cuối");
        assert!(so == 0 || (t == TangId::GanDa && so <= 400 && xa <= 0.6), "{ten} {t:?}: hình cuối sai");
    }
}

#[test]
#[ignore = "cần Antonia thật; đo lúc máy rảnh"]
fn nhip_keo_4_ca() {
    let (mut u, mut mot) = (mo_app(), mo_app());
    mot.xu_ly(&chan_dai(3, SO_KHUNG));
    cho_xong(&mut mot);
    for (ten, ao, toc) in [("do lot", None, false), ("do lot + toc", None, true), ("do chien", Some("do_chien"), false), ("cong so + toc", Some("bo_cong_so"), true)] {
        chon(&mut u, ao, toc);
        chon(&mut mot, ao, toc);
        for lan in 1..=3 {
            keo(&mut u, ten, lan);
        }
        so_hinh_cuoi(&u, &mot, ten);
    }
}
