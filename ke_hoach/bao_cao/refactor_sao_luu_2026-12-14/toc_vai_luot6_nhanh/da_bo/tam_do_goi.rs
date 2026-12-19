//! TẠM (lượt 6): đo các phần dựng gói kéo của xuong-pbd trên váy thật.
mod chung_that;
mod chung_vua;
use chung_that::kho::KhoThat;
use chung_that::than_bat_buoc;
use chung_vua::mac;
use std::time::Instant;
use xuong_vai::ao_nhanh::BoRong;
use xuong_vai::mac_nghi::mac_nghi_co_da;

#[test]
#[ignore = "tạm"]
fn do_goi() {
    let t = than_bat_buoc();
    let than = mac(&t.nv);
    let (bo, cao) = KhoThat::mo().nap("vay_xanh_mu").unwrap();
    let (bo, _) = mac_nghi_co_da(bo, &than, &t.kc, cao);
    let br = BoRong::moi(&bo, &than);
    let b = br.manh[0].1.bo();
    let mp = &b.mp;
    let gv: Vec<xuong_pbd::kieu::Ghim> = mp.ghim.dinh.iter().map(|&d| xuong_pbd::kieu::Ghim { dinh: d, dich: mp.vai.x[d as usize], mem: 0.0 }).collect();
    let g = &gv;
    let n = mp.vai.x.len();
    let c = Instant::now();
    let _ = xuong_pbd::trac_dia_mat::trac_dia_mat(n, &mp.keo, &mp.uon, g);
    println!("trac_dia_mat {:.1} ms (n {n}, keo {}, uon {}, ghim {})", c.elapsed().as_secs_f64() * 1e3, mp.keo.len(), mp.uon.len(), g.len());
    let c = Instant::now();
    let tt: Vec<u32> = (0..mp.uon.len() as u32).collect();
    let _ = xuong_pbd::to_mau::to_mau(&tt, n, |j| mp.uon[j as usize].p);
    println!("to_mau {:.1} ms", c.elapsed().as_secs_f64() * 1e3);
    let c = Instant::now();
    let _ = xuong_pbd::neo_nhieu::dung_neo_nhieu(n, &mp.keo, &mp.uon, g, xuong_pbd::neo_nhieu::SO_NEO);
    println!("dung_neo_nhieu {:.1} ms", c.elapsed().as_secs_f64() * 1e3);
    let mut goi = xuong_pbd::goi::Goi::default();
    let c = Instant::now();
    goi.cap_nhat(&mp.vai.w, &mp.keo, &mp.uon, g, 0.004, 0.004);
    println!("Goi::cap_nhat {:.1} ms", c.elapsed().as_secs_f64() * 1e3);
}

#[test]
#[ignore = "tạm"]
fn lech_dung_yen() {
    let t = than_bat_buoc();
    let than = mac(&t.nv);
    let (bo, cao) = KhoThat::mo().nap("vay_xanh_mu").unwrap();
    let (bo, _) = mac_nghi_co_da(bo, &than, &t.kc, cao);
    let mut br = BoRong::moi(&bo, &than);
    let m = &bo.manh[br.manh[0].0];
    let x0 = br.manh[0].1.bo().mp.vai.x.clone();
    let dep0 = br.manh[0].1.dinh().to_vec();
    let mt = vec![xuong_kieu::kieu::Mat4::IDENTITY; t.nv.khung.xuong.len()];
    for f in 0..60 {
        br.vat.cap_nhat(&mt);
        let vat = &br.vat;
        let r = &mut br.manh[0].1;
        r.buoc(&mt, vat, xuong_vai::mac_khung::DT);
        if f % 10 == 9 || f == 0 {
            let mp = &r.bo().mp;
            let thuan = xuong_vai::proxy::ap_proxy(&mp.proxy, &mp.vai.x);
            let l = |a: &[xuong_vai::kieu::Vec3], b: &[xuong_vai::kieu::Vec3]| a.iter().zip(b).map(|(p, q)| p.distance(*q)).enumerate().fold((0, 0.0f32), |m, (i, d)| if d > m.1 { (i, d) } else { m });
            let (ip, dp) = l(&mp.vai.x, &x0);
            let (it, dt) = l(&thuan, &m.dinh);
            let (id, dd) = l(r.dinh(), &m.dinh);
            let (i0, d0) = l(&dep0, &m.dinh);
            let so = r.dinh().iter().zip(&m.dinh).filter(|(a, b)| a.distance(**b) > 0.1).count();
            println!("khung {f}: proxy dời max {:.1} cm (đỉnh {ip}, w {}) | dựng thô lệch nghỉ {:.1} cm (đỉnh {it}) | hiển thị lệch {:.1} cm (đỉnh {id}), {so} đỉnh > 10 cm | lúc dựng lệch {:.1} cm (đỉnh {i0})",
                dp * 100.0, mp.vai.w[ip], dt * 100.0, dd * 100.0, d0 * 100.0);
            let tp = mp.proxy.bam_dep.tam_than.get(id).copied();
            if let Some(tp) = tp {
                let tri = mp.proxy.tam[tp as usize];
                println!("    đỉnh {id}: tam giác proxy {tp} = {tri:?}, dời {:?} cm, lech_dep {:?}", tri.map(|k| (mp.vai.x[k as usize].distance(x0[k as usize]) * 100.0) as i32), mp.proxy.lech_dep.get(id));
            }
        }
    }
}

#[test]
#[ignore = "tạm"]
fn lech_dung_proxy() {
    use xuong_vai::proxy::ap_proxy;
    let t = than_bat_buoc();
    let than = mac(&t.nv);
    let (bo, cao) = KhoThat::mo().nap("vay_xanh_mu").unwrap();
    let (bo, _) = mac_nghi_co_da(bo, &than, &t.kc, cao);
    let m = bo.manh.iter().find(|m| m.loai == xuong_vai::kieu::LoaiManh::Rong).unwrap();
    let l = |p: &xuong_vai::kieu::Proxy, ten: &str| {
        let d = ap_proxy(p, &p.dinh);
        let x = d.iter().zip(&m.dinh).map(|(a, b)| a.distance(*b)).enumerate().fold((0, 0.0f32), |m, (i, d)| if d > m.1 { (i, d) } else { m });
        let so = d.iter().zip(&m.dinh).filter(|(a, b)| a.distance(**b) > 0.1).count();
        println!("{ten}: proxy {} đỉnh, dựng lại lệch max {:.1} cm (đỉnh {}), {so} đỉnh > 10 cm", p.dinh.len(), x.1 * 100.0, x.0);
    };
    let p = xuong_vai::proxy_han::dung_proxy_han(m, xuong_vai::kieu_rong::TOI_DA_PROXY);
    l(&p, "dung_proxy_han");
    let p = xuong_vai::proxy_gop::gop_canh_ngan(p, &m.dinh);
    l(&p, "gop_canh_ngan");
    let mp = xuong_vai::kieu::Manh { dinh: p.dinh.clone(), tam: p.tam.clone(), ..Default::default() };
    let kc = xuong_va_cham::kc_luoi::KcLuoi::moi(than.dinh, than.tam);
    let (g, _) = xuong_vai::ghim_lui::chon_ghim_lui(&mp, &than, &kc, xuong_vai::kieu_rong::NGUONG_GHIM).unwrap();
    let v = xuong_vai::vo_theo::tach_vo_theo(p, g, &than, &kc);
    l(&v.proxy, "tach_vo_theo");
}

#[test]
#[ignore = "tạm"]
fn lech_lang_nghi() {
    use xuong_vai::kieu::TruongKc;
    let t = than_bat_buoc();
    let than = mac(&t.nv);
    for ten in ["vay_xanh_mu", "bo_cong_so"] {
        let (bo, cao) = KhoThat::mo().nap(ten).unwrap();
        let (bo, _) = mac_nghi_co_da(bo, &than, &t.kc, cao);
        let br = BoRong::moi(&bo, &than);
        let cu = xuong_vai::rong_khung::RongSong::moi(&bo.manh[br.manh[0].0], &than);
        let mc = &cu.bo().mp;
        let dc = mc.vai.x.iter().zip(&mc.proxy.dinh).map(|(a, b)| a.distance(*b)).fold(0.0f32, f32::max);
        println!("[{ten}] ĐƯỜNG CŨ lắng nghỉ: dời max {:.1} cm, {} đỉnh > 10 cm, ghim {} → {}", dc * 100.0, mc.vai.x.iter().zip(&mc.proxy.dinh).filter(|(a, b)| a.distance(**b) > 0.1).count(), mc.ghim.dinh.len(), cu.bo().ghim.len());
        let mp = &br.manh[0].1.bo().mp;
        println!("[{ten}] NHANH ghim còn {}", mp.ghim.dinh.len());
        let d: Vec<f32> = mp.vai.x.iter().zip(&mp.proxy.dinh).map(|(a, b)| a.distance(*b)).collect();
        let mut tt: Vec<usize> = (0..d.len()).collect();
        tt.sort_by(|&a, &b| d[b].total_cmp(&d[a]));
        println!("[{ten}] lắng nghỉ: proxy dời so với dựng max {:.1} cm, {} đỉnh > 10 cm, {} > 3 cm / {}", d[tt[0]] * 100.0, d.iter().filter(|&&x| x > 0.1).count(), d.iter().filter(|&&x| x > 0.03).count(), d.len());
        let (nhan, so) = xuong_vai::cung_xuong::manh_roi(&mp.proxy.dinh, &mp.proxy.tam);
        let c = nhan[tt[0]];
        let n_vo = nhan.iter().filter(|&&x| x == c).count();
        let g_vo: Vec<u32> = mp.ghim.dinh.iter().copied().filter(|&g| nhan[g as usize] == c).collect();
        let roi = d.iter().enumerate().filter(|(i, &x)| x > 0.1 && nhan[*i] == c).count();
        println!("[{ten}] vỏ của đỉnh tụt nhất: {n_vo} đỉnh / {so} vỏ, {} ghim, {roi} đỉnh tụt > 10 cm thuộc vỏ này, ghim cao {:?}", g_vo.len(),
            g_vo.iter().take(8).map(|&g| (mp.proxy.dinh[g as usize].y * 100.0) as i32).collect::<Vec<_>>());
        for &i in tt.iter().take(4) {
            let p = mp.proxy.dinh[i];
            let v = (0..t.nv.dinh.len()).min_by(|&a, &b| t.nv.dinh[a].distance_squared(p).total_cmp(&t.nv.dinh[b].distance_squared(p))).unwrap();
            let (xs, ws) = t.nv.da.as_ref().unwrap().hang(v);
            let x = xs.iter().zip(ws).max_by(|a, b| a.1.total_cmp(b.1)).map_or(0, |x| *x.0);
            println!("    đỉnh {i}: dời {:.1} cm (dy {:.1} cm), cách thân lúc dựng {:.1} cm, kc vật {:.1} cm, ở {p:?}, xương thân {}", d[i] * 100.0, (mp.vai.x[i].y - p.y) * 100.0, t.kc.kc(p).0 * 100.0, br.vat.kc(p).0 * 100.0, t.nv.khung.xuong[x as usize].ten);
        }
    }
}
