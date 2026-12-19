//! Chẩn đoán vùng môi (chỉ in, không chấm): `CHAN_DOAN_MOI=1 cargo test -p xuong-mat-vung --release --test
//! chan_doan_moi -- --nocapture`. Không đặt biến → bỏ qua.

mod do_cat;
#[allow(dead_code)]
mod do_moi;
mod nap_moi;

use do_cat::{gan_mat, DoCat};
use do_moi::ca::dung;
use xuong_kieu::kieu::Vec3;
use xuong_mat::kieu::NutArkit::*;

fn bat() -> bool {
    std::env::var("CHAN_DOAN_MOI").is_ok()
}

/// Khe từng đỉnh `gan0` ở cột gần u = ±0,4 của Press L/R + đỉnh gương.
#[test]
fn press_tung_dinh() {
    if !bat() {
        return;
    }
    let Some(ca) = dung(1.0, Vec3::ZERO) else { return };
    let (h, nen) = (&ca.h, ca.nen());
    let dc = DoCat::moi(nen, &ca.tam_da, h.khoe, [h.giua_tren, h.giua_duoi]);
    println!("khoé L {:.4?} R {:.4?} mm; tâm đo {:.4?} mm; ex {:.5?}", nen[h.khoe[0] as usize] * 1e3, nen[h.khoe[1] as usize] * 1e3, dc.tam * 1e3, dc.truc[0]);
    let (pl, pr) = (ca.ap(&[(MouthPressLeft, 1.0)]), ca.ap(&[(MouthPressRight, 1.0)]));
    let khe = |p: &[Vec3], i: usize| gan_mat(p[i], &dc_tam(&dc, i), p);
    let x = |i: usize| (nen[i] - dc.tam).dot(dc.truc[0]) * 1e3;
    let mut ds: Vec<usize> = (0..nen.len()).filter(|&i| dc.gan0[i] && (6.0..20.0).contains(&x(i))).collect();
    ds.sort_by(|a, b| x(*a).total_cmp(&x(*b)));
    for i in ds {
        let j = h.guong[i].map(|j| j as usize);
        let kj = j.map(|j| (x(j), khe(&pr, j) * 1e3, dc.gan0[j]));
        println!("đỉnh {i:>5} x {:+.3} nhãn {} khe L {:.3} | gương {:?} → {:?} | lệch gương {:.4} mm", x(i), dc.nhan[i], khe(&pl, i) * 1e3, j, kj,
            j.map_or(-1.0, |j| nen[i].distance(Vec3::new(-nen[j].x, nen[j].y, nen[j].z)) * 1e3));
    }
}

/// Cặp cắt sâu nhất của các tổ hợp đỏ: vị trí (u, cao, trước mm ở lưới nghỉ) + nhãn hai đầu cạnh / tam giác.
#[test]
fn cap_sau_to_hop() {
    if !bat() {
        return;
    }
    let Some(ca) = dung(1.0, Vec3::ZERO) else { return };
    let (h, nen) = (&ca.h, ca.nen());
    let dc = DoCat::moi(nen, &ca.tam_da, h.khoe, [h.giua_tren, h.giua_duoi]);
    let cac = [
        ("Funnel + Pucker", vec![(MouthFunnel, 1.0), (MouthPucker, 1.0)]),
        ("RollUpper + Funnel", vec![(MouthRollUpper, 1.0), (MouthFunnel, 1.0)]),
        ("RollLower + Funnel", vec![(MouthRollLower, 1.0), (MouthFunnel, 1.0)]),
        ("jawLeft 0.25", vec![(JawLeft, 0.25)]),
        ("jawLeft 1", vec![(JawLeft, 1.0)]),
    ];
    for (ten, ws) in cac {
        let p = ca.ap(&ws);
        let mut v: Vec<_> = dc.cat(&p).into_iter().chain(dc.tu_cat(&p)).filter(|x| x.1 > 1e-4).collect();
        v.sort_by(|a, b| b.1.total_cmp(&a.1));
        println!("{ten}: {} cặp > 0,1 mm", v.len());
        for (k, d) in v.iter().take(8) {
            let m = (nen[k.0 as usize] + nen[k.1 as usize]) * 0.5 - dc.tam;
            let t = k.2.map(|i| (h.tren[i as usize] as u8, (h.s[i as usize] * 1e3).round()));
            println!("  sâu {:.3}: u {:+.2} cao {:+.2} trước {:+.2} | kiểu {} | trên? cạnh {}{} s {:.1}/{:.1} | tam {:?}", d * 1e3, dc.u(k.0 as usize), m.dot(dc.truc[1]) * 1e3, m.dot(dc.truc[2]) * 1e3, k.3,
                h.tren[k.0 as usize] as u8, h.tren[k.1 as usize] as u8, h.s[k.0 as usize] * 1e3, h.s[k.1 as usize] * 1e3, t);
        }
    }
}

/// Lõi gỡ trên dáng hàm (chỉ vùng hàm + hình môi không kể hình tiếp xúc): thống kê từng mốc.
#[test]
fn tiep_ham() {
    if !bat() {
        return;
    }
    use xuong_mat_vung::go_cai::{go_cai, ThamSoGoCai, VaoGoCai};
    let Some(ca) = dung(1.0, Vec3::ZERO) else { return };
    let (h, nen) = (&ca.h, ca.nen());
    let nhan = xuong_mat_vung::go_cai_khep::nhan_hop(h, nen.len());
    let sua: Vec<_> = ca.ra.sua.iter().filter(|s| !s.ten.contains("tiep")).cloned().collect();
    for (nut, nut2) in [(MouthRollUpper, Some(MouthFunnel)), (MouthRollLower, Some(MouthFunnel)), (MouthFunnel, Some(MouthPucker)), (JawLeft, None), (JawRight, None)] {
        for m in [0.25f32, 0.5, 0.75, 1.0] {
            let mut w = [0.0f32; 52];
            w[nut.chi_so()] = m;
            let mut ws = vec![(nut, m)];
            if let Some(b) = nut2 {
                w[b.chi_so()] = m;
                ws.push((b, m));
            }
            let mut p = vec![Vec3::ZERO; nen.len()];
            xuong_mat::tron::tron(&[&xuong_mat_vung::ham::VungHam], std::slice::from_ref(&ca.ra_ham), &w, nen, &mut p);
            let dm = xuong_mat_vung::moi_tiep::dang_sua(&sua, nen.len(), &ws);
            p.iter_mut().zip(&dm).for_each(|(a, b)| *a += *b);
            let g: &[Option<u32>] = if nut2.is_some() { &h.guong } else { &[] };
            let vao = VaoGoCai { dinh: &p, tam: &ca.tam_da, nhan: &nhan, len: h.truc[1], guong: g, chan: &[] };
            let ts = ThamSoGoCai { dich_toi_da: f32::INFINITY, ..xuong_mat_vung::go_cai_moi::tham_so_theo_rong(h.rong) };
            match go_cai(&vao, &ts) {
                Ok(g) => println!("{} {m}: cặp {} → {} (sâu {:.3} → {:.3}), {} vòng, dời max {:.3} mm, lật {}, góc {:.1}°", nut.ten(), g.so_cap_truoc, g.so_cap_sau, g.sau_truoc * 1e3, g.sau_sau * 1e3, g.so_vong, g.dich_max * 1e3, g.lat, g.goc_max),
                Err(e) => println!("{} {m}: lỗi {e:?}", nut.ten()),
            }
        }
    }
}

fn dc_tam(dc: &DoCat, i: usize) -> Vec<[u32; 3]> {
    dc.tam_moi_cua(2 - dc.nhan[i] as usize)
}
