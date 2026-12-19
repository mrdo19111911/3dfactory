//! Áo theo dáng người (2026-12-16): đổi dáng (chân dài, tay dài, hông…) thì mỗi mảnh áo phải nằm đúng chỗ như ở dáng gốc.
//! `do_ba_bo` (`#[ignore]`, CHỈ IN SỐ): 3 bộ chuẩn × nhiều dáng, so đường CŨ (mặc lại từ tệp lên thân đã đổi,
//! `mac_nghi_co_da`) với đường MỚI (mặc ở dáng gốc rồi `theo_dang`). Thước "lệch tâm" của một mảnh = |dời tâm mảnh so
//! với dáng gốc − dời trung bình của điểm da gần nhất từng đỉnh|: 0 = mảnh đi đúng theo vùng thân của nó.
//! Chạy: `cargo test --offline --release -p xuong-vai --test ao_theo_dang -- --ignored --nocapture`.

mod chung_that;
mod chung_vua;

use chung_that::kho::KhoThat;
use std::sync::Arc;
use std::time::Instant;
use xuong_kieu::kieu::{MayHinhNguoi, NhanVat, TuyChonDung};
use xuong_va_cham::kc_hop::KcHop;
use xuong_va_cham::kc_luoi::diem_gan_tam_giac;
use xuong_vai::bam_mat_than::ThanBam;
use xuong_vai::kieu::{BoDo, Manh, ThanMac, TruongKc, Vec3};
use xuong_vai::mac_nghi::mac_nghi_co_da;
use xuong_vai::theo_dang::theo_dang;

const CHAN: [&str; 4] = ["MR dai dui L", "MR dai dui R", "MR dai cang chan L", "MR dai cang chan R"];
const TAY: [&str; 4] = ["MR dai canh tay L", "MR dai canh tay R", "MR dai cang tay L", "MR dai cang tay R"];

/// Dựng nhân vật với các thanh `ten` ở phần `f` của mức thường (âm = về phía nhỏ nhất).
fn nguoi(may: &mut xuong_nguon::kieu::MayHinh, ten: &[&str], f: f32) -> NhanVat {
    for k in 0..may.thanh().len() {
        let t = may.thanh()[k].clone();
        let v = if !ten.contains(&t.ten.as_str()) { t.mac_dinh } else if f >= 0.0 { f * t.lon_nhat } else { -f * t.nho_nhat };
        MayHinhNguoi::dat_thanh(may, k, v);
    }
    may.dung_nhan_vat(&TuyChonDung::default()).expect("dựng")
}

fn than(nv: &NhanVat) -> ThanMac<'_> {
    ThanMac { dinh: &nv.dinh, tam: &nv.tam, khung: &nv.khung, da: nv.da.as_ref().expect("da"), moc: &[] }
}

fn tam(d: &[Vec3]) -> Vec3 {
    d.iter().copied().sum::<Vec3>() / d.len().max(1) as f32
}

/// Phân vị `q` (tự sắp).
fn pv(mut v: Vec<f32>, q: f32) -> f32 {
    v.sort_by(f32::total_cmp);
    v.get(((v.len().max(1) - 1) as f32 * q) as usize).copied().unwrap_or(f32::NAN)
}

/// Dời trung bình (m) của điểm da gần nhất mỗi đỉnh mảnh khi thân `goc` → `moi`.
fn doi_da(m: &Manh, tb: &ThanBam, moi: &[Vec3]) -> Vec3 {
    let d: Vec<Vec3> = m.dinh.iter().filter_map(|p| tb.gan_nhat_loc(*p, 2.0, |_| true).map(|(_, t)| {
        let t = tb.tam[t as usize].map(|i| i as usize);
        let (q, b) = diem_gan_tam_giac(*p, tb.dinh[t[0]], tb.dinh[t[1]], tb.dinh[t[2]]);
        b.x * moi[t[0]] + b.y * moi[t[1]] + b.z * moi[t[2]] - q
    })).collect();
    tam(&d)
}

/// (p50 |kc| mm, p95 |kc| mm, % đỉnh sâu > 1 mm trong thân).
fn so_kc(d: &[Vec3], kc: &dyn TruongKc) -> (f32, f32, f32) {
    let v: Vec<f32> = d.iter().map(|p| kc.kc(*p).0 * 1e3).collect();
    let trong = 100.0 * v.iter().filter(|x| **x < -1.0).count() as f32 / v.len().max(1) as f32;
    let a: Vec<f32> = v.iter().map(|x| x.abs()).collect();
    (pv(a.clone(), 0.5), pv(a, 0.95), trong)
}

/// Tỉ số dài cạnh sau / trước: (p1, p99, số cạnh > 2× và dài thêm > 2 mm).
fn canh(sau: &Manh, truoc: &Manh) -> (f32, f32, usize) {
    let (mut v, mut n) = (Vec::new(), 0);
    for t in &sau.tam {
        for k in 0..3 {
            let (i, j) = (t[k] as usize, t[(k + 1) % 3] as usize);
            let (a, b) = (truoc.dinh[i].distance(truoc.dinh[j]), sau.dinh[i].distance(sau.dinh[j]));
            if a > 1e-5 {
                v.push(b / a);
                n += (b > 2.0 * a + 0.002) as usize;
            }
        }
    }
    (pv(v.clone(), 0.01), pv(v, 0.99), n)
}

fn gop(b: &BoDo) -> Vec<Vec3> {
    b.manh.iter().flat_map(|m| m.dinh.iter().copied()).collect()
}

/// Trụ tròn cao 1,7 m làm "thân"; nửa dưới dài thêm 20 % (như kéo chân dài) thì vòng áo ở chân đi theo đúng chỗ, vòng áo
/// ở ngực và đỉnh trùng chỗ giữ nguyên quan hệ, vạt xa thân không bị xé.
#[test]
fn ao_di_theo_vung_than() {
    let vong = |y: f32, r: f32| (0..48).map(move |k| {
        let (s, c) = (k as f32 * std::f32::consts::TAU / 48.0).sin_cos();
        Vec3::new(r * c, y, r * s)
    });
    let goc: Vec<Vec3> = (0..=170).flat_map(|i| vong(i as f32 * 0.01, 0.1)).collect();
    let dai = |y: f32| if y < 0.8 { y * 1.2 } else { y + 0.16 };
    let moi: Vec<Vec3> = goc.iter().map(|p| Vec3::new(p.x, dai(p.y), p.z)).collect();
    let cot = |y: f32| [vong(y, 0.105), vong(y, 0.105)].into_iter().flatten().collect::<Vec<_>>();
    let mut bo = BoDo { manh: [0.3, 1.3].map(|y| Manh { dinh: cot(y), ..Default::default() }).to_vec(), ..Default::default() };
    struct Tru;
    impl TruongKc for Tru {
        fn kc(&self, p: Vec3) -> (f32, Vec3) {
            let r = Vec3::new(p.x, 0.0, p.z);
            (r.length() - 0.1, r.normalize_or_zero())
        }
    }
    theo_dang(&mut bo, &goc, &moi, &Tru);
    for (m, y) in bo.manh.iter().zip([0.3, 1.3]) {
        assert!((tam(&m.dinh).y - dai(y)).abs() < 2e-3, "vòng ở {y}: tới {} thay vì {}", tam(&m.dinh).y, dai(y));
        assert!(m.dinh[..48] == m.dinh[48..], "đỉnh trùng chỗ phải vẫn trùng");
        assert!(m.dinh.iter().all(|p| (Vec3::new(p.x, 0.0, p.z).length() - 0.105).abs() < 1e-3), "khoảng hở tới da đổi");
    }
    let truoc = bo.manh[0].dinh.clone();
    theo_dang(&mut bo, &moi, &moi, &Tru);
    assert!(bo.manh[0].dinh == truoc, "thân không đổi: áo không đổi");
}

#[test]
#[ignore = "đo: cần Antonia + quan_ao thật"]
fn do_ba_bo() {
    let t = Instant::now();
    let ncm = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&chung_vua::goc_du_an())).expect("nạp Antonia");
    let mut may = xuong_nguon::kieu::MayHinh::moi(Arc::new(ncm));
    let goc = may.dung_nhan_vat(&TuyChonDung::default()).expect("dựng");
    println!("nạp + dựng thân gốc {:.2} s, {} đỉnh", t.elapsed().as_secs_f32(), goc.dinh.len());
    let tb = ThanBam::moi(&goc.dinh, &goc.tam);
    let kc0 = KcHop::moi(&goc.dinh, &goc.tam, 1e-6);
    let kho = KhoThat::mo();
    let bo: Vec<_> = ["vay_xanh_mu", "do_chien", "bo_cong_so"].iter().map(|b| {
        let (mut tho, cao) = kho.nap(b).expect("nạp");
        tho.ten = (*b).into();
        let g = mac_nghi_co_da(tho.clone(), &than(&goc), &kc0, cao).0;
        let k = so_kc(&gop(&g), &kc0);
        println!("GỐC {b}: {} đỉnh, p50/p95 {:.1}/{:.1} mm, trong thân {:.1} %", gop(&g).len(), k.0, k.1, k.2);
        (*b, tho, cao, g)
    }).collect();
    let chi_tiet = std::env::var_os("CHI_TIET").is_some();
    let dang: [(&str, Vec<&str>, f32); 15] = [
        ("chân 50", CHAN.to_vec(), 0.5), ("chân 100", CHAN.to_vec(), 1.0), ("chân -100", CHAN.to_vec(), -1.0),
        ("tay 100", TAY.to_vec(), 1.0), ("tay -100", TAY.to_vec(), -1.0),
        ("eo hẹp + hông rộng", vec!["Waist narrow", "Hip wide"], 1.0), ("eo hông 200", vec!["Waist narrow", "Hip wide"], 2.0), ("ngực to", vec!["Breast big"], 1.0),
        ("mũm mĩm", vec!["Chubby"], 1.0), ("gầy", vec!["Thin"], 1.0), ("săn chắc", vec!["Athletic"], 1.0),
        ("đầu to", vec!["Head big"], 1.0), ("rộng vai", vec!["MR rong vai"], 1.0),
        ("chân tay 100", [CHAN, TAY].concat(), 1.0), ("chân tay -100", [CHAN, TAY].concat(), -1.0),
    ];
    for (nhan, ten, f) in dang {
        let nv = nguoi(&mut may, &ten, f);
        let cao = |d: &[Vec3]| d.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.y), b.max(p.y)));
        let (c0, c1) = (cao(&goc.dinh), cao(&nv.dinh));
        println!("\n=== {nhan}: cao {:.3} → {:.3} m; da đổi: {}", c0.1 - c0.0, c1.1 - c1.0, nv.da != goc.da);
        let kc = KcHop::moi(&nv.dinh, &nv.tam, 1e-6);
        for (ten_bo, tho, cao, g) in &bo {
            let t = Instant::now();
            let cu = mac_nghi_co_da(tho.clone(), &than(&nv), &kc, *cao).0;
            let ms_cu = t.elapsed().as_millis();
            let t = Instant::now();
            let mut moi = g.clone();
            theo_dang(&mut moi, &goc.dinh, &nv.dinh, &kc);
            let ms_moi = t.elapsed().as_millis();
            for (n, b, ms) in [("CŨ ", &cu, ms_cu), ("MỚI", &moi, ms_moi)] {
                let mut lech = Vec::new();
                let (mut xau, mut p99, mut p1) = (0, 0.0f32, f32::MAX);
                for m in &g.manh {
                    let Some(s) = b.manh.iter().find(|s| s.ten == m.ten && s.dinh.len() == m.dinh.len()) else { continue };
                    let l = (tam(&s.dinh) - tam(&m.dinh) - doi_da(m, &tb, &nv.dinh)).length() * 1e3;
                    let c = canh(s, m);
                    (xau, p99, p1) = (xau + c.2, p99.max(c.1), p1.min(c.0));
                    if chi_tiet {
                        let (k0, k) = (so_kc(&m.dinh, &kc0), so_kc(&s.dinh, &kc));
                        println!("     {n} [{:?}] {:<34} lệch tâm {l:6.1} mm | p50/p95 gốc {:.1}/{:.1} → {:.1}/{:.1} mm, trong {:.1} → {:.1} % | cạnh p1/p99 {:.2}/{:.2}, >2x {}", m.loai, m.ten, k0.0, k0.1, k.0, k.1, k0.2, k.2, c.0, c.1, c.2);
                    }
                    lech.push((l, m.ten.clone()));
                }
                lech.sort_by(|a, b| b.0.total_cmp(&a.0));
                let k = so_kc(&gop(b), &kc);
                println!("  {n} {ten_bo:<12} {ms:>5} ms, mảnh {}/{}: lệch tâm max {:6.1} mm ({}), tb {:5.1} | p50/p95 {:5.1}/{:5.1} mm, trong {:4.1} % | cạnh p1/p99 {p1:.2}/{p99:.2}, >2x {xau}",
                    b.manh.len(), g.manh.len(), lech[0].0, lech[0].1, lech.iter().map(|x| x.0).sum::<f32>() / lech.len() as f32, k.0, k.1, k.2);
            }
        }
    }
}
