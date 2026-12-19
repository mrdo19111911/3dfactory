//! X12 (đợt 1812d): `chia_nhan_vat` — chia nhỏ phần da + vải của nhân vật cho tệp xuất.
//! Tiêu chí: `ks_xuat.txt` 8.4 "X2 chia_nho (i)–(v)" + mục X12 của `GIAO_DIEN_XUAT.md`; xuất GLB / VRM đọc lại được.
use std::collections::BTreeMap;
use std::time::{Duration, Instant};
use xuong_app::ghep::chia_xuat::chia_nhan_vat;
use xuong_app::kieu::NguongTach;
use xuong_app::kieu_ghep::NguonGhep;
use xuong_app::tach::tham_so_tach;
use xuong_app::ung_dung::UngDungXuong;
use xuong_chia::ThamSo;
use xuong_kieu::kieu::{LoaiBe, NhanVat, Vec3};
use xuong_ve::kieu::UngDung;

#[path = "chia_xuat_chung/mod.rs"]
mod chia_xuat_chung;
use chia_xuat_chung::{nhan_vat_thu, ts};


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
        let goc: Vec<_> = nv.hinh.iter().map(|h| h.ten.clone()).collect();
        let thay: Vec<_> = ten.iter().filter(|t| goc.contains(t)).cloned().collect();
        assert_eq!(thay, goc, "{dang}: tên nút gạt đọc lại phải đủ và ĐÚNG THỨ TỰ (đọc được {ten:?})");
        let b2 = xuong_app::ghep::xuat::xuat_byte_voi(dang, &chia_nhan_vat(&nv, &ts()).unwrap().0, &[], None, 0).unwrap();
        assert!(b2.byte == kq.byte, "{dang}: tất định từng byte");
        bam.push(kq.byte.len());
    }
    println!("[X12] glb {} B, vrm {} B", bam[0], bam[1]);
}

/// Bật Tách ở đường hiển thị (`du_an.tach`, đồng bộ mỗi khung) rồi trả `so_tam` mà dải Góc nhìn báo.
fn bat_hien_thi(u: &mut UngDungXuong, ng: NguongTach) -> (usize, usize) {
    let mut bv = xuong_ve::gia::BoVeGia::default();
    let ctx = xuong_bang::chay_thu::ctx_moi();
    let mut gio = 0.0;
    u.du_an.tach = Some(ng);
    for _ in 0..4 {
        gio += 1.0 / 60.0;
        let vao = xuong_bang::chay_thu::dau_vao(1280.0, 800.0, Vec::new(), gio);
        ctx.run_pass(vao, |c| u.giao_dien(c)).drop_without_applying_deltas();
        let _ = u.khung(1.0 / 60.0, &mut bv);
    }
    assert!(u.canh.chia.bat, "Tách đang bật");
    u.xem.goc_nhin.tach.so_tam
}

/// (v) / X12: số tam giác sau chia của đường xuất == `so_tam` mà đường hiển thị (`ChiaCanh`) báo, cùng nhân vật, cùng ThamSo.
#[test]
fn v_khop_duong_hien_thi() {
    let mut u = UngDungXuong::moi_ghep(NguonGhep::gia(), None);
    assert!(u.cho_tinh_xong(Duration::from_secs(30)));
    let hien = bat_hien_thi(&mut u, NguongTach { canh_mm: 20.0, goc_do: 15.0 });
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
        for t in [ts(), tham_so_tach(NguongTach::default())] {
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
    let hien = bat_hien_thi(&mut u, NguongTach::default());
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
