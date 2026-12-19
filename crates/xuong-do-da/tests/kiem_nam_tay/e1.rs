//! Phần E1 của `kiem_nam_tay.rs` (tách để file < 300 dòng).
use super::*;

// ---------- E1: ứng viên VÒNG 2, thước ĐỘC LẬP (định nghĩa góc + bán kính tự chép) ----------

fn tim_goc(ca: &Ca) -> [Goc; 2] {
    let tg = ca.dang(&ca.tt_nam).tg;
    tim_kiem::tim_doi_xung(&Tay::moi(ca, &tg, 0), &Tay::moi(ca, &tg, 1))
}

fn dung_uv(ca: &Ca, g: &[Goc; 2]) -> TuTheChuan {
    let tg = ca.dang(&ca.tt_nam).tg;
    ung_vien(ca, [&Tay::moi(ca, &tg, 0), &Tay::moi(ca, &tg, 1)], [&g[0], &g[1]])
}

/// Trục + góc theo ĐÚNG định nghĩa `xuong-dong/src/gioi_han.rs` (bản chép của TÔI, không dùng `goc_bang.rs` của tác giả).
fn k_truc(ca: &Ca, b: usize) -> (DMat3, DVec3, DVec3, DVec3) {
    let n = ca.nv.khung.xuong[b].nghi.as_dmat4();
    let y = n.y_axis.truncate().normalize();
    let z0 = n.z_axis.truncate();
    let z = (z0 - z0.dot(y) * y).normalize();
    let r0 = DMat3::from_cols(y.cross(z), y, z);
    let bs = if ca.ben[b] == 1 { -1.0 } else { 1.0 };
    let lb = y.cross(DVec3::Z).normalize() * bs;
    let f = (lb - 0.6 * DVec3::Z).normalize();
    let mut g = y.cross(f);
    if g.length() < 0.3 { let g2 = y.cross(lb); if g2.length() > g.length() { g = g2 } }
    let g = g.normalize();
    let a = y.cross(g);
    (r0, y, g, if g.dot(DVec3::Y) >= 0.0 { a } else { -a })
}

fn k_goc(ca: &Ca, b: usize, q: Quat) -> [f64; 3] {
    let (r0, y, g, a) = k_truc(ca, b);
    let v = r0 * DVec3::new(q.x as f64, q.y as f64, q.z as f64);
    let mut w = DQuat::from_xyzw(v.x, v.y, v.z, q.w as f64).normalize();
    if w.w < 0.0 { w = -w }
    let p = DVec3::new(w.x, w.y, w.z).dot(y);
    let nn = w.w.hypot(p);
    let tw = DQuat::from_xyzw(y.x * p / nn, y.y * p / nn, y.z * p / nn, w.w / nn);
    let sw = w * tw.conjugate();
    let sw = if sw.w < 0.0 { -sw } else { sw };
    let vv = DVec3::new(sw.x, sw.y, sw.z);
    let vr = if vv.length() < 1e-300 { DVec3::ZERO } else { vv * (2.0 * vv.length().atan2(sw.w) / vv.length()) };
    [(2.0 * p.atan2(w.w)).to_degrees(), vr.dot(g).to_degrees(), vr.dot(a).to_degrees()]
}

const K_GH: [[(f64, f64); 3]; 3] = [
    [(-30.0, 30.0), (-20.0, 50.0), (-40.0, 40.0)], [(-15.0, 15.0), (-10.0, 60.0), (-15.0, 15.0)], [(-10.0, 10.0), (-20.0, 80.0), (-10.0, 10.0)]];

/// Tư thế VÒNG 1 dựng lại từ công thức cũ (gập quanh y(Meta)×y(Prox), dạng quanh trục ⟂, xoắn quanh xương Meta).
fn dung_v1(ca: &Ca) -> TuTheChuan {
    let k = &ca.nv.khung;
    let nghi = xuong_kieu::dong_hoc::nghi_cuc_bo(k);
    let mut t = ca.tt_nam.clone();
    for s in 0..2 {
        let sg = if s == 0 { 1.0 } else { -1.0 };
        let c = &ca.dai[s][1];
        let y = |i: usize| k.xuong[c[i]].nghi.y_axis.truncate().as_dvec3().normalize();
        let truc = y(0).cross(y(1)).normalize();
        let dang = truc.cross(y(0)).normalize();
        let tp = [(18.0, 40.0 * sg, 30.0 * sg), (42.5, 0.0, 0.0), (40.0, 6.0 * sg, 0.0)];
        for i in 0..3 {
            let (f, a, w) = tp[i];
            let q = |ax: DVec3, g: f64| DQuat::from_axis_angle(ax, g.to_radians());
            let r0 = DQuat::from_mat3(&DMat3::from_mat4(k.xuong[c[i]].nghi.as_dmat4())).normalize();
            let l = (r0.inverse() * (q(dang, a) * q(truc, f) * q(y(0), w)) * r0).normalize();
            let ql = Quat::from_xyzw(l.x as f32, l.y as f32, l.z as f32, l.w as f32);
            t.xoay[c[i]] = ql;
            t.tu_the.cuc_bo[c[i]] = Trs { r: (nghi[c[i]].r * ql).normalize(), ..nghi[c[i]].clone() };
        }
    }
    t
}

/// Hình dạng ngón cái ở dáng `tg` của tay `s`: (góc cái–mặt lòng bàn °, đầu cái→tâm bàn mm, đầu cái→mặt đốt giữa trỏ/giữa mm,
/// đầu cái→đỉnh da ngón khác gần nhất mm, cách tâm bàn của đầu ngón dài trung bình mm, phía lưng?).
fn hinh_cai(ca: &Ca, d: &ctx::Dang, s: usize) -> [f64; 6] {
    let k = &ca.nv.khung;
    let tg = &d.tg;
    let h = |b: usize| tg[b].w_axis.truncate().as_dvec3();
    let mut tam = h(ca.dai[s][0][0]);
    for ch in 2..6 { tam += h(ca.dai[s][ch][0]) }
    tam /= 5.0;
    let nm = (h(ca.dai[s][2][0]) - h(ca.dai[s][0][0])).cross(h(ca.dai[s][5][0]) - h(ca.dai[s][0][0])).normalize();
    let c = &ca.dai[s][1];
    let (a2, tip) = doan_xuong(&tg[c[2]], k.xuong[c[2]].dai);
    let hd = (tip - a2).normalize();
    let goc = hd.dot(nm).abs().asin().to_degrees();
    let (mut mat, mut lung) = (f64::INFINITY, false);
    for ch in [2usize, 3] {
        let b = ca.dai[s][ch][1];
        let (a, e) = doan_xuong(&tg[b], k.xuong[b].dai);
        let (dd, t) = kc_doan_diem(tip, a, e);
        mat = mat.min((dd - ca.bk[b]) * 1e3);
        lung |= tip.distance(tam) > (a + (e - a) * t).distance(tam);
    }
    let da_ngon = (0..ca.nv.dinh.len()).filter(|&v| ca.cw[s][v][1] < 0.5 && ca.cw[s][v][..6].iter().sum::<f32>() >= 0.5)
        .map(|v| tip.distance(d.dinh[v].as_dvec3())).fold(f64::INFINITY, f64::min) * 1e3;
    let mut dau = 0.0;
    for ch in 2..6 { let b = *ca.dai[s][ch].last().unwrap(); dau += doan_xuong(&tg[b], k.xuong[b].dai).1.distance(tam) / 4.0 }
    [goc, tip.distance(tam) * 1e3, mat, da_ngon, dau * 1e3, lung as u8 as f64]
}

fn xuyen_cai(ca: &Ca, d: &ctx::Dang, s: usize) -> usize {
    let sub: Vec<[u32; 3]> = ca.tam_tay[s].iter().map(|&t| ca.nv.tam[t as usize]).collect();
    let dinh: Vec<DVec3> = d.dinh.iter().map(|p| p.as_dvec3()).collect();
    let cai = |t: &[u32; 3]| t.iter().all(|&v| ca.cw[s][v as usize][1] >= 0.5);
    xuong_do_da::xuyen::cap_tu_xuyen_f64(&dinh, &sub).into_iter().filter(|&(i, j)| cai(&sub[i as usize]) != cai(&sub[j as usize])).count()
}

fn cac_cau_hinh() -> Vec<(&'static str, NhanVat, CauHinhNgon)> {
    let goc = antonia();
    let p14 = xuong_phu::cau_hinh::them_mac_dinh(&goc).unwrap();
    let p16 = xuong_phu::cau_hinh_16::them_theo_16(&goc, &xuong_phu::cau_hinh_16::DE_XUAT_16).unwrap();
    vec![("mac_dinh", p14.clone(), CauHinhNgon::default()), ("goc_gon", p14.clone(), CauHinhNgon::GOC_GON), ("goc_ke", p14, CauHinhNgon::GOC_KE),
         ("p16_goc_gon", p16, CauHinhNgon::GOC_GON)]
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture --test-threads=1"]
fn kiem_e1_vong2() {
    let cs = cac_cau_hinh();
    let ca_t = moi_cu(&cs[1].1, &cs[1].2);
    let g = tim_goc(&ca_t);
    for s in 0..2 { println!("E1 tay {s} p {:.2?} khả thi {} da {:.2} ghi_chu {}", g[s].p, g[s].kha_thi, g[s].da, g[s].ghi_chu) }
    // nghiệm KHÔNG phạt da: hở an toàn + đầu cái phía lưng, chỉ tối thiểu hoá khoảng cách tới mặt lưng
    let tg0 = ca_t.dang(&ca_t.tt_nam).tg;
    let (tl, tr) = (Tay::moi(&ca_t, &tg0, 0), Tay::moi(&ca_t, &tg0, 1));
    // API mới: không còn `luoi()`; thay bằng tìm cực tiểu `xa` (cùng ý: chỉ kéo đầu cái về mặt lưng) trong miền cả hai tay khả thi.
    let khong_phat = tim_kiem::tim_cuc_tri(&|p| {
        if tl.kha_thi(p) && tr.kha_thi(&tim_kiem::guong(p)) { tl.cham(p).xa } else { f64::INFINITY }
    }).map(|x| x.1);
    let g_kp = khong_phat.map(|p| {
        let q = tim_kiem::guong(&p);
        let (cl, cr) = (tl.cham(&p), tr.cham(&q));
        [Goc { p, ho: cl.ho, xa: cl.xa, goc: cl.goc, kha_thi: true, da: f64::NAN, ghi_chu: String::new() },
         Goc { p: q, ho: cr.ho, xa: cr.xa, goc: cr.goc, kha_thi: true, da: f64::NAN, ghi_chu: String::new() }]
    });
    if let Some(x) = &g_kp { println!("E1 KHÔNG-PHẠT-DA p {:.2?} (xa {:.1} mm)", x[0].p, x[0].xa * 1e3) } else { println!("E1 KHÔNG-PHẠT-DA: không nghiệm") }
    let v1 = {
        let mut t = dung_v1(&ca_t);
        t.ten = "v1".into();
        t
    };
    for (ten, nvp, ch) in &cs {
        let mut ca = moi_cu(nvp, ch);
        let uv = dung_uv(&ca, &g);
        let (c, d1, d2) = (ca.dang(&ca.tt_nam), ca.dang(&v1), ca.dang(&uv));
        println!("=== E1 [{ten}]");
        // (2) góc
        let mut vmax = 0f64;
        for s in 0..2 {
            let m: Vec<String> = (0..3).map(|i| {
                let b = ca.dai[s][1][i];
                let a = k_goc(&ca, b, uv.xoay[b]);
                let v = (0..3).map(|j| (K_GH[i][j].0 - a[j]).max(a[j] - K_GH[i][j].1).max(0.0)).fold(0.0, f64::max);
                vmax = vmax.max(v);
                format!("{:+.1}/{:+.1}/{:+.1}", a[0], a[1], a[2])
            }).collect();
            println!("  (2) góc tay {s} CMC|MCP|IP (xoắn/gập/dạng) {} ; 4 ngón khác cổng: {}", m.join(" | "),
                     (0..ca.nv.khung.so_xuong()).filter(|b| !ca.dai[s][1].contains(b) && uv.xoay[*b] != ca.tt_nam.xoay[*b]).count());
        }
        println!("  (2) vượt giới hạn max {vmax:.3}°");
        // (1) hở theo bán kính của tôi
        let goc_bk = ca.bk.clone();
        let p90 = bk_phan_vi(&ca, 0.90);
        for (bt, bk) in [("trung vị", goc_bk.clone()), ("x1,15", goc_bk.iter().map(|x| x * 1.15).collect()), ("p75", bk_phan_vi(&ca, 0.75)), ("p90(tôi)", p90)] {
            let r: Vec<String> = (0..2).map(|s| {
                let (hc, hu) = (ho_cap_bk(&ca, &c.tg, s, &bk), ho_cap_bk(&ca, &d2.tg, s, &bk));
                let m = hu[..5].iter().cloned().fold(f64::INFINITY, f64::min) * 1e3;
                let mc = hc[..5].iter().cloned().fold(f64::INFINITY, f64::min) * 1e3;
                format!("tay {s} min cái {m:+.2} (cổng {mc:+.2}) [cái–trỏ {:+.1} giữa {:+.1} nhẫn {:+.1} út {:+.1} lòngbàn {:+.1}]", hu[0] * 1e3, hu[1] * 1e3, hu[2] * 1e3, hu[3] * 1e3, hu[4] * 1e3)
            }).collect();
            println!("  (1) bán kính {bt:<9}: {}", r.join(" ; "));
        }
        ca.bk = goc_bk;
        // (3) hình dạng
        for (nhan, d) in [("cổng", &c), ("vòng1", &d1), ("vòng2", &d2)] {
            let h = hinh_cai(&ca, d, 0);
            println!("  (3) {nhan:<6} tay 0: góc cái–mặt lòng bàn {:.0}° | đầu cái→tâm bàn {:.0} mm (đầu ngón dài {:.0}) | →mặt đốt giữa trỏ/giữa {:.1} mm | →da ngón khác gần nhất {:.1} mm | phía lưng {} | cặp da cái xuyên ngón {}",
                     h[0], h[1], h[4], h[2], h[3], h[5] > 0.5, xuyen_cai(&ca, d, 0));
        }
        let km = |d: &ctx::Dang| -> f64 {
            let k = &ca.nv.khung;
            let m = (0..3).map(|i| { let (l, r) = (ca.dai[0][1][i], ca.dai[1][1][i]); let (a1, e1) = doan_xuong(&d.tg[l], k.xuong[l].dai); let (a2, e2) = doan_xuong(&d.tg[r], k.xuong[r].dai);
                let mi = |p: DVec3| DVec3::new(-p.x, p.y, p.z); a1.distance(mi(a2)).max(e1.distance(mi(e2))) }).fold(0.0, f64::max);
            m * 1e3
        };
        println!("  (4) đối xứng gương lớn nhất (mm): cổng {:.3} vòng1 {:.3} vòng2 {:.3}", km(&c), km(&d1), km(&d2));
        // bảng ô
        let (kc, ku) = (do_bang::cham(&ca, &ca.tt_nam), do_bang::cham(&ca, &uv));
        println!("  Ô đạt cổng {} → vòng2 {} ; lật thực L/R cổng {}/{} → {}/{}", kc[0].o_dat + kc[1].o_dat, ku[0].o_dat + ku[1].o_dat, kc[0].lat_thuc, kc[1].lat_thuc, ku[0].lat_thuc, ku[1].lat_thuc);
        let kv = do_bang::cham(&ca, &v1);
        println!("  Ô đạt vòng1 {} ; lật thực L/R {}/{}", kv[0].o_dat + kv[1].o_dat, kv[0].lat_thuc, kv[1].lat_thuc);
        if let Some(x) = &g_kp {
            let u2 = dung_uv(&ca, x);
            let k2 = do_bang::cham(&ca, &u2);
            let d3 = ca.dang(&u2);
            let h = hinh_cai(&ca, &d3, 0);
            println!("  KHÔNG-PHẠT-DA: ô đạt {} lật thực {}/{} ; đầu cái→mặt đốt {:.1} mm, →da ngón {:.1} mm, cặp da xuyên {}", k2[0].o_dat + k2[1].o_dat, k2[0].lat_thuc, k2[1].lat_thuc, h[2], h[3], xuyen_cai(&ca, &d3, 0));
        }
        for (x, y) in do_bang::trang_thai(&ca, &ca.tt_nam).iter().zip(do_bang::trang_thai(&ca, &uv)).filter(|(x, y)| x.2 != y.2) {
            println!("  ĐỔI ô {} (tay {}): cổng {} → vòng2 {} | {}", x.0, x.1, x.2, y.2, y.3);
        }
    }
}
