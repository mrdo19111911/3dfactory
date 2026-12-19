//! DA-5.2 đợt 13 "vai 150°" (chỉ IN). `vai150_chan_doan`: tam giác bẹp/giãn, cạnh max/min theo vùng (nách/đỉnh vai/trước/
//! sau × thân/tay) và trọng số chính; V theo lát; tư thế cổng so với nhịp vai (`vai_150_chia_don`). `vai17_quet`: cổng P+N
//! cho #14, #16, `DE_XUAT_17`, quét `VAI17_RONG`/`VAI17_QUET`. `vai_loi_chan_doan`, `vai90_v_chan_doan`: lồi và V vai 90°.
//! Chạy: `cargo test -p xuong-do-da --release --test vai150_cd -- --ignored --nocapture --test-threads=1`.
mod chung_cong;

use chung_cong::{antonia, lbs};
use xuong_do_da::cong::cat::cat_nhan_vat;
use xuong_do_da::cong::{chay_cong_k, chuan_bi_vung, do_mot_o, gan_tu_the, CauHinhCong};
use xuong_do_da::gian::chi_tiet_gian;
use xuong_do_da::kieu::{CapCong, ChiSo, KetQuaCong, VungKhop};
use xuong_do_da::nen_o::{nguong_o_voi, BoNen};
use xuong_do_da::nguong::kiem;
use xuong_do_da::the_tich::the_tich_kin;
use xuong_do_da::tu_the_chuan::{tu_the, CachVai, TuTheChuan};
use xuong_do_da::vung::tam_doan;
use xuong_kieu::kieu::*;
use xuong_phu::kieu::XuongPhu;

/// Tên 8 vùng: (đỉnh vai | nách | trước | sau) × (thân t < 0 | tay t ≥ 0).
const VUNG: [&str; 8] = ["tren/than", "nach/than", "truoc/than", "sau/than", "tren/tay", "nach/tay", "truoc/tay", "sau/tay"];
/// Loại trọng số chính: cánh tay (cây con), xương phụ khớp vai (lớp Sua, cha = xương đòn), xương đòn, thân/khác.
const LOAI: [&str; 4] = ["canh_tay", "phu_vai", "don", "than"];

struct Hinh { c0: DVec3, a: DVec3, len: f64, up: DVec3, fr: DVec3 }

impl Hinh {
    fn moi(k: &BoKhung, phai: bool) -> (usize, Hinh) {
        let ben = |t: TenVrm| if phai { t.doi_ben() } else { t };
        let (i, j) = (k.vrm_xuong(ben(TenVrm::LeftUpperArm)).unwrap(), k.vrm_xuong(ben(TenVrm::LeftLowerArm)).unwrap());
        let (c0, c1) = (k.dau(i).as_dvec3(), k.dau(j).as_dvec3());
        let a = (c1 - c0).normalize();
        let up = (DVec3::Y - a * a.y).normalize();
        let fr = (DVec3::Z - a * a.z - up * up.z).normalize();
        (i, Hinh { c0, a, len: (c1 - c0).length(), up, fr })
    }
    /// (chỉ số vùng 0..8, t dọc trục theo dài cánh tay).
    fn vung(&self, p: DVec3) -> (usize, f64) {
        let d = p - self.c0;
        let (t, ru, rf) = (d.dot(self.a) / self.len, d.dot(self.up), d.dot(self.fr));
        let g = if ru.abs() >= rf.abs() { if ru > 0.0 { 0 } else { 1 } } else if rf > 0.0 { 2 } else { 3 };
        (g + if t < 0.0 { 0 } else { 4 }, t)
    }
}

/// Loại xương của mỗi xương khung (chỉ số `LOAI`).
fn loai_xuong(k: &BoKhung, i_tay: usize) -> Vec<usize> {
    let don = k.xuong[i_tay].cha;
    let mut cay = vec![false; k.so_xuong()];
    cay[i_tay] = true;
    for j in i_tay + 1..k.so_xuong() {
        cay[j] = k.xuong[j].cha.is_some_and(|c| cay[c]);
    }
    (0..k.so_xuong()).map(|j| {
        if cay[j] { 0 } else if Some(j) == don { 2 }
        else if k.xuong[j].cha == don && k.xuong[j].lop == LopXuong::Sua && k.xuong[j].ten.starts_with(&k.xuong[i_tay].ten) { 1 }
        else { 3 }
    }).collect()
}

fn loai_tam(nv: &NhanVat, loai: &[usize], t: &[u32; 3]) -> usize {
    let da = nv.da.as_ref().unwrap();
    let mut s = [0f64; 4];
    for &v in t {
        let (x, w) = da.hang(v as usize);
        x.iter().zip(w).for_each(|(&b, &w)| s[loai[b as usize]] += w as f64);
    }
    (0..4).max_by(|&a, &b| s[a].total_cmp(&s[b])).unwrap()
}

fn tam_dvec(dinh: &[Vec3], t: &[u32; 3]) -> [DVec3; 3] {
    t.map(|v| dinh[v as usize].as_dvec3())
}

/// In chẩn đoán một ô (tư thế `tt`, vùng cánh tay bên `phai`).
fn chan_doan(ten: &str, nv: &NhanVat, phu: &[Box<dyn XuongPhu>], tt: &TuTheChuan, phai: bool) {
    let (i, h) = Hinh::moi(&nv.khung, phai);
    let vk = VungKhop::moi(i);
    let (dinh, tg, mt) = gan_tu_the(nv, lbs(nv).as_ref(), phu, tt).expect("gắn tư thế");
    let vd = chuan_bi_vung(nv, &vk);
    let cs = do_mot_o(nv, &vd, &mt, &tg, &dinh);
    let vrm = if phai { "rightUpperArm" } else { "leftUpperArm" };
    let ng = nguong_o_voi(BoNen::V5, "vai_150", vrm, CapCong::P);
    let b = if phai { "R" } else { "L" };
    println!("DO {ten:14} {b} | V {:.3} bep {} gian2 {} cmin {:.3} cmax {:.2} lat {} xuyen {} | truot {:?}",
             cs.v_v0, cs.bep05, cs.gian2, cs.canh_min, cs.canh_max, cs.lat, cs.xuyen_them, kiem(&cs, &ng));
    let loai = loai_xuong(&nv.khung, i);
    let ct = chi_tiet_gian(&nv.dinh, &dinh, &vd.tam_nhom);
    let mut dem = [[0u32; 4]; 8]; // [tổng, bẹp, giãn, bẹp có loại != canh_tay]
    let mut loai_bep = [[0u32; 4]; 8];
    for (n, t) in vd.tam_nhom.iter().enumerate() {
        let p = tam_dvec(&nv.dinh, t);
        let (g, _) = h.vung((p[0] + p[1] + p[2]) / 3.0);
        dem[g][0] += 1;
        if ct.mat_na_bep[n] { dem[g][1] += 1; loai_bep[g][loai_tam(nv, &loai, t)] += 1; }
        if ct.mat_na_gian[n] { dem[g][2] += 1; }
    }
    for g in (0..8).filter(|&g| dem[g][1] + dem[g][2] > 0) {
        let lb: Vec<String> = (0..4).filter(|&l| loai_bep[g][l] > 0).map(|l| format!("{}:{}", LOAI[l], loai_bep[g][l])).collect();
        println!("   VUNG {:11} tam {:4} bep {:3} gian {:3} | bep theo w {}", VUNG[g], dem[g][0], dem[g][1], dem[g][2], lb.join(" "));
    }
    for (nhan, chon_max) in [("cmax", true), ("cmin", false)] {
        let it = ct.ti_le_canh.iter().enumerate().flat_map(|(n, c)| (0..3).map(move |e| (n, e, c[e])));
        let (n, e, r) = if chon_max { it.max_by(|a, b| a.2.total_cmp(&b.2)) } else { it.min_by(|a, b| a.2.total_cmp(&b.2)) }.unwrap();
        let t = vd.tam_nhom[n];
        let p = tam_dvec(&nv.dinh, &t);
        let (g, tt_) = h.vung((p[0] + p[1] + p[2]) / 3.0);
        let l0 = (p[e] - p[(e + 1) % 3]).length() * 1000.0;
        println!("   {nhan} {r:.2} tai {} t {tt_:.2} loai_w {} canh_nghi {l0:.1} mm -> {:.1} mm", VUNG[g], LOAI[loai_tam(nv, &loai, &t)], l0 * r);
    }
    in_v(nv, &h, i, &dinh, tg[i].w_axis.truncate().as_dvec3());
}

/// V theo lát dọc trục (mỗi lát đóng nắp riêng) và ΔV/V0 quy cho từng vùng (đóng góp có dấu quanh tâm khớp, không nắp).
fn in_v(nv: &NhanVat, h: &Hinh, i: usize, dinh: &[Vec3], c1: DVec3) {
    let lay = |tu: f32, den: f32| -> Vec<[u32; 3]> { tam_doan(nv, i, tu, den).iter().map(|&k| nv.tam[k as usize]).collect() };
    let tat = lay(-0.4, 0.4);
    let v0 = the_tich_kin(&nv.dinh, &tat);
    let lat: Vec<String> = [(-0.4, -0.2), (-0.2, 0.0), (0.0, 0.2), (0.2, 0.4)].iter().map(|&(a, b)| {
        let t = lay(a, b);
        let (x0, x1) = (the_tich_kin(&nv.dinh, &t), the_tich_kin(dinh, &t));
        format!("[{a:+.1},{b:+.1}] {:.3} (dV {:+.4})", x1 / x0.max(1e-30), (x1 - x0) / v0)
    }).collect();
    println!("   V lat: {}", lat.join(" | "));
    let mut dv = [0f64; 8];
    let det = |p: [DVec3; 3], o: DVec3| (p[0] - o).dot((p[1] - o).cross(p[2] - o)) / 6.0;
    for t in &tat {
        let (p0, p1) = (tam_dvec(&nv.dinh, t), tam_dvec(dinh, t));
        dv[h.vung((p0[0] + p0[1] + p0[2]) / 3.0).0] += det(p1, c1) - det(p0, h.c0);
    }
    let s: Vec<String> = (0..8).map(|g| format!("{} {:+.4}", VUNG[g], dv[g] / v0)).collect();
    println!("   dV/V0 theo vung (khong nap, tong {:+.4}): {}", dv.iter().sum::<f64>() / v0, s.join(" | "));
}

fn tu_the_nv(nv: &NhanVat, ten: &str) -> TuTheChuan {
    let mut t = tu_the(&nv.khung, ten, CachVai::KhongChiaDon).unwrap();
    t.tu_the.hinh = vec![0.0; nv.hinh.len()];
    t
}

/// Góc mức XƯƠNG của tư thế: nâng cánh tay so với buông (thế giới), góc cánh tay so với xương đòn (ổ chảo–cánh tay).
fn goc_xuong(nv: &NhanVat, tt: &TuTheChuan, phai: bool) -> String {
    let (i, _) = Hinh::moi(&nv.khung, phai);
    let j = nv.khung.vrm_xuong(if phai { TenVrm::RightLowerArm } else { TenVrm::LeftLowerArm }).unwrap();
    let don = nv.khung.xuong[i].cha.unwrap();
    let mut tg = Vec::new();
    the_gioi(&nv.khung, &tt.tu_the, &mut tg);
    let huong = |m: &[Mat4]| (m[j].w_axis.truncate() - m[i].w_axis.truncate()).as_dvec3().normalize();
    let nghi: Vec<Mat4> = nv.khung.xuong.iter().map(|x| x.nghi).collect();
    let (d0, d1) = (huong(&nghi), huong(&tg));
    let nang = |d: DVec3| d.angle_between(-DVec3::Y).to_degrees();
    let r_don = |m: &[Mat4]| DQuat::from_mat4(&m[don].as_dmat4()).normalize();
    let gh = (r_don(&tg).inverse() * d1).angle_between(r_don(&nghi).inverse() * d0).to_degrees();
    let dd = r_don(&tg).angle_between(r_don(&nghi)).to_degrees();
    format!("nang nghi {:.1} -> {:.1} | xuong don quay {dd:.1} | canh tay so voi don quay {gh:.1}", nang(d0), nang(d1))
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn vai150_chan_doan() {
    let (phu, khong, [nv14, nv16], nv0) = (xuong_phu::chuoi::mac_dinh(), Vec::<Box<dyn XuongPhu>>::new(), hai_nv(), cat_nhan_vat(&antonia(), 6));
    for phai in [false, true] {
        for ten in ["vai_150", "vai_150_chia_don", "vai_90"] {
            println!("XUONG {ten} {} | {}", if phai { "R" } else { "L" }, goc_xuong(&nv16, &tu_the_nv(&nv16, ten), phai));
        }
        chan_doan("khong_phu", &nv0, &khong, &tu_the_nv(&nv0, "vai_150"), phai);
        chan_doan("#14", &nv14, &phu, &tu_the_nv(&nv14, "vai_150"), phai);
        chan_doan("#16", &nv16, &phu, &tu_the_nv(&nv16, "vai_150"), phai);
        chan_doan("#16 chia_don", &nv16, &phu, &tu_the_nv(&nv16, "vai_150_chia_don"), phai);
        chan_doan("khong chia_don", &nv0, &khong, &tu_the_nv(&nv0, "vai_150_chia_don"), phai);
    }
}

// ---------------- Quét ứng viên #17 bằng đúng thước cổng P + N ----------------
const O_VAI: [(&str, &str); 4] = [("vai_90", "upper_arm.L"), ("vai_90", "upper_arm.R"), ("vai_150", "upper_arm.L"), ("vai_150", "upper_arm.R")];

/// (hướng xấu: +1 cao tệ, −1 thấp tệ, 0 xa 1 tệ; sàn; giá trị) — cùng luật "tệ hơn > 5 %" với `bang_16.rs`.
fn chi_so_so(c: &ChiSo) -> [(i8, f64, f64); 11] {
    [(0, 0.02, c.v_v0 as f64), (-1, 0.1, c.r_r0 as f64), (1, 1.0, c.lat as f64), (1, 1.0, c.xuyen_them as f64),
     (1, 1.0, c.nep_moi as f64), (1, 1.0, c.gian2 as f64), (1, 1.0, c.bep05 as f64), (1, 0.1, c.canh_max as f64),
     (-1, 0.1, c.canh_min as f64), (1, 1.0, c.loi_mm as f64), (-1, 1.0, c.lom_mm as f64)]
}
const TEN_CS: [&str; 11] = ["V", "r", "lat", "xuyen", "nep", "gian2", "bep05", "cmax", "cmin", "loi", "lom"];

fn te_hon(h: i8, san: f64, a: f64, b: f64) -> bool {
    let doi = (b - a).abs() > 0.01 * a.abs().max(b.abs()).max(1e-9) && (b - a).abs() > 1e-6;
    let (xa, xb, r) = if h == 0 { ((a - 1.0).abs(), (b - 1.0).abs(), (a - 1.0).abs().max(san)) } else { (a, b, a.abs().max(san)) };
    doi && (if h == 0 { xb - xa } else { h as f64 * (xb - xa) }) > 0.05 * r
}

/// So `b` với nền `a` (#14): (số đạt, ô trượt mới, (ô, chỉ số) tệ hơn > 5 %).
fn so(a: &KetQuaCong, b: &KetQuaCong) -> (usize, Vec<String>, Vec<String>) {
    let mut moi = Vec::new();
    let mut te = Vec::new();
    for (x, y) in a.o.iter().zip(&b.o) {
        if x.truot.is_empty() && !y.truot.is_empty() { moi.push(format!("{}/{}{:?}", x.tu_the, x.vung, y.truot)); }
        let (ca, cb) = (chi_so_so(&x.chi_so), chi_so_so(&y.chi_so));
        for j in (0..11).filter(|&j| te_hon(ca[j].0, ca[j].1, ca[j].2, cb[j].2)) {
            te.push(format!("{}/{}:{} {:.3}->{:.3}", x.tu_the, x.vung, TEN_CS[j], ca[j].2, cb[j].2));
        }
    }
    (b.o.iter().filter(|o| o.truot.is_empty()).count(), moi, te)
}

fn in_bien_the(ten: &str, nv: &NhanVat, n14: &[KetQuaCong; 2]) {
    let phu = xuong_phu::chuoi::mac_dinh();
    let kq = [CapCong::P, CapCong::N].map(|c| chay_cong_k(nv, &lbs, &phu, c, &CauHinhCong::default()));
    for (i, cap) in ["P", "N"].iter().enumerate() {
        let (d, moi, te) = so(&n14[i], &kq[i]);
        println!("Q {ten:22} {cap} {d}/67 | lech_TP {:.3} | cat_k_w {:?} | truot_moi {} {:?} | te_hon5 {} {:?}", kq[i].chung.lech_trai_phai_mm,
                 kq[i].chung.cat_k.as_ref().map(|c| c.w_cat_max), moi.len(), moi, te.len(), te);
    }
    for (t, v) in O_VAI {
        let o = kq[0].o.iter().find(|o| o.tu_the == t && o.vung == v).unwrap();
        let c = &o.chi_so;
        println!("   {t}/{v} V {:.3} bep {} gian2 {} cmin {:.3} cmax {:.2} loi {:.2} lom {:.2} | P {:?}", c.v_v0, c.bep05, c.gian2,
                 c.canh_min, c.canh_max, c.loi_mm, c.lom_mm, o.truot);
    }
}

/// `VAI17_QUET="α,β,γ;…"` (mặc định một bộ nhỏ); `VAI17_TOAN=1` → giải K toàn thân thay vì đoạn chi.
#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn vai17_quet() {
    use xuong_phu::can::CachCan;
    let goc = antonia();
    let phu = xuong_phu::chuoi::mac_dinh();
    let nv14 = xuong_phu::cau_hinh::them_mac_dinh(&goc).unwrap();
    let n14 = [CapCong::P, CapCong::N].map(|c| chay_cong_k(&nv14, &lbs, &phu, c, &CauHinhCong::default()));
    in_bien_the("#14", &nv14, &n14);
    let nv16 = xuong_phu::cau_hinh_16::them_theo_16(&goc, &xuong_phu::cau_hinh_16::DE_XUAT_16).unwrap();
    in_bien_the("#16", &nv16, &n14);
    let d17 = xuong_phu::cau_hinh_17::them_theo_17(&goc, &xuong_phu::cau_hinh_17::DE_XUAT_17).unwrap();
    in_bien_the("DE_XUAT_17", &d17, &n14);
    for r in std::env::var("VAI17_RONG").unwrap_or_default().split(',').filter_map(|x| x.trim().parse::<f64>().ok()) {
        for doan in [false, true] {
            let co_so = xuong_phu::cau_hinh::CauHinhPhu { rong_cau: r, ..Default::default() };
            let ch = xuong_phu::cau_hinh_16::CauHinhPhu16 { co_so, doi_xung: false, k_doan_chi: doan };
            in_bien_the(&format!("rong_cau {r} doan {doan}"), &xuong_phu::cau_hinh_16::them_theo_16(&goc, &ch).unwrap(), &n14);
        }
    }
    let ds = std::env::var("VAI17_QUET").unwrap_or_else(|_| "0,0,1;0,0.5,1;-0.5,0.5,1;0,0,2".into());
    let cach = if std::env::var("VAI17_TOAN").is_ok() { CachCan::ToanThan } else { CachCan::DoanChi };
    for h in ds.split(';').filter(|s| !s.trim().is_empty()) {
        let v: Vec<f64> = h.split(',').map(|x| x.trim().parse().unwrap()).collect();
        let nv = xuong_phu::cau_hinh_17::dat_hinh_cau(&nv16, [v[0], v[1], v[2]], 0.10, cach).unwrap();
        in_bien_the(&format!("hinh {h} {cach:?}"), &nv, &n14);
    }
}

/// (#14, #16) đã cắt k = 6.
fn hai_nv() -> [NhanVat; 2] {
    let goc = antonia();
    [xuong_phu::cau_hinh::them_mac_dinh(&goc).unwrap(), xuong_phu::cau_hinh_16::them_theo_16(&goc, &xuong_phu::cau_hinh_16::DE_XUAT_16).unwrap()]
        .map(|nv| cat_nhan_vat(&nv, 6))
}

/// Lồi: đỉnh có r1 − r0 lớn nhất (vùng, t, loại trọng số chính) + số đỉnh vượt `nguong` mm theo vùng — #14 và #16.
#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn vai_loi_chan_doan() {
    let (phu, [nv14, nv16]) = (xuong_phu::chuoi::mac_dinh(), hai_nv());
    for (tt, phai, nguong) in [("vai_90", false, 3.25), ("vai_90", true, 0.63), ("vai_150", true, 2.21)] {
        for (ten, nv) in [("#14", &nv14), ("#16", &nv16)] {
            let (i, h) = Hinh::moi(&nv.khung, phai);
            let (dinh, tg, _) = gan_tu_the(nv, lbs(nv).as_ref(), &phu, &tu_the_nv(nv, tt)).unwrap();
            let vd = chuan_bi_vung(nv, &VungKhop::moi(i));
            let (c0, c1) = (vd.tam_nghi.as_dvec3(), tg[i].w_axis.truncate().as_dvec3());
            let loai = loai_xuong(&nv.khung, i);
            let da = nv.da.as_ref().unwrap();
            let lv = |v: usize| { let (x, w) = da.hang(v); let mut s = [0f64; 4];
                x.iter().zip(w).for_each(|(&b, &w)| s[loai[b as usize]] += w as f64); (0..4).max_by(|&a, &b| s[a].total_cmp(&s[b])).unwrap() };
            let mut dem = [0u32; 8];
            let mut best = (f64::MIN, 0usize);
            for &v in &vd.dinh_mom {
                let v = v as usize;
                let p0 = nv.dinh[v].as_dvec3();
                let r0 = (p0 - c0).length();
                if r0 >= vd.ban_kinh_mom as f64 { continue; }
                let d = ((dinh[v].as_dvec3() - c1).length() - r0) * 1000.0;
                if d > nguong { dem[h.vung(p0).0] += 1; }
                if d > best.0 { best = (d, v); }
            }
            let (g, t) = h.vung(nv.dinh[best.1].as_dvec3());
            let ds: Vec<String> = (0..8).filter(|&g| dem[g] > 0).map(|g| format!("{}:{}", VUNG[g], dem[g])).collect();
            println!("LOI {tt} {} {ten} max {:.2} mm tai {} t {t:.2} w {} | dinh > {nguong} mm: {}", if phai { "R" } else { "L" },
                     best.0, VUNG[g], LOAI[lv(best.1)], ds.join(" "));
        }
    }
}

/// Vai 90°: V có nắp (cổng) so với ΔV không nắp theo vùng — #14 và #16.
#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn vai90_v_chan_doan() {
    let (phu, [nv14, nv16]) = (xuong_phu::chuoi::mac_dinh(), hai_nv());
    for (phai, (ten, nv)) in [false, true].into_iter().flat_map(|p| [(p, ("90 #14", &nv14)), (p, ("90 #16", &nv16))]) {
        chan_doan(ten, nv, &phu, &tu_the_nv(nv, "vai_90"), phai);
    }
}
