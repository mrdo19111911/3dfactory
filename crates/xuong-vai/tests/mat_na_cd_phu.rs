//! Chẩn đoán mặt nạ ẩn trên áo thật (VAI-2.6), phần 2 (tách từ `mat_na_cd.rs` cho ≤ 300 dòng): đo mặt dưới da của
//! áo sau vừa dáng/bám/đẩy và phân loại mẫu mặt lún.
//! Chạy: cargo test --release --offline -p xuong-vai --test mat_na_cd_phu -- --ignored --nocapture

mod chung_that;
mod chung_vua;

use chung_that::buoc::buoc_om_n;
use chung_that::kho::KhoThat;
use chung_that::om::{OmChay, OmGoc};
use chung_vua::mac;
use xuong_vai::kieu::{LoaiManh, LopDo, Manh, Vec3};
use xuong_vai::phan_loai_manh::phan_loai_bo;
use xuong_vai::vua_dang::{vua_dang_do, ThamSoVua};

fn thong_ke(ten: &str, kc: &dyn xuong_va_cham::kieu::TruongKc, d: &[Vec3], tam: &[[u32; 3]]) {
    let sau = |v: Vec<f32>| -> String {
        let mut x: Vec<f32> = v.into_iter().filter(|&k| k < 0.0).map(|k| -k * 1000.0).collect();
        x.sort_by(|a, b| a.total_cmp(b));
        if x.is_empty() { return "0".into(); }
        format!("{} (sâu p50 {:.1} / max {:.1} mm)", x.len(), x[x.len() / 2], x[x.len() - 1])
    };
    let dd: Vec<f32> = d.iter().map(|&p| kc.kc(p).0).collect();
    let mut mau = Vec::new();
    for t in tam {
        let [a, b, c] = t.map(|i| d[i as usize]);
        mau.extend([(a + b + c) / 3.0, (a + b) * 0.5, (b + c) * 0.5, (c + a) * 0.5].map(|p| kc.kc(p).0));
    }
    println!("   {ten}: {} đỉnh; dưới da theo đỉnh: {}; theo mẫu tam giác (trọng tâm+trung điểm cạnh, {}): {}", d.len(), sau(dd), mau.len(), sau(mau));
}

#[test]
#[ignore = "GLB thật"]
fn ao_duoi_da_o_nghi() {
    use xuong_vai::kiem_dau_vao::loc_manh_hong;
    use xuong_vai::vua_dang::ti_le_cao;
    let Some(t) = chung_that::than_hoac_bo_qua() else { return };
    let kho = KhoThat::mo();
    let than = mac(&t.nv);
    for ten in kho.ten() {
        let glb = kho.glb(&ten);
        if !["ao_thun", "jean_ao", "ao_quan_tam"].iter().any(|k| glb.contains(k)) { continue; }
        let Ok((mut bo, cao)) = kho.nap(&ten) else { continue };
        phan_loai_bo(&mut bo, &than, &t.kc, &[]);
        let (bo2, hong) = loc_manh_hong(&bo, &t.kc, xuong_vai::vua_dang::ti_le_cao(&than, cao));
        let _ = ti_le_cao;
        println!("== {glb}: mảnh {} → sau lọc {} (hỏng: {:?})", bo.manh.len(), bo2.manh.len(), hong);
        for (nhan, b) in [("không lọc", &bo), ("có lọc (đường sản phẩm)", &bo2)] {
            let (moi, so_vua) = vua_dang_do(b, &than, &t.kc, &ThamSoVua { cao_nguon: cao, ..Default::default() });
            for sm in so_vua.iter().filter(|x| x.loai == LoaiManh::Om) { println!("   mẫu mặt {}: {:?}", sm.ten, sm.mau); }
            let om: Vec<&Manh> = moi.manh.iter().filter(|m| m.loai == LoaiManh::Om && m.lop == LopDo::Ngoai).collect();
            println!("  [{nhan}] {} mảnh Om/Ngoai", om.len());
            for m in &om { thong_ke("sau vừa dáng", &t.kc, &m.dinh, &m.tam); }
            let goc: Vec<OmGoc> = om.iter().map(|m| OmGoc::moi(m, &than)).collect();
            let mut oc: Vec<OmChay> = goc.iter().map(|g| OmChay::moi(g, &than)).collect();
            buoc_om_n(&t, &mut t.tk.clone(), &mut oc, &t.nghi, 1, 0);
            for (k, o) in oc.iter().enumerate() { thong_ke("sau bám/đẩy 1 khung (nghỉ)", &t.kc, &o.dinh, &om[k].tam); }
            buoc_om_n(&t, &mut t.tk.clone(), &mut oc, &t.nghi, 10, 2);
            for (k, o) in oc.iter().enumerate() { thong_ke("sau đủ 12 khung (nghỉ)", &t.kc, &o.dinh, &om[k].tam); }
        }
    }
}

/// Phân loại mẫu mặt dưới da: (a) tam giác dài bắc vùng cong, lún nông; (b) bắc cầu khe (lún sâu, pháp tuyến
/// ba đỉnh lệch nhau); (c) `KcHop` âm nhưng `KcLuoi` dương (sai dấu).
fn phan_loai_mau(ten: &str, kc: &dyn xuong_va_cham::kieu::TruongKc, luoi: &xuong_va_cham::kc_luoi::KcLuoi,
                 d: &[Vec3], tam: &[[u32; 3]]) {
    let (mut a, mut b, mut c) = (0usize, 0usize, 0usize);
    let (mut ds_a, mut ds_b, mut ls_a, mut ls_b) = (vec![], vec![], vec![], vec![]);
    let mut xau: Vec<(f32, f32, Vec3, f32)> = vec![];
    for t in tam {
        let [p, q, r] = t.map(|i| d[i as usize]);
        let lmax = (p - q).length().max((q - r).length()).max((r - p).length());
        let nn: Vec<Vec3> = [p, q, r].iter().map(|&x| kc.kc(x).1).collect();
        let lech = nn[0].dot(nn[1]).min(nn[1].dot(nn[2])).min(nn[2].dot(nn[0]));
        for m in [(p + q + r) / 3.0, (p + q) * 0.5, (q + r) * 0.5, (r + p) * 0.5] {
            let dd = kc.kc(m).0;
            if !(dd < 0.0) { continue; }
            let sau = -dd * 1000.0;
            let dl = luoi.diem_gan(m); // chỉ để chạm cây; dấu lấy qua TruongKc
            let _ = dl;
            if xuong_va_cham::kieu::TruongKc::kc(luoi, m).0 >= 0.0 { c += 1; continue; }
            if sau > 10.0 && lech < 0.5 { b += 1; ds_b.push(sau); ls_b.push(lmax * 1000.0); xau.push((sau, lmax * 1000.0, m, lech)); }
            else { a += 1; ds_a.push(sau); ls_a.push(lmax * 1000.0); }
        }
    }
    let pc = |v: &mut Vec<f32>| { v.sort_by(|x, y| x.total_cmp(y)); if v.is_empty() { (0.0, 0.0) } else { (v[v.len() / 2], v[v.len() - 1]) } };
    println!("   {ten}: (a) {a} sâu p50/max {:?} cạnh dài p50/max {:?} mm | (b) {b} sâu {:?} cạnh {:?} | (c) {c}",
        pc(&mut ds_a), pc(&mut ls_a), pc(&mut ds_b), pc(&mut ls_b));
    xau.sort_by(|x, y| y.0.total_cmp(&x.0));
    for (s, l, m, lech) in xau.iter().take(4) { println!("      sâu {s:.1} mm, cạnh {l:.0} mm, vị trí ({:.3},{:.3},{:.3}), cos lệch pháp tuyến {lech:.2}", m.x, m.y, m.z); }
}

#[test]
#[ignore = "GLB thật"]
fn phan_loai_mau_lun() {
    use xuong_va_cham::kc_luoi::KcLuoi;
    let Some(t) = chung_that::than_hoac_bo_qua() else { return };
    let kho = KhoThat::mo();
    let than = mac(&t.nv);
    let luoi = KcLuoi::moi(than.dinh, than.tam);
    for ten in kho.ten() {
        let glb = kho.glb(&ten);
        if !["ao_thun", "jean_ao", "ao_quan_tam"].iter().any(|k| glb.contains(k)) { continue; }
        let Ok((mut bo, cao)) = kho.nap(&ten) else { continue };
        phan_loai_bo(&mut bo, &than, &t.kc, &[]);
        let s = xuong_vai::vua_dang::ti_le_cao(&than, cao);
        println!("== {glb} (ti le cao {s:.3})");
        let (moi, _) = vua_dang_do(&bo, &than, &t.kc, &ThamSoVua { cao_nguon: cao, ..Default::default() });
        for (k, m) in bo.manh.iter().enumerate() {
            if m.loai != LoaiManh::Om || m.lop != LopDo::Ngoai { continue; }
            let goc: Vec<Vec3> = m.dinh.iter().map(|&p| p * s).collect();
            phan_loai_mau("GỐC sau co giãn cao", &t.kc, &luoi, &goc, &m.tam);
            phan_loai_mau("SAU vừa dáng", &t.kc, &luoi, &moi.manh[k].dinh, &m.tam);
        }
    }
}
