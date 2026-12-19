//! Chuẩn bị chung cho các bài đo G-10 (`toc_mat_chan_doan`, `toc_mat_thoi_gian`): Antonia mặc định + kho tóc thật + bảng xuyên tâm.
use xuong_app::ghep::toc_that::{hop_dau, KhoTocThat};
use xuong_app::ghep::toc_tep;
use xuong_app::kieu_ghep::KhoToc;
use xuong_kieu::kieu::{Mat4, NhanVat, TuyChonDung, Vec3};
use xuong_toc::can_dau_mau::{bang_dau_mau, ma_tran_dau_mau, tam_xuyen_tam};
use xuong_toc::khop_tai::{dung_khop_tai, KHOP_TAI};
use xuong_toc::do_can::day_va_do;
use xuong_toc::nguon_toc::{ap_ma_tran, the_tu_nhom};
use xuong_toc::xuyen_tam::{BangXuyenTam, ThamSoXt};
use xuong_va_cham::kc_hop::KcHop;

pub struct Boi {
    pub goc: std::path::PathBuf,
    pub nv: NhanVat,
    pub kc: KcHop,
    pub hop: (Vec3, Vec3),
    pub m: Mat4,
    pub dy: f32,
    pub bang: BangXuyenTam,
    /// (id, tệp) của các kiểu `mh_*`.
    pub ds: Vec<(String, String)>,
    pub k: KhoTocThat,
}

pub fn chuan_bi() -> Boi {
    let goc = xuong_app::ghep::goc_du_an();
    let p_dm = toc_tep::duong(&goc).expect("danh mục");
    let (mut b, loi) = toc_tep::doc_tep(&p_dm);
    assert!(loi.is_none(), "{loi:?}");
    b.chan_toc = xuong_app::ghep::chan_toc::doc_tep(&xuong_app::ghep::chan_toc::duong(&p_dm)).0;
    let ncm = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let nv = xuong_nguon::dung::tu_newcharmorph(&ncm, &xuong_nguon::kieu::ThamSo::default(), &TuyChonDung::default()).expect("dựng").nv;
    let mat = xuong_nguon::doc_mat::nap(&xuong_nguon::kieu::NguonMat::mac_dinh(&goc), &ncm).expect("dữ liệu mặt");
    let pm = xuong_app::ghep::mat_mi::nap(&goc, &ncm, &mat.khop).expect("chia mặt");
    let mut k = KhoTocThat::moi(goc.clone());
    *k.tep().unwrap().write().unwrap() = b.clone();
    k.dat_dinh_mat(pm.tam[1].iter().flatten().copied().collect::<Vec<u32>>().into());
    let hop = hop_dau(&nv).unwrap();
    let kc = KcHop::moi(&nv.dinh, &nv.tam, 1e-6);
    let p_dau = b.toc.iter().find_map(|t| t.dau_mau.clone()).expect("đầu mẫu");
    let dm = the_tu_nhom(&xuong_glb::kieu::doc_tep(&goc.join(&p_dau)).unwrap().nhan_vat, |_| true).luoi;
    let m = ma_tran_dau_mau(&dm, hop, &kc).0;
    let ds: Vec<(String, String)> = b.toc.iter().filter(|t| t.dau_mau.as_ref() == Some(&p_dau) && t.id.starts_with("mh_")).map(|t| (t.id.clone(), t.tep.clone())).collect();
    assert_eq!(ds.len(), 67, "số kiểu mh_*");
    k.dung(&ds[0].0, &nv).expect("dựng");
    let dy = k.xuyen_tam().dy_gan_nhat.expect("Δy");
    let mut bang = bang_dau_mau(&dm, m, dy, hop, &kc, &ThamSoXt::default());
    // G-11: khớp tai như kho thật (`toc_xuyen_tam::khop_tai`; như `om_dau/khop_tai.rs::them_tai`)
    if KHOP_TAI {
        let chi: Vec<u32> = pm.tam[1].iter().flatten().copied().collect();
        let mat_z = chi.iter().map(|&i| nv.dinh[i as usize].z).sum::<f32>() / chi.len() as f32;
        let a: Vec<Vec3> = ap_ma_tran(&dm, m).dinh.iter().map(|p| *p + Vec3::Y * dy).collect();
        let dm_tam = dm.tam.clone();
        bang.tai = Some(dung_khop_tai((&a, &dm_tam), (&nv.dinh, &nv.tam), tam_xuyen_tam(hop), mat_z, Some(&bang)));
    }
    Boi { goc, nv, kc, hop, m, dy, bang, ds, k }
}

/// Lưới tóc thô `tep` đặt theo đúng G-9 + G-11 NGAY TRƯỚC `day_mat`: `ap_ma_tran → +Δy → bang.ap → khớp tai → day_va_do`. Trả (đỉnh, tam giác).
pub fn truoc_day_mat(b: &Boi, tep: &str) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let raw = the_tu_nhom(&xuong_glb::kieu::doc_tep(&b.goc.join(tep)).unwrap().nhan_vat, |_| true);
    let mut v = ap_ma_tran(&raw.luoi, b.m).dinh;
    v.iter_mut().for_each(|p| p.y += b.dy);
    b.bang.ap(&mut v);
    if let (true, Some(tai)) = (KHOP_TAI, &b.bang.tai) {
        tai.ap(&mut v);
    }
    day_va_do(&mut v, &b.kc, 1e-3);
    (v, raw.luoi.tam.clone())
}

/// Nhóm đỉnh trùng vị trí TỪNG BIT trên `truoc` (hình vào của `day_mat`); sau `day_mat` (`sau`): (số nhóm có ≥ 2 bản sao,
/// số nhóm mà các bản sao không còn trùng bit, độ lệch lớn nhất giữa hai bản sao của một nhóm (m)).
pub fn nhom_tach(truoc: &[Vec3], sau: &[Vec3]) -> (usize, usize, f32) {
    let bit = |p: Vec3| p.to_array().map(f32::to_bits);
    let mut id: Vec<usize> = (0..truoc.len()).collect();
    id.sort_unstable_by_key(|&i| bit(truoc[i]));
    let (mut n2, mut tach, mut lech) = (0, 0, 0f32);
    for g in id.chunk_by(|&a, &b| bit(truoc[a]) == bit(truoc[b])).filter(|g| g.len() >= 2) {
        n2 += 1;
        if g.iter().any(|&i| bit(sau[i]) != bit(sau[g[0]])) {
            tach += 1;
            lech = g.iter().flat_map(|&a| g.iter().map(move |&b| sau[a].distance(sau[b]))).fold(lech, f32::max);
        }
    }
    (n2, tach, lech)
}

// ---- Bộ quét chẩn đoán (dùng chung cho `toc_mat_chan_doan` và phần KIỂM ĐỘC LẬP của `toc_mat`) ----
pub mod day_mat_vet;
pub mod bien_the;
pub mod bien_the3;
pub mod lop_tren;
use xuong_toc::nang_chan::{DauNang, MocDau};
use xuong_va_cham::kieu::TruongKc;

pub const KHE: f32 = 0.0005;

fn tron(a: f32, b: f32, x: f32) -> f32 {
    if x <= a { return 1.0 }
    if !(x < b) { return 0.0 }
    let t = (x - a) / (b - a);
    1.0 - t * t * (3.0 - 2.0 * t)
}

fn mau(a: Vec3, b: Vec3, c: Vec3, n: usize) -> Vec<Vec3> {
    let mut r = Vec::new();
    for i in 0..=n {
        for j in 0..=n - i {
            let k = n - i - j;
            if i != n && j != n && k != n {
                r.push((a * i as f32 + b * j as f32 + c * k as f32) / n as f32);
            }
        }
    }
    r
}

/// Hộp tai (|x − O.x| ≥ dx0, y0..y1, z0..z1; m, quanh O). Vành tai = chỗ da nhô ngang |x − O.x| lớn nhất ở độ cao 30–75 % đầu, |z − O.z| < 60 mm.
pub struct Tai {
    pub dx0: f32,
    pub y: (f32, f32),
    pub z: (f32, f32),
}

pub struct Ctx {
    pub o: Vec3,
    pub moc: MocDau,
    pub tai: Tai,
}

pub fn ctx(b: &Boi) -> Ctx {
    let o = xuong_toc::can_dau_mau::tam_xuyen_tam(b.hop);
    let moc = DauNang::tu_nhan_vat(&b.nv).expect("đầu").0.moc;
    let (lo, hi) = b.hop;
    let ung: Vec<Vec3> = b.nv.dinh.iter().copied().filter(|p| p.x >= lo.x - 0.02 && p.x <= hi.x + 0.02 && p.y >= moc.y(0.30) && p.y <= moc.y(0.75) && (p.z - o.z).abs() < 0.06).collect();
    let xm = ung.iter().map(|p| (p.x - o.x).abs()).fold(0.0f32, f32::max);
    let tai: Vec<&Vec3> = ung.iter().filter(|p| (p.x - o.x).abs() >= xm - 0.015).collect();
    let mm = |f: &dyn Fn(&Vec3) -> f32| (tai.iter().map(|p| f(p)).fold(f32::MAX, f32::min) - 0.010, tai.iter().map(|p| f(p)).fold(f32::MIN, f32::max) + 0.010);
    Ctx { o, moc, tai: Tai { dx0: xm - 0.030, y: mm(&|p| p.y), z: mm(&|p| p.z - o.z) } }
}

/// Một tam giác còn thiếu khe 0,5 mm (cùng lọc + lấy mẫu như `day_mat::quet`, bỏ lọc `xet`).
pub struct Row {
    pub ti: usize,
    pub l: f32,
    pub thieu: f32,
    pub kmin: f32,
    pub vi: f32,
    pub kinh: f32,
    pub cao: f32,
    pub w: f32,
    pub cos_min: f32,
    pub thieu_sau: f32,
    pub vung: &'static str,
    pub q: Vec3,
}

impl Row {
    /// hq = hiệu quả nâng thử.
    pub fn hq(&self) -> f32 {
        1.0 - self.thieu_sau / self.thieu
    }
    /// "vong" (hq ≥ 0,7 và thiếu ≤ L²/300), "xuyen" (hq < 0,3 hoặc thiếu > L²/300), "giua".
    pub fn loai(&self) -> &'static str {
        if self.thieu > self.l * self.l / 0.3 { "xuyen" } else if self.hq() >= 0.7 { "vong" } else if self.hq() < 0.3 { "xuyen" } else { "giua" }
    }
    pub fn tsv(&self, id: &str) -> String {
        format!("{id}\t{}\t{:.2}\t{:.3}\t{:.3}\t{:.1}\t{:.1}\t{:.2}\t{:.4}\t{:.4}\t{:.3}\t{}\t{:.1}\t{:.1}\t{:.1}\n", self.ti, self.l * 1e3, self.thieu * 1e3, self.kmin * 1e3, self.vi, self.kinh, self.cao * 1e3, self.w, self.cos_min, self.thieu_sau * 1e3, self.vung, self.q.x * 1e3, self.q.y * 1e3, self.q.z * 1e3)
    }
}

pub const COT: &str = "id\tchi_so_tam\tL_mm\tthieu_mm\tkc_dinh_min_mm\tvi_do\tkinh_do\tcao_mm\tw_g9\tcos_min\tthieu_sau_thu_mm\tvung\tqx_mm\tqy_mm\tqz_mm\n";

pub fn quet_chan_doan(b: &Boi, x: &Ctx, dinh: &[Vec3], tam: &[[u32; 3]]) -> Vec<Row> {
    let mut ra = Vec::new();
    for (ti, t) in tam.iter().enumerate() {
        let v = t.map(|i| dinh[i as usize]);
        let l = v[0].distance(v[1]).max(v[1].distance(v[2])).max(v[2].distance(v[0]));
        let g = (v[0] + v[1] + v[2]) / 3.0;
        if !(l >= 0.008) { continue }
        let k = v.map(|p| b.kc.kc(p));
        let kmin = k[0].0.min(k[1].0).min(k[2].0);
        if k.iter().any(|q| !q.0.is_finite()) || kmin - l >= KHE { continue }
        let n = ((l / 0.010).ceil() as usize).clamp(2, 8);
        let (mut thap, mut sau) = (KHE, None);
        for p in mau(v[0], v[1], v[2], n) {
            let can = (0..3).map(|j| k[j].0 - p.distance(v[j])).fold(f32::MIN, f32::max);
            if can < thap {
                let d = b.kc.kc(p).0;
                if d < thap { thap = d; sau = Some(p) }
            }
        }
        let thieu = KHE - thap;
        let Some(p) = sau.filter(|_| thieu > 1e-5) else { continue };
        let (d, np) = b.kc.kc(p);
        let q = p - np * d;
        let cos_min = k.iter().map(|z| z.1.dot(np)).fold(f32::MAX, f32::min);
        let nv: Vec<Vec3> = (0..3).map(|j| v[j] + k[j].1 * thieu).collect();
        let m2 = mau(nv[0], nv[1], nv[2], n).iter().map(|s| b.kc.kc(*s).0).fold(f32::INFINITY, f32::min);
        let (r, h) = ((g - x.o).length(), (g - x.o) / (g - x.o).length());
        let (ra_, _, c) = b.bang.tra(h);
        let cao = r - ra_;
        let vi = h.y.clamp(-1.0, 1.0).acos().to_degrees();
        let pv = x.moc.phuong_vi(q);
        let (dq, tai) = (q - x.o, &x.tai);
        let vung = if dq.x.abs() >= tai.dx0 && q.y >= tai.y.0 && q.y <= tai.y.1 && dq.z >= tai.z.0 && dq.z <= tai.z.1 { "tai" }
            else if cao > 0.080 || q.y < x.moc.cam { "vai" }
            else if vi > 100.0 { "gay_co" }
            else if pv < 70.0 && q.y < x.moc.y_chan(pv) { "tran_mat" }
            else { "dinh_sau" };
        ra.push(Row { ti, l, thieu, kmin, vi, kinh: h.z.atan2(h.x).to_degrees(), cao, w: tron(0.040, 0.080, cao) * tron(0.60, 0.85, -h.y) * c, cos_min, thieu_sau: (KHE - m2).max(0.0), vung, q: dq });
    }
    ra
}
