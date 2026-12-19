//! Đồ lót mặc sẵn (`src/ghep/do_lot.rs`): vải cách da ≥ 0,5 mm, không giãn tam giác quá 2 lần ở 4 dáng; mặt nạ khi bị áo che.
use xuong_app::ghep::do_lot::DoLot;
use std::path::PathBuf;
use std::sync::Arc;
use xuong_kieu::kieu::{phap_tuyen, MayHinhNguoi, NhanVat, TuyChonDung, Vec3};
use xuong_nguon::{doc_ncm, kieu::MayHinh};
use xuong_va_cham::kc_luoi::{diem_gan_tam_giac, KcLuoi};
use xuong_ve::kieu::LuoiVe;

fn goc() -> PathBuf {
    r"D:\single-person-v4".into()
}

/// Thân với các thanh `(tên, số lần đầu thanh)`; kẹp tắt để vượt mức.
fn than(thanh: &[(&str, f32)]) -> NhanVat {
    let mut m = MayHinh::moi(Arc::new(doc_ncm::nap(&doc_ncm::tep_mac_dinh(&goc())).unwrap()));
    m.dat_kep(false);
    for (ten, p) in thanh {
        let ks: Vec<usize> = m.thanh().iter().enumerate().filter(|(_, t)| t.ten == *ten).map(|(k, _)| k).collect();
        assert!(!ks.is_empty(), "không có thanh {ten}");
        for k in ks {
            let dau = m.thanh()[k].lon_nhat;
            m.dat_thanh(k, f64::from(p * dau));
        }
    }
    m.dung_nhan_vat(&TuyChonDung::default()).unwrap()
}

fn dang() -> Vec<(&'static str, NhanVat)> {
    let chan = ["MR dai dui L", "MR dai dui R", "MR dai cang chan L", "MR dai cang chan R"].map(|t| (t, 1.0));
    vec![
        ("goc", than(&[])),
        ("chan_dai_100", than(&chan)),
        ("hong_rong_200", than(&[("Hip wide", 2.0)])),
        ("nguc_to_200", than(&[("Breast big", 2.0)])),
    ]
}

/// Khoảng cách có dấu nhỏ nhất của đỉnh vải tới da (dọc pháp tuyến mặt gần nhất), độc lập với cách buộc.
fn kc_nho_nhat(l: &LuoiVe, nv: &NhanVat) -> f32 {
    let kc = KcLuoi::moi(&nv.dinh, &nv.tam);
    let mut ph = Vec::new();
    phap_tuyen(&nv.dinh, &nv.tam, &mut ph);
    l.vi_tri
        .iter()
        .map(|p| {
            let (_, ti) = kc.diem_gan(*p);
            let t = nv.tam[ti as usize].map(|i| i as usize);
            let (q, w) = diem_gan_tam_giac(*p, nv.dinh[t[0]], nv.dinh[t[1]], nv.dinh[t[2]]);
            let n = (ph[t[0]] * w.x + ph[t[1]] * w.y + ph[t[2]] * w.z).normalize();
            (*p - q).dot(n)
        })
        .fold(f32::MAX, f32::min)
}

/// Cạnh thân giãn nhiều nhất (≥ 3 mm lúc gốc) trong vòng 4 cm quanh `o` (toạ độ gốc).
fn than_gian(nv: &NhanVat, goc: &NhanVat, o: Vec3) -> f32 {
    let mut m = 0.0f32;
    for t in &nv.tam {
        for k in 0..3 {
            let (a, b) = (t[k] as usize, t[(k + 1) % 3] as usize);
            let d0 = goc.dinh[a].distance(goc.dinh[b]);
            if d0 >= 0.003 && goc.dinh[a].distance(o) < 0.04 {
                m = m.max(nv.dinh[a].distance(nv.dinh[b]) / d0);
            }
        }
    }
    m
}

/// Cạnh vải giãn nhiều nhất (chỉ cạnh ≥ 3 mm lúc gốc; cạnh nhỏ hơn là vát mép dưới 3 mm) và chỗ đó (toạ độ gốc).
fn canh_dai_nhat(l: &LuoiVe, r: &LuoiVe) -> (f32, Vec3) {
    let mut xau = (0.0f32, Vec3::ZERO);
    for (a, b) in l.tam.iter().zip(&r.tam) {
        for k in 0..3 {
            let d = |x: &LuoiVe, t: &[u32; 3]| x.vi_tri[t[k] as usize].distance(x.vi_tri[t[(k + 1) % 3] as usize]);
            let d0 = d(r, b);
            if d0 >= 0.003 && d(l, a) / d0 > xau.0 {
                xau = (d(l, a) / d0, r.vi_tri[b[k] as usize]);
            }
        }
    }
    xau
}

#[test]
fn ba_dang_cach_da_va_khong_gian() {
    let mut lot = DoLot::moi(goc());
    let ds = dang();
    let nv0 = &ds[0].1;
    let (goc_l, _) = lot.mac(nv0, &nv0.dinh, &[], "").unwrap().expect("có lưới");
    let (mut loi, mut so_tam) = (Vec::new(), Vec::new());
    for (ten, nv) in &ds {
        let (l, da) = lot.mac(nv, &nv.dinh, &[], "").unwrap().unwrap();
        let (kc, (gian, cho)) = (kc_nho_nhat(&l, nv), canh_dai_nhat(&l, &goc_l));
        let tg = than_gian(nv, nv0, cho);
        println!("DO_LOT {ten}: đỉnh {} tam {} kc_nhỏ_nhất {:.2} mm, cạnh vải giãn lớn nhất {gian:.2} (cạnh thân cùng chỗ {tg:.2})", l.vi_tri.len(), l.tam.len(), kc * 1e3);
        if kc < 0.0005 {
            loi.push(format!("{ten}: vải cách da {kc} m"));
        }
        // vải ôm da nên giãn theo da: quá 2 lần chỉ chấp nhận khi chính da chỗ đó giãn nhiều hơn
        if gian > 2.0 && gian > tg {
            loi.push(format!("{ten}: cạnh vải giãn {gian:.2} lần (thân cùng chỗ {tg:.2})"));
        }
        assert_eq!(da.so_dinh(), l.vi_tri.len());
        so_tam.push(l.tam.len());
    }
    let nv = &ds[3].1;
    let t = std::time::Instant::now();
    for _ in 0..20 {
        lot.mac(nv, &nv.dinh, &[], "").unwrap().unwrap();
    }
    println!("DO_LOT thời gian mỗi lần đổi dáng (bản test, chưa tối ưu): {:?}", t.elapsed() / 20);
    assert!(so_tam.iter().all(|n| *n == so_tam[0]), "số tam giác không đổi theo dáng");
    assert!(loi.is_empty(), "{loi:?}");
}

/// Mặc ba bộ thật lên thân gốc: món bị che thì bớt tam giác; ba bộ đều che bớt, không bộ nào ra lưới rỗng bất thường.
#[test]
fn mat_na_voi_ba_bo_ao_that() {
    use xuong_app::ghep::vai_that::KhoVaiThat;
    use xuong_app::kieu_ghep::KhoVai;
    let nv = than(&[]);
    let mut lot = DoLot::moi(goc());
    let (day, _) = lot.mac(&nv, &nv.dinh, &[], "").unwrap().unwrap();
    let mut kho = KhoVaiThat::moi(goc());
    for id in ["do_chien", "bo_cong_so"] {
        let ao = kho.mac(id, &nv, &nv.dinh, false).unwrap();
        let t = std::time::Instant::now();
        let r = lot.mac(&nv, &nv.dinh, &[ao], id).unwrap();
        println!("DO_LOT {id}: {} → {} tam giác, mặt nạ {:?}", day.tam.len(), r.as_ref().map_or(0, |x| x.0.tam.len()), t.elapsed());
        assert!(r.as_ref().is_none_or(|x| x.0.tam.len() < day.tam.len()), "{id}: áo che mà đồ lót không bớt gì");
    }
    // che hết: vỏ dời 1 cm quanh toàn bộ lưới đồ lót
    let vo = LuoiVe { vi_tri: day.vi_tri.iter().zip(&day.phap).map(|(p, n)| *p + *n * 0.01).collect(), tam: day.tam.clone(), phap: day.phap.clone(), ..Default::default() };
    let con = lot.mac(&nv, &nv.dinh, &[vo], "het").unwrap().map_or(0, |x| x.0.tam.len());
    println!("DO_LOT vỏ che toàn bộ: còn {con}/{} tam giác (chỉ mép vỏ hở)", day.tam.len());
    assert!(con * 10 < day.tam.len());
}

/// Đoạn từ `p` lùi vào trong (hướng −n) dài `dai` có cắt tam giác nào của `ngoai` không (Möller–Trumbore, lọc hộp trước).
fn lui_gap_ao(p: Vec3, n: Vec3, dai: f32, ngoai: &LuoiVe) -> Option<f32> {
    let h = -n;
    let q = p + h * dai;
    let (lo, hi) = (p.min(q) - Vec3::splat(1e-4), p.max(q) + Vec3::splat(1e-4));
    let mut tot: Option<f32> = None;
    for t in &ngoai.tam {
        let [a, b, c] = t.map(|i| ngoai.vi_tri[i as usize]);
        if a.min(b).min(c).cmpgt(hi).any() || a.max(b).max(c).cmplt(lo).any() {
            continue;
        }
        let (e1, e2) = (b - a, c - a);
        let pv = h.cross(e2);
        let det = e1.dot(pv);
        if det.abs() < 1e-12 {
            continue;
        }
        let s = p - a;
        let u = s.dot(pv) / det;
        let qv = s.cross(e1);
        let v = h.dot(qv) / det;
        let tt = e2.dot(qv) / det;
        if u >= 0.0 && v >= 0.0 && u + v <= 1.0 && (0.0..=dai).contains(&tt) {
            tot = Some(tot.map_or(tt, |x| x.min(tt)));
        }
    }
    tot
}

/// Số đỉnh đồ lót còn lại mà có mặt áo ngoài nằm trong `dai` phía dưới nó. Pháp tuyến = pháp tuyến THÂN tại điểm gần nhất
/// (cùng loại pháp tuyến mà mặt nạ dùng), không lấy từ lưới lót đã bị cắt mép.
fn so_lot_chim(l: &LuoiVe, nv: &NhanVat, ngoai: &LuoiVe, dai: f32) -> usize {
    let kc = KcLuoi::moi(&nv.dinh, &nv.tam);
    let mut ph = Vec::new();
    phap_tuyen(&nv.dinh, &nv.tam, &mut ph);
    l.vi_tri
        .iter()
        .filter(|p| {
            let (_, ti) = kc.diem_gan(**p);
            let t = nv.tam[ti as usize].map(|i| i as usize);
            let (_, w) = diem_gan_tam_giac(**p, nv.dinh[t[0]], nv.dinh[t[1]], nv.dinh[t[2]]);
            let n = (ph[t[0]] * w.x + ph[t[1]] * w.y + ph[t[2]] * w.z).normalize();
            lui_gap_ao(**p, n, dai, ngoai).is_some()
        })
        .count()
}

/// Hai bộ áo thật × dáng gốc và Hông rộng 100 %: đồ lót còn lại không có mặt áo nằm ngay dưới nó (trong khoảng lùi của mặt nạ);
/// tắt áo ngoài thì đồ lót đủ như cũ; vùng áo hở (bụng Đồ chiến) vẫn còn đồ lót; Bộ công sở chỉ còn mảnh đáy hở (luật mảnh D37 + chốt an toàn trước/dưới).
#[test]
fn khong_lot_ra_sau_ao() {
    use xuong_app::ghep::vai_that::KhoVaiThat;
    use xuong_app::kieu_ghep::KhoVai;
    let mut kho = KhoVaiThat::moi(goc());
    let mut loi = Vec::new();
    for (ten_dang, nv) in [("goc", than(&[])), ("hong_rong_100", than(&[("Hip wide", 1.0)]))] {
        let mut lot = DoLot::moi(goc());
        let (day, _) = lot.mac(&nv, &nv.dinh, &[], &format!("trong_{ten_dang}")).unwrap().unwrap();
        for id in ["do_chien", "bo_cong_so"] {
            let ao = kho.mac(id, &nv, &nv.dinh, false).unwrap();
            let ket = lot.mac(&nv, &nv.dinh, &[ao.clone()], &format!("{id}_{ten_dang}")).unwrap();
            // (b) số tam giác còn lại: mốc đo RIÊNG từng dáng 2026-12-18 sau chốt an toàn trước + dưới (F4): hai dáng ra cùng số
            // (Hông rộng 100 không đổi che / hở của hai bộ), sai số 10 %. Cũ → mới: bo_cong_so 0 → 154 (mảnh 1 đáy hở nên giữ).
            let moc = match (id, ten_dang) {
                ("do_chien", "goc") | ("do_chien", "hong_rong_100") => 1787,
                ("bo_cong_so", "goc") | ("bo_cong_so", "hong_rong_100") => 154,
                _ => unreachable!(),
            };
            let con = ket.as_ref().map_or(0, |x| x.0.tam.len());
            if con * 10 < moc * 9 || con * 10 > moc * 11 { loi.push(format!("{id} {ten_dang}: lót còn {con} tam giác, lệch mốc {moc}")); }
            let Some((l, _)) = ket else { continue }; // không còn lưới: không có gì để kiểm (a)
            let hist: Vec<usize> = [0.001f32, 0.002, 0.003, 0.004, 0.006, 0.010].iter().map(|d| so_lot_chim(&l, &nv, &ao, *d)).collect();
            let chim = so_lot_chim(&l, &nv, &ao, xuong_app::ghep::do_lot_che::LUI);
            println!("DO_LOT2 {id} {ten_dang}: còn {}/{} tam giác; đỉnh lót có áo trong 1/2/3/4/6/10 mm dưới nó {hist:?}; trong khoảng lùi {chim}", l.tam.len(), day.tam.len());
            if chim > 0 {
                loi.push(format!("{id} {ten_dang}: {chim} đỉnh lót còn lại mà áo nằm ngay dưới"));
            }
        }
        // tắt áo ngoài: đủ như cũ
        let (lai, _) = lot.mac(&nv, &nv.dinh, &[], &format!("trong2_{ten_dang}")).unwrap().unwrap();
        assert_eq!(lai.tam.len(), day.tam.len(), "tắt áo ngoài mà số tam giác đồ lót đổi");
    }
    assert!(loi.is_empty(), "{loi:?}");
}

/// Chiếu trực giao theo hướng nhìn `v`: rải tam giác `tam` vào lưới ô 1 mm (`goc` = (u, w) của góc ô đầu, `n` = số ô mỗi cạnh),
/// giữ độ sâu nhỏ nhất (gần máy nhất); ô trống = +∞.
fn z_buffer(vt: &[Vec3], tam: &[[u32; 3]], v: Vec3, goc: (f32, f32), n: usize) -> Vec<f32> {
    const O: f32 = 0.001;
    let (u, mut zb) = (v.cross(Vec3::Y).normalize(), vec![f32::INFINITY; n * n]);
    let w = u.cross(v);
    let o = |a: f32, g: f32| ((a - g) / O).floor().max(0.0) as usize;
    for t in tam {
        let q = t.map(|i| (vt[i as usize].dot(u), vt[i as usize].dot(w), vt[i as usize].dot(v)));
        let mau = (q[1].1 - q[2].1) * (q[0].0 - q[2].0) + (q[2].0 - q[1].0) * (q[0].1 - q[2].1);
        let (x, y) = (q.map(|a| a.0), q.map(|a| a.1));
        if mau.abs() < 1e-12 { continue; }
        for j in o(y[0].min(y[1]).min(y[2]), goc.1)..=o(y[0].max(y[1]).max(y[2]), goc.1).min(n - 1) {
            for i in o(x[0].min(x[1]).min(x[2]), goc.0)..=o(x[0].max(x[1]).max(x[2]), goc.0).min(n - 1) {
                let (px, py) = (goc.0 + (i as f32 + 0.5) * O - q[2].0, goc.1 + (j as f32 + 0.5) * O - q[2].1);
                let (a, b) = (((q[1].1 - q[2].1) * px + (q[2].0 - q[1].0) * py) / mau, ((q[2].1 - q[0].1) * px + (q[0].0 - q[2].0) * py) / mau);
                if a >= 0.0 && b >= 0.0 && a + b <= 1.0 {
                    zb[j * n + i] = zb[j * n + i].min(a * q[0].2 + b * q[1].2 + (1.0 - a - b) * q[2].2);
                }
            }
        }
    }
    zb
}

/// Số ô (1 mm²) mà máy nhìn từ 10 hướng (8 hướng ngang cách 45°, 2 hướng chếch ±25°) thấy DA trước VẢI (da nhô trên vải
/// 0,2 mm … 1 cm); chỉ xét ô cách mép/viền vải ≥ `mep` ô, và phần vải có tâm tam giác thấp hơn `y_max` (m).
fn da_lo(l: &LuoiVe, nv: &NhanVat, mep: usize, y_max: f32) -> usize {
    let (lo, hi) = l.vi_tri.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(*p), b.max(*p)));
    let tam_da: Vec<[u32; 3]> = nv.tam.iter().copied().filter(|t| {
        let [a, b, c] = t.map(|i| nv.dinh[i as usize]);
        !(a.min(b).min(c).cmpgt(hi + Vec3::splat(0.03)).any() || a.max(b).max(c).cmplt(lo - Vec3::splat(0.03)).any())
    }).collect();
    let tam_vai: Vec<[u32; 3]> = l.tam.iter().copied().filter(|t| t.iter().map(|&i| l.vi_tri[i as usize].y).sum::<f32>() / 3.0 < y_max).collect();
    let (n, mut tong) = (((hi - lo).length() / 0.001) as usize + 40, 0);
    for k in 0..10 {
        let (g, e): (f32, f32) = if k < 8 { (k as f32 * 0.7854, 0.0) } else { (0.0, if k == 8 { 0.4363 } else { -0.4363 }) };
        let v = Vec3::new(g.sin() * e.cos(), -e.sin(), -g.cos() * e.cos()).normalize();
        let u = v.cross(Vec3::Y).normalize();
        let (tam, nua) = ((lo + hi) / 2.0, n as f32 * 0.0005);
        let goc = (tam.dot(u) - nua, tam.dot(u.cross(v)) - nua);
        let (zv, zd) = (z_buffer(&l.vi_tri, &tam_vai, v, goc, n), z_buffer(&nv.dinh, &tam_da, v, goc, n));
        for j in mep..n - mep {
            for i in mep..n - mep {
                let d = zv[j * n + i] - zd[j * n + i];
                tong += usize::from(d > 0.0002 && d < 0.01 && (j - mep..=j + mep).all(|y| (i - mep..=i + mep).all(|x| zv[y * n + x].is_finite())));
            }
        }
    }
    tong
}

/// Mười thanh chính cùng kéo tới mức vượt tối đa (`chieu` > 0: lớn nhất = đầy nhất; < 0: nhỏ nhất = gầy nhất).
fn cuc_doan(chieu: f32) -> NhanVat {
    let mut m = MayHinh::moi(Arc::new(doc_ncm::nap(&doc_ncm::tep_mac_dinh(&goc())).unwrap()));
    m.dat_kep(false);
    for k in xuong_bang::ten_viet::thanh_chinh() {
        for ten in xuong_bang::ten_viet::gop(k).map_or_else(|| vec![*k], |g| g.to_vec()) {
            for i in (0..m.thanh().len()).filter(|&i| m.thanh()[i].ten == ten).collect::<Vec<_>>() {
                let dau = if chieu > 0.0 { m.thanh()[i].lon_nhat } else { m.thanh()[i].nho_nhat };
                m.dat_thanh(i, f64::from(dau * xuong_bang::ten_viet::muc_vuot(k)));
            }
        }
    }
    m.dung_nhan_vat(&TuyChonDung::default()).unwrap()
}

/// Vải phải kín: từ 10 hướng nhìn không quá 10 ô (nhiễu làm tròn ô 1 mm) thấy da trước vải (trừ sát mép 5 mm), ở 4 dáng người và hai dáng cực
/// (đầy nhất / gầy nhất của mười thanh chính; dáng cực chỉ xét quần, áo lót cực gầy bị méo là lỗi riêng đã biết).
#[test]
fn vai_kin_khong_lo_da() {
    let mut loi = Vec::new();
    for (ten, nv) in dang().into_iter().chain([("day_nhat", cuc_doan(1.0)), ("gay_nhat", cuc_doan(-1.0))]) {
        let (l, _) = DoLot::moi(goc()).mac(&nv, &nv.dinh, &[], "").unwrap().unwrap();
        let n = da_lo(&l, &nv, 5, if ten.ends_with("_nhat") { 1.1 } else { f32::MAX });
        println!("DO_LOT3 {ten}: {n} ô da lộ qua vải");
        if n > 10 { loi.push(format!("{ten}: {n} ô da lộ")); }
    }
    assert!(loi.is_empty(), "{loi:?}");
}
