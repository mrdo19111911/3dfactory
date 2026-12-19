//! Đo MẶT áo ôm dưới da sau vừa dáng (VAI-2.6 / 2.3) trên 3 áo thật (cùng đường ống `mat_na_that`): mỗi mảnh Om
//! in số mẫu mặt (trọng tâm + 3 trung điểm cạnh) có kc < 0 và sâu max lúc NGHỈ (trường kc thân nghỉ) và ở TƯ THẾ A
//! (áo qua bám da sản phẩm `buoc_om_n`, trường kc của thân LBS tư thế A); tỉ số cạnh p99/max, diện tích đổi, xuyên
//! đỉnh, thời gian vừa dáng; 5 mẫu sâu nhất lúc nghỉ (vị trí, dài cạnh gốc/sau, kc 3 đỉnh, đỉnh mép).
//! Chạy: `cargo test --release --offline -p xuong-vai --test vua_mau -- --ignored --nocapture`.
#![allow(dead_code)]
mod chung_that;
mod chung_vua;

use chung_that::buoc::{buoc_om_n, than_cuoi};
use chung_that::kho::KhoThat;
use chung_that::om::{OmChay, OmGoc};
use chung_that::tu_the::khung_chuyen;
use chung_vua::mac;
use std::time::Instant;
use xuong_va_cham::kc_hop::KcHop;
use xuong_vai::kieu::{LoaiManh, Manh, TruongKc, Vec3};
use xuong_vai::mau_mat::dien_tich;
use xuong_vai::phan_loai_manh::phan_loai_bo;
use xuong_vai::vua_dang::{ti_le_cao, vua_dang_do, ThamSoVua, DUNG_SAI_HAN};
use xuong_vai::vua_dang_so::chat_luong;

const W: [[f32; 3]; 4] = [[1.0 / 3.0; 3], [0.5, 0.5, 0.0], [0.0, 0.5, 0.5], [0.5, 0.0, 0.5]];

/// Mẫu dưới da: (số, sâu max mm, danh sách (sâu mm, tam giác, vị trí)).
fn mau_duoi(dinh: &[Vec3], tam: &[[u32; 3]], kc: &dyn TruongKc) -> (u32, f32, Vec<(f32, usize, Vec3)>) {
    let mut ds = Vec::new();
    for (k, t) in tam.iter().enumerate() {
        let v = t.map(|i| dinh[i as usize]);
        for w in W {
            let p = v[0] * w[0] + v[1] * w[1] + v[2] * w[2];
            let d = kc.kc(p).0;
            if d < 0.0 {
                ds.push((-d * 1e3, k, p));
            }
        }
    }
    ds.sort_by(|a, b| b.0.total_cmp(&a.0));
    (ds.len() as u32, ds.first().map_or(0.0, |x| x.0), ds)
}

/// Đỉnh nằm trên cạnh mép (cạnh thuộc đúng một tam giác).
fn dinh_mep(n: usize, tam: &[[u32; 3]]) -> Vec<bool> {
    let mut c: Vec<(u32, u32)> = tam.iter().flat_map(|t| (0..3).map(move |k| (t[k].min(t[(k + 1) % 3]), t[k].max(t[(k + 1) % 3])))).collect();
    c.sort_unstable();
    let mut mep = vec![false; n];
    let mut i = 0;
    while i < c.len() {
        let mut j = i;
        while j < c.len() && c[j] == c[i] {
            j += 1;
        }
        if j - i == 1 {
            mep[c[i].0 as usize] = true;
            mep[c[i].1 as usize] = true;
        }
        i = j;
    }
    mep
}

fn in_manh(m0: &Manh, truoc: &[Vec3], m1: &Manh, kc: &dyn TruongKc) {
    let c = chat_luong(&m1.dinh, truoc, &m1.tam, kc);
    let dt = (dien_tich(&m1.dinh, &m1.tam) / dien_tich(truoc, &m1.tam).max(1e-12) - 1.0) * 100.0;
    let (so, sau, ds) = mau_duoi(&m1.dinh, &m1.tam, kc);
    println!("   {} ({} đỉnh, {:?}) NGHỈ: mẫu dưới da {so} sâu max {sau:.1} mm | cạnh p99 {:.3} max {:.2} | diện tích {dt:+.1} % | xuyên đỉnh {:.2} mm",
        m0.ten, m1.dinh.len(), m1.lop, c.ti_p99, c.ti_max, c.xuyen * 1e3);
    let mep = dinh_mep(m1.dinh.len(), &m1.tam);
    for (s, k, p) in ds.iter().take(5) {
        let t = m1.tam[*k].map(|i| i as usize);
        let l = |v: &[Vec3]| [0, 1, 2].map(|j| v[t[j]].distance(v[t[(j + 1) % 3]]) * 1e3);
        let kd = t.map(|i| kc.kc(m1.dinh[i]).0 * 1e3);
        println!("      sâu {s:.1} mm tại ({:.3},{:.3},{:.3}) tam {k}: cạnh gốc {:.1?} sau {:.1?} mm; kc đỉnh {:.1?}; mép {:?}",
            p.x, p.y, p.z, l(truoc), l(&m1.dinh), kd, t.map(|i| mep[i]));
    }
}

#[test]
#[ignore = "GLB thật + thân A"]
fn mau_mat_nghi_va_a() {
    let Some(t) = chung_that::than_hoac_bo_qua() else { return };
    let kho = KhoThat::mo();
    let than = mac(&t.nv);
    let a = t.tu_the.iter().find(|x| x.0 == "A").expect("tư thế A").1.clone();
    let tm_a = than_cuoi(&t, &khung_chuyen(&t.nghi, &a, 12, 12));
    let kc_a = KcHop::moi(&tm_a, &t.nv.tam, DUNG_SAI_HAN);
    for ten in kho.ten() {
        let glb = kho.glb(&ten);
        if !["ao_thun", "jean_ao", "ao_quan_tam"].iter().any(|k| glb.contains(k)) {
            continue;
        }
        let Ok((mut bo, cao)) = kho.nap(&ten) else { continue };
        phan_loai_bo(&mut bo, &than, &t.kc, &[]);
        let s = ti_le_cao(&than, cao);
        let t0 = Instant::now();
        let (moi, so) = vua_dang_do(&bo, &than, &t.kc, &ThamSoVua { cao_nguon: cao, ..Default::default() });
        println!("== {ten} ({glb}): vừa dáng {:.0} ms", t0.elapsed().as_secs_f64() * 1e3);
        let mut om = Vec::new();
        for ((m0, m1), sd) in bo.manh.iter().zip(&moi.manh).zip(&so) {
            if m0.loai != LoaiManh::Om {
                continue;
            }
            println!("   [{}{}] mau {:?}", if sd.thoi { "thổi dần" } else { "đường cũ" }, if sd.tiep_tuyen { " + tiếp tuyến" } else { "" }, sd.mau);
            let truoc: Vec<Vec3> = m0.dinh.iter().map(|&p| p * s).collect();
            in_manh(m0, &truoc, m1, &t.kc);
            om.push(m1);
        }
        // Tư thế A: áo qua bám da sản phẩm (12 khung chuyển + 2 lắng như `mat_na_that`).
        let goc: Vec<OmGoc> = om.iter().map(|m| OmGoc::moi(m, &than)).collect();
        let mut oc: Vec<OmChay> = goc.iter().map(|g| OmChay::moi(g, &than)).collect();
        buoc_om_n(&t, &mut t.tk.clone(), &mut oc, &a, 12, 2);
        for (m, o) in om.iter().zip(&oc) {
            let (so, sau, ds) = mau_duoi(&o.dinh, &m.tam, &kc_a);
            let x = ds.first().map(|x| x.2).unwrap_or(Vec3::ZERO);
            println!("   {} Ở A: mẫu dưới da {so} sâu max {sau:.1} mm tại ({:.3},{:.3},{:.3})", m.ten, x.x, x.y, x.z);
        }
    }
}
