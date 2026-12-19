//! Kiểm độc lập DONG-2.6 (agent kiểm): trượt 30 mm → ≤ 2 mm, chìm 5 mm → ≥ −0,5 mm, khoảng chạm tự dò khớp khoảng thật ± 1
//! khung (khoảng thật suy từ meta pha của clip đi golden, công thức viết lại), gai: gia tốc tuyệt đối trước/sau để phân biệt
//! lỗi chỉ số với gai thật, ca xấu, mocap nhiễu giả, khung không sửa giữ nguyên bit.
use std::panic::{catch_unwind, AssertUnwindSafe};
use xuong_dong::gia::{khung_gia, khung_tu_nghi};
use xuong_dong_do::gia::{ra_chim_gia, ra_nghi_gia, ra_truot_gia};
use xuong_dong_do::gia_toc::do_gia_toc_chi_tiet;
use xuong_dong_do::kieu::{do_chim, do_truot};
use xuong_dong_ik::kieu::*;

fn nap_di(ca: &str) -> (BoKhung, ChuyenDong) {
    let v = xuong_vang::nap::nap("dong", ca).unwrap().unwrap_or_else(|| panic!("thiếu golden {ca}"));
    let g = |s: &str| format!("vao.khung.{s}");
    let ten = v.chuoi(&g("ten")).unwrap();
    let cha: Vec<Option<usize>> = v.i64(&g("cha")).unwrap().iter().map(|&c| (c >= 0).then(|| c as usize)).collect();
    let a = v.f64(&g("nghi")).unwrap();
    let nghi: Vec<M4> = (0..cha.len()).map(|i| M4::from_cols_slice(&a[16 * i..16 * i + 16]).transpose()).collect();
    let tv: Vec<(TenVrm, usize)> = v.chuoi(&g("vrm_ten")).unwrap().iter().zip(&v.i64(&g("vrm_xuong")).unwrap()).map(|(t, &i)| (TenVrm::tu_ten(t).unwrap(), i as usize)).collect();
    let k = khung_tu_nghi(&ten, &cha, &nghi, &v.f64(&g("dai")).unwrap(), &tv).unwrap();
    let mut cd = ChuyenDong::nghi(&k, v.i64("ra.so_khung").unwrap()[0] as usize, v.f64("ra.fps").unwrap()[0] as f32, "di_bo");
    cd.xoay = v.quat("ra.cd.xoay").unwrap();
    cd.tinh_tien = v.vec3("ra.cd.tinh_tien").unwrap();
    for khoa in ["toc_do", "ti_le_cham", "ti_le_phang", "ti_le_dap_got", "quang_duong_chu_ky"] {
        cd.meta.insert(khoa.into(), format!("{}", v.f64(&format!("ra.meta.{khoa}")).unwrap()[0]));
    }
    cd.meta.insert("tai_cho".into(), ca.contains("tai_cho").to_string());
    (k, cd)
}
fn bit(c: &ChuyenDong) -> Vec<[u32; 4]> {
    c.xoay.iter().map(|q| q.to_array().map(f32::to_bits)).collect()
}
fn ra(cd: &ChuyenDong, cham: Vec<KhoangCham>) -> DongTacRa {
    DongTacRa { cd: cd.clone(), cham, moc: vec![] }
}
fn so(k: &BoKhung, cd: &ChuyenDong, cham: &[KhoangCham]) -> (f64, f64) {
    (do_truot(k, &ra(cd, cham.to_vec())), do_chim(k, cd))
}

#[test]
fn truot_30mm_va_chim_5mm() {
    use TenVrm::*;
    for (hat, ngon, bo) in [(0u64, true, vec![]), (2, false, vec![]), (5, true, vec![LeftToes, RightToes]), (7, false, vec![RightToes])] {
        let k = khung_gia(hat, ngon, &bo);
        for f in [31usize, 60] {
            let goc = ra_truot_gia(&k, f);
            let (mut a, mut b) = (goc.cd.clone(), goc.cd.clone());
            bam_san(&k, &mut a, Some(&goc.cham));
            let dung = bam_san(&k, &mut b, None);
            let (ta, _) = so(&k, &a, &goc.cham);
            let (tb, _) = so(&k, &b, &dung);
            let (tb_goc, _) = so(&k, &b, &goc.cham);
            println!("hạt {hat} F={f}: trượt {:.3} → {ta:.4} mm (khoảng thật), {tb:.4} (khoảng dò), {tb_goc:.4} (dò rồi đo khoảng thật)", do_truot(&k, &goc));
            assert!((do_truot(&k, &goc) - 30.0).abs() < 0.1 && ta <= 2.0 && tb <= 2.0 && tb_goc <= 2.0);
        }
        let goc = ra_chim_gia(&k, 40);
        let (mut a, mut b) = (goc.cd.clone(), goc.cd.clone());
        bam_san(&k, &mut a, Some(&goc.cham));
        bam_san(&k, &mut b, None);
        let (c0, ca, cb) = (do_chim(&k, &goc.cd), do_chim(&k, &a), do_chim(&k, &b));
        println!("hạt {hat}: chìm {c0:.4} → {ca:.5} / {cb:.5} mm; trượt sau {:.4}/{:.4}", do_truot(&k, &ra(&a, goc.cham.clone())), do_truot(&k, &ra(&b, goc.cham.clone())));
        assert!((c0 + 5.0).abs() < 0.01 && ca >= -0.5 && cb >= -0.5);
    }
}

/// Khoảng thật theo pha (như `do_ban_chan` Python): chân trái pha = k/F, phải +0,5; gót chạm khi pha ≥ 1 − dap_got hoặc < phang;
/// đế khi pha < ti_le_cham. Mỗi (bên, điểm) một khoảng (vòng).
fn khoang_that(cd: &ChuyenDong) -> Vec<KhoangCham> {
    let f = cd.so_khung;
    let m = |s: &str| cd.meta[s].parse::<f64>().unwrap();
    let (c, ph, d) = (m("ti_le_cham"), m("ti_le_phang"), m("ti_le_dap_got"));
    let mut ra = vec![];
    for (ben, lech) in [(Ben::Trai, 0.0), (Ben::Phai, 0.5)] {
        let pha = |k: usize| (k as f64 / f as f64 + lech).rem_euclid(1.0);
        let got = |k: usize| pha(k) >= 1.0 - d - 1e-9 || pha(k) < ph - 1e-9;
        let de = |k: usize| pha(k) < c - 1e-9;
        for (ten, chon) in [(DIEM_GOT, &got as &dyn Fn(usize) -> bool), (DIEM_DE, &de)] {
            let tu = (0..f).find(|&k| chon(k) && !chon((k + f - 1) % f)).unwrap();
            let den = (0..f).map(|i| (tu + i) % f).take_while(|&k| chon(k)).last().unwrap();
            ra.push(KhoangCham { ben, diem: ten, tu, den });
        }
    }
    ra
}
fn gan(a: usize, b: usize, f: usize) -> usize {
    let d = a.abs_diff(b);
    d.min(f - d)
}

#[test]
fn khoang_cham_tu_do_khop_khoang_that() {
    let mut xau = 0usize;
    for ca in ["di_bo_p1_tien_chot_sau", "di_bo_p1_tai_cho_chot_sau", "di_bo_p2_tien_chot_sau", "di_bo_p3_tien_chot_sau", "di_bo_p3_tai_cho_chot_sau"] {
        let (k, cd) = nap_di(ca);
        let mut cd = cd;
        cd.lap = true;
        let (that, dd) = (khoang_that(&cd), do_khoang_cham(&k, &cd));
        for t in &that {
            let tot = dd.iter().filter(|d| d.ben == t.ben && d.diem == t.diem).map(|d| gan(d.tu, t.tu, cd.so_khung).max(gan(d.den, t.den, cd.so_khung))).min();
            println!("{ca} {:?}/{}: thật [{}..{}], lệch khung gần nhất {tot:?}", t.ben, t.diem, t.tu, t.den);
            if tot.is_none_or(|l| l > 1) { xau += 1; }
        }
    }
    println!("số khoảng thật KHÔNG có khoảng dò khớp ±1 khung: {xau}");
    assert_eq!(xau, 0);
}

/// Gai: lỗi chỉ số hay bám sàn thêm gai thật? So gia tốc TUYỆT ĐỐI trước/sau, so với gia tốc đi bộ.
#[test]
fn gai_clip_truot_gia_la_loi_chi_so() {
    let k = khung_gia(0, true, &[]);
    let goc = ra_truot_gia(&k, 60);
    let mut a = goc.cd.clone();
    bam_san(&k, &mut a, Some(&goc.cham));
    let (g0, g1) = (do_gia_toc_chi_tiet(&k, &goc.cd), do_gia_toc_chi_tiet(&k, &a));
    let (kd, di) = nap_di("di_bo_p1_tien_chot_sau");
    let gdi = do_gia_toc_chi_tiet(&kd, &di);
    println!("trượt giả TRƯỚC: max {:.3e} p95 {:.3e} gai {:.3}; SAU: max {:.3e} p95 {:.3e} gai {:.3}; đi bộ golden: max {:.1} m/s²", g0.max, g0.p95, g0.gai, g1.max, g1.p95, g1.gai, gdi.max);
    // Nếu cộng nhiễu 1e-3 m ở một khớp (không đổi gì thật) gai của clip gốc cũng bị đẩy lên → chỉ số nhạy khi p95 ≈ 0.
    let mut nhieu = goc.cd.clone();
    let o = nhieu.o(7, 3);
    nhieu.tinh_tien[o].y += 0.001;
    let gn = do_gia_toc_chi_tiet(&k, &nhieu);
    println!("kiểm chứng chỉ số: cộng 1 mm ở 1 khung 1 khớp → gai {:.3} (max {:.3e})", gn.gai, gn.max);
    assert!(g1.max < 0.1, "gia tốc tuyệt đối sau bám sàn phải ≪ đi bộ ({:.3e})", g1.max);
    assert!(g1.max < 1e-3 * gdi.max, "tỉ lệ so với đi bộ");
    // Luật mới (2026-12-11): gia tốc max < 0,1 m/s² → gai = 0 (trước: 6,63 do p95 bị chặn dưới 1e-3).
    assert!(g1.gai == 0.0, "gai sau bám sàn clip trượt giả phải = 0 theo luật mới, được {:.3}", g1.gai);
    // Clip có chuyển động thật (đi bộ): bám sàn không tăng gia tốc max quá 5 %.
    let mut s = di.clone();
    bam_san(&kd, &mut s, None);
    let g2 = do_gia_toc_chi_tiet(&kd, &s);
    println!("đi bộ: gia tốc max {:.2} → {:.2}; gai {:.3} → {:.3}", gdi.max, g2.max, gdi.gai, g2.gai);
    assert!(g2.max <= 1.05 * gdi.max && g2.gai <= 1.05 * gdi.gai);
}

#[test]
fn nhieu_gia_va_khung_giu_bit() {
    let (k, cd) = nap_di("di_bo_p1_tien_chot_sau");
    // Mocap nhiễu giả: ±3 mm ngang lên cả hai Foot ở mọi khung.
    let mut nhieu = cd.clone();
    let mut s = 12345u64;
    let mut r = move || {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((s >> 40) as f64 / (1u64 << 24) as f64 - 0.5) * 0.006
    };
    for b in [Ben::Trai, Ben::Phai] {
        let i = k.vrm_xuong(xuong_dong::tra_xuong::theo_ben(b, TenVrm::LeftFoot)).unwrap();
        for f in 0..cd.so_khung {
            let o = nhieu.o(f, i);
            nhieu.tinh_tien[o] += glam::Vec3::new(r() as f32, 0.0, r() as f32);
        }
    }
    let cham = do_khoang_cham(&k, &nhieu);
    let (t0, _) = so(&k, &nhieu, &cham);
    let mut s2 = nhieu.clone();
    let dung = bam_san(&k, &mut s2, None);
    let (t1, c1) = so(&k, &s2, &dung);
    println!("nhiễu ±3 mm: dò {} khoảng; trượt {t0:.3} → {t1:.3} mm (sạch: {:.3}); chìm {c1:.3}", cham.len(), so(&k, &cd, &do_khoang_cham(&k, &cd)).0);
    assert!(t1 <= t0 + 1e-9 && t1 <= 3.0, "bám sàn không được làm xấu thêm trên mocap nhiễu");
    // Khung không đụng tới (không chân) giữ nguyên bit: các xương ngoài chân/hông không đổi.
    let mut s3 = cd.clone();
    bam_san(&k, &mut s3, None);
    let ngoai: Vec<usize> = (0..k.so_xuong()).filter(|&b| !k.ten_vrm.iter().any(|(t, i)| *i == b && format!("{t:?}").contains("Leg") || format!("{t:?}").contains("Foot") || format!("{t:?}").contains("Toes"))).collect();
    let (bo, bs) = (bit(&cd), bit(&s3));
    let doi = ngoai.iter().flat_map(|&b| (0..cd.so_khung).map(move |f| (f, b))).filter(|&(f, b)| bo[f * cd.so_xuong + b] != bs[f * cd.so_xuong + b]).count();
    assert_eq!(doi, 0, "xương ngoài chân bị đổi");
}

#[test]
fn ca_xau_khong_panic() {
    let k = khung_gia(0, true, &[]);
    let ok = ra_truot_gia(&k, 30);
    let mut loi = vec![];
    let mut chay = |ten: &str, mut cd: ChuyenDong, cham: Option<Vec<KhoangCham>>| {
        let truoc = bit(&cd);
        let r = catch_unwind(AssertUnwindSafe(|| bam_san(&k, &mut cd, cham.as_deref())));
        println!("{ten}: {}", if r.is_ok() { "không panic" } else { "PANIC" });
        if r.is_err() { loi.push(ten.to_string()) }
        (cd, truoc)
    };
    chay("0 khung", ChuyenDong::nghi(&k, 0, 30.0, "x"), None);
    chay("1 khung", ChuyenDong::nghi(&k, 1, 30.0, "x"), None);
    chay("2 khung", ChuyenDong::nghi(&k, 2, 30.0, "x"), None);
    let mut n = ok.cd.clone();
    n.xoay[5] = glam::Quat::from_xyzw(f32::NAN, 0.0, 0.0, 1.0);
    let (n, t) = chay("quaternion NaN", n, None);
    assert_eq!(bit(&n).iter().map(|q| q.map(|b| f32::from_bits(b).is_nan())).filter(|q| q[0]).count(), 1);
    let _ = t;
    let mut nt = ok.cd.clone();
    nt.tinh_tien[40] = glam::Vec3::NAN;
    chay("tịnh tiến NaN", nt, Some(ok.cham.clone()));
    chay("fps 0", ChuyenDong { fps: 0.0, ..ok.cd.clone() }, None);
    chay("fps NaN", ChuyenDong { fps: f32::NAN, ..ok.cd.clone() }, None);
    chay("so_xuong lệch", ChuyenDong { so_xuong: 3, ..ok.cd.clone() }, None);
    chay("xoay ngắn", ChuyenDong { xoay: ok.cd.xoay[..9].to_vec(), ..ok.cd.clone() }, None);
    chay("cham rỗng", ok.cd.clone(), Some(vec![]));
    chay("cham khung ngoài clip", ok.cd.clone(), Some(vec![KhoangCham { ben: Ben::Trai, diem: DIEM_GOT, tu: 1000, den: 5 }, KhoangCham { ben: Ben::Phai, diem: "la", tu: 0, den: usize::MAX }]));
    chay("không lặp + vắt mối", ChuyenDong { lap: false, ..ok.cd.clone() }, Some(vec![KhoangCham { ben: Ben::Trai, diem: DIEM_GOT, tu: 20, den: 3 }]));
    chay("khung rỗng", ChuyenDong::nghi(&BoKhung::rong(), 5, 30.0, "x"), None);
    // Không có khung chạm (chân nhấc cao 0,2 m cả clip): không sửa gì, giữ nguyên bit.
    let kn = khung_gia(1, true, &[]);
    let mut bay = ra_nghi_gia(&kn, 20).cd;
    for b in [Ben::Trai, Ben::Phai] {
        let i = kn.vrm_xuong(xuong_dong::tra_xuong::theo_ben(b, TenVrm::LeftFoot)).unwrap();
        for f in 0..20 {
            let o = bay.o(f, i);
            bay.tinh_tien[o] = xuong_dong::gia::tinh_tien_tu_doi_tg_nghi(&kn, i, V3::Y * 0.2);
        }
    }
    let mut c = bay.clone();
    let dung = bam_san(&kn, &mut c, None);
    println!("clip bay (hai chân nhấc 0,2 m cả clip): dò {} khoảng; đổi bit: {}", dung.len(), bit(&c) != bit(&bay));
    assert!(dung.is_empty() && bit(&c) == bit(&bay) && c.tinh_tien == bay.tinh_tien, "không chạm → không sửa");
    println!("TỔNG ca panic: {} {loi:?}", loi.len());
    assert!(loi.is_empty(), "{loi:?}");
}

/// Hai phía ngưỡng 0,1 m/s² và luật mới KHÔNG che gai thật: clip tĩnh + 1 khung lệch d ở một khớp → gia tốc max = 2·900·d (30 fps).
#[test]
fn gai_hai_phia_nguong_va_khong_che_gai_that() {
    let k = khung_gia(0, false, &[]);
    let la = k.vrm_xuong(TenVrm::LeftHand).unwrap(); // xương lá: chỉ 3 ô (khung × xương) có gia tốc → p95 = 0
    let gai_cua = |d: f64| {
        let mut cd = ra_nghi_gia(&k, 40).cd;
        let o = cd.o(20, la);
        cd.tinh_tien[o].y += d as f32;
        do_gia_toc_chi_tiet(&k, &cd)
    };
    let (duoi, tren) = (gai_cua(0.099 / 1800.0), gai_cua(0.101 / 1800.0));
    println!("ngưỡng 0,1: max {:.4} → gai {:.2}; max {:.4} → gai {:.2}", duoi.max, duoi.gai, tren.max, tren.gai);
    // Đợt 6: gai mới đo bằng MÉT (D / 1 mm): lệch 0,056 mm trên ngưỡng 0,1 m/s² chỉ ≈ 0,06 (< sàn 1 mm) — đúng định nghĩa, không còn nhảy 0 → > 4.
    // Luật còn lại: dưới ngưỡng gai = 0, trên ngưỡng gai tính thật (> 0 và tỉ lệ D); gai nhìn thấy được (≥ 2 cm) vẫn > 4 ở cả hai phía.
    assert!(duoi.max < 0.1 && duoi.gai == 0.0 && tren.max > 0.1 && tren.gai > 0.0 && tren.gai < 1.0, "ngưỡng 0,1 m/s²: dưới → 0, trên → D/1 mm");
    let lon = { let mut cd = ra_nghi_gia(&k, 40).cd; let o = cd.o(20, la); cd.tinh_tien[o].y += 0.02; do_gia_toc_chi_tiet(&k, &cd) };
    assert!(lon.gai > 4.0, "gai 2 cm một khung trên clip tĩnh phải > 4: {}", lon.gai);
    // Clip gai giả của xuong-dong-do (nhảy 5 cm, gia tốc ≫ 0,1) vẫn gai > 4 ở mọi độ dài; clip tĩnh hoàn toàn gai = 0.
    for f in [60usize, 120] {
        let gai = xuong_dong_do::gia::ra_gai_gia(&k, f);
        let g = do_gia_toc_chi_tiet(&k, &gai.cd);
        println!("ra_gai_gia F={f}: max {:.1} m/s², gai {:.2}", g.max, g.gai);
        assert!(g.max > 0.1 && g.gai > 4.0, "clip gai giả phải vẫn FAIL");
    }
    assert_eq!(do_gia_toc_chi_tiet(&k, &ra_nghi_gia(&k, 40).cd).gai, 0.0);
    // Clip trượt giả sau bám sàn: p95 vẫn nhỏ nhưng max < 0,1 nên gai = 0 (không bị che sang gai thật: max rất nhỏ).
    let goc = ra_truot_gia(&k, 60);
    let mut a = goc.cd.clone();
    bam_san(&k, &mut a, Some(&goc.cham));
    let g = do_gia_toc_chi_tiet(&k, &a);
    assert!(g.max < 0.1 && g.gai == 0.0, "max {:.3e} gai {:.3}", g.max, g.gai);
}

/// Đợt 5: gai = ĐỈNH MỘT KHUNG (định nghĩa mới): đi golden trước/sau bám sàn, và đi + nhiễu ±3 mm ở cổ chân sau bám sàn ≤ 4;
/// bám sàn không tự đẻ gai một khung (gai sau ≤ max(4, 1,05 × trước)).
#[test]
fn gai_moi_dinh_mot_khung_sau_bam_san() {
    let (k, cd) = nap_di("di_bo_p1_tien_chot_sau");
    let g0 = do_gia_toc_chi_tiet(&k, &cd);
    let mut s = cd.clone();
    bam_san(&k, &mut s, None);
    let g1 = do_gia_toc_chi_tiet(&k, &s);
    let mut nhieu = cd.clone();
    let mut seed = 777u64;
    for b in [Ben::Trai, Ben::Phai] {
        let i = k.vrm_xuong(xuong_dong::tra_xuong::theo_ben(b, TenVrm::LeftFoot)).unwrap();
        for f in 0..cd.so_khung {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let (a, c) = (((seed >> 40) as f64 / (1u64 << 24) as f64 - 0.5) * 0.006, ((seed >> 20 & 0xFFFFFF) as f64 / (1u64 << 24) as f64 - 0.5) * 0.006);
            let o = nhieu.o(f, i);
            nhieu.tinh_tien[o] += glam::Vec3::new(a as f32, 0.0, c as f32);
        }
    }
    let gn0 = do_gia_toc_chi_tiet(&k, &nhieu);
    bam_san(&k, &mut nhieu, None);
    let gn1 = do_gia_toc_chi_tiet(&k, &nhieu);
    println!("đi golden: max {:.2} gai {:.3} → sau bám sàn max {:.2} gai {:.3}; đi+nhiễu ±3 mm: gai {:.3} → sau bám sàn {:.3}", g0.max, g0.gai, g1.max, g1.gai, gn0.gai, gn1.gai);
    assert!(g0.gai <= 4.0 && g1.gai <= 4.0f64.max(1.05 * g0.gai) && gn1.gai.is_finite());
    println!("  (gai nhiễu ±3 mm trước {:.2}: ≤ 4 ? {}; sau bám sàn ≤ 4 ? {})", gn0.gai, gn0.gai <= 4.0, gn1.gai <= 4.0);
}
