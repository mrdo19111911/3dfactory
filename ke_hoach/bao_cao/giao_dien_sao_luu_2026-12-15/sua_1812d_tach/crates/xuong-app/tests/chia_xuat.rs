//! X12 (đợt 1812d): `chia_nhan_vat` — chia nhỏ phần da + vải của nhân vật cho tệp xuất.
//! Tiêu chí: `ks_xuat.txt` 8.4 "X2 chia_nho (i)–(v)" + mục X12 của `GIAO_DIEN_XUAT.md`; xuất GLB / VRM đọc lại được.
use std::collections::BTreeMap;
use std::time::{Duration, Instant};
use xuong_app::ghep::chia_xuat::chia_nhan_vat;
use xuong_app::kieu::{Lenh, LenhXem};
use xuong_app::kieu_ghep::NguonGhep;
use xuong_app::ung_dung::UngDungXuong;
use xuong_bang::kieu::CHIA_NHO_GOC;
use xuong_chia::ThamSo;
use xuong_kieu::kieu::{Da, Hinh, LoaiBe, NhanVat, NhomLuoi, Vec2, Vec3};
use xuong_ve::kieu::UngDung;

/// Ống trục y (tâm `tam`, bán kính r, đáy y0, `vong` + 1 đỉnh mỗi vòng do đường may UV): (đỉnh, uv, pháp tuyến, tam giác).
fn ong(tam: Vec3, r: f32, y0: f32, vong: u32, doc: u32, dau: u32) -> (Vec<Vec3>, Vec<Vec2>, Vec<Vec3>, Vec<[u32; 3]>) {
    let (mut d, mut uv, mut p, mut t) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for j in 0..doc {
        for i in 0..=vong {
            let a = std::f32::consts::TAU * i as f32 / vong as f32;
            d.push(tam + Vec3::new(r * a.cos(), y0 + 0.04 * j as f32, r * a.sin()));
            uv.push(Vec2::new(i as f32 / vong as f32, j as f32 / doc as f32));
            p.push(Vec3::new(a.cos(), 0.0, a.sin()));
        }
    }
    let c = vong + 1;
    for j in 0..doc - 1 {
        for i in 0..vong {
            let (a, b, e, f) = (j * c + i, j * c + i + 1, (j + 1) * c + i, (j + 1) * c + i + 1);
            t.extend([[a, e, b], [b, e, f]].map(|m| m.map(|x| x + dau)));
        }
    }
    (d, uv, p, t)
}

/// Nhân vật thử: thân ống (Da | Mat | Da), hai ống vải (Vai), một ống tóc (Toc); da 2 xương/đỉnh, 4 nút gạt.
fn nhan_vat_thu() -> NhanVat {
    let khung = xuong_vrm::gia::khung_gia_a();
    let mut nv = NhanVat { ten: "thu_chia".into(), khung, ..NhanVat::default() };
    let (mut uv, mut phap, mut da) = (Vec::new(), Vec::new(), Da { con_tro: vec![0], ..Da::default() });
    let phan = [(Vec3::ZERO, 0.1, 0.0, 10), (Vec3::ZERO, 0.12, 0.1, 4), (Vec3::new(0.3, 0.0, 0.0), 0.06, 0.0, 6), (Vec3::new(0.0, 0.4, 0.0), 0.08, 0.0, 3)];
    let mut khoang = Vec::new();
    for (k, &(tam, r, y0, doc)) in phan.iter().enumerate() {
        let (d, u, p, t) = ong(tam, r, y0, 14, doc, nv.dinh.len() as u32);
        for (i, _) in d.iter().enumerate() {
            if k == 3 && i % 5 == 0 {
                da.con_tro.push(da.xuong.len() as u32); // tóc: vài đỉnh đứng yên
                continue;
            }
            let w = 0.5 + 0.4 * (i as f32 / d.len() as f32);
            da.xuong.extend([(i % 3) as u32, 3 + (k as u32)]);
            da.trong_so.extend([w, 1.0 - w]);
            let n = da.xuong.len();
            if da.trong_so[n - 1] > da.trong_so[n - 2] {
                da.xuong.swap(n - 1, n - 2);
                da.trong_so.swap(n - 1, n - 2);
            }
            da.con_tro.push(n as u32);
        }
        khoang.push((nv.tam.len() as u32, nv.tam.len() as u32 + t.len() as u32));
        nv.dinh.extend(d);
        uv.extend(u);
        phap.extend(p);
        nv.tam.extend(t);
    }
    let than = khoang[0];
    let giua = than.0 + 14 * 2 * 4; // vòng 4..6 của thân là "mắt"
    let nhom = |tam: std::ops::Range<u32>, vat_lieu, loai| NhomLuoi { tam, vat_lieu, loai };
    nv.nhom = vec![
        nhom(than.0..giua, 0, LoaiBe::Da),
        nhom(giua..giua + 14 * 2 * 2, 1, LoaiBe::Mat),
        nhom(giua + 14 * 2 * 2..than.1, 2, LoaiBe::Da),
        nhom(khoang[1].0..khoang[1].1, 3, LoaiBe::Vai),
        nhom(khoang[2].0..khoang[2].1, 4, LoaiBe::Vai),
        nhom(khoang[3].0..khoang[3].1, 5, LoaiBe::Toc),
    ];
    let phong = |chon: &dyn Fn(usize) -> bool| -> (Vec<u32>, Vec<Vec3>) {
        let cs: Vec<u32> = (0..nv.dinh.len()).filter(|&i| chon(i)).map(|i| i as u32).collect();
        let d = cs.iter().map(|&i| phap[i as usize] * 0.01).collect();
        (cs, d)
    };
    let (n_than, n_vai) = (15 * 10, 15 * 10 + 15 * 4);
    let (a, b) = phong(&|i| i < n_than && i % 3 == 0);
    let (c, d) = phong(&|i| (n_than..n_vai).contains(&i));
    nv.hinh = vec![
        Hinh { ten: "eyeBlinkLeft".into(), chi_so: a, delta: b },
        Hinh { ten: "rong".into(), ..Hinh::default() },
        Hinh { ten: "vai_phong".into(), chi_so: c, delta: d },
        Hinh { ten: "khong".into(), chi_so: vec![1, 2], delta: vec![Vec3::ZERO; 2] },
    ];
    (nv.uv, nv.phap, nv.da) = (Some(uv), Some(phap), Some(da));
    nv.ghi_chu = BTreeMap::from([("nguon".to_string(), "thu".to_string())]);
    nv.kiem().expect("nhân vật thử hợp lệ");
    nv
}

fn ts() -> ThamSo {
    ThamSo { goc_do: CHIA_NHO_GOC.0, so_luot: 2, ..ThamSo::default() }
}

/// Tổng độ dài cạnh biên (cạnh chỉ một tam giác dùng, sau khi hàn đỉnh theo vị trí 1e-5 m) của các tam giác `tam`.
fn do_dai_bien(dinh: &[Vec3], tam: &[[u32; 3]]) -> f64 {
    let q = |i: u32| dinh[i as usize].to_array().map(|x| (x * 1e5).round() as i64);
    let mut dem: BTreeMap<([i64; 3], [i64; 3]), (u32, f64)> = BTreeMap::new();
    for t in tam {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            let (qa, qb) = (q(a), q(b));
            let e = dem.entry(if qa < qb { (qa, qb) } else { (qb, qa) }).or_insert((0, 0.0));
            e.0 += 1;
            e.1 = dinh[a as usize].distance(dinh[b as usize]) as f64;
        }
    }
    dem.values().filter(|e| e.0 == 1).map(|e| e.1).sum()
}

fn tam_nhom(nv: &NhanVat, loai: LoaiBe) -> Vec<[u32; 3]> {
    nv.nhom.iter().filter(|g| g.loai == loai).flat_map(|g| nv.tam[g.tam.start as usize..g.tam.end as usize].iter().copied()).collect()
}

#[test]
fn i_khong_chia_tra_nguyen() {
    let nv = nhan_vat_thu();
    for t in [ThamSo { so_luot: 0, ..ts() }, ThamSo { goc_do: 179.0, ..ts() }] {
        let (ra, tk) = chia_nhan_vat(&nv, &t).unwrap();
        assert!(ra == nv, "không chia → == đầu vào");
        assert_eq!(tk.dinh, (nv.dinh.len(), nv.dinh.len()));
    }
}

#[test]
fn ii_iii_iv_bat_chia() {
    let nv = nhan_vat_thu();
    let (ra, tk) = chia_nhan_vat(&nv, &ts()).unwrap();
    ra.kiem().unwrap();
    let n = nv.dinh.len();
    assert!(ra.dinh.len() > n && ra.tam.len() > nv.tam.len(), "{tk:?}");
    assert_eq!(tk.dinh, (n, ra.dinh.len()));
    assert_eq!(tk.tam, (nv.tam.len(), ra.tam.len()));
    // đỉnh cũ bit nguyên
    assert_eq!(&ra.dinh[..n], &nv.dinh[..]);
    assert_eq!(&ra.phap.as_ref().unwrap()[..n], &nv.phap.as_ref().unwrap()[..]);
    assert_eq!(&ra.uv.as_ref().unwrap()[..n], &nv.uv.as_ref().unwrap()[..]);
    let (da0, da1) = (nv.da.as_ref().unwrap(), ra.da.as_ref().unwrap());
    assert!((0..n).all(|i| da0.hang(i) == da1.hang(i)));
    assert!(da1.nhieu_nhat() <= da0.nhieu_nhat(), "K không tăng");
    // nhóm: thứ tự, loại, vật liệu giữ; phủ đủ; nhóm không chia nguyên văn
    assert_eq!(ra.nhom.len(), nv.nhom.len());
    assert_eq!(ra.nhom.iter().map(|g| g.tam.len()).sum::<usize>(), ra.tam.len());
    for (a, b) in nv.nhom.iter().zip(&ra.nhom) {
        assert_eq!((a.loai, a.vat_lieu), (b.loai, b.vat_lieu));
    }
    for l in [LoaiBe::Mat, LoaiBe::Toc] {
        assert_eq!(tam_nhom(&ra, l), tam_nhom(&nv, l), "{l:?} nguyên văn");
    }
    for l in [LoaiBe::Da, LoaiBe::Vai] {
        assert!(tam_nhom(&ra, l).len() > tam_nhom(&nv, l).len(), "{l:?} được chia");
    }
    // nút gạt: tên, thứ tự giữ; rỗng vẫn rỗng; phần cũ chép nguyên; đỉnh mới có delta
    assert_eq!(ra.hinh.iter().map(|h| &h.ten).collect::<Vec<_>>(), nv.hinh.iter().map(|h| &h.ten).collect::<Vec<_>>());
    assert_eq!(ra.hinh[1], nv.hinh[1]);
    assert_eq!(ra.hinh[3], nv.hinh[3]);
    for i in [0, 2] {
        assert_eq!(&ra.hinh[i].chi_so[..nv.hinh[i].chi_so.len()], &nv.hinh[i].chi_so[..]);
        assert!(ra.hinh[i].chi_so.len() > nv.hinh[i].chi_so.len(), "nút gạt {i} có đỉnh mới");
    }
    // (iii) kín mép: độ dài biên (đã hàn) của da và vải không đổi (không hở khe)
    for l in [LoaiBe::Da, LoaiBe::Vai] {
        let (a, b) = (do_dai_bien(&nv.dinh, &tam_nhom(&nv, l)), do_dai_bien(&ra.dinh, &tam_nhom(&ra, l)));
        assert!((a - b).abs() <= 1e-4 * a.max(1.0), "{l:?}: biên {a} → {b}");
    }
    // (iv) tất định
    assert!(chia_nhan_vat(&nv, &ts()).unwrap().0 == ra);
    println!("[X12] thử: đỉnh {:?}, tam {:?}", tk.dinh, tk.tam);
}

#[test]
fn xuat_glb_vrm_doc_lai() {
    let nv = nhan_vat_thu();
    let (ra, tk) = chia_nhan_vat(&nv, &ts()).unwrap();
    let mut bam = Vec::new();
    for dang in ["glb", "vrm"] {
        let kq = xuong_app::ghep::xuat::xuat_byte_voi(dang, &ra, &[], None, 0).unwrap_or_else(|e| panic!("{dang}: {e}"));
        let doc = xuong_glb::kieu::doc(&kq.byte).unwrap_or_else(|e| panic!("đọc lại {dang}: {e}"));
        assert_eq!(doc.nhan_vat.tam.len(), tk.tam.1, "{dang}: số tam giác");
        // nhiều primitive chung accessor → bộ đọc có thể nhân bản đỉnh: chỉ đòi ≥
        assert!(doc.nhan_vat.dinh.len() >= tk.dinh.1, "{dang}: {} < {}", doc.nhan_vat.dinh.len(), tk.dinh.1);
        let ten: Vec<_> = doc.nhan_vat.hinh.iter().map(|h| h.ten.clone()).collect();
        assert!(nv.hinh.iter().all(|h| ten.contains(&h.ten)) || dang == "vrm", "{dang}: tên nút gạt {ten:?}");
        let b2 = xuong_app::ghep::xuat::xuat_byte_voi(dang, &chia_nhan_vat(&nv, &ts()).unwrap().0, &[], None, 0).unwrap();
        assert!(b2.byte == kq.byte, "{dang}: tất định từng byte");
        bam.push(kq.byte.len());
    }
    println!("[X12] glb {} B, vrm {} B", bam[0], bam[1]);
}

/// Bật Chia nhỏ ở đường hiển thị (ngưỡng nhỏ nhất, 2 lượt) rồi trả `so_tam` mà dải Góc nhìn báo.
fn bat_hien_thi(u: &mut UngDungXuong) -> (usize, usize) {
    let mut bv = xuong_ve::gia::BoVeGia::default();
    let ctx = xuong_bang::chay_thu::ctx_moi();
    let mut gio = 0.0;
    let mut chay = |u: &mut UngDungXuong| {
        for _ in 0..2 {
            gio += 1.0 / 60.0;
            let vao = xuong_bang::chay_thu::dau_vao(1280.0, 800.0, Vec::new(), gio);
            ctx.run_pass(vao, |c| u.giao_dien(c)).drop_without_applying_deltas();
            let _ = u.khung(1.0 / 60.0, &mut bv);
        }
    };
    chay(u);
    for x in [LenhXem::ChiaNhoGoc(CHIA_NHO_GOC.0), LenhXem::ChiaNho(true)] {
        u.xu_ly(&[Lenh::Xem(x)]);
        chay(u);
    }
    u.xem.goc_nhin.chia_nho.as_ref().expect("Chia nhỏ đang bật").so_tam
}

/// (v) / X12: số tam giác sau chia của đường xuất == `so_tam` mà đường hiển thị (`ChiaCanh`) báo, cùng nhân vật, cùng ThamSo.
#[test]
fn v_khop_duong_hien_thi() {
    let mut u = UngDungXuong::moi_ghep(NguonGhep::gia(), None);
    assert!(u.cho_tinh_xong(Duration::from_secs(30)));
    let hien = bat_hien_thi(&mut u);
    let nv = u.nhan_vat_hien_tai().expect("có nhân vật").clone();
    let (_, tk) = chia_nhan_vat(&nv, &u.canh.chia.ts).unwrap();
    assert!(hien.1 > hien.0, "hiển thị có chia: {hien:?}");
    println!("[X12] hiển thị {hien:?}, xuất {:?} (đỉnh {:?})", tk.tam, tk.dinh);
    assert_eq!(tk.tam, hien, "đường xuất chia giống đường hiển thị");
}

/// Nhân vật thật (Antonia): thời gian và số liệu. Chạy: `-- --ignored --nocapture`.
#[test]
#[ignore = "cần Antonia thật"]
fn antonia_thoi_gian() {
    let goc = xuong_app::ghep::goc_du_an();
    let n = xuong_app::ghep::nguon_tu_tep(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let mut u = UngDungXuong::moi_ghep(n, None);
    assert!(u.cho_tinh_xong(Duration::from_secs(900)));
    let tm = std::env::temp_dir().join(format!("x12_antonia_{}", std::process::id()));
    u.thu_muc_xuat = Some(tm.clone());
    let p = u.xuat_dang(xuong_bang::kieu::DangXuat::Glb).expect("xuất GLB");
    // thân (tầng Xuong/Dong, một nhóm da) → chia + ghi GLB; tệp GLB đọc lại (50k đỉnh, mất vật liệu) → chỉ chia
    let than = u.nhan_vat_hien_tai().expect("có nhân vật").clone();
    let tep = xuong_glb::kieu::doc_tep(&p).expect("đọc GLB").nhan_vat;
    for (ten, nv, ghi) in [("thân", &than, true), ("tệp đọc lại", &tep, false)] {
        for t in [ts(), ThamSo { goc_do: 15.0, so_luot: 2, ..ThamSo::default() }] {
            let t0 = Instant::now();
            let (ra, tk) = chia_nhan_vat(nv, &t).unwrap();
            let ms = t0.elapsed().as_secs_f64() * 1e3;
            let moi: usize = ra.hinh.iter().zip(&nv.hinh).map(|(a, b)| a.chi_so.len() - b.chi_so.len()).sum();
            println!("[X12] Antonia {ten} {}°/{}: đỉnh {:?}, tam {:?}, {} nút gạt (+{moi} phần tử), {ms:.0} ms", t.goc_do, t.so_luot, tk.dinh, tk.tam, nv.hinh.len());
            if ghi {
                let t1 = Instant::now();
                let kq = xuong_app::ghep::xuat::xuat_byte_voi("glb", &ra, &[], None, 0).unwrap();
                println!("[X12]   ghi GLB {} B trong {:.0} ms", kq.byte.len(), t1.elapsed().as_secs_f64() * 1e3);
            }
        }
    }
    let _ = std::fs::remove_dir_all(tm);
    // so với đường hiển thị: nhân vật xuất = thân đã chia bộ phận (`xuat_mat::chia`, nhóm Da = lưới da GanDa 0)
    let hien = bat_hien_thi(&mut u);
    let pm = u.kho.get(&xuong_app::kieu::TangId::GanDa).and_then(|k| k.du_lieu.phan_mat.clone()).expect("có chia bộ phận");
    let xuat = xuong_app::ghep::xuat_mat::chia(&than, &pm, &u.du_an.ngoai_hinh).expect("chia bộ phận");
    let (ra, tk) = chia_nhan_vat(&xuat, &u.canh.chia.ts).unwrap();
    let da = (tam_nhom(&xuat, LoaiBe::Da).len(), tam_nhom(&ra, LoaiBe::Da).len());
    // vải đang mặc (đồ lót mặc định): đường hiển thị chia mỗi lưới Vai riêng → trừ ra bằng lap_bang y như `chia_nho_canh::lap`
    let vai: usize = u.kho.get(&xuong_app::kieu::TangId::Vai).map_or(0, |k| k.luoi.iter().map(|l| xuong_chia::lap_bang(&l.vi_tri, &l.tam, &u.canh.chia.ts).tam.len()).sum());
    println!("[X12] Antonia: phần da của hiển thị sau chia = {} (đã trừ vải {vai})", hien.1 - vai);
    println!("[X12] Antonia hiển thị {hien:?}, xuất: nhóm da {da:?}, cả nhân vật {:?}", tk.tam);
    assert_eq!(da.1, hien.1 - vai, "da: đường xuất chia giống đường hiển thị");
}
