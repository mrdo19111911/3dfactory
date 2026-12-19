//! So bit trước/sau tối ưu tốc độ: chạy MỘT bộ (mặc định `do_chien`) ở MỘT tư thế (mặc định tư thế có "squat",
//! khớp gập sâu → có vùng thân nguy) qua `chung_that::bo::chay_tu_the`, ghi mọi đỉnh áo ôm + vải rộng cuối tư thế
//! ra tệp `SO_BIT_TEP`. Tệp chưa có → ghi chuẩn; đã có → so: đếm đỉnh khác bit, lệch lớn nhất (m), đòi ≤ 1e-6 m.
//! Chạy: `SO_BIT_TEP=<tệp> cargo test --release --offline -p xuong-vai --test so_bit -- --ignored --nocapture`.
#![allow(dead_code)]
mod chung_that;
mod chung_vua;

use chung_that::buoc::chay_tu_the;
use chung_that::kho::KhoThat;
use chung_that::om::OmGoc;
use chung_that::rong::RongGoc;
use chung_vua::mac;
use xuong_vai::kieu::{LoaiManh, Manh, Vec3};
use xuong_vai::phan_loai_manh::phan_loai_bo;
use xuong_vai::vua_dang::{vua_dang_do, ThamSoVua};

fn ghi(dinh: &[Vec3]) -> Vec<u8> {
    dinh.iter().flat_map(|p| p.to_array()).flat_map(|x| x.to_bits().to_le_bytes()).collect()
}

#[test]
#[ignore = "so bit một bộ một tư thế (SO_BIT_TEP=<tệp>)"]
fn so_bit_mot_tu_the() {
    let Some(t) = chung_that::than_hoac_bo_qua() else { return };
    let kho = KhoThat::mo();
    let ten = std::env::var("SO_BIT_BO").unwrap_or_else(|_| "do_chien".into());
    let tep = std::env::var("SO_BIT_TEP").expect("đặt SO_BIT_TEP=<tệp>");
    let than = mac(&t.nv);
    let (mut bo, cao) = kho.nap(&ten).expect("nạp");
    phan_loai_bo(&mut bo, &than, &t.kc, &[]);
    let (moi, _) = vua_dang_do(&bo, &than, &t.kc, &ThamSoVua { cao_nguon: cao, ..Default::default() });
    let loai = |l: LoaiManh| moi.manh.iter().filter(move |m| m.loai == l).collect::<Vec<&Manh>>();
    let (om, rong) = (loai(LoaiManh::Om), loai(LoaiManh::Rong));
    let ti = t.tu_the.iter().position(|(n, _)| n.contains("squat")).unwrap_or(0);
    println!("bộ {ten}: {} Om, {} Rong; tư thế {} ({:?})", om.len(), rong.len(), ti, t.tu_the.iter().map(|x| &x.0).collect::<Vec<_>>());
    let oms: Vec<OmGoc> = om.iter().map(|m| OmGoc::moi(m, &than)).collect();
    let rongs: Vec<RongGoc> = rong.iter().map(|m| RongGoc::moi(m, &than)).collect();
    let t0 = std::time::Instant::now();
    let (oc, rc) = chay_tu_the(&t, &than, &oms, &rongs, &t.tu_the[ti].1);
    println!("chạy tư thế: {:.1} s", t0.elapsed().as_secs_f64());
    let mut dinh: Vec<Vec3> = oc.iter().flat_map(|o| o.dinh.iter().copied()).collect();
    rc.iter().for_each(|r| dinh.extend(r.dinh_dep()));
    let moi_bit = ghi(&dinh);
    let Ok(cu) = std::fs::read(&tep) else {
        std::fs::write(&tep, &moi_bit).expect("ghi chuẩn");
        println!("ĐÃ GHI CHUẨN {} đỉnh → {tep}", dinh.len());
        return;
    };
    assert_eq!(cu.len(), moi_bit.len(), "số đỉnh khác chuẩn");
    let doc = |b: &[u8]| -> Vec<f32> { b.chunks(4).map(|c| f32::from_bits(u32::from_le_bytes([c[0], c[1], c[2], c[3]]))).collect() };
    let (a, b) = (doc(&cu), doc(&moi_bit));
    let mut khac = 0usize;
    let mut lech = 0.0f32;
    for (x, y) in a.chunks(3).zip(b.chunks(3)) {
        if x.iter().zip(y).any(|(u, v)| u.to_bits() != v.to_bits()) {
            khac += 1;
            lech = lech.max(Vec3::from_slice(x).distance(Vec3::from_slice(y)));
        }
    }
    println!("SO BIT: {} đỉnh, khác bit {khac}, lệch lớn nhất {lech:.3e} m", dinh.len());
    assert!(lech <= 1e-6 && lech.is_finite() || khac == 0, "lệch {lech} m > 1e-6");
}
