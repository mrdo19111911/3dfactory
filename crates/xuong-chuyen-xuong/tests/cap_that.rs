//! Test T-3 (c), (e) trên cặp tệp thật của công cụ `hullyeah · don` (chỉ đọc `_log/dot_1812e/khong_da/`). Chạy:
//! `cargo test --offline --profile thu -p xuong-chuyen-xuong --test cap_that -- --ignored --nocapture`
use glam::{Quat, Vec3};
use std::path::PathBuf;
use std::time::Instant;
use xuong_chuyen_xuong::luoi_o::LuoiO;
use xuong_chuyen_xuong::sinh_lai_xuong;
use xuong_kieu::chuyen_dong::TuThe;
use xuong_kieu::da::Da;
use xuong_kieu::lbs::lbs;
use xuong_kieu::luoi::NhanVat;

fn doc(ten: &str) -> NhanVat {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../_log/dot_1812e/khong_da").join(ten);
    xuong_glb::kieu::doc_tep(&p).unwrap_or_else(|e| panic!("đọc {}: {e:?}", p.display())).nhan_vat
}

/// Xoay thêm xương `ten` một góc (độ) quanh trục cục bộ.
fn xoay(nv: &NhanVat, tt: &mut TuThe, ten: &str, truc: Vec3, do_: f32) {
    let i = nv.khung.vi_tri(ten).unwrap_or_else(|| panic!("không có xương {ten}"));
    tt.cuc_bo[i].r = (tt.cuc_bo[i].r * Quat::from_axis_angle(truc, do_.to_radians())).normalize();
}

/// Bốn tư thế: vai + khuỷu, hông + gối, cổ + đầu + lưng, và cổ + MỌI nút gạt = 1.
fn tu_the(nv: &NhanVat) -> Vec<(&'static str, TuThe)> {
    let mut ds = Vec::new();
    let mut t = nv.tu_the_nghi();
    xoay(nv, &mut t, "upper_arm.L", Vec3::Z, 70.0);
    xoay(nv, &mut t, "forearm.L", Vec3::X, 90.0);
    xoay(nv, &mut t, "upper_arm.R", Vec3::X, -60.0);
    xoay(nv, &mut t, "forearm.R", Vec3::Z, -80.0);
    ds.push(("vai + khuỷu", t));
    let mut t = nv.tu_the_nghi();
    xoay(nv, &mut t, "thigh.L", Vec3::X, 80.0);
    xoay(nv, &mut t, "shin.L", Vec3::X, -90.0);
    xoay(nv, &mut t, "thigh.R", Vec3::Z, 45.0);
    xoay(nv, &mut t, "shin.R", Vec3::X, -60.0);
    ds.push(("hông + gối", t));
    let mut t = nv.tu_the_nghi();
    xoay(nv, &mut t, "neck", Vec3::X, 45.0);
    xoay(nv, &mut t, "head", Vec3::Y, 60.0);
    xoay(nv, &mut t, "spine.002", Vec3::Z, 30.0);
    ds.push(("cổ + đầu + lưng", t.clone()));
    t.hinh.iter_mut().for_each(|h| *h = 1.0);
    ds.push(("cổ + mọi nút gạt = 1", t));
    ds
}

/// Xương trội (tên) của đỉnh `i`.
fn troi(nv: &NhanVat, da: &Da, i: usize) -> String {
    da.hang(i).0.first().map_or("-".into(), |&x| nv.khung.xuong[x as usize].ten.clone())
}

fn phan_vi(d: &mut [f32], q: f64) -> f32 {
    d.sort_unstable_by(f32::total_cmp);
    d[((d.len() as f64 * q).ceil() as usize).clamp(1, d.len()) - 1]
}

#[test]
#[ignore = "cần cặp tệp thật _log/dot_1812e/khong_da/moi_vao.glb + moi_ra.glb; nặng (~vài giây)"]
fn c_cap_that_dat_tu_the_va_chan_trai_phai() {
    let (cu, moi) = (doc("moi_vao.glb"), doc("moi_ra.glb"));
    println!("cũ: {} đỉnh {} tam {} xương K={}", cu.dinh.len(), cu.tam.len(), cu.khung.so_xuong(), cu.da.as_ref().unwrap().nhieu_nhat());
    println!("mới: {} đỉnh {} tam {} xương", moi.dinh.len(), moi.tam.len(), moi.khung.so_xuong());
    let t = Instant::now();
    let (nv, bc) = sinh_lai_xuong(&cu, &moi).unwrap();
    println!("chép: {bc:?}; đo ngoài {:.1} ms", t.elapsed().as_secs_f32() * 1000.0);
    // (e) chạy lần hai trùng từng bit.
    let (nv2, _) = sinh_lai_xuong(&cu, &moi).unwrap();
    let bit = |x: &NhanVat| {
        let d = x.da.as_ref().unwrap();
        let w: Vec<u32> = d.trong_so.iter().map(|v| v.to_bits()).collect();
        let h: Vec<[u32; 3]> = x.hinh.iter().flat_map(|h| h.delta.iter().map(|v| v.to_array().map(f32::to_bits))).collect();
        (d.con_tro.clone(), d.xuong.clone(), w, x.hinh.iter().map(|h| h.chi_so.clone()).collect::<Vec<_>>(), h)
    };
    assert!(bit(&nv) == bit(&nv2), "hai lần chạy khác nhau");
    assert_eq!((nv.khung.so_xuong(), nv.hinh.len(), nv.dinh.len()), (cu.khung.so_xuong(), cu.hinh.len(), moi.dinh.len()));

    let (dc, dm) = (cu.da.as_ref().unwrap(), nv.da.as_ref().unwrap());
    let nghi = LuoiO::moi(&cu.dinh, &cu.tam);
    let mut dat = true;
    for (ten, tt) in tu_the(&cu) {
        let (mut pc, mut pm) = (Vec::new(), Vec::new());
        lbs(&cu, &tt, &mut pc);
        lbs(&nv, &tt, &mut pm);
        let luoi = LuoiO::moi(&pc, &cu.tam);
        let mut d: Vec<(f32, usize)> = pm
            .iter()
            .enumerate()
            .map(|(i, &p)| (luoi.gan_nhat(p, f32::INFINITY, |_| true).unwrap().d2.sqrt() * 1000.0, i))
            .collect();
        let mut chi: Vec<f32> = d.iter().map(|x| x.0).collect();
        let (p50, p99, max) = (phan_vi(&mut chi, 0.5), phan_vi(&mut chi, 0.99), phan_vi(&mut chi, 1.0));
        println!("[{ten}] p50 {p50:.4} mm  p99 {p99:.4} mm  max {max:.3} mm  xa {}", bc.so_dinh_xa);
        if p99 > 1.0 || max > 5.0 {
            dat = false;
        }
        d.sort_by(|a, b| b.0.total_cmp(&a.0));
        for &(dd, i) in d.iter().take(10) {
            let tr = nghi.gan_nhat(moi.dinh[i], f32::INFINITY, |_| true).unwrap();
            let vc = cu.tam[tr.tam as usize][(0..3).max_by(|&a, &b| tr.bary[a].total_cmp(&tr.bary[b])).unwrap()] as usize;
            println!(
                "    đỉnh {i} nghỉ {:?} lệch {dd:.3} mm | xương trội mới {} cũ {} | lệch nghỉ {:.4} mm",
                moi.dinh[i], troi(&nv, dm, i), troi(&cu, dc, vc), tr.d2.sqrt() * 1000.0
            );
        }
    }
    in_dinh_xa(&cu, &moi, &nv);
    let (bam, _) = xuong_chuyen_xuong::diem_bam(&cu, &moi).unwrap();
    // Chân: đỉnh vùng chân một bên nghe xương chân bên kia. Gốc cũng có (trọng số nhỏ ở mông / bẹn), nên ở đây chỉ
    // đòi chép KHÔNG SINH THÊM: trọng số chéo của đỉnh mới ≤ trọng số chéo lớn nhất của 3 đỉnh cũ của tam giác bám.
    // Tiêu chí tuyệt đối "= 0" nằm ở bài riêng `c_chan_trai_phai_tuyet_doi` (bài đó trượt vì chính nhân vật gốc).
    for (ben, kia) in [(".L", ".R"), (".R", ".L")] {
        let (vm, ds_m) = kiem_chan(&nv, dm, ben, kia);
        let (vc, ds_c) = kiem_chan(&cu, dc, ben, kia);
        println!("chân{ben}: mới {vm} đỉnh vùng, {} nghe chân{kia}; gốc {vc} đỉnh vùng, {} nghe chân{kia}", ds_m.len(), ds_c.len());
        let xk = xuong_chan(&cu, kia);
        for (i, w) in ds_m {
            let w_cu = cu.tam[bam[i].tam as usize].iter().map(|&v| trong_so_len(dc, v as usize, &xk)).fold(0.0, f32::max);
            println!("    đỉnh {i} {:?}: chéo mới {w:.5}, gốc tại điểm bám {w_cu:.5}", moi.dinh[i]);
            assert!(w <= w_cu + 1e-6, "đỉnh {i}: chép sinh thêm trọng số chân bên kia");
        }
    }
    assert!(dat, "không đạt ngưỡng p99 ≤ 1 mm, max ≤ 5 mm (xem số in ở trên)");
    assert!(bc.ms <= 1000.0, "chậm: {} ms", bc.ms);
}

/// Bốn xương chân bên `ben` (".L" / ".R").
fn xuong_chan(nv: &NhanVat, ben: &str) -> Vec<u32> {
    ["thigh", "shin", "foot", "toe"].iter().map(|t| nv.khung.vi_tri(&format!("{t}{ben}")).unwrap() as u32).collect()
}

/// Tổng trọng số của đỉnh `i` lên các xương `ds`.
fn trong_so_len(da: &Da, i: usize, ds: &[u32]) -> f32 {
    let (xs, ws) = da.hang(i);
    xs.iter().zip(ws).filter(|(x, _)| ds.contains(x)).map(|(_, w)| w).sum()
}

/// Vùng chân bên `ben` = đỉnh thấp hơn đầu xương thigh`ben` và cùng dấu toạ độ x với nó (cách giữa > 1 cm).
/// Trả (số đỉnh vùng, các (đỉnh, trọng số) trong vùng có tổng trọng số lên xương chân bên `kia` > 0).
fn kiem_chan(nv: &NhanVat, da: &Da, ben: &str, kia: &str) -> (usize, Vec<(usize, f32)>) {
    let hong = nv.khung.xuong[nv.khung.vi_tri(&format!("thigh{ben}")).unwrap()].nghi.w_axis.truncate();
    let xk = xuong_chan(nv, kia);
    let vung: Vec<usize> =
        (0..nv.dinh.len()).filter(|&i| nv.dinh[i].y < hong.y && nv.dinh[i].x * hong.x.signum() > 0.01).collect();
    let cheo = vung.iter().map(|&i| (i, trong_so_len(da, i, &xk))).filter(|e| e.1 > 0.0).collect();
    (vung.len(), cheo)
}

/// In tối đa 10 đỉnh "xa" (không có tam giác cũ cùng phía trong BAN_KINH_TIM): vị trí, xương trội.
fn in_dinh_xa(cu: &NhanVat, moi: &NhanVat, nv: &NhanVat) {
    let luoi = LuoiO::moi(&cu.dinh, &cu.tam);
    let pm: Vec<Vec3> =
        cu.tam.iter().map(|t| (cu.dinh[t[1] as usize] - cu.dinh[t[0] as usize]).cross(cu.dinh[t[2] as usize] - cu.dinh[t[0] as usize])).collect();
    let mut n = vec![Vec3::ZERO; moi.dinh.len()];
    for t in &moi.tam {
        let c = (moi.dinh[t[1] as usize] - moi.dinh[t[0] as usize]).cross(moi.dinh[t[2] as usize] - moi.dinh[t[0] as usize]);
        t.iter().for_each(|&i| n[i as usize] += c);
    }
    let xa: Vec<usize> = (0..moi.dinh.len())
        .filter(|&i| n[i] != Vec3::ZERO)
        .filter(|&i| luoi.gan_nhat(moi.dinh[i], xuong_chuyen_xuong::BAN_KINH_TIM, |t| pm[t as usize].dot(n[i]) > 0.0).is_none())
        .collect();
    println!("đỉnh xa: {} (in tối đa 10)", xa.len());
    for &i in xa.iter().take(10) {
        let t = luoi.gan_nhat(moi.dinh[i], f32::INFINITY, |_| true).unwrap();
        let cos = pm[t.tam as usize].normalize_or_zero().dot(n[i].normalize_or_zero());
        let ten = troi(nv, nv.da.as_ref().unwrap(), i);
        println!("    đỉnh {i} {:?} xương trội {ten} lệch {:.4} mm, cos(pháp mới, pháp mặt cũ gần nhất) {cos:.3}", moi.dinh[i], t.d2.sqrt() * 1000.0);
    }
}

#[test]
#[ignore = "cần cặp tệp thật; TRƯỢT vì chính nhân vật gốc có trọng số chéo chân (xem chuyen_xuong_xong.txt)"]
fn c_chan_trai_phai_tuyet_doi() {
    let (cu, moi) = (doc("moi_vao.glb"), doc("moi_ra.glb"));
    let (nv, _) = sinh_lai_xuong(&cu, &moi).unwrap();
    let dm = nv.da.as_ref().unwrap();
    let (trai, phai) = (kiem_chan(&nv, dm, ".L", ".R"), kiem_chan(&nv, dm, ".R", ".L"));
    println!("chân trái {} đỉnh, {} nghe chân phải; chân phải {} đỉnh, {} nghe chân trái", trai.0, trai.1.len(), phai.0, phai.1.len());
    assert_eq!((trai.1.len(), phai.1.len()), (0, 0), "đỉnh vùng chân nghe xương chân bên kia");
}
