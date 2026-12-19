//! Test GD-2.2: thợ nền tính tầng, huỷ theo thế hệ; UI không chờ.
//! Thời gian: chỉ đo phần việc UI trong khung (không tính lúc ngủ chờ khung sau); ngưỡng p99 20 ms có lề rất rộng
//! so với việc thật (~micro giây) nên không chập chờn khi máy bận.
use std::collections::BTreeMap;
use std::time::{Duration, Instant};
use xuong_app::gia::{tang_gia_cho, TangGia};
use xuong_app::kieu::*;
use xuong_app::lich_su::LichSu;
use xuong_app::tang::DoThiTang;
use xuong_app::tho::Tho;

/// Bộ thử: tầng giả Than → Xuong → Da (mỗi tầng `ms`), thợ, đồ thị, kho kết quả đang hiện.
struct Bo {
    gia: Vec<TangGia>,
    tho: Tho,
    dt: DoThiTang,
    hien: BTreeMap<TangId, KetQuaTang>,
}

const BA: [TangId; 3] = [TangId::Than, TangId::Xuong, TangId::Da];

impl Bo {
    fn moi(ms: u64) -> Bo {
        let gia: Vec<TangGia> = BA.iter().map(|&t| tang_gia_cho(t, ms)).collect();
        let tho = Tho::moi(gia.iter().map(|g| Box::new(g.clone()) as Box<dyn MayTang>).collect());
        Bo { gia, tho, dt: DoThiTang::moi(), hien: BTreeMap::new() }
    }
    /// Tầng bẩn trong 3 tầng thử (bỏ tầng không có máy).
    fn ban(&self) -> Vec<TangId> {
        self.dt.ban().into_iter().filter(|t| BA.contains(t)).collect()
    }
    fn gui(&mut self, da: &DuAn) -> u64 {
        let (ban, g) = (self.ban(), self.dt.the_he());
        self.tho.gui_the_he(da.clone(), ban, g)
    }
    /// Một lần lấy kết quả như UI: hiện kết quả, gỡ cờ theo thế hệ. Trả số kết quả nhận.
    fn nhan(&mut self) -> usize {
        let kq = self.tho.nhan();
        for k in &kq {
            let t = k.tang.unwrap();
            assert!(self.dt.xong_the_he(t, k.the_he), "kết quả {t:?} thế hệ {} đã cũ mà vẫn tới UI", k.the_he);
            self.hien.insert(t, k.clone());
        }
        kq.len()
    }
    /// Chờ (vòng hỏi 2 ms) tới khi 3 tầng sạch, tối đa `han`.
    fn cho_sach(&mut self, han: Duration) -> bool {
        let dau = Instant::now();
        while dau.elapsed() < han {
            self.nhan();
            if self.ban().is_empty() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        false
    }
    fn so_lan(&self) -> Vec<usize> {
        self.gia.iter().map(|g| g.so_lan()).collect()
    }
}

fn thanh(v: f32) -> Lenh {
    Lenh::DatThanh { tang: TangId::Than, ten: "Chiều cao".into(), cu: None, moi: Some(v) }
}

/// Chiều cao lưới ống của tầng giả = 1 + 0,1·tổng thanh thân.
fn cao(k: &KetQuaTang) -> f32 {
    k.luoi[0].vi_tri.iter().map(|p| p.y).fold(f32::MIN, f32::max)
}

#[test]
fn keo_60_lenh_moi_giay_ui_khong_cho() {
    let mut b = Bo::moi(200);
    let (mut ls, mut da) = (LichSu::moi(), DuAn::default());
    let mut khung_ms = Vec::new();
    let nhip = Duration::from_micros(16_667);
    let dau = Instant::now();
    ls.thuc_hien(&mut da, &Lenh::BatDauKeo);
    for i in 0..180 {
        let t0 = Instant::now();
        let l = thanh(i as f32 / 100.0);
        ls.thuc_hien(&mut da, &l);
        b.dt.danh_dau(&l);
        b.gui(&da);
        let nhan = b.nhan();
        assert_eq!(nhan, 0, "khung {i}: đang kéo (tầng 200 ms, lệnh mỗi 16,7 ms) thì không kết quả nào còn hiệu lực");
        khung_ms.push(t0.elapsed().as_secs_f64() * 1e3);
        let toi = dau + nhip * (i + 1);
        std::thread::sleep(toi.saturating_duration_since(Instant::now()));
    }
    ls.thuc_hien(&mut da, &Lenh::KetThucKeo);
    let lan_keo = b.so_lan();
    assert!(b.cho_sach(Duration::from_secs(10)), "sau khi thả: 3 tầng phải xong");
    khung_ms.sort_by(f64::total_cmp);
    let p99 = khung_ms[khung_ms.len() * 99 / 100];
    let max = *khung_ms.last().unwrap();
    println!("khung UI: {} mẫu, p50 {:.3} ms, p99 {:.3} ms, max {:.3} ms", khung_ms.len(), khung_ms[90], p99, max);
    println!("số lần tính lúc kéo {lan_keo:?}, tổng {:?}", b.so_lan());
    assert!(p99 <= 20.0, "p99 khung UI {p99:.3} ms > 20 ms");
    // chỉ thế hệ cuối được hiện, đúng giá trị cuối
    let g = b.tho.the_he();
    for t in BA {
        let k = &b.hien[&t];
        assert_eq!(k.the_he, g, "{t:?}");
        assert!((cao(k) - (1.0 + 0.179)).abs() < 1e-5, "{t:?} cao {}", cao(k));
    }
    // huỷ theo thế hệ: 3 s kéo với tầng 200 ms → Than tính ~15 lần (không phải 180), tầng sau gần như không
    let than = b.so_lan()[0];
    assert!(than <= 30, "Than tính {than} lần: không huỷ theo thế hệ");
}

#[test]
fn viec_moi_huy_tang_sau_cua_viec_cu() {
    let mut b = Bo::moi(80);
    let mut da = DuAn::default();
    for v in [0.3, 0.6] {
        let l = thanh(v);
        xuong_app::lenh::ap(&mut da, &l);
        b.dt.danh_dau(&l);
        b.gui(&da);
    }
    assert!(b.cho_sach(Duration::from_secs(10)));
    let n = b.so_lan();
    assert!(n[0] <= 2 && n[1] == 1 && n[2] == 1, "Than ≤ 2, Xuong = Da = 1; được {n:?}");
    assert!(BA.iter().all(|t| b.hien[t].the_he == b.tho.the_he()));
    assert!((cao(&b.hien[&TangId::Da]) - 1.06).abs() < 1e-5);
}

#[test]
fn gop_tap_ban_cua_viec_bi_huy() {
    // việc 1 chỉ bẩn Da, việc 2 chỉ bẩn Than (gửi ngay sau): Da của việc 1 không được mất.
    let mut b = Bo::moi(60);
    let da = DuAn::default();
    b.dt.danh_dau(&thanh(0.0)); // lượt đầu: tính sạch cả 3
    b.gui(&da);
    assert!(b.cho_sach(Duration::from_secs(10)));
    let truoc = b.so_lan();
    b.dt.danh_dau_tang(TangId::Da);
    let g1 = b.gui(&da);
    b.tho.gui_the_he(da.clone(), vec![TangId::Than], g1 + 1);
    let dau = Instant::now();
    while b.hien[&TangId::Than].the_he < g1 + 1 || b.hien[&TangId::Da].the_he < g1 {
        assert!(dau.elapsed() < Duration::from_secs(10), "chờ quá lâu");
        b.nhan();
        std::thread::sleep(Duration::from_millis(2));
    }
    let sau = b.so_lan();
    assert_eq!(sau[0] - truoc[0], 1);
    assert_eq!(sau[2] - truoc[2], 1, "Da của việc bị gộp vẫn được tính");
}

#[test]
fn tang_loi_khong_lam_hong_ui() {
    let mut b = Bo::moi(5);
    b.gia[1].dat_hong(true); // Xuong trả Err
    let da = DuAn::default();
    b.gui(&da);
    let dau = Instant::now();
    let mut loi = Vec::new();
    while loi.is_empty() && dau.elapsed() < Duration::from_secs(10) {
        b.nhan();
        loi.extend(b.tho.lay_loi());
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(matches!(loi.as_slice(), [LoiApp::Tang { tang: TangId::Xuong, .. }]), "{loi:?}");
    std::thread::sleep(Duration::from_millis(50));
    b.nhan();
    assert_eq!(b.so_lan()[2], 0, "Da đọc Xuong lỗi: không tính");
    assert!(b.dt.la_ban(TangId::Xuong) && b.dt.la_ban(TangId::Da) && !b.dt.la_ban(TangId::Than));
    // hết lỗi, gửi lại tập bẩn → xong
    b.gia[1].dat_hong(false);
    b.dt.danh_dau_tang(TangId::Xuong);
    b.gui(&da);
    assert!(b.cho_sach(Duration::from_secs(10)));
}

#[test]
fn bo_tho_khong_cho_tang_dang_tinh() {
    let mut b = Bo::moi(300);
    b.gui(&DuAn::default());
    std::thread::sleep(Duration::from_millis(20));
    let t0 = Instant::now();
    drop(b);
    assert!(t0.elapsed() < Duration::from_millis(100), "bỏ thợ phải không chờ luồng nền");
}
