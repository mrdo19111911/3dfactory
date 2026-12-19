//! Thân GLB có nguồn gốc là lưới Antonia (xuất từ app, dù đã kéo dáng, có hay không có tóc) mặc đồ may sẵn như trong app.
//! Mọi bài nặng đều `--ignored`; đồ lót nằm trong tệp (đồ lót của tệp là lưới riêng, không tính vào bộ đồ).
//! Chạy: `cargo test --offline --profile thu -p xuong-app --test glb_may_san -- --ignored --nocapture --test-threads=1`.
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use xuong_app::ghep::{goc_du_an, may_san_glb};
use xuong_app::kieu::{Lenh, TangId};
use xuong_app::kieu_ghep::KhoVai;
use xuong_app::ung_dung::UngDungXuong;
use xuong_app::ung_dung_theo::tao_dang;
use xuong_bang::kieu::DangXuat;
use xuong_kieu::kieu::{MayHinhNguoi, NhanVat, TuyChonDung, Vec3};
use xuong_nguon::{doc_ncm, kieu::MayHinh};
use xuong_vai::kieu::BoDo;

const HAN: Duration = Duration::from_secs(900);
const BO: [&str; 2] = ["bo_cong_so", "do_chien"];

fn thu(ten: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("glb_may_san").join(ten)
}

fn chay(u: &mut UngDungXuong, l: &[Lenh]) {
    u.xu_ly(l);
    assert!(u.cho_tinh_xong(HAN), "{:?}", u.nhat_ky.xem());
}

fn antonia(ra: &str) -> UngDungXuong {
    let n = xuong_app::ghep::nguon_tu_tep(&doc_ncm::tep_mac_dinh(&goc_du_an())).expect("nạp Antonia");
    let mut u = UngDungXuong::moi_ghep(n, None);
    u.thu_muc_xuat = Some(thu(ra));
    chay(&mut u, &[]);
    u
}

/// Dáng: (tên, có tóc, chiều cao đặt cho người (m), có kéo ngực + eo).
const DANG: [(&str, bool, Option<f32>, bool); 4] = [("goc", false, None, false), ("goc_toc", true, None, false), ("keo", false, Some(1.80), true), ("keo_toc", true, Some(1.80), true)];

/// Antonia ở dáng `d` (chưa mặc) và hệ số phóng của dáng ấy.
fn dung_dang(ten: &str, d: &(&str, bool, Option<f32>, bool)) -> (UngDungXuong, f32) {
    let mut u = antonia(ten);
    if d.1 {
        let id = u.xem.chon_toc.kieu[0].id.clone();
        chay(&mut u, &[Lenh::ChonToc { cu: None, moi: Some(id) }]);
    }
    if d.3 {
        let thanh = |t: &str, v: f32| Lenh::DatThanh { tang: TangId::Than, ten: t.into(), cu: None, moi: Some(v) };
        chay(&mut u, &[thanh("Breast big", 0.8), thanh("Waist narrow", 0.8)]);
    }
    let k = d.2.map_or(1.0, |c| c / u.xem.tao_than.cao_goc_m);
    if k != 1.0 {
        chay(&mut u, &[Lenh::DatCoNguoi { cu: 1.0, moi: k }]);
    }
    (u, k)
}

/// Xuất GLB rồi mở lại thành app mới.
fn mo_lai(u: &mut UngDungXuong, ra: &str) -> (PathBuf, UngDungXuong) {
    let tep = u.xuat_dang(DangXuat::Glb).expect("xuất GLB");
    let n = xuong_app::ghep::nguon_glb::nguon_tu_glb(&tep, &goc_du_an()).expect("mở lại");
    let mut m = UngDungXuong::moi_ghep(n, None);
    m.thu_muc_xuat = Some(thu(ra));
    chay(&mut m, &[]);
    (tep, m)
}

/// Các mảnh của bộ đã mặc (bỏ đồ lót).
fn bo_mac(u: &UngDungXuong) -> Vec<Arc<BoDo>> {
    u.kho[&TangId::Vai].du_lieu.ao_bo.as_ref().map_or_else(Vec::new, |b| b.0.iter().flatten().cloned().collect())
}

/// Lệch lớn nhất (mm) giữa `k·a` và `b` ở mọi đỉnh mọi mảnh; mảnh khác tên/số đỉnh → vô cực.
fn lech(a: &[Arc<BoDo>], b: &[Arc<BoDo>], k: f32) -> (f32, usize) {
    let (ma, mb): (Vec<_>, Vec<_>) = (a.iter().flat_map(|x| &x.manh).collect(), b.iter().flat_map(|x| &x.manh).collect());
    if ma.len() != mb.len() {
        return (f32::INFINITY, ma.len().min(mb.len()));
    }
    let l = ma.iter().zip(&mb).map(|(p, q)| if p.ten == q.ten && p.dinh.len() == q.dinh.len() { p.dinh.iter().zip(&q.dinh).map(|(x, y)| (*x * k).distance(*y)).fold(0.0, f32::max) * 1e3 } else { f32::INFINITY });
    (l.fold(0.0, f32::max), ma.len())
}

#[test]
#[ignore = "cần Antonia + quan_ao + do_mac thật"]
fn mac_giong_trong_app() {
    let mut xau = Vec::new();
    for d in &DANG {
        for id in BO {
            let (mut u, k) = dung_dang(&format!("a_{}", d.0), d);
            let (_, mut m) = mo_lai(&mut u, &format!("m_{}", d.0));
            let (t0, a) = (Instant::now(), {
                chay(&mut u, &[Lenh::MacDo { id: id.into(), mac: true }]);
                bo_mac(&u)
            });
            let t_app = t0.elapsed();
            let t1 = Instant::now();
            chay(&mut m, &[Lenh::MacDo { id: id.into(), mac: true }]);
            let t_tep = t1.elapsed();
            let b = bo_mac(&m);
            let (mm, so) = lech(&a, &b, k);
            println!("KQ {:<9} {id:<10} k {k:.4}: {so} mảnh, lệch tối đa {mm:.4} mm; mặc lần đầu app {t_app:?} / tệp {t_tep:?}; nhật ký tệp {:?}", d.0, m.nhat_ky.xem());
            if !(mm < 0.1 && so > 0) {
                xau.push(format!("{} {id}: {so} mảnh, lệch {mm} mm", d.0));
            }
        }
    }
    assert!(xau.is_empty(), "đồ trên thân mở lại khác trong app: {xau:#?}");
}

/// Đi bộ, ngồi: đỉnh áo trên thân GLB so với Antonia cùng thời điểm (cùng dáng gốc, không tóc).
#[test]
#[ignore = "cần Antonia + quan_ao + do_mac thật"]
fn dong_tac_voi_do_may() {
    for id in BO {
        let (mut a, _) = dung_dang("dt_a", &DANG[0]);
        let (_, mut m) = mo_lai(&mut a, "dt_m");
        for u in [&mut a, &mut m] {
            chay(u, &[Lenh::MacDo { id: id.into(), mac: true }]);
        }
        for clip in ["di_bo", "ngoi"] {
            let dai = a.xem.chuyen_dong.clip.iter().find(|c| c.ten == clip).map_or(1.0, |c| c.dai);
            for ti_le in [0.0, 0.37, 0.81] {
                let mut dinh = Vec::new();
                for u in [&mut a, &mut m] {
                    chay(u, &[Lenh::ChonClip { cu: None, moi: Some(clip.into()) }, Lenh::DatGiay(dai * ti_le)]);
                    let mtd = u.kho[&TangId::Dong].du_lieu.ma_tran_da.clone().expect("ma trận da");
                    let kq = tao_dang(&u.kho[&TangId::Vai], &mtd, 0);
                    // bỏ đồ lót (lưới đầu khi bật)
                    let bo = u.kho[&TangId::Vai].du_lieu.ao_bo.as_ref().expect("ao_bo");
                    let co: Vec<usize> = bo.0.iter().enumerate().filter(|b| b.1.is_some()).map(|b| b.0).collect();
                    dinh.push(co.iter().flat_map(|&i| kq.luoi[i].vi_tri.clone()).collect::<Vec<Vec3>>());
                }
                assert_eq!(dinh[0].len(), dinh[1].len(), "{id} {clip}: số đỉnh");
                let mut l: Vec<f32> = dinh[0].iter().zip(&dinh[1]).map(|(p, q)| p.distance(*q) * 1e3).collect();
                l.sort_by(f32::total_cmp);
                println!("KQ {id} {clip} @{ti_le}: lệch đỉnh áo p50 {:.3} p95 {:.3} max {:.3} mm", l[l.len() / 2], l[l.len() * 95 / 100], l[l.len() - 1]);
            }
        }
    }
}

/// Thân Antonia thật: dựng gốc để so.
fn than_goc() -> NhanVat {
    let nv = doc_ncm::nap(&doc_ncm::tep_mac_dinh(&goc_du_an())).expect("npz");
    MayHinh::moi(Arc::new(nv)).dung_nhan_vat(&TuyChonDung::default()).expect("dựng")
}

/// Thân không phải Antonia hoặc lưới bị cắt: không nhận, kho vẫn mặc được (đường cũ hoặc lời từ chối, không hoảng).
#[test]
#[ignore = "cần Antonia thật"]
fn khong_nhan_than_la_hoac_cat() {
    let a = than_goc();
    let n = a.dinh.len();
    let mut kho = xuong_app::ghep::vai_that::KhoVaiThat::tu_tep(goc_du_an());
    let la = xuong_kieu::kieu::gia::nhan_vat_gia(12, 25);
    // cắt 100 đỉnh cuối cùng cùng mọi tam giác dùng chúng
    let mut cat = a.clone();
    cat.dinh.truncate(n - 100);
    cat.tam.retain(|t| t.iter().all(|&i| (i as usize) < n - 100));
    // đủ đỉnh nhưng còn 40% tam giác
    let mut thua = a.clone();
    thua.tam.truncate(a.tam.len() * 2 / 5);
    // một tam giác sai trong số đỉnh Antonia
    let mut sai = a.clone();
    sai.tam[100] = [sai.tam[100][0], sai.tam[100][2], sai.tam[100][1]];
    for (ten, nv) in [("giả", la), ("cắt đỉnh", cat), ("còn 40% tam giác", thua), ("một tam giác ngược", sai)] {
        println!("KQ {ten}: nhận = {}", may_san_glb::nhan(&nv, &a).is_some());
        assert!(may_san_glb::nhan(&nv, &a).is_none(), "{ten} không được nhận");
        let mut k = xuong_app::ghep::vai_that::KhoVaiThat::tu_tep(goc_du_an());
        assert!(k.than_antonia(&nv).is_none());
        let _ = kho.mac("bo_cong_so", &nv, &nv.dinh, false); // không panic
    }
    assert!(may_san_glb::nhan(&a, &a).is_some(), "chính Antonia phải nhận");
}

/// Mở lại → mặc → xuất lại: đủ mảnh và vật liệu như Antonia mặc cùng bộ rồi xuất.
#[test]
#[ignore = "cần Antonia + quan_ao + do_mac thật"]
fn mac_roi_xuat_lai() {
    for id in BO {
        let (mut u, _) = dung_dang("xl_a", &DANG[1]);
        let (_, mut m) = mo_lai(&mut u, "xl_m");
        chay(&mut u, &[Lenh::MacDo { id: id.into(), mac: true }]);
        chay(&mut m, &[Lenh::MacDo { id: id.into(), mac: true }]);
        let (a, b) = (u.xuat_dang(DangXuat::Glb).expect("xuất Antonia"), m.xuat_dang(DangXuat::Glb).expect("xuất thân mở lại"));
        let tom = |p: &PathBuf| {
            let kq = xuong_glb::kieu::doc_tep(p).expect("đọc");
            let mut ten: Vec<(String, usize)> = kq.vat_lieu.iter().enumerate().map(|(i, v)| (v.ten.clone(), kq.nhan_vat.nhom.iter().filter(|g| g.vat_lieu as usize == i).map(|g| (g.tam.end - g.tam.start) as usize).sum())).filter(|x| x.1 > 0).collect();
            ten.sort();
            ten
        };
        let (ta, tb) = (tom(&a), tom(&b));
        println!("KQ {id}: Antonia {} vật liệu {} tam giác; mở lại {} vật liệu {} tam giác", ta.len(), ta.iter().map(|x| x.1).sum::<usize>(), tb.len(), tb.iter().map(|x| x.1).sum::<usize>());
        for (x, y) in ta.iter().zip(&tb).filter(|(x, y)| x != y) {
            println!("   khác: {x:?} / {y:?}");
        }
        let thieu: Vec<_> = ta.iter().filter(|x| x.0 != "vai" && !tb.iter().any(|y| y.0 == x.0)).collect();
        assert!(thieu.is_empty(), "{id}: thiếu vật liệu {thieu:?}");
    }
}

/// Thời gian nhận Antonia trong tệp (một lần lúc mặc đầu) và lần gọi sau (đã nhớ).
#[test]
#[ignore = "cần Antonia thật"]
fn thoi_gian_nhan() {
    let mut u = antonia("tg_a");
    let tep = u.xuat_dang(DangXuat::Glb).expect("xuất");
    let g = xuong_glb::kieu::doc_tep(&tep).expect("đọc").nhan_vat;
    let goc = than_goc();
    let t0 = Instant::now();
    let t = may_san_glb::nhan(&g, &goc).expect("nhận");
    println!("KQ nhận Antonia trong tệp {} đỉnh / {} tam giác: {:?}; k {} t {:?}", g.dinh.len(), g.tam.len(), t0.elapsed(), t.k, t.t);
    let mut kho = xuong_app::ghep::vai_that::KhoVaiThat::tu_tep(goc_du_an());
    let (t1, a) = (Instant::now(), kho.than_antonia(&g).is_some());
    let (t2, b) = (Instant::now(), kho.than_antonia(&g).is_some());
    println!("KQ than_antonia lần đầu (gồm dựng thân Antonia gốc) {:?} -> {a}; lần sau {:?} -> {b}", t1.elapsed(), t2.elapsed());
}
