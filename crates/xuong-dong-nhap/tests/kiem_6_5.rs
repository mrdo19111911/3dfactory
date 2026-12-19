//! Kiểm độc lập DONG-6.5 (agent kiểm): đi bộ golden trên khung phóng 1,15× → ghi BVH → đọc → `bvh_sang_cd` → `anh_xa_ten` → `gan_vrm` →
//! `sau_nhap`. T-trượt đo ba cách: khoảng `sau_nhap` trả về, khoảng dò ban đầu (trên clip nhập chưa xử lý) và khoảng chạm THẬT suy từ
//! pha của clip nguồn (ti_le_* của golden); chìm; 0 khung vượt giới hạn (ngưỡng 0,5° và 1e-4°); ca xấu.
//! Vòng 2 (đợt 5, tiêu chuẩn mới 2026-12-11): CHẤM T-trượt ≤ 3 mm chỉ trên clip TRONG giới hạn (p1 mặc định, p2 sải ngắn), CẢ khoảng
//! trả về lẫn khoảng dò ban đầu (và khoảng thật theo pha); p3 (sải dài, còn vượt cổ chân/đùi) chỉ IN số "tồn", không tính.
use xuong_dong::gia::{chuyen_dong_nghi_gia, khung_gia, khung_tu_nghi};
use xuong_dong_do::kieu::{do_chim, do_truot};
use xuong_dong_nhap::kieu::*;

fn nap_di(ca: &str, s: f64) -> (BoKhung, ChuyenDong, f64, Vec<f64>) {
    let v = xuong_vang::nap::nap("dong", ca).unwrap().unwrap_or_else(|| panic!("thiếu {ca}"));
    let g = |x: &str| format!("vao.khung.{x}");
    let mut ten = v.chuoi(&g("ten")).unwrap();
    let cha: Vec<Option<usize>> = v.i64(&g("cha")).unwrap().iter().map(|&c| (c >= 0).then(|| c as usize)).collect();
    let a = v.f64(&g("nghi")).unwrap();
    let nghi: Vec<M4> = (0..cha.len()).map(|i| { let mut m = M4::from_cols_slice(&a[16 * i..16 * i + 16]).transpose(); m.w_axis = (m.w_axis.truncate() * s).extend(1.0); m }).collect();
    let dai: Vec<f64> = v.f64(&g("dai")).unwrap().iter().map(|d| d * s).collect();
    let tv: Vec<(TenVrm, usize)> = v.chuoi(&g("vrm_ten")).unwrap().iter().zip(&v.i64(&g("vrm_xuong")).unwrap()).map(|(t, &i)| (TenVrm::tu_ten(t).unwrap(), i as usize)).collect();
    for &(t, i) in &tv { ten[i] = t.ten().to_string(); }
    let k = khung_tu_nghi(&ten, &cha, &nghi, &dai, &tv).unwrap();
    let mut cd = ChuyenDong::nghi(&k, v.i64("ra.so_khung").unwrap()[0] as usize, v.f64("ra.fps").unwrap()[0] as f32, "di_bo");
    cd.xoay = v.quat("ra.cd.xoay").unwrap();
    cd.tinh_tien = v.vec3("ra.cd.tinh_tien").unwrap().iter().map(|t| *t * s as f32).collect();
    let pha = ["ti_le_cham", "ti_le_phang", "ti_le_dap_got"].map(|m| v.f64(&format!("ra.meta.{m}")).unwrap()[0]).to_vec();
    (k, cd, v.f64("ra.meta.quang_duong_chu_ky").unwrap()[0] * s, pha)
}
/// Khoảng chạm thật theo pha (như do_ban_chan Python): chân trái pha = k/F, phải +0,5; gót chạm khi pha ≥ 1 − dap_got hoặc < phang; đế khi pha < ti_le_cham.
fn khoang_that(f: usize, pha: &[f64]) -> Vec<KhoangCham> {
    let (c, ph, d) = (pha[0], pha[1], pha[2]);
    let mut ra = vec![];
    for (ben, lech) in [(Ben::Trai, 0.0), (Ben::Phai, 0.5)] {
        let p = |k: usize| (k as f64 / f as f64 + lech).rem_euclid(1.0);
        let got = |k: usize| p(k) >= 1.0 - d - 1e-9 || p(k) < ph - 1e-9;
        let de = |k: usize| p(k) < c - 1e-9;
        for (ten, chon) in [(DIEM_GOT, &got as &dyn Fn(usize) -> bool), (DIEM_DE, &de)] {
            let tu = (0..f).find(|&k| chon(k) && !chon((k + f - 1) % f)).unwrap();
            let den = (0..f).map(|i| (tu + i) % f).take_while(|&k| chon(k)).last().unwrap();
            ra.push(KhoangCham { ben, diem: ten, tu, den });
        }
    }
    ra
}

#[test]
fn di_bo_phong_bvh_nhap_ve_khung_gia() {
    let bang = bang_gioi_han();
    let (mut cham_ok, mut ton) = (0, vec![]);
    for ca in ["di_bo_p1_tai_cho_chot_sau", "di_bo_p2_tien_chot_sau", "di_bo_p3_tai_cho_chot_sau", "di_bo_p3_tien_chot_sau"] {
        let (kp, cdp, qd, pha) = nap_di(ca, 1.15);
        let b = doc_bvh(&ghi_bvh(&kp, &cdp, 1.0)).unwrap();
        let (kn, cdn) = bvh_sang_cd(&b, 1.0, DoiTruc::GiuNguyen);
        let (xa, _) = anh_xa_ten(&kn.xuong.iter().map(|x| x.ten.clone()).collect::<Vec<_>>());
        let kd = khung_gia(0, true, &[]);
        let mut cd = gan_vrm(&kn, &cdn, &xa, &kd);
        let ti_le = (kd.dau(kd.vrm_xuong(TenVrm::Hips).unwrap()).y / kn.dau(xa[&TenVrm::Hips]).y) as f64;
        cd.lap = true;
        cd.meta.insert("tai_cho".into(), ca.contains("tai_cho").to_string());
        cd.meta.insert("quang_duong_chu_ky".into(), format!("{}", qd * ti_le));
        let f = cd.so_khung;
        let (vuot0, chim0) = (kiem_chuyen_dong(&kd, &cd, &bang).iter().filter(|v| v.do_vuot > 0.5).count(), do_chim(&kd, &cd));
        let cham_goc = do_khoang_cham(&kd, &cd);
        let tr_truoc = do_truot(&kd, &DongTacRa { cd: cd.clone(), cham: cham_goc.clone(), moc: vec![] });
        let cham = sau_nhap(&kd, &mut cd, &bang);
        let t_tra = do_truot(&kd, &DongTacRa { cd: cd.clone(), cham: cham.clone(), moc: vec![] });
        let t_goc = do_truot(&kd, &DongTacRa { cd: cd.clone(), cham: cham_goc, moc: vec![] });
        let t_that = do_truot(&kd, &DongTacRa { cd: cd.clone(), cham: khoang_that(f, &pha), moc: vec![] });
        let chim = do_chim(&kd, &cd);
        let (v05, v1e4) = {
            let v = kiem_chuyen_dong(&kd, &cd, &bang);
            (v.iter().filter(|x| x.do_vuot > 0.5).count(), v.iter().filter(|x| x.do_vuot > 1e-4).count())
        };
        println!("{ca}: trước: trượt {tr_truoc:.3} mm (khoảng dò), chìm {chim0:.3}, {vuot0} vượt>0,5°; SAU: trượt {t_tra:.3} (khoảng trả về), {t_goc:.3} (khoảng dò ban đầu), {t_that:.3} (khoảng THẬT theo pha); chìm {chim:.3}; vượt >0,5°: {v05}, >1e-4°: {v1e4}");
        let trong_gh = ca.contains("p1") || ca.contains("p2");
        assert!(chim >= -1.0 && v05 == 0 && v1e4 == 0, "{ca}: chìm {chim} vượt {v05}/{v1e4}");
        if trong_gh {
            // Chấm: clip trong giới hạn (trước sau_nhap cũng 0 vượt), trượt ≤ 3 mm trên MỌI khoảng.
            assert!(vuot0 == 0, "{ca}: clip nhập phải đã trong giới hạn (vượt {vuot0})");
            assert!(t_tra <= 3.0 && t_goc <= 3.0 && t_that <= 3.0, "{ca}: trượt {t_tra} / {t_goc} / {t_that} mm");
            cham_ok += 1;
        } else {
            println!("  TỒN (không tính): {ca} trượt {t_tra:.3} (trả về) / {t_goc:.3} (dò ban đầu) / {t_that:.3} (thật) mm; trước sau_nhap {vuot0} vượt");
            ton.push((ca, t_tra, t_goc));
        }
    }
    assert_eq!(cham_ok, 2, "p1 (1 ca) và p2 (1 ca) phải được chấm");
    println!("p3 tồn: {ton:.3?}");
}

#[test]
fn clip_hong_khong_panic() {
    let k = khung_gia(1, false, &[]);
    let bang = bang_gioi_han();
    for f in [0usize, 1, 3] {
        let mut cd = chuyen_dong_nghi_gia(&k, f, 30.0);
        let _ = sau_nhap(&k, &mut cd, &bang);
    }
    let mut nan = chuyen_dong_nghi_gia(&k, 3, 30.0);
    let o = nan.o(1, 0);
    nan.tinh_tien[o].x = f32::NAN;
    let _ = sau_nhap(&k, &mut nan, &[]);
    let mut lech = chuyen_dong_nghi_gia(&khung_gia(1, true, &[]), 2, 30.0);
    let _ = sau_nhap(&k, &mut lech, &bang);
    let mut ngan = chuyen_dong_nghi_gia(&k, 5, 30.0);
    ngan.xoay.truncate(7);
    let _ = sau_nhap(&k, &mut ngan, &bang);
}
