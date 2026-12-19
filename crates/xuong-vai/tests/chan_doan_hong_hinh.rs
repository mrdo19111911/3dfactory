//! Chẩn đoán "áo hỏng hình trong app" (2026-12-15, `ke_hoach/bao_cao/chan_doan_hong_hinh_2026-12-15.md`): TÁI HIỆN
//! đúng lời gọi app (`xuong-app/src/ghep/vai_that.rs`): thân = `MayHinh` (dung_nhan_vat + luoi_nghi, như app), `cao`
//! từ `_ket_qua.json`, `KcHop::moi(dinh_nghi, tam, 1e-6)`, gọi `mac_nghi_co_da`. In từng bộ: mảnh/đỉnh/tam giác giữ
//! lại / tổng, lý do loại (số đo so ngưỡng), p50/p95 |kc| và % đỉnh > 5 mm trên mảnh GIỮ và trên CẢ bộ (mảnh bị loại
//! đo ở chỗ trước lọc), độ dời của bước vừa dáng, cạnh biên. Xuất OBJ `_thu/vai/lech_ao/anh/luot3/<bo>_<NHAN>.obj`
//! (`NHAN` = biến môi trường `NHAN`, mặc định "hien_tai") + `<bo>_nguon.obj` (chỉ co theo chiều cao) + `than.obj`.
//! Chạy: `bash xuong/_thu/vai/cargo_2khe.sh test --offline -p xuong-vai --release --test chan_doan_hong_hinh -- --ignored --nocapture`.

mod chung_that;
mod chung_vua;

use chung_that::kho::KhoThat;
use std::fmt::Write as _;
use std::sync::Arc;
use xuong_kieu::kieu::{MayHinhNguoi, TuyChonDung};
use xuong_va_cham::kc_hop::KcHop;
use xuong_vai::can_cung::can_ca_bo;
use xuong_vai::kiem_dau_vao::do_lech;
use xuong_vai::kieu::{BoDo, ThanMac, TruongKc, Vec3};
use xuong_vai::mac_nghi::mac_nghi_co_da;
use xuong_vai::phan_loai_manh::phan_loai_bo;
use xuong_vai::vua_dang::ti_le_cao;

/// (p50 mm, p95 mm, % đỉnh |kc| > 5 mm, % đỉnh trong thân) của |kc| có dấu.
fn so_kc(d: &[Vec3], kc: &dyn TruongKc) -> (f32, f32, f32, f32) {
    let mut v: Vec<f32> = d.iter().map(|p| kc.kc(*p).0).filter(|x| x.is_finite()).collect();
    if v.is_empty() {
        return (f32::NAN, f32::NAN, f32::NAN, f32::NAN);
    }
    let n = v.len() as f32;
    let (xa, trong) = (v.iter().filter(|x| x.abs() > 0.005).count() as f32, v.iter().filter(|x| **x < 0.0).count() as f32);
    v.iter_mut().for_each(|x| *x = x.abs());
    v.sort_by(f32::total_cmp);
    let q = |f: f32| v[((v.len() - 1) as f32 * f) as usize] * 1e3;
    (q(0.5), q(0.95), 100.0 * xa / n, 100.0 * trong / n)
}

/// Số cạnh biên (thuộc đúng 1 tam giác) / tổng cạnh.
fn canh_bien(tam: &[[u32; 3]]) -> (usize, usize) {
    let mut c: Vec<(u32, u32)> = tam.iter().flat_map(|t| (0..3).map(move |k| (t[k].min(t[(k + 1) % 3]), t[k].max(t[(k + 1) % 3])))).collect();
    c.sort_unstable();
    let (mut bien, mut tong, mut i) = (0, 0, 0);
    while i < c.len() {
        let mut j = i;
        while j < c.len() && c[j] == c[i] {
            j += 1;
        }
        tong += 1;
        bien += (j - i == 1) as usize;
        i = j;
    }
    (bien, tong)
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
#[ignore = "chẩn đoán hỏng hình: cần Antonia + quan_ao thật"]
fn chan_doan_hong_hinh() {
    let goc = chung_vua::goc_du_an();
    let ncm = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let may = xuong_nguon::kieu::MayHinh::moi(Arc::new(ncm));
    let nv = may.dung_nhan_vat(&TuyChonDung::default()).expect("dựng");
    let mut dinh_nghi = Vec::new();
    may.luoi_nghi(&mut dinh_nghi);
    let mien = chung_that::than_bat_buoc();
    let lech = dinh_nghi.iter().zip(&mien.nv.dinh).map(|(a, b)| (*a - *b).length()).fold(0.0f32, f32::max);
    println!("THÂN app-like {} đỉnh vs thân miền (tu_newcharmorph) {} đỉnh: lệch max {:.3} mm; tam giác {} vs {}", dinh_nghi.len(), mien.nv.dinh.len(), lech * 1e3, nv.tam.len(), mien.nv.tam.len());
    let kc = KcHop::moi(&dinh_nghi, &nv.tam, 1e-6);
    let than = ThanMac { dinh: &dinh_nghi, tam: &nv.tam, khung: &nv.khung, da: nv.da.as_ref().expect("da"), moc: &[] };
    let nhan = std::env::var("NHAN").unwrap_or_else(|_| "hien_tai".into());
    let ra = chung_that::thu_muc_ra().join("lech_ao").join("anh").join("luot3");
    std::fs::create_dir_all(&ra).expect("tạo luot3");
    std::fs::write(ra.join("than.obj"), obj(&BoDo { manh: vec![xuong_vai::kieu::Manh { ten: "than".into(), dinh: dinh_nghi.clone(), tam: nv.tam.clone(), ..Default::default() }], ..Default::default() })).expect("ghi thân");
    let kho = KhoThat::mo();
    for b in ["vay_xanh_mu", "do_chien", "bo_cong_so"] {
        let (mut bo, cao) = kho.nap(b).expect("nạp");
        bo.ten = b.into();
        let t0 = std::time::Instant::now();
        // Trước lọc (như mac_nghi tới trước loc_manh_hong, không căn giày): để đo mảnh bị loại ở đúng chỗ của nó.
        let mut truoc = bo.clone();
        let san = dinh_nghi.iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
        let s = ti_le_cao(&than, cao);
        let mut nguon = bo.clone();
        nguon.manh.iter_mut().flat_map(|m| m.dinh.iter_mut()).for_each(|p| *p *= s);
        std::fs::write(ra.join(format!("{b}_nguon.obj")), obj(&nguon)).expect("ghi nguồn");
        can_ca_bo(&mut truoc, s, san, &kc);
        phan_loai_bo(&mut truoc, &than, &kc, &[]);
        let (moi, hong) = mac_nghi_co_da(bo.clone(), &than, &kc, cao);
        let (n_tong, d_tong, t_tong) = (bo.manh.len(), bo.manh.iter().map(|m| m.dinh.len()).sum::<usize>(), bo.manh.iter().map(|m| m.tam.len()).sum::<usize>());
        let (d_giu, t_giu) = (moi.manh.iter().map(|m| m.dinh.len()).sum::<usize>(), moi.manh.iter().map(|m| m.tam.len()).sum::<usize>());
        println!("\n===== {b} (cao {cao:?}, co {s:.4}) {:.1} s: mảnh {}/{n_tong}, đỉnh {d_giu}/{d_tong} ({:.1} %), tam giác {t_giu}/{t_tong}", t0.elapsed().as_secs_f32(), moi.manh.len(), 100.0 * d_giu as f32 / d_tong as f32);
        for l in do_lech(&truoc, &kc, 1.0) {
            let bi_loai = hong.iter().any(|h| h.0 == l.ten);
            println!("  LỌC {:<34} {:?} trung vị {:6.1} cm (ngưỡng xa {:.0} cm), p10 {:6.1} cm (ngưỡng {:.0} cm) nhóm {} {}", l.ten, l.loai, l.trung_vi * 100.0, xuong_vai::kiem_dau_vao::NGUONG_XA_THAN * 100.0, l.p10 * 100.0, xuong_vai::kiem_dau_vao::NGUONG_P10 * 100.0, l.nhom.ten(), if bi_loai { "→ BỊ LOẠI" } else { "" });
        }
        let tat_moi: Vec<Vec3> = moi.manh.iter().flat_map(|m| m.dinh.iter().copied()).collect();
        let k = so_kc(&tat_moi, &kc);
        println!("  ĐẦU RA (mảnh giữ) p50/p95 {:.1}/{:.1} mm, >5 mm {:.1} %, trong thân {:.1} %", k.0, k.1, k.2, k.3);
        let mut ca_bo = tat_moi.clone();
        for m in truoc.manh.iter().filter(|m| hong.iter().any(|h| h.0 == m.ten)) {
            ca_bo.extend_from_slice(&m.dinh);
        }
        let k2 = so_kc(&ca_bo, &kc);
        println!("  CẢ BỘ (kể mảnh bị loại ở chỗ trước lọc) p50/p95 {:.1}/{:.1} mm, >5 mm {:.1} %", k2.0, k2.1, k2.2);
        for m in &moi.manh {
            let g = bo.manh.iter().find(|g| g.ten == m.ten).expect("mảnh gốc");
            let t = truoc.manh.iter().find(|g| g.ten == m.ten).expect("mảnh trước");
            let mut dd: Vec<f32> = m.dinh.iter().zip(&t.dinh).map(|(a, b)| (*a - *b).length() * 1e3).collect();
            dd.sort_by(f32::total_cmp);
            let (cb, ct) = canh_bien(&m.tam);
            let mut gian = 0usize;
            for f in &m.tam {
                for e in 0..3 {
                    let (i, j) = (f[e] as usize, f[(e + 1) % 3] as usize);
                    let (l0, l1) = ((g.dinh[i] - g.dinh[j]).length() * s, (m.dinh[i] - m.dinh[j]).length());
                    gian += (l1 > 2.0 * l0 + 0.002) as usize;
                }
            }
            let km = so_kc(&m.dinh, &kc);
            let nh = xuong_vai::han_trung::nhom_trung(&g.dinh);
            println!("   TRÙNG {:<34} nhóm {} ({} đỉnh), tách >0,1 mm: {}", m.ten, nh.len(), nh.iter().map(|x| x.len()).sum::<usize>(), xuong_vai::han_trung::dem_tach(&m.dinh, &nh));
            println!("   [{:?}] {:<34} đỉnh {:>5}/{:<5} tam {:>5}/{:<5} p50/p95 {:6.1}/{:6.1} mm >5mm {:5.1} % | dời bởi vừa dáng p50/p95/max {:.1}/{:.1}/{:.1} mm | cạnh biên {cb}/{ct} ({:.1} %) | cạnh giãn >2x {gian}",
                m.loai, m.ten, m.dinh.len(), g.dinh.len(), m.tam.len(), g.tam.len(), km.0, km.1, km.2, dd[dd.len() / 2], dd[(dd.len() - 1) * 95 / 100], dd[dd.len() - 1], 100.0 * cb as f32 / ct.max(1) as f32);
        }
        std::fs::write(ra.join(format!("{b}_{nhan}.obj")), obj(&moi)).expect("ghi ra");
        so_sanh_tu_the(bo, &than, &kc, s, san);
    }
}

/// Cùng các bước của `mac_nghi` tới trước vừa dáng, rồi vừa dáng từng mảnh ôm theo 4 cấu hình đặt tư thế: BAT (theo
/// đỉnh, cách cũ) / TAT / LUAT1 (theo đỉnh hoặc không, chọn ít cạnh giãn) / LUAT2 (thêm theo đảo) / CHON (theo đảo hoặc theo đỉnh = src `UNG_VIEN`).
/// In từng mảnh: cách được chọn, cạnh giãn > 2× (`dem_gian`), p50/p95 |kc|; và cả bộ.
fn so_sanh_tu_the(mut bo: BoDo, than: &ThanMac, kc: &dyn TruongKc, s: f32, san: f32) {
    use xuong_vai::vua_dang::{vua_manh, ThamSoVua, DUNG_SAI_HAN};
    use xuong_vai::vua_dang_chon_tt::{dem_gian, vua_co_tu_the, CachTuThe::*, UNG_VIEN};
    can_ca_bo(&mut bo, s, san, kc);
    phan_loai_bo(&mut bo, than, kc, &[]);
    xuong_vai::can_giay::can_giay(&mut bo, than.dinh);
    xuong_vai::dat_manh_lech::dat_lai_manh_lech(&mut bo, than.dinh, kc);
    let (bo, _) = xuong_vai::kiem_dau_vao::loc_manh_hong(&bo, kc, 1.0);
    let (hd, ht, ax) = xuong_va_cham::han_dinh::han_dinh(than.dinh, than.tam, DUNG_SAI_HAN);
    let tb = xuong_vai::bam_mat_than::ThanBam::moi(&hd, &ht);
    let tx = xuong_vai::vua_dang_tu_the::ThanXuong::moi(than, &tb, &ax);
    let ts = ThamSoVua { tu_the: true, ..Default::default() };
    for (ten, uv) in [("BAT", &[TheoDinh][..]), ("TAT", &[Khong][..]), ("LUAT1", &[TheoDinh, Khong][..]), ("LUAT2", &[TheoDao, TheoDinh, Khong][..]), ("CHON", &UNG_VIEN[..])] {
        let t0 = std::time::Instant::now();
        let (mut tat, mut gian_tong) = (Vec::new(), 0);
        for g in &bo.manh {
            let mut m = g.clone();
            let cach = if m.loai == xuong_vai::kieu::LoaiManh::Om { format!("{:?}", vua_co_tu_the(&mut m, &tb, &tx, kc, &ts, uv).1) } else { vua_manh(&mut m, kc, &tb, &ts); "-".into() };
            let gian = dem_gian(&m.dinh, &g.dinh, &m.tam);
            gian_tong += gian;
            let k = so_kc(&m.dinh, kc);
            println!("   {ten:<5} [{:?}] {:<34} {cach:<8} giãn>2x {gian:>4} | p50/p95 {:.1}/{:.1} mm", m.loai, m.ten, k.0, k.1);
            tat.extend_from_slice(&m.dinh);
        }
        let k = so_kc(&tat, kc);
        println!("  {ten:<5} CẢ BỘ: giãn>2x {gian_tong}, p50/p95 {:.1}/{:.1} mm, {:.1} s", k.0, k.1, t0.elapsed().as_secs_f32());
    }
}
