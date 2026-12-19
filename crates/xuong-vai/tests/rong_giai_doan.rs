//! B0 vòng cuối (`_thu/vai/thiet_ke_vong_cuoi.md` §2): giãn LƯỚI HIỂN THỊ mảnh rộng theo từng giai đoạn của
//! `DayDep` (dựng từ proxy → thoát → khối cứng → giới hạn), max qua MỌI khung (như thước `chung_that::rong`),
//! cho bản không làm trơn, bản thoát trượt (vòng 2, giai đoạn cuối "truot") và bản làm trơn trường đẩy (B2). (Lần đo B1 khung theo đỉnh: `vong_cuoi/B0_giai_doan.log`.) Kèm 20 cạnh tệ nhất ở khung giãn max: cùng/khác tam
//! giác proxy, góc gập proxy, |cao|, |lệch|, độ dời do đẩy. Chọn bộ `GD_BO=vay_xanh_mu,...`, tư thế `GD_TU_THE=squat`.
//! `cargo test --release --offline -p xuong-vai --test rong_giai_doan -- --ignored --nocapture`.

mod chung_that;
mod chung_vua;

use chung_that::bo::{RONG_CHUYEN, RONG_LANG};
use chung_that::kho::KhoThat;
use chung_that::rong::{gian_hien_thi, xuyen_luoi, RongGoc};
use chung_that::tu_the::{khung_chuyen, than_va_ma_tran};
use chung_that::DT;
use chung_vua::mac;
use xuong_va_cham::kc_hop::KcHop;
use xuong_va_cham::kc_luoi::KcLuoi;
use xuong_vai::day_dep::{DayDep, GiaiDoan, GIOI_DEP, KHE_DEP};
use xuong_vai::day_truot::ThamSoTruot;
use xuong_vai::kieu::{LoaiManh, Manh, MoPhongRong, Vec3};
use xuong_vai::kieu_rong::BoMoPhongRong;
use xuong_vai::phan_loai_manh::phan_loai_bo;
use xuong_vai::vua_dang::{vua_dang_do, ThamSoVua};

fn ds_env(k: &str, mac_dinh: &str) -> Vec<String> {
    std::env::var(k).unwrap_or_else(|_| mac_dinh.into()).split(',').filter(|s| !s.is_empty()).map(String::from).collect()
}

/// Một biến thể máy đẩy: tên, máy, max giãn mỗi giai đoạn, (khung, giai đoạn chụp) ở max giai đoạn cuối, xuyên max.
struct BienThe {
    ten: &'static str,
    day: DayDep,
    gmax: Vec<(&'static str, f32)>,
    chup: Option<(u32, GiaiDoan, Vec<Vec3>)>,
    xuyen: (u32, f32),
    /// Thoát trượt: max vòng, tổng truy vấn kc, max đỉnh sửa cuối, max cạnh còn vượt, số khung chọn `gioi_han` dự phòng.
    st: (u32, u64, u32, u32, u32),
}

/// Góc gập (độ) giữa hai tam giác proxy hiện tại.
fn goc_gap(mp: &MoPhongRong, x: &[Vec3], ta: u32, tb: u32) -> f32 {
    let n = |t: u32| {
        let [a, b, c] = mp.proxy.tam[t as usize].map(|i| x[i as usize]);
        (b - a).cross(c - a).normalize_or_zero()
    };
    n(ta).dot(n(tb)).clamp(-1.0, 1.0).acos().to_degrees()
}

fn in_canh_te(m: &Manh, mp: &MoPhongRong, x: &[Vec3], gd: &GiaiDoan) {
    let cuoi = &gd.last().expect("giai đoạn").1;
    let mut ds: Vec<(f32, usize, usize)> = Vec::new();
    for t in &m.tam {
        for k in 0..3 {
            let (a, b) = (t[k].min(t[(k + 1) % 3]) as usize, t[k].max(t[(k + 1) % 3]) as usize);
            let l0 = m.dinh[a].distance(m.dinh[b]);
            if l0 > 0.0 {
                ds.push(((cuoi[a].distance(cuoi[b]) - l0) / l0, a, b));
            }
        }
    }
    ds.sort_by(|x, y| y.0.total_cmp(&x.0).then((x.1, x.2).cmp(&(y.1, y.2))));
    ds.dedup_by(|x, y| x.1 == y.1 && x.2 == y.2);
    let ax = &mp.proxy.bam_dep;
    let lech = |i: usize| mp.proxy.lech_dep.get(i).map_or(0.0, |l| l.length() * 1e3);
    for &(_, a, b) in ds.iter().take(20) {
        let l0 = m.dinh[a].distance(m.dinh[b]);
        let theo: Vec<String> = gd.iter().map(|(_, v)| format!("{:.0}", (v[a].distance(v[b]) - l0) / l0 * 100.0)).collect();
        let (ta, tb) = if ax.tam_than.is_empty() { (0, 0) } else { (ax.tam_than[a], ax.tam_than[b]) };
        let cao = |i: usize| ax.cao.get(i).map_or(0.0, |c| c.abs() * 1e3);
        let doi = |i: usize| cuoi[i].distance(gd[0].1[i]) * 1e3;
        println!("       giãn % {} | l0 {:.2} mm | tam {} gập {:.0}° | cao {:.1}/{:.1} mm lệch {:.1}/{:.1} mm | đẩy {:.1}/{:.1} mm",
            theo.join("→"), l0 * 1e3, if ta == tb { "cùng".to_string() } else { format!("khác {ta}/{tb}") },
            if ax.tam_than.is_empty() { 0.0 } else { goc_gap(mp, x, ta, tb) }, cao(a), cao(b), lech(a), lech(b), doi(a), doi(b));
    }
}

/// Cỡ cụm cạnh < 2 mm + đỉnh trùng bit (như `day_truot`) của mỗi đỉnh — chẩn đoán `GD_XUYEN`.
fn co_cum(m: &Manh) -> Vec<u32> {
    let n = m.dinh.len();
    let mut c: Vec<u32> = (0..n as u32).collect();
    fn re(c: &mut [u32], mut x: u32) -> u32 {
        while c[x as usize] != x {
            (c[x as usize], x) = (c[c[x as usize] as usize], c[c[x as usize] as usize]);
        }
        x
    }
    let mut hop = |a: u32, b: u32| {
        let (ra, rb) = (re(&mut c, a), re(&mut c, b));
        c[ra.max(rb) as usize] = ra.min(rb);
    };
    for t in &m.tam {
        (0..3).filter(|&k| m.dinh[t[k] as usize].distance(m.dinh[t[(k + 1) % 3] as usize]) < 0.002).for_each(|k| hop(t[k], t[(k + 1) % 3]));
    }
    let khoa = |i: u32| m.dinh[i as usize].to_array().map(f32::to_bits);
    let mut id: Vec<u32> = (0..n as u32).collect();
    id.sort_by_key(|&i| (khoa(i), i));
    id.windows(2).filter(|w| khoa(w[0]) == khoa(w[1])).for_each(|w| hop(w[0], w[1]));
    let r: Vec<u32> = (0..n as u32).map(|i| re(&mut c, i)).collect();
    let mut so = vec![0u32; n];
    r.iter().for_each(|&x| so[x as usize] += 1);
    r.iter().map(|&x| so[x as usize]).collect()
}

/// In ≤ 5 đỉnh xuyên của bản trượt: chỉ số, kc cuối, kc sau "khoi" và sau "dung" (mm), cỡ cụm, dời so với "khoi".
fn in_xuyen(f: u32, dep: &[Vec3], gd: &GiaiDoan, kc: &KcHop, co: &[u32]) {
    use xuong_vai::kieu::TruongKc;
    let khoi = &gd.iter().find(|x| x.0 == "khoi").expect("khoi").1;
    for (i, p) in dep.iter().enumerate().filter(|(_, p)| kc.kc(**p).0 < 0.0).take(5) {
        println!("     XUYÊN khung {f} đỉnh {i}: kc {:.2} mm, sau khoi {:.2} mm, dựng {:.2} mm, cụm {} đỉnh, dời {:.1} mm", kc.kc(*p).0 * 1e3,
            kc.kc(khoi[i]).0 * 1e3, kc.kc(gd[0].1[i]).0 * 1e3, co[i], p.distance(khoi[i]) * 1e3);
    }
}

#[test]
#[ignore = "B0 vòng cuối: --release --test rong_giai_doan -- --ignored --nocapture"]
fn rong_giai_doan() {
    let Some(t) = chung_that::than_hoac_bo_qua() else { return };
    let kho = KhoThat::mo();
    let (bo_loc, tt_loc) = (ds_env("GD_BO", "vay_xanh_mu,do_chien,bo_cong_so"), ds_env("GD_TU_THE", "squat,ngoi"));
    let (nv, than) = (&t.nv, mac(&t.nv));
    for bo in kho.ten().into_iter().filter(|b| bo_loc.iter().any(|l| b == l)) {
        let (mut b, cao) = kho.nap(&bo).expect("nạp");
        phan_loai_bo(&mut b, &than, &t.kc, &[]);
        let (moi, _) = vua_dang_do(&b, &than, &t.kc, &ThamSoVua { cao_nguon: cao, ..Default::default() });
        for m in moi.manh.iter().filter(|m| m.loai == LoaiManh::Rong) {
            let g = RongGoc::moi(m, &than);
            let Some(day) = g.day.clone() else { println!("== {bo}/{}: lỗi {:?}", m.ten, g.loi); continue };
            let co_cum = co_cum(m);
            for (ten, den) in t.tu_the.iter().filter(|(n, _)| tt_loc.iter().any(|l| l == n)) {
                let moi = |ten, day| BienThe { ten, day, gmax: Vec::new(), chup: None, xuyen: (0, 0.0), st: (0, 0, 0, 0, 0) };
                let mut bt = vec![
                    moi("khong_tron", day.clone().tron(false).truot(false)),
                    moi("truot", day.clone().tron(false).truot(true)),
                ];
                if std::env::var("GD_TRON").map_or(true, |v| v != "0") {
                    bt.push(moi("tron", day.clone().tron(true).truot(false)));
                }
                // Thử số vòng trượt khác: `GD_VONG=96,192` (biến thể "truot_v<số>").
                for v in ds_env("GD_VONG", "").iter().filter_map(|v| v.parse::<u32>().ok()) {
                    let ts = ThamSoTruot { vong: v, gioi: GIOI_DEP, khe: KHE_DEP, ..Default::default() };
                    bt.push(moi(Box::leak(format!("truot_v{v}").into_boxed_str()), day.clone().tron(false).truot(true).truot_voi(&m.dinh, &m.tam, ts)));
                }
                let (mut bo_g, mut proxy_max) = (BoMoPhongRong::tu_mp(g.mp0.clone(), 0), 0.0f64);
                let (mut tm, mut mt) = (Vec::new(), Vec::new());
                let mut ms = vec![0.0f64; bt.len()];
                for f in 1..=(RONG_CHUYEN + RONG_LANG) as u32 {
                    than_va_ma_tran(nv, &khung_chuyen(&t.nghi, den, (f as usize).min(RONG_CHUYEN), RONG_CHUYEN), &mut tm, &mut mt);
                    let kc = KcLuoi::moi(&tm, &nv.tam);
                    bo_g.buoc(&tm, &nv.tam, &kc, DT).expect("bước");
                    proxy_max = proxy_max.max(xuong_pbd::so_do::do_vai(&bo_g.mp.vai, &bo_g.mp.keo, Vec3::ZERO).gian_max);
                    let kch = KcHop::moi(&tm, &nv.tam, 1e-6);
                    for (k, v) in bt.iter_mut().enumerate() {
                        let mut gd = GiaiDoan::new();
                        let t0 = std::time::Instant::now();
                        let (dep, _) = v.day.dinh_ghi(&bo_g.mp, &kch, Some(&mut gd));
                        ms[k] += t0.elapsed().as_secs_f64() * 1e3;
                        let st = v.day.so_truot();
                        v.st = (v.st.0.max(st.vong), v.st.1 + st.truy_van as u64, v.st.2.max(st.dinh_sua_cuoi), v.st.3.max(st.canh_vuot_cuoi), v.st.4 + st.chon_gioi_han as u32);
                        let x = xuyen_luoi(&dep, &kch);
                        if x.0 > 0 && v.ten.starts_with("truot") && std::env::var("GD_XUYEN").is_ok() {
                            in_xuyen(f, &dep, &gd, &kch, &co_cum);
                        }
                        v.xuyen = (v.xuyen.0.max(x.0), v.xuyen.1.max(x.1));
                        let gs: Vec<(&'static str, f32)> = gd.iter().map(|(n, d)| (*n, gian_hien_thi(d, &m.dinh, &m.tam).0)).collect();
                        if v.gmax.is_empty() {
                            v.gmax = gs.iter().map(|&(n, _)| (n, 0.0)).collect();
                        }
                        let moi_max = gs.last().map_or(0.0, |x| x.1) > v.gmax.last().map_or(0.0, |x| x.1);
                        v.gmax.iter_mut().zip(&gs).for_each(|(a, b)| a.1 = a.1.max(b.1));
                        if moi_max {
                            v.chup = Some((f, gd, bo_g.mp.vai.x.clone()));
                        }
                    }
                }
                println!("== {bo} / {} ({} đỉnh, proxy {}) / {ten} | giãn proxy max {:.1} %", m.ten, m.dinh.len(), g.mp0.vai.x.len(), proxy_max * 100.0);
                for (k, v) in bt.iter().enumerate() {
                    let s: Vec<String> = v.gmax.iter().map(|(n, x)| format!("{n} {:.1}", x * 100.0)).collect();
                    println!("   GIAI_DOAN {:>10}: {} % | xuyên {} đỉnh {:.2} mm | {:.2} ms/khung đẩy", v.ten, s.join(" | "), v.xuyen.0, v.xuyen.1,
                        ms[k] / (RONG_CHUYEN + RONG_LANG) as f64);
                    if v.ten.starts_with("truot") {
                        println!("     trượt: max {} vòng, {:.0} truy vấn kc/khung, max {} đỉnh sửa cuối, max {} cạnh còn vượt, {} khung chọn gioi_han dự phòng",
                            v.st.0, v.st.1 as f64 / (RONG_CHUYEN + RONG_LANG) as f64, v.st.2, v.st.3, v.st.4);
                    }
                    if let Some((f, gd, x)) = &v.chup {
                        println!("     20 cạnh tệ nhất (khung {f}; giãn theo giai đoạn {}):", gd.iter().map(|x| x.0).collect::<Vec<_>>().join("→"));
                        in_canh_te(m, &bo_g.mp, x, gd);
                    }
                }
            }
        }
    }
}
