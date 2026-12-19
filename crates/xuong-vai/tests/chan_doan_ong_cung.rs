//! Chẩn đoán NỞ ỐNG mảnh Cứng (lượt 7, 2026-12-16, `ke_hoach/bao_cao/no_ong_cung_2026-12-16.md`): đúng lời gọi app
//! như `chan_doan_hong_hinh` (thân `MayHinh` dáng nghỉ, `KcHop::moi(.., 1e-6)`, `mac_nghi_co_da`), CHỈ 3 bộ chuẩn.
//! In mỗi mảnh Cứng và từng mảnh rời của nó: cạnh giãn > 2× (định nghĩa `chan_doan_hong_hinh`: so GLB thô đã co,
//! dài sau > 2·dài gốc + 2 mm), p50/p95 |kc| (mm), số đỉnh xuyên (kc < 0) và độ xuyên sâu nhất (mm), tâm mảnh rời.
//! Xuất OBJ `_thu/vai/lech_ao/anh/luot7_ong/<bo>_<NHAN>.obj` + `than.obj`.
//! Chạy: `bash xuong/_thu/vai/cargo_2khe.sh test --offline -p xuong-vai --release --test chan_doan_ong_cung -- --ignored --nocapture`.

mod chung_that;
mod chung_vua;

use chung_that::kho::KhoThat;
use std::fmt::Write as _;
use std::sync::Arc;
use xuong_kieu::kieu::{MayHinhNguoi, TuyChonDung};
use xuong_va_cham::kc_hop::KcHop;
use xuong_vai::kieu::{BoDo, LoaiManh, ThanMac, TruongKc, Vec3};
use xuong_vai::mac_nghi::mac_nghi_co_da;

/// (p50 mm, p95 mm, số đỉnh kc < 0, xuyên sâu nhất mm).
fn so_kc(d: &[Vec3], kc: &dyn TruongKc) -> (f32, f32, usize, f32) {
    let v: Vec<f32> = d.iter().map(|p| kc.kc(*p).0).filter(|x| x.is_finite()).collect();
    if v.is_empty() {
        return (f32::NAN, f32::NAN, 0, 0.0);
    }
    let xuyen = v.iter().filter(|x| **x < 0.0).count();
    let sau = -v.iter().copied().fold(0.0f32, f32::min) * 1e3;
    let mut a: Vec<f32> = v.iter().map(|x| x.abs()).collect();
    a.sort_by(f32::total_cmp);
    let q = |f: f32| a[((a.len() - 1) as f32 * f) as usize] * 1e3;
    (q(0.5), q(0.95), xuyen, sau)
}

fn obj(bo: &BoDo) -> String {
    let (mut s, mut off) = (String::new(), 1usize);
    for m in &bo.manh {
        let _ = writeln!(s, "o {}", m.ten.split('|').next().unwrap_or(&m.ten));
        m.dinh.iter().for_each(|p| { let _ = writeln!(s, "v {} {} {}", p.x, p.y, p.z); });
        m.tam.iter().for_each(|f| { let _ = writeln!(s, "f {} {} {}", f[0] as usize + off, f[1] as usize + off, f[2] as usize + off); });
        off += m.dinh.len();
    }
    s
}

#[test]
#[ignore = "chẩn đoán nở ống: cần Antonia + quan_ao thật"]
fn chan_doan_ong_cung() {
    let goc = chung_vua::goc_du_an();
    let ncm = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let may = xuong_nguon::kieu::MayHinh::moi(Arc::new(ncm));
    let nv = may.dung_nhan_vat(&TuyChonDung::default()).expect("dựng");
    let mut dinh_nghi = Vec::new();
    may.luoi_nghi(&mut dinh_nghi);
    let kc = KcHop::moi(&dinh_nghi, &nv.tam, 1e-6);
    let than = ThanMac { dinh: &dinh_nghi, tam: &nv.tam, khung: &nv.khung, da: nv.da.as_ref().expect("da"), moc: &[] };
    let nhan = std::env::var("NHAN").unwrap_or_else(|_| "hien_tai".into());
    let ra = chung_that::thu_muc_ra().join("lech_ao").join("anh").join("luot7_ong");
    std::fs::create_dir_all(&ra).expect("tạo luot7_ong");
    let than_bo = BoDo { manh: vec![xuong_vai::kieu::Manh { ten: "than".into(), dinh: dinh_nghi.clone(), tam: nv.tam.clone(), ..Default::default() }], ..Default::default() };
    std::fs::write(ra.join("than.obj"), obj(&than_bo)).expect("ghi thân");
    let kho = KhoThat::mo();
    for b in ["vay_xanh_mu", "do_chien", "bo_cong_so"] {
        let (mut bo, cao) = kho.nap(b).expect("nạp");
        bo.ten = b.into();
        let s = xuong_vai::vua_dang::ti_le_cao(&than, cao);
        let t0 = std::time::Instant::now();
        let (moi, hong) = mac_nghi_co_da(bo.clone(), &than, &kc, cao);
        let tg = t0.elapsed().as_secs_f32();
        let (dv, dr) = (bo.manh.iter().map(|m| m.dinh.len()).sum::<usize>(), moi.manh.iter().map(|m| m.dinh.len()).sum::<usize>());
        let (tv, tr) = (bo.manh.iter().map(|m| m.tam.len()).sum::<usize>(), moi.manh.iter().map(|m| m.tam.len()).sum::<usize>());
        println!("\n===== {b}: {tg:.1} s, mảnh {}/{}, đỉnh {dr}/{dv}, tam giác {tr}/{tv}, loại {hong:?}", moi.manh.len(), bo.manh.len());
        for m in &moi.manh {
            let g = bo.manh.iter().find(|g| g.ten == m.ten).expect("mảnh gốc");
            let tho: Vec<Vec3> = g.dinh.iter().map(|p| *p * s).collect();
            let gian_cua = |ids: Option<&[bool]>| {
                let mut n = 0usize;
                for f in &m.tam {
                    if ids.is_some_and(|c| !c[f[0] as usize]) {
                        continue;
                    }
                    for e in 0..3 {
                        let (i, j) = (f[e] as usize, f[(e + 1) % 3] as usize);
                        n += ((m.dinh[i] - m.dinh[j]).length() > 2.0 * (tho[i] - tho[j]).length() + 0.002) as usize;
                    }
                }
                n
            };
            let k = so_kc(&m.dinh, &kc);
            println!("  [{:?}] {:<34} đỉnh {:>5} giãn>2x {:>4} | p50/p95 {:6.1}/{:6.1} mm | xuyên {:>4} đỉnh, sâu {:.1} mm", m.loai, m.ten, m.dinh.len(), gian_cua(None), k.0, k.1, k.2, k.3);
            if m.loai != LoaiManh::Cung {
                continue;
            }
            let (nhan_roi, so) = xuong_vai::cung_xuong::manh_roi(&tho, &m.tam);
            for c in 0..so as u32 {
                let co: Vec<bool> = nhan_roi.iter().map(|&x| x == c).collect();
                let d: Vec<Vec3> = m.dinh.iter().zip(&co).filter(|x| *x.1).map(|x| *x.0).collect();
                if d.len() < 20 {
                    continue;
                }
                let tam = d.iter().fold(Vec3::ZERO, |a, p| a + *p) / d.len() as f32;
                let kr = so_kc(&d, &kc);
                println!("      rời {c:>2}: {:>5} đỉnh, tâm ({:.3}, {:.3}, {:.3}) giãn>2x {:>4} | p50/p95 {:6.1}/{:6.1} | xuyên {:>4}, sâu {:.1} mm", d.len(), tam.x, tam.y, tam.z, gian_cua(Some(&co)), kr.0, kr.1, kr.2, kr.3);
            }
        }
        std::fs::write(ra.join(format!("{b}_{nhan}.obj")), obj(&moi)).expect("ghi ra");
    }
}

/// Tách gốc lùi `ba_bo` (2026-12-16): đầu ra `mac_nghi` của bo_cong_so → `CungTheo` của mảnh Cứng đặt lại lên CHÍNH thân
/// nghỉ (như `ba_bo` ở tư thế gần nghỉ) → in đẩy tối đa; rồi dời riêng các đỉnh giày còn trong thân > 5 mm ra mặt da
/// (+1 mm) và đo lại. Chạy: `... --test chan_doan_ong_cung chan_doan_ong_day -- --ignored --nocapture`.
#[test]
#[ignore = "chẩn đoán: cần Antonia + quan_ao thật"]
fn chan_doan_ong_day() {
    use xuong_va_cham::kc_luoi::KcLuoi;
    use xuong_vai::cung_theo::{CungTheo, ThamSoCung};
    let t = chung_that::than_bat_buoc();
    let than = chung_vua::mac(&t.nv);
    let kcl = KcLuoi::moi(than.dinh, than.tam);
    let (bo, cao) = KhoThat::mo().nap("bo_cong_so").expect("nạp");
    let (moi, _) = xuong_vai::mac_nghi::mac_nghi(bo, &than, &t.kc, cao);
    for m in moi.manh.iter().filter(|m| m.loai == LoaiManh::Cung) {
        let do_day = |d: &[Vec3]| {
            let ct = CungTheo::moi(d, &m.tam, than.dinh, than.tam, &kcl, ThamSoCung::default());
            let mut ra = Vec::new();
            let kq = ct.dat(than.dinh, &kcl, &mut ra);
            (kq.doi_day_max * 1e3, kq.con_duoi)
        };
        let sau: Vec<(usize, f32)> = m.dinh.iter().enumerate().map(|(i, p)| (i, kcl.kc(*p).0)).filter(|x| x.1 < -0.005).collect();
        println!("{}: đỉnh trong thân > 5 mm: {:?}", m.ten, sau.iter().map(|(i, d)| (*i, m.dinh[*i], d * 1e3)).collect::<Vec<_>>());
        println!("  đẩy tối đa CungTheo (nghỉ): {:?} mm/còn dưới", do_day(&m.dinh));
        let mut d2 = m.dinh.clone();
        for &(i, _) in &sau {
            let (d, n) = kcl.kc(d2[i]);
            d2[i] += n * (0.001 - d);
        }
        println!("  sau khi dời riêng {} đỉnh ra da: {:?} mm/còn dưới", sau.len(), do_day(&d2));
    }
}
