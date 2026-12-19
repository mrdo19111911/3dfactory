//! Đo độ rách của đồ mặc bằng ĐƯỜNG CŨ (`mac_nghi_co_da`) trên thân mở từ GLB, so với cùng đường trên thân Antonia.
//! Chỉ số theo từng mảnh: cạnh giãn (tỉ lệ với áo gốc đã co), cạnh mới bị gập (hai mặt kề từ cùng chiều thành ngược
//! chiều), độ hở với thân Antonia (người thật bên trong), độ lệch đỉnh so với bản mặc trên Antonia.
//! Chạy: `GLB_THAN=<tệp.glb> cargo test --offline --profile thu -p xuong-app --test glb_mac_do -- --ignored --nocapture`.
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use xuong_app::ghep::{goc_du_an, vai_glb::DocGlbApp};
use xuong_kieu::kieu::{MayHinhNguoi, NhanVat, TuyChonDung, Vec3};
use xuong_nguon::{doc_ncm, kieu::MayHinh};
use xuong_va_cham::kc_hop::KcHop;
use xuong_va_cham::kieu::TruongKc;
use xuong_vai::kieu::{BoDo, KhoDo, Manh, ThanMac};
use xuong_vai::mac_nghi::{do_rach, mac_nghi_co_da, than_tran};
use xuong_vai::nap_kho::KhoThuMuc;

struct Nho(KcHop, RefCell<HashMap<[u32; 3], (f32, Vec3)>>);
impl TruongKc for Nho {
    fn kc(&self, p: Vec3) -> (f32, Vec3) {
        *self.1.borrow_mut().entry(p.to_array().map(f32::to_bits)).or_insert_with(|| self.0.kc(p))
    }
}

fn antonia() -> NhanVat {
    let nv = doc_ncm::nap(&doc_ncm::tep_mac_dinh(&goc_du_an())).expect("npz Antonia");
    MayHinh::moi(Arc::new(nv)).dung_nhan_vat(&TuyChonDung::default()).expect("dựng Antonia")
}

fn pv(v: &mut [f32], q: f32) -> f32 {
    v.sort_by(f32::total_cmp);
    v.get(((v.len().max(1) - 1) as f32 * q) as usize).copied().unwrap_or(f32::NAN)
}

/// (tỉ lệ dài mới/gốc của mọi cạnh, số cạnh gập mới, số cạnh kề hai mặt).
fn do_canh(goc: &Manh, moi: &Manh, co: f32) -> (Vec<f32>, usize, usize) {
    let phap = |d: &[Vec3], t: &[u32; 3]| {
        let [a, b, c] = t.map(|i| d[i as usize]);
        (b - a).cross(c - a).normalize_or_zero()
    };
    let mut ke: HashMap<[[u32; 3]; 2], Vec<usize>> = HashMap::new();
    let mut ti = Vec::new();
    for (k, t) in moi.tam.iter().enumerate() {
        for e in 0..3 {
            let (a, b) = (t[e] as usize, t[(e + 1) % 3] as usize);
            let l = goc.dinh[a].distance(goc.dinh[b]) * co;
            if l > 1e-5 {
                ti.push(moi.dinh[a].distance(moi.dinh[b]) / l);
            }
            let mut c = [goc.dinh[a], goc.dinh[b]].map(|p| p.to_array().map(f32::to_bits));
            c.sort_unstable();
            ke.entry(c).or_default().push(k);
        }
    }
    let doi: Vec<&Vec<usize>> = ke.values().filter(|v| v.len() == 2).collect();
    let g = |m: &Manh, v: &[usize]| phap(&m.dinh, &moi.tam[v[0]]).dot(phap(&m.dinh, &moi.tam[v[1]]));
    let gap = doi.iter().filter(|v| g(goc, v) > 0.5 && g(moi, v) < 0.0).count();
    (ti, gap, doi.len())
}

fn bang(ten: &str, goc: &BoDo, moi: &BoDo, mau: Option<&BoDo>, co: f32, kc_that: &dyn TruongKc) {
    println!("== {ten}");
    println!("{:<34}{:>6}{:>7}{:>7}{:>7}{:>7}{:>8}{:>8}{:>8}{:>8}{:>8}{:>8}", "mảnh", "đỉnh", "gi50", "gi99", "max", ">2 %", "<0,5 %", "gập %", "kc50mm", "lún %", "lệch50", "lệch95");
    for m in &moi.manh {
        let g = goc.manh.iter().find(|g| g.ten == m.ten && g.dinh.len() == m.dinh.len());
        let Some(g) = g else { println!("{}: không thấy mảnh gốc cùng số đỉnh", m.ten); continue };
        let g = Manh { tam: m.tam.clone(), ..g.clone() };
        let (mut t, gap, n) = do_canh(&g, m, co);
        let pc = |f: &dyn Fn(f32) -> bool| t.iter().filter(|x| f(**x)).count() as f32 * 100.0 / t.len().max(1) as f32;
        let (hon, kem) = (pc(&|x| x > 2.0), pc(&|x| x < 0.5));
        let mut k: Vec<f32> = m.dinh.iter().map(|p| kc_that.kc(*p).0 * 1e3).collect();
        let lun = k.iter().filter(|x| **x < -1.0).count() as f32 * 100.0 / k.len() as f32;
        let mut l: Vec<f32> = mau.and_then(|b| b.manh.iter().find(|x| x.ten == m.ten && x.dinh.len() == m.dinh.len())).map_or(vec![], |x| x.dinh.iter().zip(&m.dinh).map(|(a, b)| a.distance(*b) * 1e3).collect());
        println!("{:<34}{:>6}{:>7.2}{:>7.2}{:>7.1}{:>7.2}{:>8.2}{:>8.2}{:>8.1}{:>8.2}{:>8.1}{:>8.1}", m.ten.chars().take(33).collect::<String>(), m.dinh.len(), pv(&mut t, 0.5), pv(&mut t, 0.99), pv(&mut t, 1.0), hon, kem, gap as f32 * 100.0 / n.max(1) as f32, pv(&mut k, 0.5), lun, pv(&mut l, 0.5), pv(&mut l, 0.95));
    }
}

#[test]
#[ignore = "đo trên dữ liệu thật; cần GLB_THAN + quan_ao"]
fn do_rach_tung_manh() {
    let glb = PathBuf::from(std::env::var("GLB_THAN").expect("đặt GLB_THAN"));
    let a = antonia();
    let g = xuong_glb::kieu::doc_tep(&glb).expect("đọc GLB");
    for (i, n) in g.nhan_vat.nhom.iter().enumerate() {
        println!("nhóm {i}: {} tam giác, vật liệu {:?}", n.tam.len(), g.vat_lieu.get(n.vat_lieu as usize).map(|v| &v.ten));
    }
    let g = g.nhan_vat;
    let bo_nhom = |cs: &dyn Fn(usize) -> bool| {
        let tam = g.nhom.iter().enumerate().filter(|(i, _)| cs(*i)).flat_map(|(_, n)| g.tam[n.tam.start as usize..n.tam.end as usize].to_vec()).collect();
        NhanVat { tam, ..g.clone() }
    };
    let cuoi = g.nhom.len() - 1;
    let ban = [("Antonia", a.clone()), ("GLB đủ", g.clone()), ("GLB đã lọc", NhanVat { tam: than_tran(&g.dinh, &g.tam), ..g.clone() }), ("GLB bỏ nhóm cuối", bo_nhom(&|i| i != cuoi)), ("GLB chỉ nhóm đầu", bo_nhom(&|i| i == 0))];
    let that = Nho(KcHop::moi(&a.dinh, &a.tam, 1e-6), RefCell::default());
    let kho = KhoThuMuc::mo(&goc_du_an().join("quan_ao"), Box::new(DocGlbApp)).expect("kho áo");
    let chi = std::env::var("BO").unwrap_or("bo_cong_so,do_chien".into());
    let so_ban: usize = std::env::var("SO_BAN").ok().and_then(|s| s.parse().ok()).unwrap_or(5);
    let cao: HashMap<String, f32> = {
        let s = std::fs::read_to_string(goc_du_an().join("quan_ao/_ket_qua.json")).unwrap();
        let v: serde_json::Value = serde_json::from_str(&s).unwrap();
        v["bo"].as_array().unwrap().iter().filter_map(|o| Some((o["bo"].as_str()?.to_string(), o["cao_nguoi_m"].as_f64()? as f32))).collect()
    };
    for id in chi.split(',') {
        let goc = kho.nap(id).expect("nạp bộ");
        let mut mau: Option<BoDo> = None;
        for (ten, nv) in &ban[..so_ban] {
            let kc = Nho(KcHop::moi(&nv.dinh, &nv.tam, 1e-6), RefCell::default());
            let than = ThanMac { dinh: &nv.dinh, tam: &nv.tam, khung: &nv.khung, da: nv.da.as_ref().unwrap(), moc: &[] };
            let t0 = std::time::Instant::now();
            let (bo, hong) = mac_nghi_co_da(goc.clone(), &than, &kc, cao.get(id).copied());
            println!("\n#### {id} trên {ten}: {} đỉnh thân, {} khối kín, {:.1} s, loại {hong:?}", nv.dinh.len(), kc.0.so_thanh_phan(), t0.elapsed().as_secs_f32());
            let co = xuong_vai::vua_dang::ti_le_cao(&than, cao.get(id).copied());
            bang(&format!("{id} / {ten}"), &goc, &bo, mau.as_ref(), co, &that);
            if let Some(m) = &mau {
                for x in &m.manh {
                    let mut d: Vec<f32> = x.dinh.iter().map(|p| (kc.kc(*p).0 - that.kc(*p).0) * 1e3).collect();
                    println!("  trường kc tại áo Antonia, {:<34} chênh p05 {:>7.1} p50 {:>7.1} p95 {:>7.1} mm", x.ten, pv(&mut d, 0.05), pv(&mut d, 0.5), pv(&mut d, 0.95));
                }
            } else {
                mau = Some(bo);
            }
        }
    }
}

#[test]
#[ignore = "đo trên dữ liệu thật; cần GLB_THAN"]
fn do_khoi_roi() {
    let g = xuong_glb::kieu::doc_tep(std::env::var("GLB_THAN").expect("đặt GLB_THAN").as_ref()).expect("đọc GLB").nhan_vat;
    let (d, t, _) = xuong_va_cham::han_dinh::han_dinh(&g.dinh, &g.tam, 1e-6);
    let (tp, so) = xuong_vai::manh_nho::thanh_phan_tam(d.len(), &t);
    let mut khoi = vec![Vec::new(); so];
    t.iter().zip(&tp).for_each(|(t, c)| khoi[*c as usize].push(*t));
    khoi.sort_by_key(|k| std::cmp::Reverse(k.len()));
    let a = antonia();
    println!("Antonia: {} tam giác, lọc còn {}; GLB: {}, lọc còn {}", a.tam.len(), than_tran(&a.dinh, &a.tam).len(), g.tam.len(), than_tran(&g.dinh, &g.tam).len());
    let kc = Nho(KcHop::moi(&d, &khoi[0], 1e-6), RefCell::default());
    println!("{} khối; khối lớn nhất {} tam giác", so, khoi[0].len());
    for k in khoi.iter().skip(1).take(40) {
        let mut v: Vec<f32> = k.iter().map(|t| kc.kc((d[t[0] as usize] + d[t[1] as usize] + d[t[2] as usize]) / 3.0).0 * 1e3).collect();
        let hop = k.iter().flatten().fold((Vec3::MAX, Vec3::MIN), |(a, b), &i| (a.min(d[i as usize]), b.max(d[i as usize])));
        println!("{:>6} tam giác, kc tới khối lớn nhất (mm): p05 {:>7.2} p50 {:>7.2} p95 {:>7.2} max {:>7.2}; y {:.2}–{:.2}, rộng {:.2}", k.len(), pv(&mut v, 0.05), pv(&mut v, 0.5), pv(&mut v, 0.95), pv(&mut v, 1.0), hop.0.y, hop.1.y, hop.1.x - hop.0.x);
    }
}

/// Băm kết quả mặc 2 bộ may sẵn lên Antonia (dáng gốc + dáng phóng 1,02) — chạy trước và sau khi sửa phải trùng.
#[test]
#[ignore = "cần thân Antonia + do_mac"]
fn bam_do_may_antonia() {
    use std::hash::{DefaultHasher, Hash, Hasher};
    use xuong_app::kieu_ghep::KhoVai;
    let nv = antonia();
    let mut k = xuong_app::ghep::vai_that::KhoVaiThat::moi(goc_du_an());
    for he in [1.0f32, 1.02] {
        let d: Vec<Vec3> = nv.dinh.iter().map(|p| *p * he).collect();
        for id in ["do_chien", "bo_cong_so"] {
            let l = k.mac(id, &nv, &d, false).expect("mặc");
            assert!(k.may(id).is_some(), "{id}: phải đi đường may sẵn");
            let mut h = DefaultHasher::new();
            l.vi_tri.iter().chain(&l.phap).for_each(|p| p.to_array().map(f32::to_bits).hash(&mut h));
            l.tam.hash(&mut h);
            let da = k.da(id).expect("da");
            (da.con_tro, da.xuong).hash(&mut h);
            da.trong_so.iter().for_each(|w| w.to_bits().hash(&mut h));
            println!("BĂM {id} x{he}: {} đỉnh {:016x}", l.vi_tri.len(), h.finish());
        }
    }
}

/// Đồ lót nằm sẵn trong GLB có lòi ra ngoài áo mới mặc không (mặt áo nằm dưới đỉnh lót ≤ 10 mm), theo đường app thật.
#[test]
#[ignore = "cần GLB_THAN + quan_ao"]
fn do_lot_glb_loi_ra() {
    use xuong_app::ghep::do_lot_che::{che_boi, LUI};
    use xuong_app::kieu_ghep::KhoVai;
    let g = xuong_glb::kieu::doc_tep(std::env::var("GLB_THAN").expect("đặt GLB_THAN").as_ref()).expect("đọc GLB").nhan_vat;
    let mut phap = Vec::new();
    xuong_kieu::kieu::phap_tuyen(&g.dinh, &g.tam, &mut phap);
    let giu: std::collections::HashSet<[u32; 3]> = than_tran(&g.dinh, &g.tam).into_iter().collect();
    let mut k = xuong_app::ghep::vai_that::KhoVaiThat::moi(goc_du_an());
    for id in ["do_chien", "bo_cong_so"] {
        let t0 = std::time::Instant::now();
        let l = k.mac(id, &g, &g.dinh, false);
        println!("{id}: {} sau {:.1} s", l.as_ref().map_or_else(|e| e.clone(), |_| "mặc được".into()), t0.elapsed().as_secs_f32());
        let Ok(l) = l else { continue };
        for n in g.nhom.iter().rev().take(1) {
            let mut v: Vec<u32> = g.tam[n.tam.start as usize..n.tam.end as usize].iter().filter(|t| !giu.contains(*t)).flatten().copied().collect();
            v.sort_unstable();
            v.dedup();
            let (p, h): (Vec<Vec3>, Vec<Vec3>) = v.iter().map(|&i| (g.dinh[i as usize], phap[i as usize])).unzip();
            // tia bắt đầu từ đỉnh lót lùi `s` mm: áo nằm dưới đỉnh lót sâu tới đâu
            let che = |s: f32| che_boi(&p.iter().zip(&h).map(|(p, h)| *p + *h * (LUI - s * 1e-3)).collect::<Vec<_>>(), &h, std::slice::from_ref(&l));
            let tren = che(0.0);
            println!("  đồ lót trong GLB: {} đỉnh, áo che {}", p.len(), tren.iter().filter(|x| **x).count());
            for s in [0.5, 1.0, 2.0, 3.0, 5.0, 10.0] {
                println!("    lòi ra ngoài áo ≤ {s} mm: {}", che(s).iter().zip(&tren).filter(|(a, b)| **a && !**b).count());
            }
        }
    }
}

/// `do_rach` (dùng để chặn bộ rách) của hai bộ trên nhiều thân: Antonia đổi dáng (lành) và GLB chưa lọc đồ lót (trường sai, rách).
#[test]
#[ignore = "cần GLB_THAN + quan_ao"]
fn do_moc_rach() {
    let dang = |thanh: &[&str]| {
        let mut m = MayHinh::moi(Arc::new(doc_ncm::nap(&doc_ncm::tep_mac_dinh(&goc_du_an())).unwrap()));
        for t in thanh {
            let ks: Vec<usize> = (0..m.thanh().len()).filter(|&k| m.thanh()[k].ten == *t).collect();
            assert!(!ks.is_empty(), "không có thanh {t}");
            ks.into_iter().for_each(|k| m.dat_thanh(k, m.thanh()[k].lon_nhat.into()));
        }
        m.dung_nhan_vat(&TuyChonDung::default()).unwrap()
    };
    let g = xuong_glb::kieu::doc_tep(std::env::var("GLB_THAN").expect("đặt GLB_THAN").as_ref()).expect("đọc GLB").nhan_vat;
    let sach = NhanVat { tam: than_tran(&g.dinh, &g.tam), ..g.clone() };
    let chan = ["MR dai dui L", "MR dai dui R", "MR dai cang chan L", "MR dai cang chan R"];
    let ban = [("Antonia", antonia()), ("hông rộng", dang(&["Hip wide"])), ("chân dài", dang(&chan)), ("GLB đã lọc", sach), ("GLB đủ (trường sai)", g)];
    let kho = KhoThuMuc::mo(&goc_du_an().join("quan_ao"), Box::new(DocGlbApp)).expect("kho áo");
    for id in ["bo_cong_so", "do_chien"] {
        let goc = kho.nap(id).expect("nạp bộ");
        for (ten, nv) in &ban {
            let kc = Nho(KcHop::moi(&nv.dinh, &nv.tam, 1e-6), RefCell::default());
            let than = ThanMac { dinh: &nv.dinh, tam: &nv.tam, khung: &nv.khung, da: nv.da.as_ref().unwrap(), moc: &[] };
            let mut r = do_rach(&goc, &mac_nghi_co_da(goc.clone(), &than, &kc, None).0);
            r.sort_by(|a, b| b.1.total_cmp(&a.1));
            println!("RÁCH {id} / {ten}: {}", r.iter().map(|(t, x)| format!("{} {x:.2}", t.split('|').next_back().unwrap())).collect::<Vec<_>>().join(", "));
        }
    }
}
