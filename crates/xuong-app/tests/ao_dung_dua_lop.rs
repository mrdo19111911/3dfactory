//! Áo đung đưa không được lọt vào dưới lớp đồ ôm (`#[ignore]`, Antonia thật + 2 bộ, clip `ngoi` và `di_bo`). Mỗi khung đếm
//! đỉnh đồ ôm lúc nghỉ có vải rộng che mà nay nằm NGOÀI vải đó (tia ra ngoài không gặp vải rộng, tia vào trong thì gặp),
//! cho bản theo xương và bản mô phỏng; kèm biên độ đung đưa, độ rung, giãn cạnh và ms mỗi bước.
#[path = "gd_7_chung/mod.rs"]
mod gd_7_chung;

use gd_7_chung::*;
use std::collections::BTreeMap;
use std::time::Duration;
use xuong_app::kieu::*;
use xuong_app::ung_dung::UngDungXuong;
use xuong_kieu::kieu::{phap_tuyen, Vec3};
use xuong_va_cham::kc_luoi::KcLuoi;
use xuong_vai::kieu::{BoDo, LoaiManh, TruongKc};
use xuong_vai::tia_ao::TiaAo;

/// Vải rộng cách đồ ôm quá chừng này (m) thì không coi là đang che / đã chìm vào trong.
const TAM_CHE: f32 = 0.06;
const TAM_CHIM: f32 = 0.04;
/// Vải bay ra xa tới chừng này (m) vẫn tính là che.
const TAM_BAY: f32 = 0.25;

/// Tam giác (chỉ số trong lưới gộp) và đỉnh của các mảnh loại `loai`.
fn phan(bo: &BoDo, loai: LoaiManh) -> (Vec<[u32; 3]>, Vec<u32>) {
    let (mut dau, mut tam, mut dinh) = (0u32, Vec::new(), Vec::new());
    for m in &bo.manh {
        let n = m.dinh.len() as u32;
        if m.loai == loai {
            tam.extend(m.tam.iter().map(|t| t.map(|i| i + dau)));
            dinh.extend(dau..dau + n);
        }
        dau += n;
    }
    (tam, dinh)
}

/// Một khung như `khung` (phần áo): (bản theo xương, bản đã qua áo đung đưa) của lưới Vai thứ `i`.
fn mot_khung(u: &mut UngDungXuong, i: usize) -> (LuoiVe, LuoiVe) {
    u.buoc_phat(1.0 / 60.0);
    assert!(u.cho_tinh_xong(Duration::from_secs(300)), "{:?}", u.nhat_ky.xem());
    let mut moi = BTreeMap::from([(TangId::Dong, u.kho[&TangId::Dong].clone())]);
    u.tao_dang_toc_vai(&mut moi);
    let lbs = moi[&TangId::Vai].luoi[i].clone();
    u.buoc_ao_song(&mut moi);
    (lbs, moi[&TangId::Vai].luoi[i].clone())
}

/// (số đỉnh lòi ra ngoài, số đỉnh hở vì vải đã bay đi, chìm sâu nhất (m), số đỉnh mà vải chìm vào cả da).
fn dem_loi(l: &LuoiVe, rong: &[[u32; 3]], che: &[u32], da: Option<&KcLuoi>) -> (usize, usize, f32, usize) {
    let tia = TiaAo::dung(&l.vi_tri, rong);
    let mut r = (0, 0, 0.0f32, 0);
    for &i in che {
        let (p, n) = (l.vi_tri[i as usize], l.phap[i as usize]);
        if tia.chan(p, n, 0.0, TAM_BAY) {
            continue;
        }
        let mut gan = f32::MAX;
        tia.giao(p, -n, 0.0, TAM_CHIM, |x, _, _| gan = gan.min(x));
        if gan == f32::MAX {
            r.1 += 1;
        } else {
            r = (r.0 + 1, r.1, r.2.max(gan), r.3 + da.is_some_and(|d| d.diem_gan(p).0.distance(p) < gan) as usize);
        }
    }
    r
}

fn pv(v: &mut [f32], p: f32) -> f32 {
    v.sort_by(f32::total_cmp);
    v.get(((v.len().max(1) - 1) as f32 * p) as usize).copied().unwrap_or(0.0)
}

#[test]
#[ignore = "cần Antonia + đồ thật"]
fn do_om_khong_loi_ra_ngoai_vai_rong() {
    let goc = xuong_app::ghep::goc_du_an();
    let n = xuong_app::ghep::nguon_tu_tep(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let mut u = UngDungXuong::moi_ghep(n, None);
    let mut k = Khung::moi();
    for id in ["bo_cong_so", "do_chien"] {
        u.xu_ly(&[Lenh::MacDo { id: id.into(), mac: true }, Lenh::Xem(LenhXem::AoDungDua(true))]);
        assert!(u.cho_tinh_xong(Duration::from_secs(900)), "{:?}", u.nhat_ky.xem());
        for _ in 0..6000 {
            k.chay(&mut u);
            if u.ao_song.san_sang() {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(u.ao_song.san_sang(), "{:?}", u.nhat_ky.xem());
        let (stt, bo) = u.kho[&TangId::Vai].du_lieu.ao_bo.as_ref().unwrap().0.iter().enumerate().find_map(|(i, b)| Some((i, b.clone()?))).expect("bộ đã mặc");
        let (mut rong, v_rong) = phan(&bo, LoaiManh::Rong);
        let (_, v_om) = phan(&bo, LoaiManh::Om);
        println!("[{id}] mảnh: {:?}", bo.manh.iter().map(|m| (m.ten.as_str(), m.loai.ten(), m.dinh.len())).collect::<Vec<_>>());
        if rong.is_empty() {
            println!("[{id}] không có mảnh rộng");
        }
        let mut nghi = u.kho[&TangId::Vai].luoi[stt].clone();
        // Bỏ tam giác nắp nằm trong thân (không nhìn thấy, không che gì).
        let than = KcLuoi::moi(&u.kho[&TangId::Vai].du_lieu.ao_bo.as_ref().unwrap().1, &u.kho[&TangId::GanDa].luoi[0].tam);
        rong.retain(|t| than.kc(t.iter().map(|&i| nghi.vi_tri[i as usize]).sum::<Vec3>() / 3.0).0 > -2e-3);
        // Đồ ôm được vải rộng che lúc nghỉ: đỉnh quay mặt ra ngoài thân, vải cách > 1 mm (sát 0 là nắp khâu vào cạp, không che).
        phap_tuyen(&nghi.vi_tri.clone(), &nghi.tam, &mut nghi.phap);
        let che: Vec<u32> = if rong.is_empty() { Vec::new() } else {
            let tia = TiaAo::dung(&nghi.vi_tri, &rong);
            v_om.iter().copied().filter(|&i| {
                let (p, n) = (nghi.vi_tri[i as usize], nghi.phap[i as usize]);
                than.kc(p).1.dot(n) > 0.3 && tia.chan(p, n, 1e-3, TAM_CHE)
            }).collect()
        };
        let canh: Vec<(usize, usize, f32)> = rong.iter().flat_map(|t| (0..3).map(|j| (t[j] as usize, t[(j + 1) % 3] as usize)))
            .map(|(a, b)| (a, b, nghi.vi_tri[a].distance(nghi.vi_tri[b]))).filter(|c| c.2 > 2e-3).collect();
        for (clip, khung) in [("ngoi", 242), ("di_bo", 192)] {
            u.xu_ly(&[Lenh::ChonClip { cu: u.du_an.clip.clone(), moi: Some(clip.into()) }, Lenh::Phat(true)]);
            let (mut loi, mut ms, mut lech_max, mut lech_tb, mut rung, mut rung_lbs, mut gian) = ([[0usize; 4]; 2], Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), [Vec::new(), Vec::new()]);
            let mut sau = [0.0f32; 2];
            let mut cu: Vec<[Vec<Vec3>; 2]> = Vec::new();
            for f in 0..khung {
                let (lbs, ra) = mot_khung(&mut u, stt);
                ms.push(u.ao_song.ms);
                assert!(ra.vi_tri.iter().all(|p| p.is_finite()));
                if che.is_empty() {
                    continue;
                }
                let than = (f % 60 == 30).then(|| &u.kho[&TangId::GanDa].luoi[0]).map(|t| KcLuoi::moi(&t.vi_tri, &t.tam));
                for (j, l) in [&lbs, &ra].into_iter().enumerate() {
                    let r = dem_loi(l, &rong, &che, than.as_ref());
                    loi[j] = [loi[j][0] + r.0, loi[j][1].max(r.0), loi[j][2] + r.1, loi[j][3].max(r.1)];
                    sau[j] = sau[j].max(r.2);
                    if j == 1 && than.is_some() {
                        println!("[{id}/{clip}] khung {f}: lòi {} (vải chìm cả vào da {}), hở {}, sâu {:.1} mm", r.0, r.3, r.1, r.2 * 1e3);
                    }
                }
                let mut l: Vec<f32> = v_rong.iter().map(|&i| lbs.vi_tri[i as usize].distance(ra.vi_tri[i as usize])).collect();
                (lech_tb.push(l.iter().sum::<f32>() / l.len() as f32), lech_max.push(pv(&mut l, 1.0)));
                let x = [lbs.vi_tri, ra.vi_tri];
                if cu.len() == 2 {
                    for (j, r) in [&mut rung_lbs, &mut rung].into_iter().enumerate() {
                        let mut a: Vec<f32> = v_rong.iter().map(|&i| i as usize).map(|i| (x[j][i] - 2.0 * cu[1][j][i] + cu[0][j][i]).length()).collect();
                        r.push(pv(&mut a, 0.99));
                    }
                    cu.remove(0);
                }
                for (x, gian) in x.iter().zip(&mut gian) {
                    let mut g: Vec<f32> = canh.iter().map(|c| x[c.0].distance(x[c.1]) / c.2 - 1.0).collect();
                    gian.push(pv(&mut g, 0.999));
                }
                cu.push(x);
            }
            let tb = |v: &[f32]| v.iter().sum::<f32>() / v.len().max(1) as f32;
            println!("[{id}/{clip}] ms mỗi bước p50 {:.2} p95 {:.2}", pv(&mut ms.clone(), 0.5), pv(&mut ms, 0.95));
            for (j, ten) in ["theo xương", "đung đưa"].iter().enumerate() {
                println!("[{id}/{clip}] {ten}: lòi tb {:.1} max {} / {} đỉnh được che; hở tb {:.1} max {}; chìm sâu nhất {:.1} mm", loi[j][0] as f32 / khung as f32, loi[j][1], che.len(), loi[j][2] as f32 / khung as f32, loi[j][3], sau[j] * 1e3);
            }
            // Trước khi có `LopDuoi`: lòi tb 49,5 (ngồi), 42,4 (đi bộ).
            assert!(loi[1][0] <= 5 * khung, "[{id}/{clip}] đồ ôm lòi ra ngoài vải rộng: tb {:.1} đỉnh", loi[1][0] as f32 / khung as f32);
            println!("[{id}/{clip}] lệch so theo xương: tb {:.1} mm, max {:.1} mm; gia tốc p99 tb/max mm/khung²: đung đưa {:.2}/{:.2}, xương {:.2}/{:.2}; giãn p99,9 tb/max: đung đưa {:.1}/{:.1} %, xương {:.1}/{:.1} %",
                tb(&lech_tb) * 1e3, pv(&mut lech_max, 1.0) * 1e3, tb(&rung) * 1e3, pv(&mut rung, 1.0) * 1e3, tb(&rung_lbs) * 1e3, pv(&mut rung_lbs, 1.0) * 1e3, tb(&gian[1]) * 100.0, pv(&mut gian[1], 1.0) * 100.0, tb(&gian[0]) * 100.0, pv(&mut gian[0], 1.0) * 100.0);
        }
        u.xu_ly(&[Lenh::ChonClip { cu: u.du_an.clip.clone(), moi: None }, Lenh::MacDo { id: id.into(), mac: false }]);
        assert!(u.cho_tinh_xong(Duration::from_secs(300)), "{:?}", u.nhat_ky.xem());
        k.chay(&mut u);
    }
}
