//! Test GD-2.1: đồ thị tầng + cờ bẩn, đếm số lần tính bằng tầng giả của `xuong_app::gia`.
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};
use xuong_app::gia::{bo_tang_gia, TangGia};
use xuong_app::kieu::*;
use xuong_app::tang::{self, truoc, DoThiTang};

/// Bọc `TangGia`: ghi thứ tự gọi, kiểm `vao` đúng `truoc(t)`, công tắc `hong` trả Err (TangGia chỉ panic được).
struct MayThu(TangGia, Arc<Mutex<Option<TangId>>>, Arc<Mutex<Vec<TangId>>>);

impl MayTang for MayThu {
    fn tang(&self) -> TangId {
        self.0.tang
    }
    fn tinh(&mut self, du_an: &DuAn, vao: &[&KetQuaTang]) -> Result<KetQuaTang, LoiApp> {
        let t = self.0.tang;
        let tang_vao: Vec<_> = vao.iter().map(|v| v.tang).collect();
        assert_eq!(tang_vao, truoc(t).iter().map(|&p| Some(p)).collect::<Vec<_>>(), "vao của {t:?}");
        let kq = self.0.tinh(du_an, vao)?;
        self.2.lock().unwrap().push(t);
        match *self.1.lock().unwrap() == Some(t) {
            true => Err(LoiApp::Tang { tang: t, noi_dung: "lỗi giả".into() }),
            false => Ok(kq),
        }
    }
}

/// Bộ thử: tầng giả + đồ thị + kho kết quả. `hong` = tầng đang trả lỗi; `nhat_ky` = thứ tự gọi.
struct Bo {
    gia: Vec<TangGia>,
    hong: Arc<Mutex<Option<TangId>>>,
    nhat_ky: Arc<Mutex<Vec<TangId>>>,
    may: Vec<Box<dyn MayTang>>,
    dt: DoThiTang,
    kho: BTreeMap<TangId, KetQuaTang>,
}

impl Bo {
    fn moi() -> Bo {
        let (gia, hong, nhat_ky) = (bo_tang_gia(0), Arc::default(), Arc::default());
        let may = gia.iter().map(|g| Box::new(MayThu(g.clone(), Arc::clone(&hong), Arc::clone(&nhat_ky))) as _).collect();
        Bo { gia, hong, nhat_ky, may, dt: DoThiTang::moi(), kho: BTreeMap::new() }
    }
    /// Chạy một lượt; trả (kết quả, số lần mỗi tầng tính trong lượt) và in bảng số lần.
    fn chay(&mut self, ten: &str, da: &DuAn) -> (Result<Vec<TangId>, tang::LuotLoi>, BTreeMap<TangId, usize>) {
        let c: Vec<usize> = self.gia.iter().map(|g| g.so_lan()).collect();
        let kq = self.dt.chay(&mut self.may, da, &mut self.kho);
        let m = self.gia.iter().zip(c).map(|(g, c)| (g.tang, g.so_lan() - c)).collect();
        println!("{ten:<32} {m:?}");
        (kq, m)
    }
}

fn mong(ds: &[TangId]) -> BTreeMap<TangId, usize> {
    TangId::TAT_CA.iter().map(|&t| (t, ds.contains(&t) as usize)).collect()
}

fn thanh(t: TangId) -> Lenh {
    Lenh::DatThanh { tang: t, ten: "x".into(), cu: Some(0.0), moi: Some(0.5) }
}

#[test]
fn luc_moi_va_khong_lenh() {
    let (mut b, da) = (Bo::moi(), DuAn::default());
    assert_eq!(b.dt.ban(), TangId::TAT_CA.to_vec());
    let (kq, m) = b.chay("lượt đầu", &da);
    assert_eq!((kq.unwrap(), m), (TangId::TAT_CA.to_vec(), mong(&TangId::TAT_CA)));
    assert_eq!(*b.nhat_ky.lock().unwrap(), TangId::TAT_CA.to_vec(), "thứ tự tô-pô");
    let (kq, m) = b.chay("lượt không lệnh", &da);
    assert_eq!((kq.unwrap(), m), (vec![], mong(&[])));
}

/// Mẫu lệnh: (tên, lệnh — `None` = thanh thân KHÔNG đổi xương, tầng gốc, tầng phải tính lại sau lệnh).
type Mau = (&'static str, Option<Lenh>, Vec<TangId>, Vec<TangId>);

fn mau_lenh() -> Vec<Mau> {
    use TangId::*;
    let (q, het) = (Quat::IDENTITY, TangId::TAT_CA.to_vec());
    let mau = DuAnTomTat { toc: Some(None), do_mac: Some(BTreeSet::new()), ..Default::default() };
    let ap = Lenh::ApMau { cu: Box::default(), moi: Box::new(mau) };
    let mau2 = DuAnTomTat { than: Some(BTreeMap::new()), mat: Some(BTreeMap::new()), ..Default::default() };
    let ap2 = Lenh::ApMau { cu: Box::new(mau2), moi: Box::default() };
    let (mgv, dgv) = (vec![Mat, GanDa, Ve], vec![Dong, GanDa, Ve]);
    vec![
        ("cỡ người", Some(Lenh::DatCoNguoi { cu: 1.0, moi: 1.1 }), vec![], vec![]),
        ("màu các phần", Some(Lenh::DatNgoaiHinh(NgoaiHinh::default())), vec![], vec![]),
        ("núm mặt (DatThanh Mat)", Some(thanh(Mat)), vec![Mat], mgv.clone()),
        ("nút gạt", Some(Lenh::DatNutGat { ten: "a".into(), cu: None, moi: Some(1.0) }), vec![Mat], mgv),
        ("đổi tóc", Some(Lenh::ChonToc { cu: None, moi: Some("t".into()) }), vec![Toc], vec![Toc, Ve]),
        ("thanh thân (mặc định)", Some(thanh(Than)), vec![Than], het.clone()),
        ("thanh thân không đổi xương", None, vec![Than], vec![Than, Da, Mat, Toc, Vai, GanDa, Ve]),
        ("mặc đồ", Some(Lenh::MacDo { id: "ao".into(), mac: true }), vec![Vai], vec![Vai, Ve]),
        ("chọn clip", Some(Lenh::ChonClip { cu: None, moi: Some("di".into()) }), vec![Dong], dgv.clone()),
        ("đặt giây", Some(Lenh::DatGiay(1.0)), vec![Dong], dgv.clone()),
        ("xoay xương", Some(Lenh::XoayXuong { xuong: "a".into(), cu: Some(q), moi: Some(q) }), vec![Dong], dgv),
        ("áp mẫu tóc+đồ", Some(ap), vec![Toc, Vai], vec![Toc, Vai, Ve]),
        ("áp mẫu thân+mặt (ở cu)", Some(ap2), vec![Than, Mat], het),
        ("xem", Some(Lenh::Xem(LenhXem::XoaLoi)), vec![], vec![]), ("phát", Some(Lenh::Phat(true)), vec![], vec![]),
        ("bắt đầu kéo", Some(Lenh::BatDauKeo), vec![], vec![]), ("kết thúc kéo", Some(Lenh::KetThucKeo), vec![], vec![]),
    ]
}

fn danh_dau_mau(dt: &mut DoThiTang, l: &Option<Lenh>) {
    if let Some(l) = l { dt.danh_dau(l) } else { dt.danh_dau_thanh_than(false) }
}

#[test]
fn bang_lenh_tinh_lai() {
    let (mut b, da) = (Bo::moi(), DuAn::default());
    b.chay("lượt đầu", &da).0.unwrap();
    for (ten, lenh, goc, ky_vong) in &mau_lenh() {
        assert_eq!(&tang::tang_goc(lenh.as_ref().unwrap_or(&thanh(TangId::Than))), goc, "{ten}");
        danh_dau_mau(&mut b.dt, lenh);
        assert_eq!(b.chay(ten, &da).1, mong(ky_vong), "{ten}");
    }
    b.dt.danh_dau_thanh_than(true);
    assert_eq!(b.chay("thanh thân đổi xương", &da).1, mong(&TangId::TAT_CA));
}

#[test]
fn keo_60_lenh_gop_co() {
    let (mut b, mut da) = (Bo::moi(), DuAn::default());
    b.chay("lượt đầu", &da).0.unwrap();
    for i in 0..60 {
        da.than.insert("cao".into(), i as f32 * 0.01);
        b.dt.danh_dau(&thanh(TangId::Than));
        b.dt.danh_dau(&thanh(TangId::Mat));
    }
    assert_eq!(b.chay("60 lệnh kéo", &da).1, mong(&TangId::TAT_CA));
}

#[test]
fn tang_loi_giu_co_va_tinh_bu() {
    use TangId::*;
    let mut b = Bo::moi();
    b.chay("lượt đầu", &DuAn::default()).0.unwrap();
    let (cu, mut da1) = (b.kho[&Da].clone(), DuAn::default());
    da1.than.insert("cao".into(), 3.0);
    *b.hong.lock().unwrap() = Some(Da);
    b.dt.danh_dau(&thanh(Than));
    let (kq, m) = b.chay("Da lỗi", &da1);
    let e = kq.unwrap_err();
    assert_eq!((e.loi.len(), e.da_tinh), (1, vec![Than, Xuong, Mat, Toc, Dong]));
    assert_eq!(m, mong(&[Than, Xuong, Da, Mat, Toc, Dong]));
    assert_eq!(b.kho[&Da], cu, "giữ kết quả cũ");
    assert_eq!(b.dt.ban(), vec![Da, Vai, GanDa, Ve]);
    *b.hong.lock().unwrap() = None;
    let (kq, m) = b.chay("hết lỗi, tính bù", &da1);
    assert_eq!((kq.unwrap(), m), (vec![Da, Vai, GanDa, Ve], mong(&[Da, Vai, GanDa, Ve])));
    assert!(b.kho[&Da] != cu && b.dt.ban().is_empty(), "kết quả mới, hết bẩn");
}

#[test]
fn tinh_chat_do_thi() {
    let vt = |t: TangId| TangId::TAT_CA.iter().position(|&x| x == t).unwrap();
    for t in TangId::TAT_CA {
        for &p in truoc(t) {
            assert!(vt(p) < vt(t), "{p:?} phải trước {t:?}");
        }
        assert!(tang::sau(t).iter().all(|&c| truoc(c).contains(&t)));
    }
    // vị trí trong TAT_CA tăng ngặt dọc mọi cạnh ⇒ đồ thị không vòng, TAT_CA (= thứ tự `ban()`) là tô-pô.
}

/// Bao đóng vét cạn: lặp tới điểm bất động, không đi vào `chan`.
fn vet_can(goc: &[TangId], chan: Option<TangId>) -> BTreeSet<TangId> {
    let mut tap: BTreeSet<TangId> = goc.iter().copied().collect();
    let ke = |tap: &BTreeSet<TangId>| {
        TangId::TAT_CA.into_iter().find(|&t| Some(t) != chan && !tap.contains(&t) && truoc(t).iter().any(|p| tap.contains(p)))
    };
    while let Some(t) = ke(&tap) {
        tap.insert(t);
    }
    tap
}

#[test]
fn ngau_nhien_1000_chuoi() {
    let mau = mau_lenh();
    let mut hat: u64 = 0x2545_F491_4F6C_DD1D;
    let mut rnd = move |n: u64| {
        (hat ^= hat << 13, hat ^= hat >> 7, hat ^= hat << 17);
        hat % n
    };
    for _ in 0..1000 {
        let mut dt = DoThiTang::moi();
        TangId::TAT_CA.iter().for_each(|&t| dt.xong(t));
        let mut ky_vong = BTreeSet::new();
        for _ in 0..1 + rnd(8) {
            if let Some((_, lenh, goc, _)) = mau.get(rnd(mau.len() as u64 + 1) as usize) {
                danh_dau_mau(&mut dt, lenh);
                ky_vong.extend(vet_can(goc, if lenh.is_none() { Some(TangId::Xuong) } else { None }));
            } else {
                let t = TangId::TAT_CA[rnd(9) as usize];
                dt.danh_dau_tang(t);
                ky_vong.extend(vet_can(&[t], None));
            }
        }
        assert_eq!(dt.ban().into_iter().collect::<BTreeSet<_>>(), ky_vong);
    }
}

#[test]
fn xong_the_he_khong_go_tang_da_ban_lai() {
    let mut dt = DoThiTang::moi();
    TangId::TAT_CA.iter().for_each(|&t| dt.xong(t));
    dt.danh_dau(&thanh(TangId::Mat));
    let g1 = dt.the_he();
    dt.danh_dau(&Lenh::ChonToc { cu: None, moi: Some("t".into()) }); // Ve bẩn lại ở thế hệ sau
    assert!(dt.the_he() > g1);
    assert!(dt.xong_the_he(TangId::Mat, g1), "Mat không bẩn lại: kết quả g1 gỡ được");
    assert!(!dt.xong_the_he(TangId::Ve, g1), "Ve đã bẩn lại sau g1: kết quả cũ không được gỡ cờ");
    assert!(dt.la_ban(TangId::Ve) && !dt.la_ban(TangId::Mat));
    assert!(dt.xong_the_he(TangId::Ve, dt.the_he()));
    let g = dt.the_he();
    dt.danh_dau(&Lenh::Phat(true)); // không bẩn gì: thế hệ không đổi
    assert_eq!(dt.the_he(), g);
}

/// Bật/tắt lông vùng kín (`long_mu`) phải làm bẩn GanDa ở cả lệnh thường, hoàn tác lẫn làm lại; đổi màu thì không bẩn.
#[test]
fn long_mu_lam_ban_gan_da() {
    use std::time::Duration;
    use xuong_app::ung_dung::UngDungXuong;
    let mut u = UngDungXuong::gia(0);
    assert!(u.cho_tinh_xong(Duration::from_secs(5)));
    let dat = |bat: bool, u: &UngDungXuong| Lenh::DatNgoaiHinh(NgoaiHinh { long_mu: bat, ..u.du_an.ngoai_hinh.clone() });
    let (l, ban) = (dat(true, &u), |u: &UngDungXuong| u.do_thi.la_ban(TangId::GanDa));
    u.xu_ly(&[l]);
    assert!(ban(&u), "bật long_mu");
    assert!(u.cho_tinh_xong(Duration::from_secs(5)) && !ban(&u));
    let l = dat(false, &u);
    u.xu_ly(&[l]);
    assert!(ban(&u), "tắt long_mu");
    assert!(u.cho_tinh_xong(Duration::from_secs(5)));
    u.hoan_tac();
    assert!(ban(&u) && u.du_an.ngoai_hinh.long_mu, "hoàn tác");
    assert!(u.cho_tinh_xong(Duration::from_secs(5)));
    u.lam_lai();
    assert!(ban(&u) && !u.du_an.ngoai_hinh.long_mu, "làm lại");
    assert!(u.cho_tinh_xong(Duration::from_secs(5)));
    let mau = NgoaiHinh { mau_toc: Some([0.2, 0.3, 0.4]), ..u.du_an.ngoai_hinh.clone() };
    u.xu_ly(&[Lenh::DatNgoaiHinh(mau)]);
    assert!(u.du_an.ngoai_hinh.mau_toc.is_some() && !ban(&u), "chỉ đổi màu thì GanDa không bẩn");
}
