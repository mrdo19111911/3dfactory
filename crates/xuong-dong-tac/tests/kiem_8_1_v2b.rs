//! Kiểm độc lập DONG-8.1 VÒNG 2 — NGỒI (hình học riêng, FK riêng) + bảng de Leva chép trong `ngoi/tam.rs` so với bản
//! gốc `xuong_dong_do::trong_tam`. Khung giả + 3 khung thật; mặc định và biến thể (ghế 0,40/0,45/0,50, nhanh/chậm,
//! `tay_truoc_toi_da` 90).
mod kiem_8_1_chung;
mod kiem_8_1_v2_chung;
use kiem_8_1_chung::*;
use kiem_8_1_v2_chung::*;
use xuong_dong::gia::khung_gia;
use xuong_dong_tac::kieu::*;

/// Cho `#[path]` bên dưới: `ngoi/tam.rs` gọi `crate::kieu::…`.
mod kieu {
    pub use xuong_dong_tac::kieu::*;
}
#[allow(dead_code)]
#[path = "../src/ngoi/tam.rs"]
mod tam;

fn cac_khung() -> Vec<(&'static str, BoKhung)> {
    vec![("giả", khung_gia(0, true, &[])), ("A45", khung(Kh::That45).clone()), ("A0", khung(Kh::That0).clone()), ("md45", khung(Kh::MacDinh45).clone())]
}

fn bien_the() -> Vec<(&'static str, ThamSo)> {
    let t = ThamSo::moi(30.0);
    vec![
        ("mặc định", t.clone()),
        ("ghế 0,40", t.clone().dat("cao_ghe", 0.40)),
        ("ghế 0,50", t.clone().dat("cao_ghe", 0.50)),
        ("nhanh 0,8", t.clone().dat("giay_xuong", 0.8).dat("giay_len", 0.8)),
        ("chậm 3", t.clone().dat("giay_xuong", 3.0).dat("giay_len", 3.0)),
        ("tay 90", t.clone().dat("tay_truoc_toi_da", 90.0)),
    ]
}

fn dau(w: &[M4], i: usize) -> V3 {
    w[i].w_axis.truncate()
}

/// Khoảng cách điểm → đoạn (3D).
fn doan3(p: V3, a: V3, b: V3) -> f64 {
    let d = b - a;
    let t = ((p - a).dot(d) / d.length_squared()).clamp(0.0, 1.0);
    (p - a - d * t).length()
}

/// Đo một clip ngồi; trả các lỗi (rỗng = đạt) và in một dòng bảng.
fn do_ngoi(tk: &str, nhan: &str, k: &BoKhung, ts: &ThamSo) -> Vec<String> {
    use TenVrm::*;
    let ra = bo("ngoi").sinh(k, ts).unwrap();
    let (kq, ld) = cham(k, &ra, "ngoi");
    let tg = fk_all(k, &ra.cd);
    let n = ra.cd.so_khung;
    let (nx, nr) = (moc(&ra, "cham_ghe").unwrap(), moc(&ra, "roi_ghe").unwrap());
    let h = ra.cd.meta.get("cao_ghe").unwrap().parse::<f64>().unwrap();
    // Trọng tâm (trừ đoạn tì ghế [nx, nr]): ra ngoài z, lề nhỏ nhất tới gót.
    let (mut ngoai_z, mut le_got) = (0.0f64, f64::MAX);
    for f in (0..n).filter(|&f| f < nx || f > nr) {
        let (_, vz, lg) = tt_de(k, &ra, &tg[f], f).unwrap();
        ngoai_z = ngoai_z.max(vz);
        le_got = le_got.min(lg);
    }
    let (v, giat, v_dau) = than_toc_giat(k, &tg, 0, n - 1);
    let c = do_cham(k, &ra, &tg);
    // Đáy chậu tự tính: giữa hai khớp háng − 0,2 × dài đùi theo trục đứng của hông.
    let (iu, ir, il, ih) = (bat(k, LeftUpperLeg).unwrap(), bat(k, RightUpperLeg).unwrap(), bat(k, LeftLowerLeg).unwrap(), bat(k, Hips).unwrap());
    let dui = (dau_nghi(k, il) - dau_nghi(k, iu)).length();
    let dc = |f: usize| 0.5 * (dau(&tg[f], iu) + dau(&tg[f], ir)) - delta_tg(k, &tg[f], ih) * LEN * (0.2 * dui);
    let mong = (dc(nx).y - h) * 1000.0;
    let mong_min = (0..n).map(|f| dc(f).y).fold(f64::MAX, f64::min) - h;
    // Tay: cổ tay (đầu Hand) tới tâm đầu và tới trục thân (Hips → Neck), nhỏ nhất cả clip.
    let (ihd, ine) = (bat(k, Head).unwrap(), bat(k, Neck).unwrap());
    let (mut toi_dau, mut toi_than) = (f64::MAX, f64::MAX);
    for w in &tg {
        let tam_dau = dau(w, ihd) + w[ihd].y_axis.truncate() * (0.5 * k.xuong[ihd].dai as f64);
        for t in [LeftHand, RightHand] {
            let p = dau(w, bat(k, t).unwrap());
            toi_dau = toi_dau.min((p - tam_dau).length());
            toi_than = toi_than.min(doan3(p, dau(w, ih), dau(w, ine)));
        }
    }
    // Tay về nghỉ giữa đoạn giữ (bướu = 1): góc cục bộ UpperArm so với khung 0.
    let ng = nr - nx;
    let iua = bat(k, LeftUpperArm).unwrap();
    let q = |f: usize| Q::from_mat3(&(M3::from_mat4(tg[f][ie(k, Chest)]).transpose() * M3::from_mat4(tg[f][iua])));
    let tay_giu = if ng >= 2 { let (a, b) = (q(0), q(nx + ng / 2)); 2.0 * (a.conjugate() * b).xyz().length().atan2((a.conjugate() * b).w.abs()).to_degrees() } else { f64::NAN };
    // Đứng lên ↔ ngồi xuống đối xứng thời gian: khung j vs n − 1 − j (vị trí mọi khớp, mm).
    let nl = n - 1 - nr;
    let doi = if nl == nx {
        (0..=nx).map(|j| (0..k.so_xuong()).map(|i| (dau(&tg[j], i) - dau(&tg[n - 1 - j], i)).length()).fold(0.0, f64::max)).fold(0.0, f64::max) * 1000.0
    } else { f64::NAN };
    // Liên tục ở chỗ nối pha: bước (max dời khớp, mm) quanh nx và nr; khung trùng hệt.
    let buoc = |f: usize| (0..k.so_xuong()).map(|i| (dau(&tg[f + 1], i) - dau(&tg[f], i)).length()).fold(0.0, f64::max) * 1000.0;
    let trung = (0..n - 1).filter(|&f| buoc(f) < 1e-6).count();
    let noi = |f: usize| if f >= 1 && f + 1 < n - 1 { format!("{:.1}/{:.1}/{:.1}", buoc(f - 1), buoc(f), buoc(f + 1)) } else { "-".into() };
    println!(
        "{tk:<5} {nhan:<10} {} n{n} | tt sau gót max {ngoai_z:.2} mm lề gót min {le_got:.2} mm meta_thiếu {:?} | thân v {v:.2}°/kh giật {giat:.3} (cổng {:.3}) đầu v {v_dau:.2} | trượt {:.3} chìm {:.3} lơ {:.3} | mông@chạm {mong:+.1} mm min {:+.1} | vượt {:?} | tay {:?}° cổ tay→đầu {:.0} →trục thân {:.0} mm, giữa giữ {tay_giu:.1}° | đối xứng {doi:.3} mm | nối xuống {} giữ→lên {} trùng {trung} | {ld:?}",
        if ld.is_empty() { "PASS" } else { "FAIL" }, ra.cd.meta.get("trong_tam_ngoai_de_mm"), kq.giat_than_30, c.truot_mm, c.chim_mm, c.lo_lung_mm,
        mong_min * 1000.0, kq.vuot_gioi_han, ra.cd.meta.get("tay_truoc_max_do"), toi_dau * 1000.0, toi_than * 1000.0, noi(nx), noi(nr)
    );
    let mut loi = Vec::new();
    let mut e = |dk: bool, s: String| if !dk { loi.push(format!("{tk}/{nhan}: {s}")) };
    e(ld.is_empty(), format!("cổng FAIL {ld:?}"));
    e(ngoai_z <= 0.01, format!("trọng tâm sau gót/trước mũi {ngoai_z:.2} mm (đo riêng)"));
    e(giat <= 1.0, format!("giật thân đo riêng {giat:.3}°/khung"));
    e(c.truot_mm <= 1.0 && c.chim_mm >= -0.5 && c.lo_lung_mm <= 1.0, format!("chân trượt/chìm/lơ {:?}", c));
    e(mong.abs() <= 5.0, format!("mông lúc chạm ghế lệch {mong:+.1} mm"));
    e(mong_min * 1000.0 >= -5.0, format!("mông xuyên ghế {:+.1} mm", mong_min * 1000.0));
    e(toi_dau >= 0.12 && toi_than >= 0.10, format!("cổ tay sát đầu/thân: {:.0}/{:.0} mm", toi_dau * 1000.0, toi_than * 1000.0));
    e(doi.is_nan() || doi < 0.01, format!("đứng lên không đối xứng ngồi xuống {doi:.3} mm"));
    e(trung == 0, format!("{trung} khung lặp hệt"));
    loi
}

fn ie(k: &BoKhung, t: TenVrm) -> usize {
    bat(k, t).unwrap()
}

#[test]
fn ngoi_mac_dinh_hinh_hoc_rieng() {
    let mut loi = Vec::new();
    for (tk, k) in cac_khung() {
        loi.extend(do_ngoi(tk, "mặc định", &k, &ThamSo::moi(30.0)));
    }
    assert!(loi.is_empty(), "{}", loi.join("\n"));
}

#[test]
fn ngoi_bien_the_hinh_hoc_rieng() {
    // TỒN đã biết, tách riêng (vẫn in), không tính lỗi mới — CHỈ phần trọng tâm, trên khung thật:
    // ghế 0,40 (tác giả báo 6,3–7,8 mm); `tay_truoc_toi_da` 90 = bản B chờ người dùng chọn (ghi chú ảnh: 8,6 / 9,2 mm).
    let (mut loi, mut ton) = (Vec::new(), Vec::new());
    for (tk, k) in cac_khung() {
        for (nhan, ts) in bien_the().into_iter().skip(1) {
            for l in do_ngoi(tk, nhan, &k, &ts) {
                let tt = l.contains("trọng tâm") || l.contains("[\"tt_ngoai_de\"]");
                if (nhan == "ghế 0,40" || nhan == "tay 90") && tk != "giả" && tt { ton.push(l) } else { loi.push(l) }
            }
        }
    }
    println!("TỒN (ghế 0,40, tay 90 trên khung thật):\n{}", ton.join("\n"));
    assert!(loi.is_empty(), "{}", loi.join("\n"));
}

#[test]
fn bang_de_leva_chep_khop_ban_goc() {
    // So trọng tâm của bản chép (`ngoi/tam.rs`, qua #[path]) với bản gốc trên nhiều tư thế, 4 khung.
    let mut lech = 0.0f64;
    for (_, k) in cac_khung() {
        for (ten, ts) in [("ngoi", ThamSo::moi(30.0)), ("quay_nguoi", ThamSo::moi(30.0)), ("thu_bien_do", ThamSo::moi(30.0)), ("chay", ThamSo::moi(30.0))] {
            let ra = bo(ten).sinh(&k, &ts).unwrap();
            for f in (0..ra.cd.so_khung).step_by(3) {
                let w = fk(&k, &ra.cd, f);
                lech = lech.max((tam::trong_tam_de_leva(&k, &w) - tt(&k, &w)).abs().max_element());
            }
        }
    }
    println!("de Leva chép vs gốc: lệch max {lech:.3e} m");
    assert!(lech <= 1e-9, "bảng de Leva chép lệch gốc {lech}");
}
