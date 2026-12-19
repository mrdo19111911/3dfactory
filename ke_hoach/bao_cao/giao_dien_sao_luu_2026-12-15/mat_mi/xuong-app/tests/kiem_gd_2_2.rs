//! Kiểm độc lập GD-2.2 (`tho.rs` + thế hệ trong `tang.rs`): UI không chờ, huỷ theo thế hệ, chỉ kết quả cuối hiện.
//! Tự viết vòng UI 60 Hz riêng; đo cả thời gian việc UI lẫn độ trễ giữa các khung. Tầng tự viết (spin CPU).

use std::collections::BTreeMap;
use std::time::{Duration, Instant};
use xuong_app::gia::{bo_tang_gia, tang_gia, tang_gia_cho};
use xuong_app::kieu::*;
use xuong_app::tang::bao_dong_xuoi;
use xuong_app::tho::Tho;

fn cao_cua(du: &DuAn) -> f32 {
    1.0 + du.than.values().sum::<f32>() * 0.1
}

fn p(v: &mut Vec<f64>, q: f64) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[((v.len() - 1) as f64 * q).round() as usize]
}

/// Tầng bận CPU `ms` mili-giây (không ngủ) — thử UI khi nền chiếm CPU.
struct Ban(TangId, u64);
impl MayTang for Ban {
    fn tang(&self) -> TangId {
        self.0
    }
    fn tinh(&mut self, du: &DuAn, _: &[&KetQuaTang]) -> Result<KetQuaTang, LoiApp> {
        let t = Instant::now();
        let mut x = 1u64;
        while t.elapsed() < Duration::from_millis(self.1) {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        }
        std::hint::black_box(x);
        Ok(KetQuaTang { luoi: vec![xuong_app::gia::luoi_ong(8, cao_cua(du), 0.1)], ..Default::default() })
    }
}

/// Chạy một phiên kéo: `so_lenh` lệnh ở 60 Hz; mỗi khung: sửa DuAn, `gui`, `nhan`. Trả (thời gian việc từng khung ms,
/// khoảng cách giữa 2 khung ms, kết quả đã hiện theo thứ tự, danh sách (thế hệ → dự án), thế hệ cuối).
struct Phien {
    viec_ms: Vec<f64>,
    cach_ms: Vec<f64>,
    hien: Vec<KetQuaTang>,
    du_an: BTreeMap<u64, DuAn>,
    cuoi: u64,
}

fn keo(tho: &mut Tho, tang: &[TangId], so_lenh: usize) -> Phien {
    let mut du = DuAn::default();
    let mut ph = Phien { viec_ms: vec![], cach_ms: vec![], hien: vec![], du_an: BTreeMap::new(), cuoi: 0 };
    let buoc = Duration::from_secs_f64(1.0 / 60.0);
    let bat_dau = Instant::now();
    let mut truoc: Option<Instant> = None;
    for k in 0..so_lenh {
        while bat_dau.elapsed() < buoc * k as u32 {
            std::thread::sleep(Duration::from_micros(300));
        }
        let t0 = Instant::now();
        if let Some(t) = truoc {
            ph.cach_ms.push((t0 - t).as_secs_f64() * 1e3);
        }
        truoc = Some(t0);
        du.than.insert("Chiều cao".into(), (k + 1) as f32);
        let g = tho.gui(du.clone(), tang.to_vec());
        ph.du_an.insert(g, du.clone());
        ph.cuoi = g;
        ph.hien.extend(tho.nhan());
        ph.viec_ms.push(t0.elapsed().as_secs_f64() * 1e3);
    }
    ph
}

fn kiem_hien(ph: &Phien, ten: &str) {
    let mut cuoi_tang: BTreeMap<TangId, u64> = BTreeMap::new();
    for kq in &ph.hien {
        let t = kq.tang.expect("kết quả không ghi tầng");
        let truoc = cuoi_tang.insert(t, kq.the_he).unwrap_or(0);
        assert!(kq.the_he > truoc, "{ten}: tầng {t:?} hiện thế hệ {} sau {truoc} (lùi/trùng)", kq.the_he);
        let du = ph.du_an.get(&kq.the_he).unwrap_or_else(|| panic!("{ten}: thế hệ {} lạ", kq.the_he));
        let cao = kq.luoi[0].vi_tri[1].y;
        assert!((cao - cao_cua(du)).abs() < 1e-4, "{ten}: kết quả thế hệ {} mang dữ liệu của dự án khác ({cao} vs {})", kq.the_he, cao_cua(du));
    }
}

fn cho_den_cuoi(tho: &mut Tho, ph: &mut Phien, tang: &[TangId], toi_da: Duration) -> Instant {
    let t = Instant::now();
    let mut xong: BTreeMap<TangId, bool> = tang.iter().map(|&t| (t, false)).collect();
    while !xong.values().all(|&b| b) {
        assert!(t.elapsed() < toi_da, "quá {toi_da:?} mà chưa đủ kết quả thế hệ cuối: {xong:?}");
        for kq in tho.nhan() {
            if kq.the_he == ph.cuoi {
                xong.insert(kq.tang.unwrap(), true);
            }
            ph.hien.push(kq);
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    Instant::now()
}

#[test]
fn mot_tang_200ms_keo_60_lenh_moi_giay() {
    let g = tang_gia(200);
    let mut tho = Tho::moi(vec![Box::new(g.clone())]);
    let mut ph = keo(&mut tho, &[TangId::Than], 180); // 3 giây
    let (mut viec, mut cach) = (ph.viec_ms.clone(), ph.cach_ms.clone());
    println!("[GD-2.2] 1 tầng×200 ms, 180 lệnh/3 s: việc UI p50 {:.3} p99 {:.3} max {:.3} ms; cách khung p99 {:.1} max {:.1} ms", p(&mut viec, 0.5), p(&mut viec, 0.99), p(&mut viec, 1.0), p(&mut cach, 0.99), p(&mut cach, 1.0));
    assert!(p(&mut viec, 0.99) <= 20.0, "khung UI p99 vượt 20 ms");
    cho_den_cuoi(&mut tho, &mut ph, &[TangId::Than], Duration::from_secs(2));
    std::thread::sleep(Duration::from_millis(600)); // chờ xem có kết quả cũ trễ nào lọt ra không
    let them = tho.nhan();
    assert!(them.is_empty(), "sau kết quả cuối vẫn có {} kết quả nữa", them.len());
    kiem_hien(&ph, "1 tầng");
    let so_tinh = g.so_lan();
    println!("[GD-2.2] 180 lệnh → {so_tinh} lần tính; hiện {} kết quả; thế hệ cuối {}", ph.hien.len(), ph.cuoi);
    assert!((2..=25).contains(&so_tinh), "tính {so_tinh} lần cho 180 lệnh — không gộp/huỷ?");
    assert_eq!(ph.hien.last().unwrap().the_he, ph.cuoi);
    assert!(tho.lay_loi().is_empty());
}

#[test]
fn chin_tang_lan_het_chuoi_chi_ra_ket_qua_cuoi() {
    let gia = bo_tang_gia(200);
    let mut tho = Tho::moi(gia.iter().map(|g| Box::new(g.clone()) as Box<dyn MayTang>).collect());
    let moi_tang = bao_dong_xuoi(&[TangId::Than], None).into_iter().collect::<Vec<_>>();
    assert_eq!(moi_tang.len(), 9);
    let mut ph = keo(&mut tho, &moi_tang, 120); // 2 giây kéo
    let (mut viec, mut cach) = (ph.viec_ms.clone(), ph.cach_ms.clone());
    println!("[GD-2.2] 9 tầng×200 ms, 120 lệnh: việc UI p99 {:.3} max {:.3} ms; cách khung p99 {:.1} ms", p(&mut viec, 0.99), p(&mut viec, 1.0), p(&mut cach, 0.99));
    assert!(p(&mut viec, 0.99) <= 20.0);
    let t_tha = Instant::now();
    let den = cho_den_cuoi(&mut tho, &mut ph, &moi_tang, Duration::from_secs(5));
    println!("[GD-2.2] từ lúc thả tới đủ 9 tầng thế hệ cuối: {:.2} s (lý thuyết ≤ 9×0,2 + 0,2 = 2,0 s)", (den - t_tha).as_secs_f64());
    kiem_hien(&ph, "9 tầng");
    std::thread::sleep(Duration::from_millis(500));
    assert!(tho.nhan().is_empty(), "còn kết quả sau thế hệ cuối");
    let tong: usize = gia.iter().map(|g| g.so_lan()).sum();
    println!("[GD-2.2] tổng lần tính 9 tầng = {tong} (không huỷ sẽ là 9×120 = 1080)");
    assert!(tong < 300, "huỷ theo thế hệ không có tác dụng: {tong} lần tính");
}

#[test]
fn nen_ban_cpu_khong_lam_cham_ui() {
    let mut tho = Tho::moi(vec![Box::new(Ban(TangId::Than, 200))]);
    let mut ph = keo(&mut tho, &[TangId::Than], 120);
    let mut viec = ph.viec_ms.clone();
    println!("[GD-2.2] nền spin CPU 200 ms: việc UI p99 {:.3} max {:.3} ms", p(&mut viec, 0.99), p(&mut viec, 1.0));
    assert!(p(&mut viec, 0.99) <= 20.0);
    cho_den_cuoi(&mut tho, &mut ph, &[TangId::Than], Duration::from_secs(2));
    kiem_hien(&ph, "spin");
}

#[test]
fn lut_gui_20000_lan_van_nhanh_va_dung_ket_qua_cuoi() {
    let g = tang_gia(5);
    let mut tho = Tho::moi(vec![Box::new(g.clone())]);
    let mut du = DuAn::default();
    let mut ph = Phien { viec_ms: vec![], cach_ms: vec![], hien: vec![], du_an: BTreeMap::new(), cuoi: 0 };
    let t = Instant::now();
    let mut max_ms = 0f64;
    for k in 0..20_000 {
        du.than.insert("x".into(), (k % 97) as f32 + 1.0);
        let t0 = Instant::now();
        ph.cuoi = tho.gui(du.clone(), vec![TangId::Than]);
        ph.du_an.insert(ph.cuoi, du.clone());
        max_ms = max_ms.max(t0.elapsed().as_secs_f64() * 1e3);
    }
    println!("[GD-2.2] 20 000 lần gui: tổng {:.0} ms, lâu nhất {max_ms:.3} ms; đã tính {} lần", t.elapsed().as_secs_f64() * 1e3, g.so_lan());
    assert!(max_ms < 20.0, "một lần gui mất {max_ms} ms");
    cho_den_cuoi(&mut tho, &mut ph, &[TangId::Than], Duration::from_secs(3));
    kiem_hien(&ph, "lụt");
    assert_eq!(ph.hien.last().unwrap().the_he, ph.cuoi);
}

#[test]
fn bo_tho_khi_dang_tinh_khong_treo() {
    let g = tang_gia(300);
    let mut tho = Tho::moi(vec![Box::new(g.clone())]);
    tho.gui(DuAn::default(), vec![TangId::Than]);
    std::thread::sleep(Duration::from_millis(50));
    let t = Instant::now();
    drop(tho);
    let ms = t.elapsed().as_secs_f64() * 1e3;
    println!("[GD-2.2] drop Tho giữa lúc tính 300 ms: {ms:.2} ms");
    assert!(ms < 50.0, "drop chờ luồng nền: {ms} ms");
    // luồng nền tự thoát: sau 700 ms bộ đếm không tăng nữa
    std::thread::sleep(Duration::from_millis(700));
    let n = g.so_lan();
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(g.so_lan(), n, "luồng nền còn chạy sau khi bỏ Tho");
}

#[test]
fn ca_xau_rong_trung_khong_co_may_tang_loi() {
    // không có máy nào: gui không panic, không có kết quả
    let mut tho = Tho::moi(vec![]);
    tho.gui(DuAn::default(), vec![TangId::Than, TangId::Ve]);
    std::thread::sleep(Duration::from_millis(50));
    assert!(tho.nhan().is_empty() && tho.lay_loi().is_empty());
    // tập tầng rỗng không gửi, nhưng thế hệ vẫn tăng đơn điệu; thế hệ nhỏ hơn được nâng lên
    let mut tho = Tho::moi(vec![Box::new(tang_gia(0))]);
    let g1 = tho.gui(DuAn::default(), vec![]);
    let g2 = tho.gui_the_he(DuAn::default(), vec![TangId::Than, TangId::Than], 0);
    assert!(g2 > g1 || g2 == tho.the_he());
    assert!(tho.the_he() >= g2);
    // trùng tầng [Than, Than] chỉ tính 1 lần
    std::thread::sleep(Duration::from_millis(100));
    let kq = tho.nhan();
    assert_eq!(kq.len(), 1, "tầng trùng phải ra 1 kết quả, ra {}", kq.len());
    // tầng Xuong lỗi: Than ra bình thường, Xuong báo lỗi, Da (đọc Xuong) KHÔNG tính; sửa xong thì chạy lại
    let gia = bo_tang_gia(0);
    let mut tho = Tho::moi(gia.iter().map(|g| Box::new(g.clone()) as Box<dyn MayTang>).collect());
    gia[1].dat_hong(true);
    let tat = [TangId::Than, TangId::Xuong, TangId::Da];
    let g = tho.gui(DuAn::default(), tat.to_vec());
    std::thread::sleep(Duration::from_millis(150));
    let kq = tho.nhan();
    let loi = tho.lay_loi();
    println!("[GD-2.2] tầng Xuong lỗi: ra {:?}; lỗi {loi:?}", kq.iter().map(|k| k.tang).collect::<Vec<_>>());
    assert_eq!(kq.iter().map(|k| k.tang.unwrap()).collect::<Vec<_>>(), vec![TangId::Than]);
    assert_eq!(loi.len(), 1);
    assert_eq!(gia[2].so_lan(), 0, "tầng Da vẫn tính dù Xuong lỗi");
    gia[1].dat_hong(false);
    let g2 = tho.gui(DuAn::default(), vec![TangId::Xuong, TangId::Da]);
    assert!(g2 > g);
    std::thread::sleep(Duration::from_millis(150));
    let t: Vec<_> = tho.nhan().iter().map(|k| k.tang.unwrap()).collect();
    assert_eq!(t, vec![TangId::Xuong, TangId::Da], "sau khi sửa lỗi phải tính lại");
    // gui tuần tự có chờ: không mất kết quả nào khi UI không kéo dồn
    let g = tang_gia_cho(TangId::Than, 0);
    let mut tho = Tho::moi(vec![Box::new(g)]);
    for i in 1..=50 {
        let gen = tho.gui(DuAn::default(), vec![TangId::Than]);
        let t = Instant::now();
        let mut thay = false;
        while t.elapsed() < Duration::from_secs(2) && !thay {
            thay = tho.nhan().iter().any(|k| k.the_he == gen);
            std::thread::sleep(Duration::from_millis(1));
        }
        assert!(thay, "lần {i}: mất kết quả thế hệ {gen}");
    }
}
