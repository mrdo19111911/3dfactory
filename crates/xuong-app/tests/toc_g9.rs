//! G-9 phía app (`ke_hoach/bao_cao/dot_1812d/GIAO_DIEN_TOC_TEP.md` G-9): đọc mốc mắt `.moc.toml`, `dat_dinh_mat` mặc
//! định không làm gì; `#[ignore]` dữ liệu thật: Antonia mặc định + kiểu danh mục ⇒ Δy 15,3 ± 1 mm, đổi kiểu không dựng
//! lại bảng, 2 kiểu cũ trùng từng bit `can_vao_than` như trước.
use std::sync::Arc;
use std::time::Instant;
use xuong_app::ghep::toc_xuyen_tam::{doc_moc, duong_moc, y_mat};
use xuong_app::kieu::LuoiVe;
use xuong_app::kieu_ghep::KhoToc;
use xuong_kieu::kieu::{TuyChonDung, Vec3};

fn tam(ten: &str) -> std::path::PathBuf {
    let p = std::env::temp_dir().join(format!("xuong_toc_g9_{ten}_{}", std::process::id()));
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn bit(v: &[Vec3]) -> Vec<[u32; 3]> {
    v.iter().map(|p| p.to_array().map(f32::to_bits)).collect()
}

#[test]
fn doc_moc_dung_thieu_hong() {
    let d = tam("moc");
    let glb = d.join("dau_mau_makehuman.glb");
    let p = duong_moc(&glb);
    assert_eq!(p, d.join("dau_mau_makehuman.moc.toml"));
    assert!(doc_moc(&p).is_err(), "thiếu tệp ⇒ lỗi");
    std::fs::write(&p, "# chú thích\nmat = [0.000000, 7.284139, 1.245356]\nkhac = 1\n").unwrap();
    assert_eq!(doc_moc(&p).unwrap(), Vec3::new(0.0, 7.284139, 1.245356));
    for hong in ["mat = [1.0, 2.0]\n", "mat = \"x\"\n", "mat = [1.0, 2.0,\n", "khong_co_mat = 1\n", "mat = [nan, 0.0, 0.0]\n"] {
        std::fs::write(&p, hong).unwrap();
        let e = doc_moc(&p).expect_err(hong);
        assert!(e.contains("moc.toml") && !e.contains('\n'), "{hong}: {e}");
    }
    std::fs::remove_dir_all(&d).ok();
}

#[test]
fn y_mat_rong_va_ngoai_pham_vi() {
    let nv = xuong_vrm::gia::nhan_vat_a();
    assert_eq!(y_mat(&nv, &[]), None);
    assert_eq!(y_mat(&nv, &[0, nv.dinh.len() as u32]), None);
    let y = y_mat(&nv, &[0, 1, 1]).unwrap();
    assert_eq!(y, (nv.dinh[0].y + nv.dinh[1].y + nv.dinh[1].y) / 3.0);
}

#[test]
fn dat_dinh_mat_mac_dinh_khong_lam_gi() {
    let nv = xuong_vrm::gia::nhan_vat_a();
    let mut kho = xuong_app::gia_ghep::KhoTocGia;
    let truoc = kho.dung("toc_gia_vua", &nv).unwrap();
    kho.dat_dinh_mat(Arc::from(vec![0u32, 1, 2]));
    let sau = kho.dung("toc_gia_vua", &nv).unwrap();
    assert_eq!(bit(&truoc[0].vi_tri), bit(&sau[0].vi_tri));
}

/// Dữ liệu thật: Antonia mặc định, danh mục thật, mốc mắt thật.
#[test]
#[ignore]
fn that_antonia_g9() {
    let goc = xuong_app::ghep::goc_du_an();
    let log = xuong_nhat_ky::mo(&tam("nhat_ky"));
    let (b, loi) = xuong_app::ghep::toc_tep::doc_tep(&xuong_app::ghep::toc_tep::duong(&goc).expect("danh mục"));
    assert!(loi.is_none(), "{loi:?}");
    let ncm = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let mat = xuong_nguon::doc_mat::nap(&xuong_nguon::kieu::NguonMat::mac_dinh(&goc), &ncm).expect("dữ liệu mặt");
    let pm = xuong_app::ghep::mat_mi::nap(&goc, &ncm, &mat.khop).expect("chia mặt");
    let nv = xuong_nguon::dung::tu_newcharmorph(&ncm, &xuong_nguon::kieu::ThamSo::default(), &TuyChonDung::default()).expect("dựng").nv;
    let mut kho = xuong_app::ghep::toc_that::KhoTocThat::moi(goc.clone());
    *kho.tep().unwrap().write().unwrap() = b.clone();
    kho.dat_dinh_mat(pm.tam[1].iter().flatten().copied().collect());
    let ds: Vec<&str> = b.toc.iter().filter(|t| t.dau_mau.is_some()).map(|t| t.id.as_str()).take(2).collect();
    assert_eq!(ds.len(), 2, "danh mục cần ≥ 2 kiểu có đầu mẫu");
    // lần 1: dựng bảng
    let t = Instant::now();
    kho.dung(ds[0], &nv).unwrap();
    let ms1 = t.elapsed().as_secs_f64() * 1e3;
    let dy = kho.xuyen_tam().dy_gan_nhat.unwrap();
    println!("{}: Δy {:+.2} mm, dựng {ms1:.0} ms (gồm đọc GLB + bảng)", ds[0], dy * 1e3);
    assert!((dy * 1e3 - 15.3).abs() <= 1.0, "Δy {} mm", dy * 1e3);
    assert_eq!(kho.xuyen_tam().so_lan_dung_bang, 1);
    assert_eq!(kho.anh(ds[0]).map(|a| a.lam_sac), Some(true), "ảnh kiểu danh mục bật lam_sac");
    // lần 2: kiểu khác, cùng nhân vật ⇒ dùng lại bảng
    let t = Instant::now();
    kho.dung(ds[1], &nv).unwrap();
    println!("{}: dựng {:.0} ms (bảng dùng lại)", ds[1], t.elapsed().as_secs_f64() * 1e3);
    assert_eq!(kho.xuyen_tam().so_lan_dung_bang, 1, "đổi kiểu không được dựng lại bảng");
    assert_eq!(kho.xuyen_tam().dy_gan_nhat, Some(dy));
    // 2 kiểu cũ: trùng từng bit `can_vao_than` như trước
    let hop = xuong_app::ghep::toc_that::hop_dau(&nv).unwrap();
    let kc = xuong_va_cham::kc_hop::KcHop::moi(&nv.dinh, &nv.tam, 1e-6);
    for id in ["voluminous_long_ponytail_with_bones", "white_hair_arraged_to_one_side_with_bones"] {
        let n = xuong_toc::kieu::NGUON_TOC_DA_CHOT.iter().find(|n| n.tep.ends_with(&format!("{id}.glb"))).expect(id);
        let t = Instant::now();
        let l: Vec<LuoiVe> = kho.dung(id, &nv).unwrap();
        let ms = t.elapsed().as_secs_f64() * 1e3;
        let tho = xuong_toc::nguon_toc::the_tu_nhom(&xuong_glb::kieu::doc_tep(&goc.join(n.tep)).unwrap().nhan_vat, |_| true).luoi;
        let (cu, ..) = xuong_toc::nguon_toc::can_vao_than(&tho, hop, &kc, 1e-3, &xuong_toc::can_dau::ThamSoCan::default());
        assert_eq!(bit(&l[0].vi_tri), bit(&cu.dinh), "{id}");
        assert_eq!(kho.anh(id).map(|a| a.lam_sac).unwrap_or(false), false, "{id}: kiểu cũ không lam_sac");
        println!("{id}: trùng bit, {ms:.0} ms");
    }
    assert_eq!(kho.xuyen_tam().so_lan_dung_bang, 1);
    if let Some(p) = log {
        let s = std::fs::read_to_string(&p).unwrap_or_default();
        s.lines().filter(|d| d.contains("toc")).for_each(|d| println!("NHẬT KÝ {d}"));
    }
}

// ---- Bộ nhớ đệm bảng xuyên tâm (`DatXuyenTam::dat`), dữ liệu dựng trong test, không cần GPU / dữ liệu thật ----

use xuong_app::ghep::toc_xuyen_tam::DatXuyenTam;
use xuong_kieu::kieu::NhanVat;
use xuong_toc::kieu::LuoiToc;
use xuong_va_cham::kc_hop::KcHop;

/// Elip (n vĩ độ × 2n kinh độ) tâm `c`, bán trục `r`: (đỉnh, tam giác hướng ra).
fn elip(c: Vec3, r: Vec3, n: usize) -> LuoiToc {
    let (mut dinh, mut tam) = (Vec::new(), Vec::new());
    for i in 0..=n {
        for j in 0..2 * n {
            let (th, ph) = (std::f32::consts::PI * i as f32 / n as f32, std::f32::consts::PI * j as f32 / n as f32);
            dinh.push(c + Vec3::new(th.sin() * ph.cos(), th.cos(), th.sin() * ph.sin()) * r);
        }
    }
    let id = |i: usize, j: usize| (i * 2 * n + j % (2 * n)) as u32;
    for i in 0..n {
        for j in 0..2 * n {
            for mut tg in [[id(i, j), id(i + 1, j), id(i + 1, j + 1)], [id(i, j), id(i + 1, j + 1), id(i, j + 1)]] {
                let [a, b, d] = tg.map(|k| dinh[k as usize]);
                if (b - a).cross(d - a).dot(a + b + d - 3.0 * c) < 0.0 {
                    tg.swap(1, 2)
                }
                tam.push(tg);
            }
        }
    }
    LuoiToc { vat_lieu: vec![0; tam.len()], dinh, tam }
}

/// Mọi thứ một lần `dat`: nhân vật giả A, đầu mẫu elip quanh hộp đầu, tóc giả quanh đầu.
struct Bo {
    nv: NhanVat,
    hop: (Vec3, Vec3),
    dau: LuoiToc,
    tho: LuoiToc,
}

fn bo(nv: NhanVat) -> Bo {
    let hop = xuong_app::ghep::toc_that::hop_dau(&nv).expect("hộp đầu của nhân vật giả");
    let (c, r) = ((hop.0 + hop.1) * 0.5, (hop.1 - hop.0) * 0.5);
    let dau = elip(c, r * 0.95, 20);
    let tho = LuoiToc { dinh: elip(c, r * 1.15, 12).dinh, tam: vec![], vat_lieu: vec![] };
    Bo { nv, hop, dau, tho }
}

/// Đặt một lần; ma trận / bảng dùng nhân vật trong `b`. `p` = đường đầu mẫu (tương đối từ `goc`).
fn dat(kho: &mut DatXuyenTam, goc: &std::path::Path, p: &str, b: &Bo) {
    let kc = KcHop::moi(&b.nv.dinh, &b.nv.tam, 1e-6);
    kho.dat(goc, "kieu_thu", p, &b.dau, &b.tho, b.hop, &kc, &b.nv);
}

/// Tệp mốc mắt hợp lệ cạnh `p` (mắt ở trước đầu mẫu, đủ để Δy hữu hạn) + chỉ số đỉnh mắt của nhân vật.
fn dung_co_moc(ten: &str, b: &Bo) -> (std::path::PathBuf, String, DatXuyenTam) {
    let goc = tam(ten);
    let (c, r) = ((b.hop.0 + b.hop.1) * 0.5, (b.hop.1 - b.hop.0) * 0.5);
    std::fs::write(goc.join("dau.moc.toml"), format!("mat = [{}, {}, {}]\n", c.x, c.y + 0.1 * r.y, c.z + 0.9 * r.z)).unwrap();
    let mut kho = DatXuyenTam::default();
    kho.dat_dinh_mat(Arc::from(vec![10u32, 11, 12, 13]));
    (goc, "dau.glb".into(), kho)
}

/// (i) cùng nhân vật đổi kiểu tóc ⇒ không dựng lại; (ii) đổi hình nhân vật (co / dời vài đỉnh đầu) ⇒ dựng lại.
#[test]
fn bang_nho_theo_hinh_nhan_vat() {
    let b = bo(xuong_vrm::gia::nhan_vat_a());
    let (goc, p, mut kho) = dung_co_moc("nho", &b);
    dat(&mut kho, &goc, &p, &b);
    assert_eq!(kho.so_lan_dung_bang, 1, "lần đầu dựng bảng");
    let dy = kho.dy_gan_nhat.expect("có Δy");
    assert!(dy.is_finite() && dy != 0.0, "Δy {dy}: bài này cần Δy ≠ 0 để khoá nhớ có bit Δy thật");
    // (i) đổi kiểu tóc: tóc khác, cùng nhân vật + cùng đầu mẫu
    let khac = Bo { tho: LuoiToc { dinh: b.tho.dinh.iter().map(|q| *q * 1.02).collect(), ..b.tho.clone() }, nv: b.nv.clone(), dau: b.dau.clone(), ..b };
    dat(&mut kho, &goc, &p, &khac);
    dat(&mut kho, &goc, &p, &khac);
    assert_eq!(kho.so_lan_dung_bang, 1, "đổi kiểu cùng nhân vật không được dựng lại");
    assert_eq!(kho.dy_gan_nhat, Some(dy));
    // (ii) đổi hình: co 2 % + dời 3 mm cho 40 đỉnh cao nhất (không nằm trong 4 đỉnh mắt giả của `dat_dinh_mat`)
    let mut nv2 = khac.nv.clone();
    let mut theo_y: Vec<usize> = (0..nv2.dinh.len()).filter(|i| !(10..14).contains(i)).collect();
    theo_y.sort_by(|&a, &b| nv2.dinh[b].y.total_cmp(&nv2.dinh[a].y));
    for &i in theo_y.iter().take(40) {
        nv2.dinh[i] = nv2.dinh[i] * 0.98 + Vec3::new(0.0, 0.003, 0.0);
    }
    assert_ne!(xuong_app::ghep::toc_xuyen_tam::van_hinh(&nv2), xuong_app::ghep::toc_xuyen_tam::van_hinh(&khac.nv));
    let doi = Bo { nv: nv2, hop: khac.hop, dau: khac.dau.clone(), tho: khac.tho.clone() };
    dat(&mut kho, &goc, &p, &doi);
    assert_eq!(kho.so_lan_dung_bang, 2, "đổi hình nhân vật phải dựng lại bảng đúng 1 lần");
    dat(&mut kho, &goc, &p, &doi);
    assert_eq!(kho.so_lan_dung_bang, 2, "cùng hình mới: dùng lại");
    std::fs::remove_dir_all(&goc).ok();
}

/// Đếm dòng nhật ký (của tệp đang ghi) chứa `chuoi`; None nếu nhật ký tắt (`XUONG_NHAT_KY=0`).
fn dem_dong(chuoi: &str) -> Option<usize> {
    let p = xuong_nhat_ky::duong()?;
    Some(std::fs::read_to_string(p).ok()?.lines().filter(|d| d.contains(chuoi)).count())
}

/// (iii) đầu mẫu không có `.moc.toml` hoặc tệp hỏng ⇒ Δy = 0, không panic, mỗi lần đặt đúng một dòng lý do "Δy = 0".
#[test]
fn thieu_hoac_hong_moc_thi_dy_bang_0() {
    let _ = xuong_nhat_ky::mo(&tam("nk_iii"));
    let b = bo(xuong_vrm::gia::nhan_vat_a());
    for (ten, noi_dung) in [("thieu", None), ("hong", Some("mat = [1.0, 2.0\n")), ("nan", Some("mat = [nan, 0.0, 0.0]\n"))] {
        let goc = tam(&format!("iii_{ten}"));
        if let Some(s) = noi_dung {
            std::fs::write(goc.join("dau.moc.toml"), s).unwrap();
        }
        let mut kho = DatXuyenTam::default();
        kho.dat_dinh_mat(Arc::from(vec![10u32, 11, 12, 13]));
        let khoa = format!("thiếu mốc mắt đầu mẫu xuong_toc_g9_iii_{ten}_{}", std::process::id()); // `p` mang tên thư mục tạm ⇒ riêng của lượt này
        let p = format!("{}/dau.glb", goc.file_name().unwrap().to_string_lossy());
        let goc_cha = goc.parent().unwrap().to_path_buf();
        let truoc = dem_dong(&khoa);
        assert!(truoc.is_some() || std::env::var_os("XUONG_NHAT_KY").is_some(), "nhật ký phải mở được");
        dat(&mut kho, &goc_cha, &p, &b);
        assert_eq!(kho.dy_gan_nhat, Some(0.0), "{ten}");
        assert_eq!(kho.so_lan_dung_bang, 1, "{ten}: vẫn dựng bảng (Δy = 0)");
        if let (Some(t), Some(s)) = (truoc, dem_dong(&khoa)) {
            assert_eq!(s - t, 1, "{ten}: đúng một dòng lý do Δy = 0 cho lần đặt đầu");
            dat(&mut kho, &goc_cha, &p, &b);
            assert_eq!(dem_dong(&khoa), Some(s + 1), "{ten}: mỗi lần đặt một dòng, không dồn");
        }
        assert_eq!(kho.so_lan_dung_bang, 1, "{ten}: lần 2 dùng lại bảng");
        std::fs::remove_dir_all(&goc).ok();
    }
}
