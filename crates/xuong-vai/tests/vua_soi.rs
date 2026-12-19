//! Chẩn đoán đầu vào vừa dáng: áo gốc (sau co giãn chiều cao) nằm sâu trong / xa thân đích ở đâu, theo xương trội
//! của điểm thân gần nhất. Chạy: `cargo test --release --offline -p xuong-vai --test vua_soi -- --ignored --nocapture`.
#![allow(dead_code)]
mod chung_that;
mod chung_vua;

use chung_that::kho::KhoThat;
use chung_vua::mac;
use std::collections::BTreeMap;
use xuong_va_cham::kc_luoi::KcLuoi;
use xuong_vai::kieu::{LoaiManh, TruongKc, Vec3};
use xuong_vai::phan_loai_manh::phan_loai_bo;
use xuong_vai::vua_dang::ti_le_cao;

#[test]
#[ignore = "GLB thật"]
fn soi_dau_vao() {
    let Some(t) = chung_that::than_hoac_bo_qua() else { return };
    let kho = KhoThat::mo();
    let than = mac(&t.nv);
    let kl = KcLuoi::moi(than.dinh, than.tam);
    for ten in kho.ten() {
        let glb = kho.glb(&ten);
        let chon = ["ao_thun", "jean_ao", "ao_quan_tam"].iter().any(|k| glb.contains(k))
            || ["vay_xanh_mu", "do_chien", "bo_cong_so"].contains(&ten.as_str());
        if !chon {
            continue;
        }
        let Ok((mut bo, cao)) = kho.nap(&ten) else { continue };
        phan_loai_bo(&mut bo, &than, &t.kc, &[]);
        let s = ti_le_cao(&than, cao);
        println!("== {ten} ({glb}) s={s:.3}");
        for m in bo.manh.iter().filter(|m| m.loai == LoaiManh::Om) {
            let mut hist = [0u32; 7];
            let mut nhom: BTreeMap<(i32, String), (u32, Vec3)> = BTreeMap::new();
            for &p0 in &m.dinh {
                let p = p0 * s;
                let d = t.kc.kc(p).0 * 1e3;
                let k = [-60.0, -30.0, -10.0, 0.0, 30.0, 60.0].iter().filter(|&&b| d >= b).count();
                hist[k] += 1;
                if d < -30.0 || d > 30.0 {
                    let (_, ti) = kl.diem_gan(p);
                    let tv = than.tam[ti as usize][0] as usize;
                    let (xs, ws) = than.da.hang(tv);
                    let b = xs.iter().zip(ws).max_by(|a, b| a.1.total_cmp(b.1)).map_or(0, |x| *x.0) as usize;
                    let e = nhom.entry((if d < 0.0 { -1 } else { 1 }, than.khung.xuong[b].ten.clone())).or_insert((0, Vec3::ZERO));
                    e.0 += 1;
                    e.1 += p;
                }
            }
            println!("  {} ({} đỉnh) d mm: <-60 {} | -60..-30 {} | -30..-10 {} | -10..0 {} | 0..30 {} | 30..60 {} | >60 {}",
                m.ten, m.dinh.len(), hist[0], hist[1], hist[2], hist[3], hist[4], hist[5], hist[6]);
            let mut ds: Vec<_> = nhom.into_iter().collect();
            ds.sort_by(|a, b| b.1 .0.cmp(&a.1 .0));
            for ((dau, x), (n, c)) in ds.iter().take(6) {
                let c = *c / *n as f32;
                println!("     {} {x}: {n} đỉnh, tâm ({:.3},{:.3},{:.3})", if *dau < 0 { "SÂU" } else { "XA " }, c.x, c.y, c.z);
            }
        }
    }
}
