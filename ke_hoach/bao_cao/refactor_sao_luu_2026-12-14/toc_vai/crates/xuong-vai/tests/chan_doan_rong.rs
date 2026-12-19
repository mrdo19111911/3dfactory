//! Chẩn đoán MẢNH RỘNG trên đồ thật (`#[ignore]`): tách giãn/xuyên trên PROXY ngay sau giải và trên LƯỚI HIỂN THỊ
//! sau bám, theo từng tư thế; 20 ràng buộc kéo giãn nhất (dài nghỉ, ghim, w, kc tới thân). Chọn bộ bằng
//! `CHAN_DOAN=vay_xanh_mu,bo_cong_so` (tên bộ trong `nap_kho`). Chạy:
//! `CHAN_DOAN=vay_xanh_mu cargo test --release --offline -p xuong-vai --test chan_doan_rong -- --ignored --nocapture`.

mod chung_that;
mod chung_vua;

use chung_that::bo::{ThanThat, RONG_CHUYEN, RONG_LANG};
use chung_that::kho::KhoThat;
use chung_that::rong::{RongGoc, MAT_DO, N_LANG_NGHI};
use xuong_vai::kieu::{Manh, ThamSoVai, ThanMac};
use xuong_vai::kieu_rong::MEM_UON_RONG;
use xuong_vai::vai_rong::thu_khoi_tao_voi;
use chung_that::tu_the::{khung_chuyen, than_va_ma_tran};
use chung_that::DT;
use chung_vua::mac;
use xuong_pbd::so_do::do_vai;
use xuong_va_cham::kc_hop::KcHop;
use xuong_va_cham::kc_luoi::KcLuoi;
use xuong_vai::kieu::{LoaiManh, MoPhongRong, TruongKc, Vec3};
use xuong_vai::kieu_rong::BoMoPhongRong;
use xuong_vai::phan_loai_manh::phan_loai_bo;
use xuong_vai::proxy::ap_proxy;
use xuong_vai::vua_dang::{vua_dang_do, ThamSoVua};

fn pv(v: &[f32], q: f32) -> f32 {
    if v.is_empty() { 0.0 } else { v[((v.len() - 1) as f32 * q).round() as usize] }
}

/// (xuyên max mm, số đỉnh xuyên > 1 mm).
fn xuyen(dinh: &[Vec3], kc: &dyn TruongKc) -> (f32, usize) {
    dinh.iter().map(|p| -kc.kc(*p).0).fold((0.0f32, 0), |(m, n), d| (m.max(d * 1e3), n + (d > 1e-3) as usize))
}

fn mo_ta(mp: &MoPhongRong, kc0: &KcHop) {
    let mut l0: Vec<f32> = mp.keo.iter().map(|k| k.l0).collect();
    l0.sort_by(f32::total_cmp);
    let w0 = mp.vai.w.iter().filter(|&&w| w == 0.0).count();
    println!("   proxy {} đỉnh {} tam giác, keo {} (l0 mm min {:.4} p1 {:.3} p50 {:.2} max {:.2}; <0,5 mm: {}), uon {}, ghim {}, w=0: {}",
        mp.vai.x.len(), mp.proxy.tam.len(), l0.len(), pv(&l0, 0.0) * 1e3, pv(&l0, 0.01) * 1e3, pv(&l0, 0.5) * 1e3, pv(&l0, 1.0) * 1e3,
        l0.iter().filter(|&&l| l < 5e-4).count(), mp.uon.len(), mp.ghim.dinh.len(), w0);
    let (xp, np) = xuyen(&mp.vai.x, kc0);
    println!("   sau lắng nghỉ: proxy giãn {:.2} %, xuyên {xp:.2} mm ({np} đỉnh)", do_vai(&mp.vai, &mp.keo, Vec3::ZERO).gian_max * 100.0);
    let la: std::collections::HashSet<u32> = mp.ghim.dinh.iter().copied().collect();
    let x = &mp.vai.x;
    let mut ds: Vec<(f32, usize)> = mp.keo.iter().enumerate().map(|(i, k)| ((x[k.a as usize].distance(x[k.b as usize]) - k.l0) / k.l0, i)).collect();
    ds.sort_by(|a, b| b.0.total_cmp(&a.0));
    for &(g, i) in ds.iter().take(4) {
        let k = mp.keo[i];
        println!("     nghỉ {:.1} % l0 {:.2} mm ghim {}/{} kc {:.1}/{:.1} mm y {:.3}", g * 100.0, k.l0 * 1e3, la.contains(&k.a), la.contains(&k.b),
            kc0.kc(x[k.a as usize]).0 * 1e3, kc0.kc(x[k.b as usize]).0 * 1e3, x[k.a as usize].y);
    }
}

/// Biến thể thử qua env: `CHAN_W_DEU=1` (khối lượng đều), `CHAN_VONG`, `CHAN_BUOC_CON`. Không env → y hệt `RongGoc`.
fn goc_thu<'a>(m: &'a Manh, than: &ThanMac) -> RongGoc<'a> {
    let env = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<u32>().ok());
    if ["CHAN_W_DEU", "CHAN_VONG", "CHAN_BUOC_CON", "CHAN_GIOI"].iter().all(|k| env(k).is_none()) {
        return RongGoc::moi(m, than);
    }
    let (mut mp, pa) = thu_khoi_tao_voi(m, than, &ThamSoVai::default(), MAT_DO, MEM_UON_RONG).expect("khởi tạo");
    if env("CHAN_W_DEU") == Some(1) {
        let tong: f64 = mp.vai.w.iter().filter(|&&w| w > 0.0).map(|&w| 1.0 / w as f64).sum();
        let wd = (mp.vai.w.len() as f64 / tong) as f32;
        mp.vai.w.iter_mut().filter(|w| **w > 0.0).for_each(|w| *w = wd);
    }
    mp.ts.vong = env("CHAN_VONG").unwrap_or(mp.ts.vong);
    mp.ts.buoc_con = env("CHAN_BUOC_CON").unwrap_or(mp.ts.buoc_con);
    // `CHAN_GIOI` = giới hạn giãn theo phần nghìn (0 = tắt).
    mp.ts.gioi_han_gian = env("CHAN_GIOI").map_or(mp.ts.gioi_han_gian, |g| g as f32 * 1e-3);
    let mut bo = BoMoPhongRong::tu_mp(mp, 0);
    let kc = KcLuoi::moi(than.dinh, than.tam);
    for _ in 0..N_LANG_NGHI {
        bo.buoc(than.dinh, than.tam, &kc, DT).expect("lắng");
    }
    let day = xuong_vai::day_dep::DayDep::moi(&bo.mp, than.dinh, than.tam).ok().map(|d| d.vo_cung(&bo.mp, &m.tam).voi_canh(&m.dinh, &m.tam));
    RongGoc { m, mp0: bo.mp, loi: None, pa: Some(pa), day }
}

/// Thành phần liên thông (qua ràng buộc kéo) của proxy: số đỉnh, dải y, số ghim, l0 min.
fn thanh_phan(mp: &MoPhongRong) {
    let n = mp.vai.x.len();
    let mut cha: Vec<usize> = (0..n).collect();
    fn goc(c: &mut [usize], mut x: usize) -> usize {
        while c[x] != x {
            c[x] = c[c[x]];
            x = c[x];
        }
        x
    }
    for k in &mp.keo {
        let (a, b) = (goc(&mut cha, k.a as usize), goc(&mut cha, k.b as usize));
        cha[a.max(b)] = a.min(b);
    }
    let mut tp: std::collections::BTreeMap<usize, (u32, f32, f32, u32)> = Default::default();
    for i in 0..n {
        let r = goc(&mut cha, i);
        let e = tp.entry(r).or_insert((0, f32::MAX, f32::MIN, 0));
        let y = mp.proxy.dinh[i].y;
        *e = (e.0 + 1, e.1.min(y), e.2.max(y), e.3);
    }
    for &i in &mp.ghim.dinh {
        let r = goc(&mut cha, i as usize);
        tp.get_mut(&r).unwrap().3 += 1;
    }
    let ma: Vec<usize> = (0..n).map(|i| goc(&mut cha, i)).collect();
    let x = &mp.proxy.dinh;
    let ds: Vec<String> = tp.iter().filter(|v| v.1 .0 >= 3).map(|(&r, v)| {
        // Khoảng cách nhỏ nhất tới đỉnh thuộc thành phần khác; số đỉnh có láng giềng khác thành phần trong 1 / 5 mm.
        let (mut dmin, mut n1, mut n5) = (f32::MAX, 0, 0);
        for i in (0..n).filter(|&i| ma[i] == r) {
            let d = (0..n).filter(|&j| ma[j] != r).map(|j| x[i].distance(x[j])).fold(f32::MAX, f32::min);
            dmin = dmin.min(d);
            n1 += (d < 1e-3) as u32;
            n5 += (d < 5e-3) as u32;
        }
        format!("{}đ y[{:.2},{:.2}] ghim {} khác-tp min {:.2} mm (<1mm {n1}, <5mm {n5})", v.0, v.1, v.2, v.3, dmin * 1e3)
    }).collect();
    println!("   thành phần ({}; ≥3 đỉnh): {}", tp.len(), ds.join(" | "));
}

/// Chạy lại tư thế `den`, in theo khung độ dài cạnh `k` và kc có dấu (KcLuoi thân khung) hai đầu.
fn vet_canh(t: &ThanThat, mp0: &MoPhongRong, den: &xuong_kieu::kieu::TuThe, k: xuong_pbd::kieu::RangBuocKeo) {
    let nv = &t.nv;
    let mut bo = BoMoPhongRong::tu_mp(mp0.clone(), 0);
    let (mut tm, mut mt) = (Vec::new(), Vec::new());
    let (a, b) = (k.a as usize, k.b as usize);
    for f in 1..=RONG_CHUYEN + RONG_LANG {
        than_va_ma_tran(nv, &khung_chuyen(&t.nghi, den, f.min(RONG_CHUYEN), RONG_CHUYEN), &mut tm, &mut mt);
        let kc = KcLuoi::moi(&tm, &nv.tam);
        let x0 = (bo.mp.vai.x[a], bo.mp.vai.x[b]);
        bo.buoc(&tm, &nv.tam, &kc, DT).expect("bước");
        let x = &bo.mp.vai.x;
        let ((da, na), (db, nb)) = (kc.kc(x[a]), kc.kc(x[b]));
        if f % 2 == 0 || f <= 4 {
            println!("       vết f{f:2}: l {:6.2} mm (l0 {:.2}) | kc a {:6.1} mm n {:?} dời {:.1} | kc b {:6.1} mm n {:?} dời {:.1}",
                x[a].distance(x[b]) * 1e3, k.l0 * 1e3, da * 1e3, na.to_array().map(|v| (v * 100.0).round() / 100.0), (x[a] - x0.0).length() * 1e3,
                db * 1e3, nb.to_array().map(|v| (v * 100.0).round() / 100.0), (x[b] - x0.1).length() * 1e3);
        }
    }
}

/// 6 cạnh hiển thị giãn nhất: l0, l, dời do đẩy hai đầu, đỉnh có thuộc tam giác proxy neo (vỏ đi theo) không.
fn vet_hien_thi(dd: &[Vec3], dep: &[Vec3], m: &Manh, mp: &MoPhongRong) {
    let mut ds: Vec<(f32, usize, usize)> = Vec::new();
    for t in &m.tam {
        for k in 0..3 {
            let (a, b) = (t[k] as usize, t[(k + 1) % 3] as usize);
            let l0 = m.dinh[a].distance(m.dinh[b]);
            if l0 > 0.0 {
                ds.push(((dd[a].distance(dd[b]) - l0) / l0, a, b));
            }
        }
    }
    ds.sort_by(|x, y| y.0.total_cmp(&x.0));
    ds.dedup_by(|x, y| x.1 == y.1 && x.2 == y.2);
    for &(g, a, b) in ds.iter().take(6) {
        let ta = mp.proxy.bam_dep.tam_than[a];
        let tb = mp.proxy.bam_dep.tam_than[b];
        println!("       hiển thị {:.0} %: l0 {:.3} mm l {:.1} mm | đẩy a {:.1} mm b {:.1} mm | tam proxy {ta}/{tb} | nghỉ a {:?}",
            g * 100.0, m.dinh[a].distance(m.dinh[b]) * 1e3, dd[a].distance(dd[b]) * 1e3, dd[a].distance(dep[a]) * 1e3, dd[b].distance(dep[b]) * 1e3, m.dinh[a]);
    }
}

#[test]
#[ignore = "chẩn đoán mảnh rộng: CHAN_DOAN=vay_xanh_mu --release --test chan_doan_rong -- --ignored --nocapture"]
fn chan_doan_rong() {
    let Some(t) = chung_that::than_hoac_bo_qua() else { return };
    let kho = KhoThat::mo();
    let loc: Vec<String> = std::env::var("CHAN_DOAN").unwrap_or_default().split(',').filter(|s| !s.is_empty()).map(String::from).collect();
    let chi_tt = std::env::var("CHAN_TU_THE").ok();
    let (nv, than) = (&t.nv, mac(&t.nv));
    for bo in kho.ten().into_iter().filter(|b| loc.iter().any(|l| b == l)) {
        let (mut b, cao) = kho.nap(&bo).expect("nạp");
        phan_loai_bo(&mut b, &than, &t.kc, &[]);
        let (moi, _) = vua_dang_do(&b, &than, &t.kc, &ThamSoVua { cao_nguon: cao, ..Default::default() });
        for m in moi.manh.iter().filter(|m| m.loai == LoaiManh::Rong) {
            println!("== {bo} / {} ({} đỉnh, {} tam giác)", m.ten, m.dinh.len(), m.tam.len());
            let g = goc_thu(m, &than);
            println!("   ghim {:?}, lỗi {:?}", g.pa, g.loi);
            mo_ta(&g.mp0, &t.kc);
            // kc có dấu tới thân nghỉ: lưới gốc vs proxy lúc dựng (trước lắng).
            let phan_bo = |v: &[Vec3]| {
                let mut d: Vec<f32> = v.iter().map(|p| t.kc.kc(*p).0 * 1e3).collect();
                d.sort_by(f32::total_cmp);
                format!("min {:.1} p1 {:.1} p5 {:.1} mm, < −1 mm: {}", pv(&d, 0.0), pv(&d, 0.01), pv(&d, 0.05), d.iter().filter(|&&x| x < -1.0).count())
            };
            println!("   kc nghỉ: GỐC {} | PROXY dựng {}", phan_bo(&m.dinh), phan_bo(&g.mp0.proxy.dinh));
            {
                // Đích ghim ở thân nghỉ so với vị trí nghỉ của proxy; giãn cạnh hai đầu ghim theo đích.
                let gh = xuong_vai::ghim_than::cap_nhat_ghim(&g.mp0.ghim, than.dinh, than.tam, 0.0);
                let mut x = g.mp0.proxy.dinh.clone();
                let lech = gh.iter().map(|q| q.dich.distance(x[q.dinh as usize])).fold(0.0f32, f32::max);
                gh.iter().for_each(|q| x[q.dinh as usize] = q.dich);
                let la: std::collections::HashSet<u32> = g.mp0.ghim.dinh.iter().copied().collect();
                let gg = g.mp0.keo.iter().filter(|k| la.contains(&k.a) && la.contains(&k.b)).map(|k| (x[k.a as usize].distance(x[k.b as usize]) - k.l0) / k.l0).fold(0.0f32, f32::max);
                println!("   đích ghim nghỉ: lệch max {:.3} mm, giãn cạnh ghim–ghim {:.2} %", lech * 1e3, gg * 100.0);
            }
            let mut bc = Default::default();
            if let Ok((dh, th, _)) = xuong_vai::don_luoi::don_luoi(&m.dinh, &m.tam, &mut bc) {
                let (_, so) = xuong_vai::manh_nho::thanh_phan_tam(dh.len(), &th);
                println!("   hàn: {} đỉnh, {} tam giác, {so} thành phần; {:?}", dh.len(), th.len(), bc);
            }
            // Ghim theo xương chính của tam giác thân đã bám + dải cao y.
            let da = nv.da.as_ref().expect("da");
            let mut dem: std::collections::BTreeMap<String, (u32, f32, f32)> = Default::default();
            for (k, &i) in g.mp0.ghim.dinh.iter().enumerate() {
                let v = nv.tam[g.mp0.ghim.bam.tam_than[k] as usize][0] as usize;
                let (xs, ws) = da.hang(v);
                let b = xs.iter().zip(ws).max_by(|a, b| a.1.total_cmp(b.1)).map_or(0, |x| *x.0);
                let y = g.mp0.proxy.dinh[i as usize].y;
                let e = dem.entry(nv.khung.xuong[b as usize].ten.clone()).or_insert((0, f32::MAX, f32::MIN));
                *e = (e.0 + 1, e.1.min(y), e.2.max(y));
            }
            println!("   ghim theo xương: {dem:?}");
            let chi = xuong_vai::ghim_lui::ghim_chi::xuong_chi(&than);
            let ds: Vec<&str> = nv.khung.xuong.iter().zip(&chi).filter(|x| *x.1).map(|x| x.0.ten.as_str()).collect();
            println!("   xương chi: {ds:?}");
            thanh_phan(&g.mp0);
            let ghim: std::collections::HashSet<u32> = g.mp0.ghim.dinh.iter().copied().collect();
            for (ten, den) in &t.tu_the {
                if chi_tt.as_ref().is_some_and(|c| c != ten) {
                    continue;
                }
                let mut bo_g = BoMoPhongRong::tu_mp(g.mp0.clone(), 0);
                let (mut tm, mut mt) = (Vec::new(), Vec::new());
                let (mut gmax, mut f_gmax, mut gloc) = (0.0f64, 0usize, 0.0f32);
                for f in 1..=RONG_CHUYEN + RONG_LANG {
                    than_va_ma_tran(nv, &khung_chuyen(&t.nghi, den, f.min(RONG_CHUYEN), RONG_CHUYEN), &mut tm, &mut mt);
                    let kc = KcLuoi::moi(&tm, &nv.tam);
                    if let Err(e) = bo_g.buoc(&tm, &nv.tam, &kc, DT) {
                        println!("   {ten}: lỗi bộ giải khung {f}: {e:?}");
                        break;
                    }
                    let s = do_vai(&bo_g.mp.vai, &bo_g.mp.keo, Vec3::ZERO).gian_max;
                    if std::env::var("CHAN_KHUNG").is_ok() {
                        println!("       khung {f}: proxy {:.1} %, ghim {}", s * 100.0, bo_g.mp.ghim.dinh.len());
                    }
                    if s > gmax {
                        (gmax, f_gmax) = (s, f);
                    }
                    let x = &bo_g.mp.vai.x;
                    gloc = bo_g.mp.keo.iter().filter(|k| k.l0 >= 1e-3).map(|k| (x[k.a as usize].distance(x[k.b as usize]) - k.l0) / k.l0).fold(gloc, f32::max);
                }
                let kch = KcHop::moi(&tm, &nv.tam, 1e-6);
                let mp = &bo_g.mp;
                let dep = ap_proxy(&mp.proxy, &mp.vai.x);
                let (xp, np) = xuyen(&mp.vai.x, &kch);
                let (xd, nd) = xuyen(&dep, &kch);
                let dd = g.day.clone().map(|mut d| d.dinh(mp, &tm, &nv.tam).0).unwrap_or_else(|| dep.clone());
                let (xdd, ndd) = xuyen(&dd, &kch);
                let (gh, gh1) = chung_that::rong::gian_hien_thi(&dd, &m.dinh, &m.tam);
                let (gt, _) = chung_that::rong::gian_hien_thi(&dep, &m.dinh, &m.tam);
                println!("  {ten:>16}: ĐẨY hiển thị xuyên {xdd:.2} mm ({ndd}), giãn hiển thị sau đẩy {:.1} % (≥1mm {:.1} %), trước đẩy {:.1} %", gh * 100.0, gh1 * 100.0, gt * 100.0);
                if std::env::var("CHAN_HIEN").is_ok() {
                    vet_hien_thi(&dd, &dep, m, mp);
                }
                if std::env::var("CHAN_XUYEN").is_ok() {
                    // Đỉnh đẹp xuyên sâu nhất: tam giác bám, cả 3 đỉnh là ghim?, |lệch khung|.
                    let mut ds: Vec<(f32, usize)> = dep.iter().enumerate().map(|(i, p)| (-kch.kc(*p).0, i)).filter(|x| x.0 > 1e-3).collect();
                    ds.sort_by(|a, b| b.0.total_cmp(&a.0));
                    for &(d, i) in ds.iter().take(6) {
                        let ti = mp.proxy.bam_dep.tam_than[i];
                        let neo = mp.proxy.tam[ti as usize].iter().all(|v| ghim.contains(v));
                        let l = mp.proxy.lech_dep.get(i).map_or(0.0, |l| l.length());
                        println!("       xuyên {:.1} mm đỉnh {i} nghỉ {:?} tam {ti} 3-ghim {neo} lệch {:.1} mm", d * 1e3, m.dinh[i], l * 1e3);
                    }
                }
                let gc = do_vai(&mp.vai, &mp.keo, Vec3::ZERO).gian_max;
                let con: std::collections::HashSet<u32> = mp.ghim.dinh.iter().copied().collect();
                println!("  {ten:>16}: ghim còn {}/{}", con.len(), ghim.len());
                let gd = chung_that::gian_canh_max(&dep, &m.dinh, &m.tam);
                println!("  {ten:>16}: PROXY giãn max-qua-khung {:.1} % (khung {f_gmax}; cạnh l0≥1mm {:.1} %), cuối {:.1} %, xuyên {xp:.2} mm ({np}) | HIỂN THỊ giãn cuối (l0≥1mm) {:.1} %, xuyên {xd:.2} mm ({nd})",
                    gmax * 100.0, gloc * 100.0, gc * 100.0, gd * 100.0);
                let mut ds: Vec<(f32, usize)> = mp.keo.iter().enumerate().map(|(i, k)| ((mp.vai.x[k.a as usize].distance(mp.vai.x[k.b as usize]) - k.l0) / k.l0, i)).collect();
                ds.sort_by(|a, b| b.0.total_cmp(&a.0));
                for &(gi, i) in ds.iter().take(if gc > 0.05 { 8 } else { 0 }) {
                    let k = mp.keo[i];
                    let (a, bb) = (k.a as usize, k.b as usize);
                    let kd = |v: usize| t.kc.kc(g.mp0.proxy.dinh[v]).0 * 1e3;
                    println!("     {:8.1} % l0 {:.3} mm l {:.2} mm | a#{a} ghim {}{} w {:.0} kc0 {:.1} mm | b#{bb} ghim {}{} w {:.0} kc0 {:.1} mm | giữa nghỉ {:?}",
                        gi * 100.0, k.l0 * 1e3, mp.vai.x[a].distance(mp.vai.x[bb]) * 1e3, ghim.contains(&k.a), if con.contains(&k.a) { "" } else { "(thả)" }, mp.vai.w[a], kd(a),
                        ghim.contains(&k.b), if con.contains(&k.b) { "" } else { "(thả)" }, mp.vai.w[bb], kd(bb), (g.mp0.proxy.dinh[a] + g.mp0.proxy.dinh[bb]) * 0.5);
                }
                if std::env::var("CHAN_VET").is_ok() && gc > 0.05 {
                    vet_canh(&t, &g.mp0, den, mp.keo[ds[0].1]);
                }
            }
        }
    }
}
