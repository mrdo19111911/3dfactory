//! Kiểm độc lập đợt 13 phần 3: tư thế ứng viên `vai_nhip` (nhịp vai–đòn). Tự đo góc đòn (độ nâng hướng đòn trong thế giới),
//! vị trí/nguyên nhân tam giác lật + cặp xuyên, và thước lồi/lõm (tâm khớp dời).
//! Chạy: `cargo test -p xuong-do-da --release --test kiem_vai_nhip -- --ignored --nocapture --test-threads=1`.

mod chung_cong;

use chung_cong::{antonia, lbs};
use std::collections::BTreeMap;
use xuong_do_da::cong::cat::cat_nhan_vat;
use xuong_do_da::cong::{chuan_bi_vung, do_mot_o, gan_tu_the};
use xuong_do_da::kieu::{CapCong, VungKhop};
use xuong_do_da::lat::mat_na_lat;
use xuong_do_da::nen_o::{nguong_o_voi, BoNen};
use xuong_do_da::tu_the_chuan::vai_nhip::vai_nhip_nv;
use xuong_do_da::tu_the_chuan::{tu_the, CachVai};
use xuong_do_da::xuyen::{cap_tu_xuyen, tam_cham};
use xuong_kieu::kieu::*;
use TenVrm as V;

fn nang_don(nv: &NhanVat, tg: &[Mat4]) -> f64 {
    // độ nâng (so với ngang) của véc-tơ đầu đòn -> đầu cánh tay, thế giới
    let k = &nv.khung;
    let (d, t) = (k.vrm_xuong(V::LeftShoulder).unwrap(), k.vrm_xuong(V::LeftUpperArm).unwrap());
    let v = (tg[t].w_axis - tg[d].w_axis).truncate().as_dvec3();
    (v.y / v.length()).asin().to_degrees()
}

/// Nhãn gộp của tam giác: xương trọng số lớn nhất (tên) — gom Sua theo tên.
fn xuong_chu(nv: &NhanVat, t: &[u32; 3]) -> String {
    let da = nv.da.as_ref().unwrap();
    let mut s = BTreeMap::<u32, f32>::new();
    for &v in t {
        let (x, w) = da.hang(v as usize);
        x.iter().zip(w).for_each(|(&b, &w)| *s.entry(b).or_default() += w);
    }
    let b = s.iter().max_by(|a, b| a.1.total_cmp(b.1)).unwrap().0;
    nv.khung.xuong[*b as usize].ten.clone()
}

fn vung_nhan(c: Vec3, c0: Vec3, a: Vec3) -> String {
    let d = c - c0;
    let t = d.dot(a);
    let up = d.y - a.y * t; // phần "lên" ngoài trục (xấp xỉ)
    format!("t{:+.0} up{:+.0} z{:+.0} mm", t * 1000.0, up * 1000.0, d.z * 1000.0)
}

#[test]
#[ignore = "nặng"]
fn kiem_vai_nhip_chi_tiet() {
    let goc = antonia();
    let nv = cat_nhan_vat(&xuong_phu::cau_hinh::them_mac_dinh(&goc).unwrap(), 6);
    let phu = xuong_phu::chuoi::mac_dinh();
    let mut cu = tu_the(&nv.khung, "vai_150", CachVai::KhongChiaDon).unwrap();
    cu.tu_the.hinh = vec![0.0; nv.hinh.len()];
    for (ten, tt) in [("cu", cu), ("nhip", vai_nhip_nv(&nv, 150.0).unwrap())] {
        let (dinh, tg, mt) = gan_tu_the(&nv, lbs(&nv).as_ref(), &phu, &tt).unwrap();
        let i = nv.khung.vrm_xuong(V::LeftUpperArm).unwrap();
        let vd = chuan_bi_vung(&nv, &VungKhop::moi(i));
        let c0 = vd.tam_nghi;
        let c1 = tg[i].w_axis.truncate();
        let a = (nv.khung.dau(nv.khung.vrm_xuong(V::LeftLowerArm).unwrap()) - nv.khung.dau(i)).normalize();
        // nâng đòn nghỉ vs tư thế
        let nghi = tu_the(&nv.khung, "vai_90", CachVai::KhongChiaDon).unwrap();
        let _ = nghi;
        println!("== {ten}: tâm khớp vai dời {:.1} mm; độ nâng véc-tơ đòn→vai {:.1}° (nghỉ ~ {:.1}°)", (c1 - c0).length() * 1000.0,
                 nang_don(&nv, &tg), {
                     let id: Vec<Mat4> = (0..nv.khung.so_xuong()).map(|j| nv.khung.xuong[j].nghi).collect();
                     nang_don(&nv, &id)
                 });
        // LẬT
        let lat = mat_na_lat(&nv, &mt, &dinh, &vd.tam_nhom);
        let mut dem = BTreeMap::<String, u32>::new();
        for (n, t) in vd.tam_nhom.iter().enumerate().filter(|(n, _)| lat[*n]) {
            let c = t.iter().map(|&v| nv.dinh[v as usize]).sum::<Vec3>() / 3.0;
            *dem.entry(format!("{} @ {}", xuong_chu(&nv, t), vung_nhan(c, c0, a))).or_default() += 1;
        }
        println!("   LẬT {}: {dem:?}", lat.iter().filter(|&&b| b).count());
        // XUYÊN mới
        let bo = tam_cham(&nv.dinh, &vd.tam_nhom);
        let cap: Vec<(u32, u32)> = cap_tu_xuyen(&dinh, &vd.tam_nhom).into_iter().filter(|&(x, y)| !bo[x as usize] && !bo[y as usize]).collect();
        let mut dx = BTreeMap::<String, u32>::new();
        for &(x, y) in &cap {
            let l = |k: u32| {
                let t = &vd.tam_nhom[k as usize];
                let c = t.iter().map(|&v| nv.dinh[v as usize]).sum::<Vec3>() / 3.0;
                format!("{} @ {}", xuong_chu(&nv, t), vung_nhan(c, c0, a))
            };
            let mut p = [l(x), l(y)];
            p.sort();
            *dx.entry(p.join("  X  ")).or_default() += 1;
        }
        println!("   XUYÊN {}: {dx:#?}", cap.len());
        // LỒI/LÕM: thước cổng (tâm mới) so với tâm nghỉ (không dời) và chỉ đỉnh do cánh tay chủ
        let da = nv.da.as_ref().unwrap();
        let (mut l_c, mut lo_c, mut l_n, mut lo_n, mut l_t, mut lo_t) = (f32::MIN, f32::MAX, f32::MIN, f32::MAX, f32::MIN, f32::MAX);
        let (mut soc, mut son) = (0, 0);
        for &v in &vd.dinh_mom {
            let r0 = (nv.dinh[v as usize] - c0).length();
            if r0 >= vd.ban_kinh_mom { continue }
            let (x, w) = da.hang(v as usize);
            let wt: f32 = x.iter().zip(w).filter(|(&b, _)| b as usize == i).map(|(_, w)| *w).sum();
            let d = (dinh[v as usize] - c1).length() - r0; // thước cổng
            let dn = (dinh[v as usize] - c0).length() - r0; // tâm đứng yên
            (l_c, lo_c, l_n, lo_n) = (l_c.max(d), lo_c.min(d), l_n.max(dn), lo_n.min(dn));
            if wt > 0.5 { (l_t, lo_t) = (l_t.max(d), lo_t.min(d)); soc += 1 } else { son += 1 }
        }
        println!("   LỒI/LÕM mm: thước cổng {:.1}/{:.1} | tâm đứng yên {:.1}/{:.1} | chỉ đỉnh w_cánh tay trực tiếp>0,5 ({soc} đỉnh; {son} đỉnh khác) {:.1}/{:.1}",
                 l_c * 1000.0, lo_c * 1000.0, l_n * 1000.0, lo_n * 1000.0, l_t * 1000.0, lo_t * 1000.0);
        let c = do_mot_o(&nv, &vd, &mt, &tg, &dinh);
        let ng = nguong_o_voi(BoNen::V5, "vai_150", "leftUpperArm", CapCong::P);
        println!("   CỔNG V {:.3} bep {} gian2 {} cmin {:.3} cmax {:.2} lat {} xuyen {} nep {} loi {:.2} | ngưỡng P {:?}", c.v_v0, c.bep05, c.gian2,
                 c.canh_min, c.canh_max, c.lat, c.xuyen_them, c.nep_moi, c.loi_mm, ng);
    }
}
