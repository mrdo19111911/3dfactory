//! Chẩn đoán "chân phía xa mất quần/giày" của Đồ chiến khi Đi bộ: đo từng mảnh lưới app đưa lên vẽ (tên, đỉnh, hộp,
//! bên, xương trội), thứ tự da gộp, LBS ở khung đi bộ (khoảng cách ủng–bàn chân, NaN), % đỉnh nằm trong thân từng chân.
//! Không assert; `#[ignore]`.
use std::path::PathBuf;
use xuong_app::ghep::da::chuan_bi;
use xuong_app::ghep::dong::lay_mau_tu_the;
use xuong_app::ghep::dong_clip::KhoClipDong;
use xuong_app::ghep::vai_that::KhoVaiThat;
use xuong_app::kieu_ghep::{CachGan, KhoClip, KhoVai};
use xuong_kieu::kieu::{lbs_dinh, ma_tran_da, sang_hoat_anh, the_gioi, Da, Mat4, TenVrm, TuyChonDung, Vec3};
use xuong_va_cham::kc_hop::KcHop;
use xuong_va_cham::kieu::TruongKc;

fn dom(d: &Da, i: usize) -> u32 {
    let (xs, ws) = d.hang(i);
    xs.iter().zip(ws).max_by(|a, b| a.1.total_cmp(b.1)).map(|x| *x.0).unwrap_or(0)
}

fn tam(p: &[Vec3]) -> Vec3 {
    p.iter().fold(Vec3::ZERO, |s, x| s + *x) / p.len().max(1) as f32
}

#[test]
#[ignore = "chẩn đoán chân xa: cần Antonia + quan_ao thật"]
fn chan_doan_chan_xa() {
    let goc = std::env::var_os("SP4_GOC").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"D:\single-person-v4"));
    let n = xuong_app::ghep::nguon_tu_tep(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let nv = n.may_nguoi.dung_nhan_vat(&TuyChonDung::default()).expect("dựng nhân vật");
    let mut nghi = Vec::new();
    n.may_nguoi.luoi_nghi(&mut nghi);
    let mut kho = KhoVaiThat::moi(goc.clone());
    let id = "do_chien";
    let l = kho.mac(id, &nv, &nghi, false).expect("mặc");
    let da = kho.da(id).expect("da gộp");
    let bo = kho.bo_da_mac(id).expect("bộ");
    println!("lưới: {} đỉnh, {} tam giác; da gộp {} đỉnh; tổng mảnh {}", l.vi_tri.len(), l.tam.len(), da.so_dinh(), bo.manh.len());
    let ten_x = |b: u32| nv.khung.xuong[b as usize].ten.clone();
    let mut dau = Vec::new();
    let mut d0 = 0usize;
    println!("--- MẢNH (tên | loại | đỉnh | x<0/x>0 | hộp min..max | tâm | xương trội | da khớp gộp?)");
    for m in &bo.manh {
        let k = m.dinh.len();
        let (lo, hi) = m.dinh.iter().fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(a, b), p| (a.min(*p), b.max(*p)));
        let (tr, ph) = (m.dinh.iter().filter(|p| p.x < 0.0).count(), m.dinh.iter().filter(|p| p.x > 0.0).count());
        let mut dem = std::collections::BTreeMap::new();
        if let Some(md) = &m.da {
            for i in 0..k {
                *dem.entry(ten_x(dom(md, i))).or_insert(0usize) += 1;
            }
        }
        let mut tv: Vec<_> = dem.into_iter().collect();
        tv.sort_by(|a, b| b.1.cmp(&a.1));
        let khop = m.da.as_ref().is_some_and(|md| md.con_tro.len() == k + 1 && (0..k).all(|i| md.hang(i) == da.hang(d0 + i)));
        println!("{:<14} {:?} n={:<6} x<0:{:<5} x>0:{:<5} {:.2?}..{:.2?} tâm {:.2?} {:?} khớp={}", m.ten, m.loai, k, tr, ph, lo, hi, tam(&m.dinh), &tv[..tv.len().min(3)], khop);
        dau.push(d0);
        d0 += k;
    }
    // Đi bộ.
    let mut kc = KhoClipDong::moi(Some(&nv.khung));
    let ten = kc.danh_muc().into_iter().find(|c| (c.dai - 1.07).abs() < 0.02).expect("clip đi bộ").ten;
    let cd = kc.chuyen_dong(&ten, &nv).expect("clip");
    let ha = sang_hoat_anh(&nv, &cd);
    let (fl, fr) = (nv.khung.vrm_xuong(TenVrm::LeftFoot).unwrap(), nv.khung.vrm_xuong(TenVrm::RightFoot).unwrap());
    println!("--- clip {ten}; foot.L = {} (x nghỉ {:.3}), foot.R = {} (x nghỉ {:.3})", nv.khung.xuong[fl].ten, nv.khung.dau(fl).x, nv.khung.xuong[fr].ten, nv.khung.dau(fr).x);
    let gan = chuan_bi(CachGan::Lbs, &nv);
    for t in [0.0f32, 0.25, 0.5, 0.75] {
        let tt = lay_mau_tu_the(&nv, Some(&ha), t);
        let (mut tg, mut mtd): (Vec<Mat4>, Vec<Mat4>) = (Vec::new(), Vec::new());
        the_gioi(&nv.khung, &tt, &mut tg);
        ma_tran_da(&nv.khung, &tg, &mut mtd);
        let mut ra = Vec::new();
        lbs_dinh(&l.vi_tri, &da, &mtd, &mut ra);
        let mut than = vec![Vec3::ZERO; nv.dinh.len()];
        gan.bo.gan(&mtd, &nghi, &mut than);
        let kct = KcHop::moi(&than, &nv.tam, 1e-6);
        let pl = mtd[fl].transform_point3(nv.khung.dau(fl));
        let pr = mtd[fr].transform_point3(nv.khung.dau(fr));
        let xxau = ra.iter().filter(|p| !p.is_finite()).count();
        println!("=== t={t}: NaN/inf {xxau}; foot.L {pl:.2?} foot.R {pr:.2?}");
        for (i, m) in bo.manh.iter().enumerate() {
            let k = m.dinh.len();
            let s = &ra[dau[i]..dau[i] + k];
            let c = tam(s);
            let xa = s.iter().zip(&m.dinh).map(|(a, b)| (*a - *b).length()).fold(0.0f32, f32::max);
            let trong = |f: &dyn Fn(&Vec3) -> bool| {
                let v: Vec<_> = s.iter().filter(|p| f(p)).collect();
                if v.is_empty() { (0, 0.0) } else { (v.len(), 100.0 * v.iter().filter(|p| kct.kc(***p).0 < 0.0).count() as f32 / v.len() as f32) }
            };
            let (nt, pt) = trong(&|p| p.x < c.x - 1e-4 || p.x < 0.0);
            let (np, pp) = trong(&|p| p.x >= 0.0);
            println!("  {:<14} tâm {:.2?} d(L)={:.3} d(R)={:.3} dời max {:.2} | trong thân: x<0 {nt} đ {pt:.0}% ; x>0 {np} đ {pp:.0}%", m.ten, c, (c - pl).length(), (c - pr).length(), xa);
        }
    }
    // ---- Đường mô phỏng (Áo đung đưa BẬT): AoNhanh như app (`dung` + `buoc` + `ghi`), mỗi khung một bước DT. ----
    use xuong_vai::ao_nhanh::{AoNhanh, BoRong};
    use xuong_vai::kieu::ThanMac;
    use xuong_vai::mac_khung::DT;
    let tm = ThanMac { dinh: &nghi, tam: &nv.tam, khung: &nv.khung, da: nv.da.as_ref().unwrap(), moc: &[] };
    let mut ao = AoNhanh::moi(&bo, &tm);
    ao.bat_mo_phong(BoRong::moi(&bo, &tm));
    println!("--- MÔ PHỎNG: mảnh ghi_de = {:?}", ao.ghi_de().iter().map(|&i| &bo.manh[i].ten).collect::<Vec<_>>());
    let mut cur = l.vi_tri.clone();
    for k in 0..360u32 {
        let t = (k as f32 * DT) % 1.07;
        let tt = lay_mau_tu_the(&nv, Some(&ha), t);
        let (mut tg, mut mtd): (Vec<Mat4>, Vec<Mat4>) = (Vec::new(), Vec::new());
        the_gioi(&nv.khung, &tt, &mut tg);
        ma_tran_da(&nv.khung, &tg, &mut mtd);
        let mut lbs = Vec::new();
        lbs_dinh(&l.vi_tri, &da, &mtd, &mut lbs);
        cur.clone_from(&lbs);
        for (i, d) in ao.buoc(&mtd, DT) {
            cur[dau[i]..dau[i] + d.len()].copy_from_slice(d);
        }
        if k % 40 != 39 { continue }
        let mut than = vec![Vec3::ZERO; nv.dinh.len()];
        gan.bo.gan(&mtd, &nghi, &mut than);
        let kct = KcHop::moi(&than, &nv.tam, 1e-6);
        let fp = |b: usize| mtd[b].transform_point3(nv.khung.dau(b));
        println!("=== MP khung {k} t={t:.2}: NaN {}", cur.iter().filter(|p| !p.is_finite()).count());
        for (i, m) in bo.manh.iter().enumerate() {
            let n = m.dinh.len();
            let (a, b) = (&cur[dau[i]..dau[i] + n], &lbs[dau[i]..dau[i] + n]);
            let dl = a.iter().zip(b).map(|(x, y)| (*x - *y).length()).fold(0.0f32, f32::max);
            let ten = &m.ten;
            if !(ten.contains("stocking") || ten.contains("Object_19") || dl > 1e-5) { continue }
            for (nhan, f) in [("R(x<0)", true), ("L(x>0)", false)] {
                let ids: Vec<usize> = (0..n).filter(|&j| (m.dinh[j].x < 0.0) == f).collect();
                if ids.is_empty() { continue }
                let s: Vec<Vec3> = ids.iter().map(|&j| a[j]).collect();
                let c = tam(&s);
                let trong = 100.0 * s.iter().filter(|p| kct.kc(**p).0 < 0.0).count() as f32 / s.len() as f32;
                let foot = if f { fp(fr) } else { fp(fl) };
                let dm = ids.iter().map(|&j| (a[j] - b[j]).length()).fold(0.0f32, f32::max);
                println!("  {:<14} {nhan} n={:<5} tâm-foot {:.3} y_tâm {:.2} trong thân {trong:.0}% dời so LBS max {dm:.3}", ten, s.len(), (c - foot).length(), c.y);
            }
        }
    }
}
