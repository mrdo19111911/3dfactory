//! Kiểm ĐỘC LẬP GD-2.1 (agent kiểm, không phải tác giả). Máy tầng giả riêng: bọc `TangGia` để đếm, mỗi tầng tính
//! "dấu vân" = băm(tham số riêng của tầng trong `DuAn` + dấu vân các tầng `truoc`), so với dấu vân tính lại từ đầu.
use std::collections::{hash_map::DefaultHasher, BTreeMap, BTreeSet};
use std::hash::{Hash, Hasher};
use std::sync::{Arc, Mutex};
use xuong_app::gia::{tang_gia_cho, TangGia};
use xuong_app::kieu::*;
use xuong_app::lenh::ap;
use xuong_app::tang::{truoc, DoThiTang, LuotLoi};
use TangId::*;

const TC: [TangId; 9] = TangId::TAT_CA;
/// (tầng đang hỏng, dấu vân MỚI NHẤT mỗi tầng đã tính ra).
type Chung = Arc<Mutex<(BTreeSet<TangId>, BTreeMap<TangId, u64>)>>;

/// Tham số `DuAn` mà tầng đọc TRỰC TIẾP (mô hình ngữ nghĩa của người kiểm, không đọc từ `tang.rs`).
fn rieng(t: TangId, d: &DuAn) -> String {
    match t {
        Than => format!("{:?}", d.than),
        Mat => format!("{:?}|{:?}", d.mat, d.nut_gat_tay),
        Toc => format!("{:?}", d.toc),
        Vai => format!("{:?}", d.do_mac),
        Dong => format!("{:?}|{}|{:?}", d.clip, d.giay.to_bits(), d.xoay_tay),
        _ => String::new(),
    }
}
fn van(t: TangId, d: &DuAn, vao: &[u64]) -> u64 {
    let mut h = DefaultHasher::new();
    (t, rieng(t, d), vao).hash(&mut h);
    h.finish()
}
fn van_tu_dau(d: &DuAn) -> BTreeMap<TangId, u64> {
    let mut m = BTreeMap::new();
    for t in TC { let v: Vec<u64> = truoc(t).iter().map(|p| m[p]).collect(); m.insert(t, van(t, d, &v)); }
    m
}
/// Bao đóng xuôi tự viết (không dùng `tang::bao_dong_xuoi`).
fn xuoi(goc: &[TangId]) -> BTreeSet<TangId> {
    let mut s: BTreeSet<TangId> = goc.iter().copied().collect();
    for _ in 0..9 {
        let them: Vec<TangId> = TC.into_iter().filter(|t| truoc(*t).iter().any(|p| s.contains(p))).collect();
        s.extend(them);
    }
    s
}
struct MayDem(TangGia, Chung);
impl MayTang for MayDem {
    fn tang(&self) -> TangId { self.0.tang }
    fn tinh(&mut self, d: &DuAn, vao: &[&KetQuaTang]) -> Result<KetQuaTang, LoiApp> {
        let (t, _) = (self.0.tang, self.0.tinh(d, vao)?); // TangGia chỉ để đếm
        let mut c = self.1.lock().unwrap();
        assert_eq!(vao.len(), truoc(t).len(), "{t:?}: số đầu vào");
        for (v, p) in vao.iter().zip(truoc(t)) {
            assert_eq!(v.tang, Some(*p), "{t:?}: thứ tự vao");
            assert_eq!(Some(v.the_he), c.1.get(p).copied(), "{t:?}: vao từ {p:?} là bản CŨ");
        }
        if c.0.contains(&t) { return Err(LoiApp::Tang { tang: t, noi_dung: "lỗi giả".into() }); }
        let fp = van(t, d, &vao.iter().map(|v| v.the_he).collect::<Vec<_>>());
        c.1.insert(t, fp);
        Ok(KetQuaTang { tang: Some(t), the_he: fp, ..Default::default() })
    }
}
struct Bo { gia: Vec<TangGia>, chung: Chung, may: Vec<Box<dyn MayTang>>, dt: DoThiTang, kho: BTreeMap<TangId, KetQuaTang>, d: DuAn }
impl Bo {
    fn moi() -> Bo {
        let chung: Chung = Arc::default();
        let gia: Vec<TangGia> = TC.iter().map(|&t| tang_gia_cho(t, 0)).collect();
        let may = gia.iter().map(|g| Box::new(MayDem(g.clone(), chung.clone())) as Box<dyn MayTang>).collect();
        Bo { gia, chung, may, dt: DoThiTang::moi(), kho: BTreeMap::new(), d: DuAn::default() }
    }
    fn dem(&self) -> [usize; 9] { std::array::from_fn(|i| self.gia[i].so_lan()) }
    fn chay(&mut self) -> (Result<Vec<TangId>, LuotLoi>, [usize; 9]) {
        let (a, r) = (self.dem(), self.dt.chay(&mut self.may, &self.d, &mut self.kho));
        let b = self.dem();
        (r, std::array::from_fn(|i| b[i] - a[i]))
    }
    fn lenh(&mut self, l: &Lenh) { ap(&mut self.d, l); self.dt.danh_dau(l); }
    fn hong(&self, s: &[TangId]) { self.chung.lock().unwrap().0 = s.iter().copied().collect(); }
    /// Không tầng nào cũ: dấu vân trong kho == tính lại toàn bộ từ đầu.
    fn kiem_moi(&self, ngu_canh: &str) {
        let tu_dau = van_tu_dau(&self.d);
        for t in TC { assert_eq!(self.kho.get(&t).map(|k| k.the_he), Some(tu_dau[&t]), "{ngu_canh}: tầng {t:?} CŨ"); }
    }
}
fn chi(s: &BTreeSet<TangId>) -> [usize; 9] { std::array::from_fn(|i| s.contains(&TC[i]) as usize) }
fn dat(t: TangId, ten: &str, moi: f32) -> Lenh { Lenh::DatThanh { tang: t, ten: ten.into(), cu: Some(0.0), moi: Some(moi) } }
fn tom(m: u32) -> DuAnTomTat {
    let b = |k: u32| m & (1 << k) != 0;
    DuAnTomTat {
        than: b(0).then(|| [("cao".to_string(), 0.3)].into()), mat: b(1).then(|| [("cuoi".to_string(), 0.5)].into()),
        toc: b(2).then(|| Some("t2".into())), do_mac: b(3).then(|| ["ao".to_string()].into()), clip: b(4).then(|| Some("di".into())),
    }
}
fn goc_tom(m: u32) -> Vec<TangId> { [Than, Mat, Toc, Vai, Dong].into_iter().enumerate().filter(|(k, _)| m & (1 << k) != 0).map(|x| x.1).collect() }
#[test]
fn tieu_chuan_luot_dau_va_bang_lenh() {
    let mut b = Bo::moi();
    assert_eq!(b.dt.ban(), TC.to_vec(), "lúc mới mọi tầng bẩn");
    let (r, d) = b.chay();
    assert!(r.unwrap() == TC.to_vec() && d == [1; 9], "lượt đầu: mỗi tầng 1 lần theo thứ tự tô-pô");
    b.kiem_moi("lượt đầu");
    assert_eq!(b.chay().1, [0; 9], "lượt hai không lệnh");
    let q = Quat::from_rotation_y(0.4);
    let ds: Vec<(&str, Lenh, Option<[usize; 9]>)> = vec![
        ("TIEU CHUAN num mat", dat(Mat, "jawOpen", 0.7), Some([0, 0, 0, 1, 0, 0, 0, 1, 1])),
        ("TIEU CHUAN doi toc", Lenh::ChonToc { cu: None, moi: Some("t1".into()) }, Some([0, 0, 0, 0, 1, 0, 0, 0, 1])),
        ("TIEU CHUAN thanh than", dat(Than, "cao", 0.2), Some([1; 9])),
        ("MacDo mac", Lenh::MacDo { id: "ao".into(), mac: true }, Some([0, 0, 0, 0, 0, 1, 0, 0, 1])),
        ("MacDo coi", Lenh::MacDo { id: "ao".into(), mac: false }, Some([0, 0, 0, 0, 0, 1, 0, 0, 1])),
        ("ChonClip", Lenh::ChonClip { cu: None, moi: Some("di".into()) }, Some([0, 0, 0, 0, 0, 0, 1, 1, 1])),
        ("DatGiay", Lenh::DatGiay(0.5), Some([0, 0, 0, 0, 0, 0, 1, 1, 1])),
        ("XoayXuong", Lenh::XoayXuong { xuong: "tay".into(), cu: Some(Quat::IDENTITY), moi: Some(q) }, Some([0, 0, 0, 0, 0, 0, 1, 1, 1])),
        ("DatNutGat Some", Lenh::DatNutGat { ten: "n".into(), cu: None, moi: Some(0.5) }, Some([0, 0, 0, 1, 0, 0, 0, 1, 1])),
        ("DatNutGat None", Lenh::DatNutGat { ten: "n".into(), cu: Some(0.5), moi: None }, Some([0, 0, 0, 1, 0, 0, 0, 1, 1])),
        ("Xem", Lenh::Xem(LenhXem::HienXuong(true)), Some([0; 9])), ("Phat", Lenh::Phat(true), Some([0; 9])),
        ("BatDauKeo", Lenh::BatDauKeo, Some([0; 9])), ("KetThucKeo", Lenh::KetThucKeo, Some([0; 9])),
    ];
    println!("{:<24}| Than Xuong Da Mat Toc Vai Dong GanDa Ve", "lenh");
    let mut bang: Vec<_> = ds.into_iter().map(|(t, l, m)| (t.to_string(), l, m)).collect();
    // DatThanh ở tầng lạ: `ap` không đổi DuAn — chỉ in để đánh giá, không ép kết quả
    bang.extend([Xuong, Da, Dong, GanDa, Ve].map(|t| (format!("DatThanh{{{t:?}}}"), dat(t, "x", 1.0), None)));
    for (m, cu) in (0..32u32).flat_map(|m| [(m, 0), (m, m.rotate_left(1) & 31)]) { // ApMau: 32 tổ hợp Some/None
        let l = Lenh::ApMau { cu: Box::new(tom(cu)), moi: Box::new(tom(m)) };
        bang.push((format!("ApMau moi={m:05b} cu={cu:05b}"), l, Some(chi(&xuoi(&[goc_tom(m), goc_tom(cu)].concat())))));
    }
    for (ten, l, mong) in bang {
        let mut b = Bo::moi();
        b.chay().0.unwrap();
        b.lenh(&l);
        let (r, d) = b.chay();
        r.unwrap();
        b.kiem_moi(&ten);
        if !ten.starts_with("ApMau") || ten.ends_with("cu=00000") { println!("{ten:<24}| {d:?}"); }
        if let Some(m) = mong { assert_eq!(d, m, "{ten}"); }
    }
}
struct Rng(u64);
impl Rng {
    fn n(&mut self, k: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15); // splitmix64
        let z = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) % k as u64) as usize
    }
}
fn lenh_ngau(r: &mut Rng) -> Lenh {
    let ten = ["a", "b", "jawOpen", ""][r.n(4)].to_string();
    let v = (r.n(9) as f32 - 4.0) * 0.25;
    let s = |r: &mut Rng| [None, Some("t1".to_string()), Some("t2".to_string())][r.n(3)].clone();
    match r.n(13) {
        0 => dat(TC[r.n(9)], &ten, v),
        1 | 2 => dat([Than, Mat][r.n(2)], &ten, v),
        3 => Lenh::ChonToc { cu: None, moi: s(r) },
        4 => Lenh::MacDo { id: ["ao", "quan"][r.n(2)].into(), mac: r.n(2) == 0 },
        5 => Lenh::ChonClip { cu: None, moi: s(r) },
        6 => Lenh::DatGiay(v),
        7 => Lenh::XoayXuong { xuong: ten, cu: Some(Quat::IDENTITY), moi: Some(Quat::from_rotation_y(v)) },
        8 => Lenh::DatNutGat { ten, cu: None, moi: (r.n(3) > 0).then_some(v) },
        9 => Lenh::ApMau { cu: Box::new(tom(r.n(32) as u32)), moi: Box::new(tom(r.n(32) as u32)) },
        10 => Lenh::Xem(LenhXem::TocDo(v)),
        11 => Lenh::Phat(r.n(2) == 0),
        _ => [Lenh::BatDauKeo, Lenh::KetThucKeo][r.n(2)].clone(),
    }
}
#[test]
fn ngau_nhien_khong_tang_nao_cu() {
    let mut r = Rng(0x6D21_A7E5_2026_1210);
    let (mut b, mut tong, mut ly_tuong, mut luot_ok, mut luot_loi) = (Bo::moi(), 0usize, 0usize, 0usize, 0usize);
    for vong in 0..2000 {
        for _ in 0..r.n(8) { b.lenh(&lenh_ngau(&mut r)); }
        let idx: Vec<usize> = b.dt.ban().iter().map(|t| TC.iter().position(|x| x == t).unwrap()).collect();
        assert!(idx.windows(2).all(|w| w[0] < w[1]), "ban() không theo thứ tự tô-pô");
        let tu_dau = van_tu_dau(&b.d);
        let can = TC.iter().filter(|t| b.kho.get(t).map(|k| k.the_he) != Some(tu_dau[t])).count();
        let hong: Vec<TangId> = if r.n(8) == 0 { (0..1 + r.n(2)).map(|_| TC[r.n(9)]).collect() } else { vec![] };
        b.hong(&hong);
        let (kq, d) = b.chay();
        tong += d.iter().sum::<usize>();
        match kq {
            Ok(_) => {
                (luot_ok, ly_tuong) = (luot_ok + 1, ly_tuong + can);
                b.kiem_moi(&format!("vòng {vong}"));
                assert!(b.dt.ban().is_empty());
            }
            Err(e) => {
                luot_loi += 1;
                let loi: Vec<TangId> = e.loi.iter().map(|l| match l { LoiApp::Tang { tang, .. } => *tang, _ => panic!() }).collect();
                assert!(loi.iter().all(|t| hong.contains(t)), "vòng {vong}: lỗi lạ");
                assert!(xuoi(&loi).iter().all(|t| b.dt.la_ban(*t)), "vòng {vong}: tầng lỗi/phụ thuộc mất cờ bẩn");
            }
        }
    }
    b.hong(&[]);
    b.chay().0.unwrap();
    b.kiem_moi("cuối");
    println!("2000 vòng: ok={luot_ok} loi={luot_loi}; tính thật={tong}; tính lại tất cả={}; tỉ lệ={:.3}; tối thiểu (dấu vân đổi)={ly_tuong}", 9 * 2000, tong as f64 / 18000.0);
    assert!(tong * 4 < 3 * 9 * 2000, "không ít hơn hẳn tính lại tất cả");
}
#[test]
fn do_thi_khong_vong_va_loi_tung_tang() {
    for (i, t) in TC.iter().enumerate() { assert!(truoc(*t).iter().all(|p| TC.iter().position(|x| x == p).unwrap() < i), "{t:?}: cạnh ngược"); }
    let mut cap: Vec<Vec<TangId>> = TC.iter().map(|&t| vec![t]).collect();
    cap.extend((0..9).flat_map(|i| (i + 1..9).map(move |j| vec![TC[i], TC[j]])));
    for h in cap {
        let mut b = Bo::moi();
        b.chay().0.unwrap();
        let cu = b.kho.clone();
        b.lenh(&dat(Than, "cao", 0.9)); // mọi tầng bẩn
        b.hong(&h);
        let ((r, d), x) = (b.chay(), xuoi(&h));
        let e = r.unwrap_err();
        // tầng hỏng được THỬ khi không có tầng hỏng khác ở thượng nguồn của nó
        let thu = |t: TangId| h.contains(&t) && !h.iter().any(|p| *p != t && xuoi(&[*p]).contains(&t));
        assert_eq!(e.loi.len(), h.iter().filter(|t| thu(**t)).count(), "{h:?}");
        let mong: [usize; 9] = std::array::from_fn(|k| (!x.contains(&TC[k]) || thu(TC[k])) as usize);
        assert_eq!(d, mong, "lỗi {h:?}: số lần");
        assert!(x.iter().all(|t| b.kho[t] == cu[t]), "lỗi {h:?}: kết quả cũ không được giữ");
        assert_eq!(b.dt.ban(), x.iter().copied().collect::<Vec<_>>(), "lỗi {h:?}: cờ bẩn");
        b.hong(&[]);
        let (r, d) = b.chay();
        assert!(r.is_ok() && d == chi(&x), "lỗi {h:?}: tính bù {d:?}");
        b.kiem_moi(&format!("sau lỗi {h:?}"));
    }
    for t in TC { // tầng không có máy: không panic, gỡ cờ, không ghi kho
        let mut may: Vec<Box<dyn MayTang>> = TC.iter().filter(|&&u| u != t).map(|&u| Box::new(tang_gia_cho(u, 0)) as Box<dyn MayTang>).collect();
        let (mut dt, mut kho) = (DoThiTang::moi(), BTreeMap::new());
        assert!(dt.chay(&mut may, &DuAn::default(), &mut kho).is_ok() && dt.ban().is_empty() && !kho.contains_key(&t));
    }
}
#[test]
fn thanh_khong_doi_xuong_va_keo_don() {
    let mut b = Bo::moi();
    b.chay().0.unwrap();
    b.dt.danh_dau_thanh_than(false);
    let d = b.chay().1;
    println!("danh_dau_thanh_than(false): {d:?}");
    assert_eq!(d, [1, 0, 1, 1, 1, 1, 0, 1, 1]);
    b.dt.danh_dau_thanh_than(true);
    assert_eq!(b.chay().1, [1; 9]);
    for (t, mong) in [(Than, [1; 9]), (Mat, [0, 0, 0, 1, 0, 0, 0, 1, 1])] {
        b.lenh(&Lenh::BatDauKeo);
        (0..60).for_each(|k| b.lenh(&dat(t, "cao", k as f32 * 0.01))); // 60 lệnh kéo dồn
        b.lenh(&Lenh::KetThucKeo);
        let (r, d) = b.chay();
        println!("60 lệnh kéo {t:?}: {d:?}");
        assert!(r.is_ok() && d == mong);
        b.kiem_moi("sau kéo");
    }
}
