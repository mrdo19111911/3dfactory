//! Kiểm độc lập DONG-8.1, phần HÌNH HỌC RIÊNG (FK tự viết, không dùng bộ đo): chạm đất (không trượt / chìm / lơ lửng,
//! kể cả chân nghỉ của đứng nghỉ, ngồi, đi, chạy); khuỷu không bẻ ngang ngoài trục bản lề + góc gập 0…150°; gối không
//! gập ngược; chiều dài xương bất biến; không NaN. Mọi động tác mặc định trên khung thật (hạ tay 45, 0, mặc định).
mod kiem_8_1_chung;
use glam::DMat3;
use kiem_8_1_chung::*;
use xuong_dong::huong::m4_sang_d;
use xuong_dong_tac::kieu::*;

fn bo(ten: &str) -> Box<dyn BoSinhDongTac> {
    danh_sach().into_iter().find(|b| b.ten() == ten).unwrap()
}
const KHUNGS: [(&str, Kh); 3] = [("A45", Kh::That45), ("A0", Kh::That0), ("macdinh45", Kh::MacDinh45)];

#[test]
fn b_cham_dat_khong_truot_chim_lo_lung() {
    let mut loi = Vec::new();
    for (tk, kh) in KHUNGS {
        let k = khung(kh);
        for b in danh_sach() {
            let ten = b.ten();
            let ra = b.sinh(k, &ThamSo::moi(30.0)).unwrap();
            let tg = fk_het(k, &ra.cd);
            let c = do_cham(k, &ra, &tg);
            println!("{tk}/{ten}: {} khoảng chạm; trượt {:.3} mm, chìm min {:.3} mm, lơ lửng max {:.3} mm", c.so_khoang, c.truot_mm, c.chim_mm, c.lo_lung_mm.max(-1.0));
            if c.so_khoang > 0 && c.truot_mm > 1.0 { loi.push(format!("{tk}/{ten}: trượt {:.3} mm > 1", c.truot_mm)); }
            if ten != "thu_bien_do" && c.chim_mm < -1.0 { loi.push(format!("{tk}/{ten}: chìm {:.3} mm", c.chim_mm)); }
            if c.so_khoang > 0 && c.lo_lung_mm > 1.0 { loi.push(format!("{tk}/{ten}: lơ lửng {:.3} mm trong khoảng chạm", c.lo_lung_mm)); }
        }
    }
    assert!(loi.is_empty(), "{}", loi.join("\n"));
}

/// Điểm thấp nhất (mm) của mỗi bàn chân ở mỗi khung (3 điểm tì), bằng FK riêng.
fn thap_nhat(k: &BoKhung, tg: &[Vec<M4>], ben: Ben) -> Vec<f64> {
    let b = diem_de(k, ben).unwrap();
    let ds: Vec<(usize, V3)> = [Some(b.got), Some(b.de), b.dau_ngon]
        .into_iter().flatten().map(|d| (d.xuong, m4_sang_d(k.xuong[d.xuong].nghi).inverse().transform_point3(d.vi_tri))).collect();
    tg.iter().map(|w| ds.iter().map(|(x, c)| w[*x].transform_point3(*c).y * 1000.0).fold(f64::MAX, f64::min)).collect()
}

#[test]
fn b_chan_nghi_va_chan_ngoi_nam_tren_san() {
    // Đứng nghỉ: CẢ chân nghỉ (tác giả chưa soi); ngồi: cả hai chân. Điểm thấp nhất mỗi chân mỗi khung ∈ [−1, +1] mm.
    let mut loi = Vec::new();
    for (tk, kh) in KHUNGS {
        let k = khung(kh);
        for (ten, ts) in [("dung_nghi", ThamSo::moi(30.0)), ("dung_nghi", ThamSo::moi(30.0).dat("ben_tru", 1.0)),
                          ("dung_nghi", ThamSo::moi(30.0).dat("nghieng_hong", 8.0).dat("dung_dua", 0.03)), ("ngoi", ThamSo::moi(30.0))] {
            let ra = bo(ten).sinh(k, &ts).unwrap();
            let tg = fk_het(k, &ra.cd);
            for ben in [Ben::Trai, Ben::Phai] {
                let t = thap_nhat(k, &tg, ben);
                let (lo, hi) = (t.iter().cloned().fold(f64::MAX, f64::min), t.iter().cloned().fold(f64::MIN, f64::max));
                println!("{tk}/{ten} {ts:?} chân {ben:?}: điểm thấp nhất ∈ [{lo:.3}, {hi:.3}] mm");
                if lo < -1.0 || hi > 1.0 { loi.push(format!("{tk}/{ten}/{ben:?}: [{lo:.3}, {hi:.3}] mm")); }
            }
        }
    }
    assert!(loi.is_empty(), "{}", loi.join("\n"));
}

fn m3(m: M4) -> DMat3 { DMat3::from_mat4(m) }
fn dau(m: M4) -> V3 { m.w_axis.truncate() }

/// Số đo khớp bản lề (tren, giua, duoi): (g0 nghỉ độ, bẻ ngang max độ [None nếu g0 < 15°], gập có dấu min/max độ).
fn do_ban_le(k: &BoKhung, tg: &[Vec<M4>], t: [TenVrm; 3], truoc: bool) -> (f64, Option<f64>, f64, f64) {
    let i = t.map(|x| k.vrm_xuong(x).unwrap());
    let n0: Vec<M4> = i.iter().map(|&x| m4_sang_d(k.xuong[x].nghi)).collect();
    let (u0, w0) = ((dau(n0[1]) - dau(n0[0])).normalize(), (dau(n0[2]) - dau(n0[1])).normalize());
    let g0 = u0.dot(w0).clamp(-1.0, 1.0).acos().to_degrees();
    let nl = m3(n0[0]).transpose() * u0.cross(w0).normalize_or_zero(); // trục bản lề nghỉ trong hệ đoạn trên
    let fl = m3(n0[0]).transpose() * TRUOC;
    let (mut bang, mut mn, mut mx) = (0.0f64, f64::MAX, f64::MIN);
    for w in tg {
        let (u, v) = ((dau(w[i[1]]) - dau(w[i[0]])).normalize(), (dau(w[i[2]]) - dau(w[i[1]])).normalize());
        let r = m3(w[i[0]]);
        bang = bang.max((r.transpose() * v).dot(nl).clamp(-1.0, 1.0).asin().to_degrees().abs());
        let a = u.dot(v).clamp(-1.0, 1.0).acos().to_degrees();
        let dau_goc = if truoc {
            // gối: gập = đoạn dưới đi RA SAU so với đoạn trên theo hướng "trước" gắn với đùi
            let f = r * fl;
            if (v - u).dot(f) <= 0.0 { 1.0 } else { -1.0 }
        } else if g0 >= 15.0 {
            u.cross(v).dot(r * nl).signum()
        } else { 1.0 };
        mn = mn.min(a * dau_goc);
        mx = mx.max(a * dau_goc);
    }
    (g0, (g0 >= 15.0).then_some(bang), mn, mx)
}

#[test]
fn b_khuyu_ban_le_goi_khong_gap_nguoc_xuong_bat_bien() {
    use TenVrm::*;
    let mut loi = Vec::new();
    for (tk, kh) in KHUNGS {
        let k = khung(kh);
        for b in danh_sach() {
            let ten = b.ten();
            let ra = b.sinh(k, &ThamSo::moi(30.0)).unwrap();
            let tg = fk_het(k, &ra.cd);
            match kiem_hinh(k, &ra.cd, &tg) {
                Ok(l) => { if l > 1e-4 { loi.push(format!("{tk}/{ten}: xương dài đổi {l:.2e} m")); } }
                Err(e) => loi.push(format!("{tk}/{ten}: {e}")),
            }
            for (nhan, t, gối) in [("khuỷu T", [LeftUpperArm, LeftLowerArm, LeftHand], false), ("khuỷu P", [RightUpperArm, RightLowerArm, RightHand], false),
                                   ("gối T", [LeftUpperLeg, LeftLowerLeg, LeftFoot], true), ("gối P", [RightUpperLeg, RightLowerLeg, RightFoot], true)] {
                let (g0, bang, mn, mx) = do_ban_le(k, &tg, t, gối);
                println!("{tk}/{ten} {nhan}: g0 nghỉ {g0:.1}°, bẻ ngang max {}, gập có dấu [{mn:.1}, {mx:.1}]°",
                         bang.map_or("n/a (g0<15°)".into(), |x| format!("{x:.3}°")));
                if let Some(x) = bang { if !gối && x > 0.5 { loi.push(format!("{tk}/{ten}/{nhan}: bẻ ngang {x:.3}° > 0,5")); } }
                if !gối && (mn < -1.0 || mx > 150.0) { loi.push(format!("{tk}/{ten}/{nhan}: gập [{mn:.1}, {mx:.1}] ngoài 0…150")); }
                // gối: không gập ngược hơn tư thế nghỉ (cho 1° dung sai); khớp cổ nhớ thân quay người nên chỉ xét khi chân có chạm
                let nghi_goi = if gối { do_ban_le(k, &fk_het(k, &ChuyenDong::nghi(k, 1, 30.0, "n")), t, true).2 } else { 0.0 };
                if gối && mn < nghi_goi.min(0.0) - 1.0 { loi.push(format!("{tk}/{ten}/{nhan}: gối gập ngược {mn:.2}° (nghỉ {nghi_goi:.2}°)")); }
            }
        }
    }
    assert!(loi.is_empty(), "{}", loi.join("\n"));
}

#[test]
fn b_ngoi_trong_tam_tren_de_chan_toi_luc_cham_ghe() {
    // Doc của ngoi.rs hứa: trọng tâm trên đế chân tới lúc chạm ghế. Đo bằng trọng tâm của xuong-dong-do (FK riêng) so với
    // khoảng z [gót sau nhất, mũi trước nhất] của hai chân. Khung giả = đối chứng (in, không assert); khung thật assert.
    let gia = xuong_dong::gia::khung_gia(0, true, &[]);
    let mut loi = Vec::new();
    for (tk, k) in std::iter::once(("giả", &gia)).chain(KHUNGS.iter().map(|(n, kh)| (*n, khung(*kh)))) {
        let ra = bo("ngoi").sinh(k, &ThamSo::moi(30.0)).unwrap();
        let tg = fk_het(k, &ra.cd);
        let nx = (ra.moc.iter().find(|m| m.0 == "cham_ghe").unwrap().1 * 30.0).round() as usize;
        let (mut ngoai, mut vuot, mut z_min) = (0, 0.0f64, f64::MAX);
        let (mut got_sau, mut mui_truoc) = (f64::MAX, f64::MIN);
        for ben in [Ben::Trai, Ben::Phai] {
            let b = diem_de(k, ben).unwrap();
            for d in [Some(b.got), Some(b.de), b.dau_ngon].into_iter().flatten() {
                got_sau = got_sau.min(d.vi_tri.z);
                mui_truoc = mui_truoc.max(d.vi_tri.z);
            }
        }
        for f in 0..=nx {
            let z = xuong_dong_do::trong_tam::trong_tam_the_gioi(k, &tg[f]).z;
            z_min = z_min.min(z);
            let v = (got_sau - z).max(z - mui_truoc).max(0.0);
            if v > 0.0 { ngoai += 1; vuot = vuot.max(v); }
        }
        println!("{tk}/ngoi: đế chân z ∈ [{got_sau:.3}, {mui_truoc:.3}] m; {ngoai}/{} khung trọng tâm ngoài đế, vượt max {:.1} mm", nx + 1, vuot * 1000.0);
        if tk != "giả" && ngoai > 0 { loi.push(format!("{tk}: {ngoai} khung trọng tâm ngoài đế, vượt {:.1} mm", vuot * 1000.0)); }
    }
    assert!(loi.is_empty(), "{}", loi.join("\n"));
}
