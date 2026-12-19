//! Mở lại GLB do app xuất khi nhân vật CÓ TÓC: áo mặc lên phải trùng áo trên thân không tóc (tóc không phải cơ thể), và
//! tóc, mắt, mi, mày… phải hiện đúng vật liệu và ảnh của tệp (không phải màu da).
//! Chạy: `cargo test --offline --profile thu -p xuong-app --test glb_toc_mau -- --ignored --nocapture --test-threads=1`.
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use xuong_app::canh::DuLieuCanh;
use xuong_app::gia_ghep::MayNguoiCoDinh;
use xuong_app::ghep::{goc_du_an, mat_mi::BO_PHAN, phan_glb::Loai, vai_glb::DocGlbApp};
use xuong_app::kieu::{Lenh, NgoaiHinh, TangId};
use xuong_app::kieu_ghep::NguonGhep;
use xuong_app::ung_dung::UngDungXuong;
use xuong_bang::kieu::DangXuat;
use xuong_kieu::kieu::NhanVat;
use xuong_va_cham::kc_hop::KcHop;
use xuong_vai::kieu::{BoDo, KhoDo, Manh, ThanMac};
use xuong_vai::mac_nghi::{do_rach, mac_nghi_co_da, than_tran, RACH};
use xuong_vai::nap_kho::KhoThuMuc;
use xuong_ve::gia::BoVeGia;
use xuong_ve::kieu::{LuoiVe, VatLieu};

const HAN: Duration = Duration::from_secs(900);
/// Hai kiểu dài (một từ tệp có xương, một sinh bằng code), một kiểu búi, một kiểu ngắn.
const TOC: [&str; 4] = ["voluminous_long_ponytail_with_bones", "sinh_dai_song", "sinh_bui_cao", "sinh_ngang_cam"];

/// Người mặc gốc của bộ công sở cao bao nhiêu (`quan_ao/_ket_qua.json`).
const CAO: f32 = 1.784;

fn thu_muc(ten: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("glb_toc_mau").join(ten)
}

fn chay(u: &mut UngDungXuong, l: &[Lenh]) {
    u.xu_ly(l);
    assert!(u.cho_tinh_xong(HAN), "{:?}", u.nhat_ky.xem());
}

/// Antonia mang tóc `toc` → GLB (không áo ngoài) → mở lại.
fn mo_lai(toc: Option<&str>) -> (PathBuf, UngDungXuong) {
    let goc = goc_du_an();
    let n = xuong_app::ghep::nguon_tu_tep(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let mut u = UngDungXuong::moi_ghep(n, None);
    u.thu_muc_xuat = Some(thu_muc(toc.unwrap_or("khong_toc")));
    chay(&mut u, &[]);
    if let Some(t) = toc {
        chay(&mut u, &[Lenh::ChonToc { cu: None, moi: Some(t.into()) }]);
    }
    let tep = u.xuat_dang(DangXuat::Glb).expect("xuất GLB");
    let n = xuong_app::ghep::nguon_glb::nguon_tu_glb(&tep, &goc).expect("mở lại");
    let mut m = UngDungXuong::moi_ghep(n, None);
    chay(&mut m, &[]);
    (tep, m)
}

/// Bộ công sở đã mặc theo mảnh; không mặc được → lời báo lỗi.
fn cong_so(u: &mut UngDungXuong) -> Result<Arc<BoDo>, String> {
    chay(u, &[Lenh::MacDo { id: "bo_cong_so".into(), mac: true }]);
    let bo = u.kho[&TangId::Vai].du_lieu.ao_bo.as_ref();
    Ok(bo.ok_or_else(|| format!("{:?}", u.nhat_ky.xem()))?.0.iter().flatten().next().expect("bộ công sở").clone())
}

/// Cách cũ: coi MỌI tam giác của lưới (cả tóc) là cơ thể.
fn cong_so_cu(goc: &BoDo, nv: &NhanVat) -> BoDo {
    let tam = than_tran(&nv.dinh, &nv.tam);
    let than = ThanMac { dinh: &nv.dinh, tam: &tam, khung: &nv.khung, da: nv.da.as_ref().unwrap(), moc: &[] };
    mac_nghi_co_da(goc.clone(), &than, &KcHop::moi(&nv.dinh, &tam, 1e-6), Some(CAO)).0
}

/// In từng mảnh: lệch tối đa so với `mau` (mm) và `do_rach`; trả lệch lớn nhất.
fn so(ten: &str, goc: &BoDo, bo: &BoDo, mau: &BoDo) -> f32 {
    let rach = do_rach(goc, bo);
    let mot = |a: &Manh| {
        let b = mau.manh.iter().find(|b| b.ten == a.ten && b.dinh.len() == a.dinh.len());
        let lech = b.map_or(f32::INFINITY, |b| a.dinh.iter().zip(&b.dinh).map(|(p, q)| p.distance(*q)).fold(0.0, f32::max) * 1e3);
        let r = rach.iter().find(|r| r.0 == a.ten).map_or("không so được".into(), |r| format!("{:.2}", r.1));
        println!("KQ {ten:<46} {:<40} lệch tối đa {lech:>8.3} mm   do_rach {r} (mốc {RACH})", a.ten);
        lech
    };
    assert_eq!(bo.manh.len(), mau.manh.len(), "{ten}: số mảnh");
    bo.manh.iter().map(mot).fold(0.0, f32::max)
}

#[test]
#[ignore = "cần Antonia + quan_ao thật"]
fn ao_khong_doi_vi_toc() {
    let goc = KhoThuMuc::mo(&goc_du_an().join("quan_ao"), Box::new(DocGlbApp)).expect("kho áo").nap("bo_cong_so").expect("bộ gốc");
    let mau = cong_so(&mut mo_lai(None).1).expect("thân không tóc");
    so("không tóc", &goc, &mau, &mau);
    let mut hong = Vec::new();
    for toc in TOC {
        let (_, mut m) = mo_lai(Some(toc));
        let nv = m.nhan_vat_hien_tai().unwrap().clone();
        so(&format!("{toc} / cách cũ"), &goc, &cong_so_cu(&goc, &nv), &mau);
        match cong_so(&mut m) {
            Ok(bo) => {
                let lech = so(&format!("{toc} / app"), &goc, &bo, &mau);
                if lech > 0.1 {
                    hong.push(format!("{toc}: lệch {lech:.1} mm"));
                }
            }
            Err(e) => hong.push(format!("{toc}: {e}")),
        }
    }
    assert!(hong.is_empty(), "áo khác bản trên thân không tóc: {hong:#?}");
}

/// Đồ chiến mặc được trên thân do app xuất (có tóc hay không): có áo, không có câu từ chối.
#[test]
#[ignore = "cần Antonia + quan_ao thật"]
fn do_chien_mac_duoc_tren_than_glb() {
    for toc in [None, Some(TOC[0]), Some(TOC[1])] {
        let (_, mut m) = mo_lai(toc);
        chay(&mut m, &[Lenh::MacDo { id: "do_chien".into(), mac: true }]);
        let k = &m.kho[&TangId::Vai];
        println!("KQ {toc:?}: lưới tầng Vai {}, {:?}", k.luoi.len(), m.nhat_ky.xem());
        assert!(k.du_lieu.ao_bo.is_some(), "phải mặc được");
        assert!(!format!("{:?}", m.nhat_ky.xem()).contains("không vừa thân này"), "không được có câu từ chối");
    }
}

/// Chép nhân vật mở từ GLB (tầng Xuong chép mỗi lần tính lại): tốn bao lâu, phần chữ (ảnh của tệp) chiếm bao nhiêu.
#[test]
#[ignore = "cần Antonia + quan_ao thật"]
fn chep_nhan_vat_ton_bao_nhieu() {
    let goc = goc_du_an();
    let n = xuong_app::ghep::nguon_tu_tep(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let mut u = UngDungXuong::moi_ghep(n, None);
    u.thu_muc_xuat = Some(thu_muc("chep"));
    chay(&mut u, &[]);
    chay(&mut u, &[Lenh::ChonToc { cu: None, moi: Some(TOC[0].into()) }, Lenh::MacDo { id: "bo_cong_so".into(), mac: true }]);
    let tep = u.xuat_dang(DangXuat::Glb).expect("xuất GLB");
    let mut m = UngDungXuong::moi_ghep(xuong_app::ghep::nguon_glb::nguon_tu_glb(&tep, &goc).expect("mở lại"), None);
    chay(&mut m, &[]);
    let nv = m.nhan_vat_hien_tai().unwrap();
    let do_ms = |f: &dyn Fn()| {
        let mut v: Vec<f32> = (0..9).map(|_| { let t = Instant::now(); f(); t.elapsed().as_secs_f32() * 1e3 }).collect();
        v.sort_by(f32::total_cmp);
        v[4]
    };
    let chu = nv.ghi_chu.values().map(String::len).sum::<usize>() as f32 / 1e6;
    println!("KQ {} đỉnh; chép cả nhân vật {:.2} ms; riêng ghi_chu {:.2} ms, {chu:.1} MB", nv.dinh.len(), do_ms(&|| drop(std::hint::black_box(nv.clone()))), do_ms(&|| drop(std::hint::black_box(nv.ghi_chu.clone()))));
}

/// Đưa mọi kết quả của `u` lên một cảnh với bộ vẽ giả, chờ đủ ảnh.
fn len_canh(u: &UngDungXuong) -> DuLieuCanh {
    let (mut c, mut bv) = (DuLieuCanh::default(), BoVeGia::default());
    c.cap_nhat(&u.kho.values().collect::<Vec<_>>(), &mut bv);
    while c.cho_anh() {
        std::thread::sleep(Duration::from_millis(2));
        c.cap_nhat(&[], &mut bv);
    }
    assert!(bv.loi.is_empty(), "{:?}", bv.loi);
    c
}

/// Người giả + tóc giả → GLB → mở lại: tóc là lưới riêng tô vật liệu tóc, không thuộc thân để mặc đồ; da vẫn đổi màu được.
#[test]
fn toc_gia_khong_phai_da() {
    let may = Box::new(MayNguoiCoDinh(xuong_vrm::gia::nhan_vat_a()));
    let mut u = UngDungXuong::moi_ghep(NguonGhep::gia_voi(may, "giả"), None);
    u.thu_muc_xuat = Some(thu_muc("gia"));
    chay(&mut u, &[]);
    let id = u.xem.chon_toc.kieu[0].id.clone();
    chay(&mut u, &[Lenh::ChonToc { cu: None, moi: Some(id) }]);
    let than = u.nhan_vat_hien_tai().unwrap().tam.len();
    let toc = u.kho[&TangId::Toc].luoi.iter().map(|l| l.tam.len()).sum::<usize>();
    let tep = u.xuat_dang(DangXuat::Glb).expect("xuất GLB");
    let mut m = UngDungXuong::moi_ghep(xuong_app::ghep::nguon_glb::nguon_tu_glb(&tep, &goc_du_an()).expect("mở lại"), None);
    chay(&mut m, &[]);
    let k = &m.kho[&TangId::GanDa];
    assert_eq!(k.luoi.iter().map(|l| l.tam.len()).collect::<Vec<_>>(), [than, toc]);
    assert_eq!(k.du_lieu.phan_tep.as_ref().unwrap().co_the.as_ref().unwrap().tam.len(), than);
    let mut c = len_canh(&m);
    assert!(matches!(c.vat[1].vat_lieu, VatLieu::Toc(_)), "{:?}", c.vat[1]);
    let da = c.vat[0].vat_lieu.clone();
    c.dat_ngoai_hinh(&NgoaiHinh { mau_da: [0.2, 0.1, 0.05], ..Default::default() });
    assert!(da != c.vat[0].vat_lieu && matches!(c.vat[1].vat_lieu, VatLieu::Toc(_)), "đổi màu da chỉ đổi da");
}

/// (loại vật liệu, màu gốc, màu vùng 2, màu vùng 3, có ảnh); mắt của app vẽ theo công thức nên không so màu.
fn tom_tat(v: &VatLieu) -> (&'static str, Vec<[f32; 3]>, bool) {
    match v {
        VatLieu::Da(d) => ("da", [Some(d.mau_goc), d.vung_2.map(|x| x.0), d.vung_3.map(|x| x.0)].into_iter().flatten().collect(), d.mau.is_some()),
        VatLieu::Toc(t) => ("toc", vec![t.mau], t.anh_alpha.is_some()),
        VatLieu::Mat(m) => ("mat", vec![], m.mong.is_some()),
        VatLieu::Vai(v) => ("vai", vec![v.mau_goc], v.mau.is_some()),
        VatLieu::Don(c) => ("don", vec![*c], false),
    }
}

/// Antonia có tóc: mỗi phần mở lại phải cùng số tam giác, cùng loại vật liệu, cùng màu với app trước khi xuất.
#[test]
#[ignore = "cần Antonia thật"]
fn mo_lai_dung_mau_tung_phan() {
    let hong: Vec<String> = TOC.iter().flat_map(|t| khac_tung_phan(t)).collect();
    assert!(hong.is_empty(), "{hong:?}");
}

/// Các phần khác bản trong app khi Antonia mang tóc `toc` được xuất rồi mở lại.
fn khac_tung_phan(toc: &str) -> Vec<String> {
    let goc = goc_du_an();
    let n = xuong_app::ghep::nguon_tu_tep(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let mut u = UngDungXuong::moi_ghep(n, None);
    chay(&mut u, &[Lenh::ChonToc { cu: None, moi: Some(toc.into()) }]);
    let (_, m) = mo_lai(Some(toc));
    let (a, b) = (len_canh(&u), len_canh(&m));
    let phan = &m.kho[&TangId::GanDa].du_lieu.phan_tep.as_ref().expect("nhận ra các phần").phan;
    assert_eq!(phan.len(), 9);
    let so_be = u.kho[&TangId::GanDa].luoi.len();
    let mut hong = Vec::new();
    for (i, p) in phan.iter().enumerate() {
        let (luoi, k) = match p.loai {
            Loai::Be(x) => (&u.kho[&TangId::GanDa].luoi, BO_PHAN.iter().position(|y| *y == x).unwrap()),
            _ => (&u.kho[&TangId::Toc].luoi, so_be),
        };
        let (x, y) = (&luoi[if k == so_be { 0 } else { k }], &m.kho[&TangId::GanDa].luoi[i]);
        let (cu, moi) = (tom_tat(&a.vat[k].vat_lieu), tom_tat(&b.vat[i].vat_lieu));
        let lech = cu.1.iter().zip(&moi.1).flat_map(|(x, y)| (0..3).map(|c| (x[c] - y[c]).abs())).fold(0.0, f32::max);
        // góc giữa hai pháp tuyến ở từng góc tam giác (độ)
        let goc3 = |l: &LuoiVe| l.tam.iter().flatten().map(|&i| l.phap[i as usize]).collect::<Vec<_>>();
        let mut g: Vec<f32> = goc3(x).iter().zip(&goc3(y)).map(|(p, q)| p.dot(*q).clamp(-1.0, 1.0).acos().to_degrees()).collect();
        g.sort_by(f32::total_cmp);
        let (g50, g95) = (g[g.len() / 2], g[g.len() * 95 / 100]);
        println!("KQ {toc} {:?}: tam giác {} → {}; trước {cu:?}; mở lại {moi:?}; lệch màu {lech:.4}; pháp tuyến p50 {g50:.1}° p95 {g95:.1}°", p.loai, x.tam.len(), y.tam.len());
        let anh = !matches!(cu.0, "toc" | "mat") || moi.2;
        if x.tam.len() != y.tam.len() || cu.0 != moi.0 || cu.1.len() != moi.1.len() || lech > 0.01 || !anh {
            hong.push(format!("{toc} {:?}", p.loai));
        }
    }
    hong
}
