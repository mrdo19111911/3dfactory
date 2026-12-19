//! Điều tra đồ lót (tạm, chỉ in số): (1) 18 đỉnh lót còn lại mà áo nằm dưới; (2) phần mảnh KHÔNG bị che nằm ở đâu (trước = +z); (3) quét ngưỡng.
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use xuong_app::ghep::do_lot::manh::chia_manh;
use xuong_app::ghep::do_lot::DoLot;
use xuong_app::ghep::do_lot_che::{che_boi, LUI};
use xuong_kieu::kieu::{phap_tuyen, MayHinhNguoi, NhanVat, TuyChonDung, Vec3};
use xuong_nguon::{doc_ncm, kieu::MayHinh};
use xuong_va_cham::kc_luoi::{diem_gan_tam_giac, KcLuoi};
use xuong_ve::kieu::LuoiVe;

fn goc() -> PathBuf {
    r"D:\single-person-v4".into()
}

fn than_goc() -> NhanVat {
    let mut m = MayHinh::moi(Arc::new(doc_ncm::nap(&doc_ncm::tep_mac_dinh(&goc())).unwrap()));
    m.dat_kep(false);
    m.dung_nhan_vat(&TuyChonDung::default()).unwrap()
}

/// Pháp tuyến thân tại điểm gần nhất của `p` (cùng cách `so_lot_chim` trong tests/do_lot.rs).
fn phap_than(kc: &KcLuoi, nv: &NhanVat, ph: &[Vec3], p: Vec3) -> (Vec3, f32) {
    let (_, ti) = kc.diem_gan(p);
    let t = nv.tam[ti as usize].map(|i| i as usize);
    let (q, w) = diem_gan_tam_giac(p, nv.dinh[t[0]], nv.dinh[t[1]], nv.dinh[t[2]]);
    ((ph[t[0]] * w.x + ph[t[1]] * w.y + ph[t[2]] * w.z).normalize(), (p - q).length())
}

/// Khoảng từ `p` lùi theo −n tới mặt áo đầu tiên (≤ dai).
fn lui_gap(p: Vec3, n: Vec3, dai: f32, ngoai: &LuoiVe) -> Option<f32> {
    let h = -n;
    let mut tot: Option<f32> = None;
    for t in &ngoai.tam {
        let [a, b, c] = t.map(|i| ngoai.vi_tri[i as usize]);
        let (e1, e2) = (b - a, c - a);
        let pv = h.cross(e2);
        let det = e1.dot(pv);
        if det.abs() < 1e-12 {
            continue;
        }
        let s = p - a;
        let (u, qv) = (s.dot(pv) / det, s.cross(e1));
        let (v, tt) = (h.dot(qv) / det, e2.dot(qv) / det);
        if u >= 0.0 && v >= 0.0 && u + v <= 1.0 && (0.0..=dai).contains(&tt) {
            tot = Some(tot.map_or(tt, |x| x.min(tt)));
        }
    }
    tot
}

fn dien_tich(l: &LuoiVe, t: &[u32; 3]) -> f32 {
    let [a, b, c] = t.map(|i| l.vi_tri[i as usize]);
    (b - a).cross(c - a).length() * 0.5
}

#[test]
#[ignore = "điều tra, cần dữ liệu thật"]
fn dieu_tra_lot() {
    use xuong_app::ghep::vai_that::KhoVaiThat;
    use xuong_app::kieu_ghep::KhoVai;
    let nv = than_goc();
    let kc = KcLuoi::moi(&nv.dinh, &nv.tam);
    let mut phn = Vec::new();
    phap_tuyen(&nv.dinh, &nv.tam, &mut phn);
    let mut kho = KhoVaiThat::moi(goc());
    let mut lot = DoLot::moi(goc());
    let (day, _) = lot.mac(&nv, &nv.dinh, &[], "").unwrap().unwrap();
    let (nhan, _, so_manh) = chia_manh(&day.vi_tri, &day.tam);
    let nd: Vec<(Vec3, f32)> = day.vi_tri.iter().map(|&p| phap_than(&kc, &nv, &phn, p)).collect();
    let ph: Vec<Vec3> = nd.iter().map(|x| x.0).collect();
    // trục trước của app = +z (hệ glTF, mặt hướng +z; xem `do_lot_manh::TRUOC`). Bản đầu của bài này tự đoán "−z" từ độ nhô của dải
    // cao nên đảo trước/sau: ngực "trước" khi ấy thật ra là LƯNG, nơi áo Công sở hở; đã sửa theo trục chuẩn.
    let s = if xuong_app::ghep::do_lot::manh::TRUOC.z > 0.0 { 1.0f32 } else { -1.0 };
    println!("DT trục: trước = +z; {so_manh} mảnh");
    let vung = |n: Vec3| if n.z * s > 0.5 { 0 } else if n.z * s < -0.5 { 1 } else { 2 };
    let ten = ["TRƯỚC", "SAU", "SƯỜN"];

    for id in ["do_chien", "bo_cong_so"] {
        let ao = kho.mac(id, &nv, &nv.dinh, false).unwrap();
        let che = che_boi(&day.vi_tri, &ph, &[ao.clone()]);
        let kq = lot.mac(&nv, &nv.dinh, &[ao.clone()], id).unwrap();
        let tk = lot.thong_ke_manh().to_vec();
        println!("DT {id}: thong_ke chính thức: {:?}", tk.iter().map(|t| (t.dinh, t.che, (t.ti_le_che() * 1000.0).round() / 1000.0, t.tam, t.tam_luat_cu)).collect::<Vec<_>>());
        // nhãn mảnh theo thứ tự xuất hiện đầu tiên trong day.tam (như manh::loc)
        let mut thu_tu: Vec<u32> = Vec::new();
        for t in &day.tam {
            if !thu_tu.contains(&nhan[t[0] as usize]) {
                thu_tu.push(nhan[t[0] as usize]);
            }
        }
        for (k, &lb) in thu_tu.iter().enumerate() {
            let dv: Vec<usize> = (0..day.vi_tri.len()).filter(|&i| nhan[i] == lb).collect();
            let c = dv.iter().filter(|&&i| che[i]).count();
            println!("DT {id} mảnh {k} (tự đo trên lưới đủ): {} đỉnh, che {c} = {:.3}", dv.len(), c as f32 / dv.len() as f32);
            // đỉnh KHÔNG che theo vùng + dải cao 2 cm
            let mut dem = [[0usize; 3]; 2]; // [che?][vùng]
            let mut cao: std::collections::BTreeMap<i32, [usize; 3]> = Default::default();
            for &i in &dv {
                let v = vung(ph[i]);
                dem[usize::from(che[i])][v] += 1;
                if !che[i] {
                    cao.entry((day.vi_tri[i].y * 50.0).floor() as i32).or_default()[v] += 1;
                }
            }
            println!("DT {id} mảnh {k}: đỉnh KHÔNG che trước/sau/sườn = {:?}; đỉnh che = {:?}", dem[0], dem[1]);
            for (b, v) in &cao {
                println!("DT {id} mảnh {k}:   y {:.2}..{:.2} m không che trước/sau/sườn {v:?}", *b as f32 / 50.0, (*b + 1) as f32 / 50.0);
            }
            // diện tích tam giác của mảnh theo vùng: (a) ≥1 đỉnh không che (đang hiện, luật cũ), (b) cả 3 không che, (c) hiện trước nhưng toàn bộ che
            let mut ds = [[0f32; 3]; 3];
            let mut nt = [[0usize; 3]; 3];
            for t in day.tam.iter().filter(|t| nhan[t[0] as usize] == lb) {
                let n = t.iter().map(|&i| ph[i as usize]).fold(Vec3::ZERO, |a, b| a + b).normalize_or_zero();
                let v = vung(n);
                let kc3 = t.iter().filter(|&&i| che[i as usize]).count();
                let a = dien_tich(&day, t);
                for (r, ok) in [(0, kc3 < 3), (1, kc3 == 0), (2, kc3 == 3)] {
                    if ok {
                        ds[r][v] += a;
                        nt[r][v] += 1;
                    }
                }
            }
            for (r, nm) in ["hiện (≥1 đỉnh không che)", "hở hẳn (3 đỉnh không che)", "bị che hết"].iter().enumerate() {
                println!("DT {id} mảnh {k}: tam giác {nm}: số {:?} diện tích cm² {:?} ({} trước/{} sau/{} sườn)", nt[r], ds[r].map(|a| (a * 1e4).round()), ten[0], ten[1], ten[2]);
            }
        }

        // lưới 2 cm (x, y) của đỉnh TRƯỚC không che ở mảnh 0, kèm khoảng cách tới đỉnh áo gần nhất (mm) trung bình
        {
            let lb = thu_tu[0];
            let mut o: std::collections::BTreeMap<(i32, i32), (usize, f32, f32)> = Default::default();
            for i in (0..day.vi_tri.len()).filter(|&i| nhan[i] == lb && !che[i] && vung(ph[i]) == 0) {
                let p = day.vi_tri[i];
                let d = ao.vi_tri.iter().map(|q| q.distance(p)).fold(f32::MAX, f32::min);
                let e = o.entry(((p.x * 50.0).floor() as i32, (p.y * 50.0).floor() as i32)).or_insert((0, 0.0, 0.0));
                e.0 += 1;
                e.1 += d * 1000.0;
                e.2 = e.2.max(d * 1000.0);
            }
            for ((x, y), (n, sd, mx)) in &o {
                println!("DT {id} TRƯỚC-không-che ô x {:.2} y {:.2}: {n} đỉnh, cách đỉnh áo gần nhất tb {:.1} mm max {:.1} mm", *x as f32 / 50.0, *y as f32 / 50.0, sd / *n as f32, mx);
            }
            let tam_any = day.tam.iter().filter(|t| t.iter().all(|&i| !che[i as usize])).count();
            println!("DT {id} luật CŨ THẬT (bỏ tam giác có BẤT KỲ đỉnh che) giữ {tam_any} tam giác; áo: {} đỉnh {} tam giác", ao.vi_tri.len(), ao.tam.len());
        }

        // chẩn đoán: đỉnh TRƯỚC không che ở vùng ngực (|x|<0.12, 1.29<y<1.37): tia +n (ra ngoài) và −n (vào trong) gặp áo ở đâu
        {
            let lb = thu_tu[0];
            let (mut n_ra, mut n_vao, mut n_tot, mut tmin_ra) = (0, 0, 0, f32::MAX);
            for i in (0..day.vi_tri.len()).filter(|&i| nhan[i] == lb && !che[i] && vung(ph[i]) == 0) {
                let p = day.vi_tri[i];
                if p.x.abs() < 0.12 && p.y > 1.29 && p.y < 1.37 {
                    n_tot += 1;
                    if let Some(t) = lui_gap(p, -ph[i], 1.0, &ao) { n_ra += 1; tmin_ra = tmin_ra.min(t); }
                    if lui_gap(p, ph[i], 0.2, &ao).is_some() { n_vao += 1; }
                }
            }
            println!("DT {id} chẩn đoán ngực không che: {n_tot} đỉnh; tia RA ≤1 m gặp áo {n_ra} (t nhỏ nhất {:.1} mm); tia VÀO ≤20 cm gặp áo {n_vao}", tmin_ra * 1000.0);
        }

        {
            let v: Vec<&Vec3> = ao.vi_tri.iter().filter(|p| p.y > 1.30 && p.y < 1.37 && p.x.abs() < 0.10).collect();
            let zmin = v.iter().map(|p| p.z).fold(f32::MAX, f32::min);
            let b: Vec<&Vec3> = nv.dinh.iter().filter(|p| p.y > 1.30 && p.y < 1.37 && p.x.abs() < 0.10).collect();
            let bmin = b.iter().map(|p| p.z).fold(f32::MAX, f32::min);
            let l: Vec<&Vec3> = day.vi_tri.iter().filter(|p| p.y > 1.30 && p.y < 1.37 && p.x.abs() < 0.10).collect();
            let lmin = l.iter().map(|p| p.z).fold(f32::MAX, f32::min);
            let bao = ao.vi_tri.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(*p), b.max(*p)));
            println!("DT {id} áo dải ngực: {} đỉnh, z min {zmin:.4}; thân z min {bmin:.4}; lót z min {lmin:.4}; bbox áo {:?}..{:?}", v.len(), bao.0, bao.1);
        }
        // quét ngưỡng
        for ng in [0.3f32, 0.4, 0.45, 0.5, 0.6, 0.7] {
            let an: Vec<usize> = tk.iter().enumerate().filter(|(_, t)| t.ti_le_che() > ng).map(|(k, _)| k).collect();
            let con: usize = tk.iter().enumerate().filter(|(k, _)| !an.contains(k)).map(|(_, t)| t.tam_luat_cu).sum();
            println!("DT {id} ngưỡng {ng}: ẩn mảnh {an:?}, còn {con} tam giác");
        }
        // (a) đỉnh lót còn lại mà áo nằm trong khoảng lùi
        if let Some((l, _)) = kq {
            let tra: HashMap<[u32; 3], usize> = day.vi_tri.iter().enumerate().map(|(i, p)| ([p.x.to_bits(), p.y.to_bits(), p.z.to_bits()], i)).collect();
            let mut so = 0;
            for p in &l.vi_tri {
                let (n, kc_da) = phap_than(&kc, &nv, &phn, *p);
                if let Some(d) = lui_gap(*p, n, LUI, &ao) {
                    let i = tra[&[p.x.to_bits(), p.y.to_bits(), p.z.to_bits()]];
                    let k = thu_tu.iter().position(|&x| x == nhan[i]).unwrap();
                    println!("DT {id} (a) #{so}: ({:.4},{:.4},{:.4}) mảnh {k} áo cách {:.1} mm lùi; cách da {:.1} mm; vùng {}; che_boi={}", p.x, p.y, p.z, d * 1000.0, kc_da * 1000.0, ten[vung(n)], che[i]);
                    so += 1;
                }
            }
            println!("DT {id} (a) tổng {so} đỉnh trên {} đỉnh còn lại", l.vi_tri.len());
        }
    }
}

fn than_voi(thanh: &[(&str, f32)]) -> NhanVat {
    let mut m = MayHinh::moi(Arc::new(doc_ncm::nap(&doc_ncm::tep_mac_dinh(&goc())).unwrap()));
    m.dat_kep(false);
    for (ten, p) in thanh {
        let ks: Vec<usize> = (0..m.thanh().len()).filter(|&k| m.thanh()[k].ten == *ten).collect();
        for k in ks {
            let dau = m.thanh()[k].lon_nhat;
            m.dat_thanh(k, f64::from(p * dau));
        }
    }
    m.dung_nhan_vat(&TuyChonDung::default()).unwrap()
}

/// Đợt 1812d (F4): bảng từng mảnh hai bộ × dáng + quét thanh (GIỮ ↔ ẨN có lật không). Chỉ in số.
#[test]
#[ignore = "điều tra: cần dữ liệu thật"]
fn bang_manh_dang_1812d() {
    use xuong_app::ghep::vai_that::KhoVaiThat;
    use xuong_app::kieu_ghep::KhoVai;
    let mut kho = KhoVaiThat::moi(goc());
    let m0 = MayHinh::moi(Arc::new(doc_ncm::nap(&doc_ncm::tep_mac_dinh(&goc())).unwrap()));
    let ten: Vec<String> = m0.thanh().iter().map(|t| t.ten.clone()).filter(|t| ["eight", "Fat", "at ", "Hip", "Breast", "Mass"].iter().any(|k| t.contains(k))).collect();
    println!("TEN_THANH {ten:?}");
    let c = |a: f32| (a * 1e4).round();
    let mut dang: Vec<(String, Vec<(&str, f32)>)> = vec![("goc".into(), vec![]), ("hong_rong_100".into(), vec![("Hip wide", 1.0)])];
    for t in ["Hip wide", "Breast big", "Weight", "Hip big", "Fat"] {
        if m0.thanh().iter().any(|x| x.ten == t) {
            for p in [0.0f32, 0.5, 1.0] {
                dang.push((format!("{t}@{p}"), vec![(t, p)]));
            }
        }
    }
    let mut kq: HashMap<String, Vec<(String, bool)>> = HashMap::new();
    for (td, th) in &dang {
        let nv = than_voi(th);
        let mut lot = DoLot::moi(goc());
        for id in ["do_chien", "bo_cong_so"] {
            let ao = kho.mac(id, &nv, &nv.dinh, false).unwrap();
            let r = lot.mac(&nv, &nv.dinh, &[ao], &format!("{id}_{td}")).unwrap();
            let con = r.as_ref().map_or(0, |x| x.0.tam.len());
            for (k, t) in lot.thong_ke_manh().iter().enumerate() {
                kq.entry(format!("{id} mảnh {k}")).or_default().push((td.clone(), t.an));
                if td == "goc" || td == "hong_rong_100" {
                    println!(
                        "BANG {id} {td} mảnh {k}: che_dỉnh {:.3} hở_trước {:.3} hở_dưới {:.3} hở_bảo_vệ {:.3} | hở cm² trước {} dưới {} bên {} sau {} | {} | luật tam giác {} | tổng lót còn {con}",
                        t.ti_le_che(), t.ti_le_ho_truoc(), t.ti_le_ho_duoi(), t.ti_le_ho_bao_ve(), c(t.ho[0]), c(t.ho[3]), c(t.ho[2]), c(t.ho[1]),
                        if t.an { "ẨN" } else { "GIỮ" }, t.tam_luat_cu
                    );
                } else {
                    println!("QUET {id} {td} mảnh {k}: che {:.3} hở_bảo_vệ {:.3} {}", t.ti_le_che(), t.ti_le_ho_bao_ve(), if t.an { "ẨN" } else { "GIỮ" });
                }
            }
        }
    }
    for (k, v) in &kq {
        let lat = v.iter().any(|x| x.1 != v[0].1);
        println!("LAT {k}: {}", if lat { format!("CÓ LẬT {:?}", v.iter().map(|x| format!("{}={}", x.0, if x.1 { "ẨN" } else { "GIỮ" })).collect::<Vec<_>>()) } else { "không lật".into() });
    }
}
