//! `ghep::mat_nguon::boc`: thêm hình ARKit vào nhân vật dựng ra (đầu giả + Antonia thật, `#[ignore]`).
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;
use xuong_app::ghep::mat_nguon::boc;
use xuong_kieu::kieu::{KhopRigify, LoiKieu, MayHinhNguoi, NhanVat, NhomTrongSo, ThanhTruot, TuyChonDung, Vec3};
use xuong_mat::kieu::NutArkit;
use xuong_nguon::kieu::DuLieuMat;

/// Máy giả trả nguyên một nhân vật.
struct MayCo(NhanVat);
impl MayHinhNguoi for MayCo {
    fn thanh(&self) -> &[ThanhTruot] {
        &[]
    }
    fn gia_tri(&self, _k: usize) -> f32 {
        0.0
    }
    fn dat_thanh(&mut self, _k: usize, _x: f32) {}
    fn thanh_doi_xuong(&self, _k: usize) -> bool {
        false
    }
    fn tam(&self) -> &[[u32; 3]] {
        &self.0.tam
    }
    fn luoi_nghi(&self, ra: &mut Vec<Vec3>) {
        ra.clone_from(&self.0.dinh)
    }
    fn dung_nhan_vat(&self, _tc: &TuyChonDung) -> Result<NhanVat, LoiKieu> {
        Ok(self.0.clone())
    }
}

/// Dữ liệu mặt từ đầu giả của miền Mặt.
fn du_gia() -> (NhanVat, DuLieuMat) {
    let g = xuong_mat::gia::dau_gia();
    let (n, k) = (&g.nhom, &g.khop);
    let du = DuLieuMat {
        l3: g.l3.clone(),
        nhom: NhomTrongSo { ten: n.ten.clone(), con_tro: n.con_tro.clone(), dinh: n.dinh.clone(), trong_so: n.trong_so.clone() },
        khop: KhopRigify { ten: k.ten.clone(), khop: k.khop.clone() },
        ..Default::default()
    };
    (g.nv, du)
}

fn ten_arkit(nv: &NhanVat) -> Vec<&str> {
    nv.hinh.iter().map(|h| h.ten.as_str()).filter(|t| NutArkit::tu_ten(t).is_some()).collect()
}

#[test]
fn dau_gia_them_hinh_arkit() {
    let (nv, du) = du_gia();
    let ra = boc(Box::new(MayCo(nv)), du).dung_nhan_vat(&TuyChonDung::default()).unwrap();
    assert!(!ten_arkit(&ra).is_empty());
    let h = &ra.hinh[ra.vi_tri_hinh("mouthSmileLeft").unwrap()];
    assert!(h.delta.iter().map(|d| d.length()).fold(0.0, f32::max) > 0.003);
}

#[test]
fn lech_so_dinh_khong_them_hinh() {
    let (mut nv, du) = du_gia();
    nv.dinh.truncate(nv.dinh.len() / 2);
    nv.tam.clear();
    let so_hinh = nv.hinh.len();
    let ra = boc(Box::new(MayCo(nv)), du).dung_nhan_vat(&TuyChonDung::default()).unwrap();
    assert_eq!(ra.hinh.len(), so_hinh);
}

#[test]
#[ignore = "cần dữ liệu Antonia thật dưới SP4_GOC"]
fn antonia_that() {
    let goc = PathBuf::from(std::env::var("SP4_GOC").unwrap_or_else(|_| r"D:\single-person-v4".into()));
    let ncm = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).unwrap();
    let du = xuong_nguon::doc_mat::nap(&xuong_nguon::kieu::NguonMat::mac_dinh(&goc), &ncm).unwrap();
    let ncm = Arc::new(ncm);
    let tc = TuyChonDung::default();
    let t0 = Instant::now();
    xuong_nguon::kieu::MayHinh::moi(ncm.clone()).dung_nhan_vat(&tc).unwrap();
    println!("dựng không bọc {:.0} ms", t0.elapsed().as_secs_f64() * 1e3);
    let may = boc(Box::new(xuong_nguon::kieu::MayHinh::moi(ncm)), du);
    let t0 = Instant::now();
    let goc_nv = may.dung_nhan_vat(&tc).unwrap();
    let t_boc = t0.elapsed();
    let ten = ten_arkit(&goc_nv);
    let thieu: Vec<&str> = NutArkit::tat_ca().map(|n| n.ten()).filter(|t| !ten.contains(t)).collect();
    println!("dựng+bọc {:.0} ms; {} đỉnh; {} hình ARKit; thiếu {}: {thieu:?}", t_boc.as_secs_f64() * 1e3, goc_nv.dinh.len(), ten.len(), thieu.len());
    assert!(ten.len() >= 30, "{}", ten.len());
    kiem_hinh(&goc_nv);
    // Luồng nền (`dung_mat_game`) xong → dựng lại cùng thân có đủ 52 hình.
    let t0 = Instant::now();
    while !xuong_app::ghep::mat_nguon::co_mat_moi() {
        assert!(t0.elapsed().as_secs() < 1800, "luồng nền chưa xong sau 30 phút");
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    let t_nen = t0.elapsed();
    let mut luoi = Vec::new();
    may.luoi_nghi(&mut luoi);
    let t0 = Instant::now();
    let nv = may.dung_nhan_vat(&tc).unwrap();
    let t_lai = t0.elapsed();
    let ten = ten_arkit(&nv);
    let thieu: Vec<&str> = NutArkit::tat_ca().map(|n| n.ten()).filter(|t| !ten.contains(t)).collect();
    let lech = nv.dinh.iter().zip(&goc_nv.dinh).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max);
    println!("nền (sau lần dựng đầu) {:.1} s; dựng lại {:.0} ms; {} hình ARKit; thiếu {thieu:?}; lưới gỡ môi lệch {:.2} mm",
        t_nen.as_secs_f64(), t_lai.as_secs_f64() * 1e3, ten.len(), lech * 1e3);
    assert!(ten.len() >= 52, "thiếu {thieu:?}");
    assert_eq!(nv.dinh.len(), goc_nv.dinh.len());
    assert_eq!(luoi, nv.dinh, "luoi_nghi phải trả lưới đã gỡ môi như nv.dinh");
    kiem_hinh(&nv);
    for t in ["mouthFunnel", "cheekPuff"] {
        let h = &nv.hinh[nv.vi_tri_hinh(t).unwrap()];
        let lon = h.delta.iter().map(|d| d.length()).fold(0.0, f32::max);
        println!("{t}: delta lớn nhất {:.2} mm", lon * 1e3);
        assert!(lon > 5e-4, "{t}: {lon}");
    }
}

/// jawOpen > 1 mm; mọi hình ARKit hữu hạn, delta dưới cổ ~0.
fn kiem_hinh(nv: &NhanVat) {
    let h = &nv.hinh[nv.vi_tri_hinh("jawOpen").unwrap()];
    let lon = h.delta.iter().map(|d| d.length()).fold(0.0, f32::max);
    println!("jawOpen: delta lớn nhất {:.2} mm", lon * 1e3);
    assert!(lon > 1e-3);
    let co = nv.khung.vrm("neck").map(|i| nv.khung.dau(i).y).unwrap();
    for h in nv.hinh.iter().filter(|h| NutArkit::tu_ten(&h.ten).is_some()) {
        assert!(h.delta.iter().all(|d| d.is_finite()), "{}", h.ten);
        let duoi_co = h.chi_so.iter().zip(&h.delta).filter(|(i, _)| nv.dinh[**i as usize].y < co - 0.05);
        let m = duoi_co.map(|(_, d)| d.length()).fold(0.0, f32::max);
        assert!(m < 1e-4, "{}: delta dưới cổ {m}", h.ten);
    }
}
