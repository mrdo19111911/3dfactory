//! Đo áo đung đưa (`#[ignore]`, Antonia thật + Bộ công sở): ms từng pha mỗi khung và độ nhảy quanh lúc clip quay về đầu
//! vòng (thân: đầu viên nang dời xa nhất; áo: đỉnh rộng dời xa nhất, so với áo theo xương), clip `ngoi` và `di_bo`.
use std::collections::BTreeMap;
use std::time::{Duration, Instant};
use xuong_app::kieu::*;
use xuong_app::ung_dung::UngDungXuong;
use xuong_kieu::kieu::{phap_tuyen, HinhVaCham, Vec3};
use xuong_vai::ao_nhanh::{AoNhanh, BoRong};
use xuong_vai::kieu::{BoDo, LoaiManh, ThanMac};
use xuong_vai::lop_duoi::LopDuoi;

fn dau(h: &HinhVaCham) -> [Vec3; 2] {
    match h {
        HinhVaCham::Cau(c) => [c.tam; 2],
        HinhVaCham::VienNang(v) => [v.a, v.b],
    }
}

/// Khoảng cách từ p tới đoạn d (trục viên nang).
fn cach_doan(p: Vec3, d: [Vec3; 2]) -> f32 {
    let v = d[1] - d[0];
    (p - d[0] - v * ((p - d[0]).dot(v) / v.length_squared().max(1e-12)).clamp(0.0, 1.0)).length()
}

fn xa(a: &[Vec3], b: &[Vec3], i: impl Iterator<Item = usize>) -> f32 {
    i.map(|i| a[i].distance(b[i])).fold(0.0, f32::max) * 1e3
}

/// Số đỉnh, ràng buộc và cỡ các nhóm nối nhau của từng mảnh đang mô phỏng.
fn in_manh(bo: &BoDo, br: &BoRong) {
    println!("hình va chạm {}", br.vat.so_hinh());
    for (i, r) in &br.manh {
        let m = &r.bo().mp;
        println!("mảnh {i} '{}' {} đỉnh {} tam; proxy {} đỉnh, {} kéo, {} uốn, {} ghim; thân cần {}", bo.manh[*i].ten, bo.manh[*i].dinh.len(), bo.manh[*i].tam.len(),
            m.vai.x.len(), m.keo.len(), m.uon.len(), m.ghim.dinh.len(), r.so_dinh_than_can());
        // Nhóm đỉnh tự do nối nhau qua cạnh kéo (đỉnh ghim không truyền gì): số cạnh mỗi nhóm.
        let g: std::collections::BTreeSet<u32> = m.ghim.dinh.iter().copied().collect();
        let mut cha: Vec<usize> = (0..m.vai.x.len()).collect();
        fn goc(c: &mut [usize], mut x: usize) -> usize { while c[x] != x { c[x] = c[c[x]]; x = c[x]; } x }
        for k in m.keo.iter().filter(|k| !g.contains(&k.a) && !g.contains(&k.b)) {
            let (a, b) = (goc(&mut cha, k.a as usize), goc(&mut cha, k.b as usize));
            cha[a.max(b)] = a.min(b);
        }
        let mut nhom = BTreeMap::new();
        for k in m.keo.iter() {
            let v = if g.contains(&k.a) { k.b } else { k.a };
            if !g.contains(&v) { *nhom.entry(goc(&mut cha, v as usize)).or_insert(0) += 1; }
        }
        println!("  cạnh mỗi nhóm đỉnh tự do: {:?}", nhom.values().collect::<Vec<_>>());
        let mut l: Vec<f32> = m.keo.iter().map(|k| k.l0 * 1e3).collect();
        l.sort_by(f32::total_cmp);
        println!("  cạnh kéo mm: {:?}; thành phần liên thông {}", [0, 1, 2, 5, 8, 9].map(|q| l[(l.len() - 1) * q / 9]), xuong_vai::manh_nho::thanh_phan_tam(m.vai.x.len(), &m.proxy.tam).1);
    }
}

#[test]
#[ignore = "cần Antonia + đồ thật"]
fn do_tung_pha_va_luc_lap() {
    let goc = xuong_app::ghep::goc_du_an();
    let n = xuong_app::ghep::nguon_tu_tep(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let mut u = UngDungXuong::moi_ghep(n, None);
    u.xu_ly(&[Lenh::MacDo { id: "bo_cong_so".into(), mac: true }]);
    assert!(u.cho_tinh_xong(Duration::from_secs(900)), "{:?}", u.nhat_ky.xem());
    let (bo, than, nv) = u.kho[&TangId::Vai].du_lieu.ao_bo.clone().unwrap();
    let (stt, bo) = bo.iter().enumerate().find_map(|(i, b)| Some((i, b.clone()?))).unwrap();
    let tm = ThanMac { dinh: &than, tam: &nv.tam, khung: &nv.khung, da: nv.da.as_ref().unwrap(), moc: &[] };
    let (mut a, br) = (AoNhanh::moi(&bo, &tm), BoRong::moi(&bo, &tm));
    let duoi = LopDuoi::moi(&bo, br.manh.iter().map(|(i, r)| (*i, &r.xa_ghim[..])));
    in_manh(&bo, &br);
    a.bat_mo_phong(br);
    let (mut rong, mut d) = (Vec::new(), 0);
    for m in &bo.manh {
        if m.loai == LoaiManh::Rong {
            rong.extend(d..d + m.dinh.len());
        }
        d += m.dinh.len();
    }
    let so = |t: &str, m: f32| std::env::var(t).ok().and_then(|s| s.parse().ok()).unwrap_or(m);
    // `DO_FPS` khung/s; `DO_DT` = giờ báo cho vải mỗi khung (s, mặc định đúng 1/fps như app; bản 1712 luôn 1/60).
    let fps = so("DO_FPS", 60.0);
    // `DO_GIAT` = giây clip: khung chạy tới đó bị khựng 0,25 s (app bận việc khác), đo 0,2 s sau khung ấy.
    let giat = so("DO_GIAT", -1.0);
    let cac_clip = std::env::var("DO_CLIP").unwrap_or("ngoi,di_bo".into());
    for clip in cac_clip.split(',') {
        let khung = (if clip == "ngoi" { 10.0 } else { 7.0 } * fps) as usize;
        let mut so_dat_lai = 0;
        u.xu_ly(&[Lenh::ChonClip { cu: u.du_an.clip.clone(), moi: Some(clip.into()) }, Lenh::Phat(true)]);
        let ten = ["vật", "skin thân ghim", "chuẩn bị ghim", "gói kéo", "bộ giải", "giới hạn giãn", "dựng+thoát", "khối cứng", "trượt", "dự phòng", "ghép", "pháp tuyến", "tổng"];
        let mut pha: Vec<Vec<f32>> = vec![Vec::new(); ten.len()];
        let (mut vong, mut dp, mut cu, mut ds) = (0u32, 0u32, None::<(Vec<[Vec3; 2]>, Vec<Vec3>, Vec<Vec3>, f32)>, Vec::new());
        for f in 0..khung {
            let khung_giat = (u.du_an.giay..u.du_an.giay + 1.0 / fps).contains(&giat);
            let dai = if khung_giat { 0.25 } else { 1.0 / fps };
            let dt = so("DO_DT", dai);
            u.buoc_phat(dai);
            assert!(u.cho_tinh_xong(Duration::from_secs(300)), "{:?}", u.nhat_ky.xem());
            let mut moi = BTreeMap::from([(TangId::Dong, u.kho[&TangId::Dong].clone())]);
            u.tao_dang_toc_vai(&mut moi);
            let mt = moi[&TangId::Dong].du_lieu.ma_tran_da.clone().unwrap();
            let mut l = moi[&TangId::Vai].luoi[stt].clone();
            let lbs = l.vi_tri.clone();
            // Cùng luật với `buoc_ao_song`.
            if f == 0 || a.mo_phong.as_ref().unwrap().vat.doi_xa(&mt) > 10.0 * dai {
                a.dat_lai(&mt);
                so_dat_lai += 1;
            }
            let t = Instant::now();
            let ra = a.buoc(&mt, dt);
            let t1 = Instant::now();
            for (i, d) in ra {
                duoi.ghep(i, d, &mut l.vi_tri, &l.phap);
            }
            let t2 = Instant::now();
            phap_tuyen(&l.vi_tri, &l.tam, &mut l.phap);
            let tong = t.elapsed().as_secs_f32() * 1e3;
            let br = a.mo_phong.as_ref().unwrap();
            let mut p = [0.0f32; 13];
            for (_, r) in &br.manh {
                assert!(r.loi.is_none(), "{:?}", r.loi);
                let q = r.pha().0;
                (1..5).for_each(|k| p[k + 1] += q[k]);
                p[1] += q[0] - q[1..5].iter().sum::<f32>();
                (0..4).for_each(|k| p[6 + k] += r.pha_day[k]);
                let s = r.so_truot().unwrap();
                (vong, dp) = (vong + s.vong, dp + s.chon_gioi_han as u32);
            }
            (p[10], p[11], p[12]) = ((t2 - t1).as_secs_f32() * 1e3, t2.elapsed().as_secs_f32() * 1e3, tong);
            p[11] = tong - (t2 - t).as_secs_f32() * 1e3;
            p[0] = (t1 - t).as_secs_f32() * 1e3 - p[1..10].iter().sum::<f32>();
            pha.iter_mut().zip(p).for_each(|(v, x)| v.push(x));
            let h: Vec<[Vec3; 2]> = br.vat.hinh().iter().map(dau).collect();
            if let Some((h0, l0, x0, g0)) = &cu {
                let th = h.iter().zip(h0).map(|(a, b)| a[0].distance(b[0]).max(a[1].distance(b[1]))).fold(0.0, f32::max) * 1e3;
                let lech = xa(&l.vi_tri, &lbs, rong.iter().copied());
                let xa_than = |v: &[Vec3]| rong.iter().map(|&i| h.iter().map(|d| cach_doan(v[i], *d)).fold(f32::MAX, f32::min)).fold(0.0, f32::max) * 1e3;
                let (xl, xs) = (xa(&lbs, l0, rong.iter().copied()), xa(&l.vi_tri, x0, rong.iter().copied()));
                ds.push([f as f32, (khung_giat || giat < 0.0 && u.du_an.giay < *g0) as u32 as f32, th, xl, xs, lech, xa_than(&lbs), xa_than(&l.vi_tri)]);
            }
            cu = Some((h, lbs, l.vi_tri, u.du_an.giay));
        }
        let tb = |v: &[f32]| v.iter().sum::<f32>() / v.len() as f32;
        println!("[{clip}] ms trung bình mỗi khung: {}", ten.iter().zip(&pha).map(|(t, v)| format!("{t} {:.2}", tb(v))).collect::<Vec<_>>().join(" | "));
        println!("[{clip}] giới hạn giãn cộng dồn (ms, lượt, chiếu): {:?}", a.mo_phong.as_ref().unwrap().manh.iter().map(|m| m.1.do_gioi_han()).collect::<Vec<_>>());
        println!("[{clip}] vòng trượt tb {:.1}, dùng bản dự phòng {dp}/{khung}; đặt lại {so_dat_lai} lần (kể cả khung đầu)", vong as f32 / khung as f32);
        let gan = |d: &[f32; 8]| ds.iter().any(|e| e[1] > 0.0 && d[0] >= e[0] && d[0] < e[0] + 0.2 * fps);
        let max = |k: usize, lap: bool| ds.iter().filter(|d| gan(d) == lap).map(|d| d[k]).fold(0.0, f32::max);
        for (t, l) in [("ngoài lúc lặp", false), ("0,2 s từ lúc lặp", true)] {
            println!("[{clip}] {t}: dời mỗi khung lớn nhất (mm): thân {:.1}, áo theo xương {:.1}, áo đung đưa {:.1}; lệch so theo xương {:.1}; áo xa thân nhất: theo xương {:.0}, đung đưa {:.0}",
                max(2, l), max(3, l), max(4, l), max(5, l), max(6, l), max(7, l));
        }
        if std::env::var("DO_KHUNG").is_ok() {
            ds.iter().filter(|d| d[0] > 3.0 * fps).for_each(|d| println!("[{clip}] giờ {:.2}{}: thân {:.1} xương {:.1} áo {:.1} lệch {:.1}; xa thân xương {:.0} áo {:.0}", d[0] / fps, if d[1] > 0.0 { " LẶP" } else { "" }, d[2], d[3], d[4], d[5], d[6], d[7]));
        }
    }
}

/// Mọi clip của app: đầu viên nang dời xa nhất mỗi khung (mm ở 60 khung/s) trong vòng và đúng khung quay về đầu.
#[test]
#[ignore = "cần Antonia + đồ thật"]
fn muc_nhay_cua_than() {
    let goc = xuong_app::ghep::goc_du_an();
    let n = xuong_app::ghep::nguon_tu_tep(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let mut u = UngDungXuong::moi_ghep(n, None);
    u.xu_ly(&[Lenh::MacDo { id: "bo_cong_so".into(), mac: true }]);
    assert!(u.cho_tinh_xong(Duration::from_secs(900)), "{:?}", u.nhat_ky.xem());
    let (bo, than, nv) = u.kho[&TangId::Vai].du_lieu.ao_bo.clone().unwrap();
    let bo = bo.iter().flatten().next().unwrap().clone();
    let tm = ThanMac { dinh: &than, tam: &nv.tam, khung: &nv.khung, da: nv.da.as_ref().unwrap(), moc: &[] };
    let vung: Vec<Vec3> = bo.manh.iter().filter(|m| m.loai == LoaiManh::Rong).flat_map(|m| m.dinh.iter().copied()).collect();
    let mut vat = xuong_vai::vat_nang::VatNang::moi(&tm, &vung);
    let clip: Vec<(String, f32)> = u.xem.chuyen_dong.clip.iter().map(|c| (c.ten.clone(), c.dai)).collect();
    for (ten, dai) in clip {
        u.xu_ly(&[Lenh::ChonClip { cu: u.du_an.clip.clone(), moi: Some(ten.clone()) }, Lenh::Phat(true)]);
        for fps in [60.0f32, 20.0] {
            let (mut cu, mut trong, mut lap, mut g0) = (None::<Vec<[Vec3; 2]>>, 0.0f32, 0.0f32, 0.0f32);
            for _ in 0..((dai * 2.2 * fps) as usize).min(3000) {
                u.buoc_phat(1.0 / fps);
                assert!(u.cho_tinh_xong(Duration::from_secs(300)));
                vat.cap_nhat(u.kho[&TangId::Dong].du_lieu.ma_tran_da.as_ref().unwrap());
                let h: Vec<[Vec3; 2]> = vat.hinh().iter().map(dau).collect();
                if let Some(h0) = &cu {
                    let d = h.iter().zip(h0).map(|(a, b)| a[0].distance(b[0]).max(a[1].distance(b[1]))).fold(0.0, f32::max) * 1e3;
                    if u.du_an.giay < g0 { lap = lap.max(d) } else { trong = trong.max(d) }
                }
                (cu, g0) = (Some(h), u.du_an.giay);
            }
            println!("{ten} ({dai:.2} s) @{fps}: trong vòng {trong:.1} mm, lúc lặp {lap:.1} mm");
        }
    }
}
