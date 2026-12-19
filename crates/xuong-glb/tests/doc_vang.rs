//! Đọc mọi GLB do Python ghi (`xuong/vang/xuat/<ca>.glb`) và so với đáp án `<ca>.npz`: thống kê, Σw = 1,
//! và lưới tự gắn da (FK + LBS tham chiếu riêng ở `chung_doc`) ở tư thế nghỉ + MỌI khung ≤ 2e-5 m.
//! Thiếu thư mục/file → in "bỏ qua". Đo thời gian đọc người thật: `--release -- --ignored`.
mod chung_doc;
use chung_doc::{gan_da, gia_tri_hinh, kiem_chung, lech_max, the_gioi};
use std::path::PathBuf;
use xuong_glb::kieu::{doc, doc_tep, KetQuaDoc};
use xuong_vang::kieu::Vang;

const NGUONG_M: f32 = 2e-5;

fn thu_muc() -> PathBuf {
    xuong_vang::nap::thu_muc_goc().join("xuat")
}

fn ds_ca() -> Vec<String> {
    let Ok(rd) = std::fs::read_dir(thu_muc()) else { return Vec::new() };
    let mut v: Vec<String> = rd
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "glb") && p.with_extension("npz").is_file())
        .filter_map(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned()))
        .collect();
    v.sort();
    v
}

fn so1(v: &Vang, k: &str) -> usize {
    v.i64(k).unwrap_or_else(|e| panic!("{k}: {e}"))[0] as usize
}

/// So thống kê; trả lệch lớn nhất (m) qua nghỉ + mọi khung mọi hoạt ảnh.
fn so_mot_ca(ca: &str, kq: &KetQuaDoc, v: &Vang) -> f32 {
    let nv = &kq.nhan_vat;
    kiem_chung(nv, &kq.hoat_anh);
    let tk = |k: &str| so1(v, &format!("ra.thong_ke.{k}"));
    assert_eq!(nv.dinh.len(), tk("so_dinh"), "{ca}: số đỉnh");
    assert_eq!(nv.tam.len(), tk("so_tam"), "{ca}: số tam giác");
    assert_eq!(nv.khung.so_xuong(), tk("so_xuong"), "{ca}: số xương");
    assert_eq!(nv.hinh.len(), tk("so_hinh"), "{ca}: số nút gạt");
    assert_eq!(kq.hoat_anh.len(), tk("so_hoat_anh"), "{ca}: số hoạt ảnh");
    assert_eq!(kq.hoat_anh.iter().map(|a| a.so_khung).sum::<usize>(), tk("so_khung"), "{ca}: tổng số khung");
    let da = nv.da.as_ref().expect("có da");
    for i in 0..da.so_dinh() {
        let tong: f64 = da.hang(i).1.iter().map(|&w| w as f64).sum();
        assert!((tong - 1.0).abs() <= 1e-5, "{ca}: đỉnh {i} Σw = {tong}");
    }
    let nghi = gan_da(nv, &the_gioi(nv, None), &gia_tri_hinh(nv, None));
    let mut lech = lech_max(&nghi, &v.vec3("ra.luoi.nghi").unwrap());
    for (i, ha) in kq.hoat_anh.iter().enumerate() {
        assert_eq!(ha.so_khung, tk(&format!("ha{i}.so_khung")), "{ca}: số khung ha{i}");
        let khoa = if v.co(&format!("ra.luoi_cat.ha{i}")) { format!("ra.luoi_cat.ha{i}") } else { format!("ra.luoi.ha{i}") };
        let vang = v.vec3(&khoa).unwrap();
        let n = nv.dinh.len();
        assert_eq!(vang.len(), ha.so_khung * n, "{ca}: cỡ {khoa}");
        for f in 0..ha.so_khung {
            let p = gan_da(nv, &the_gioi(nv, Some((ha, f))), &gia_tri_hinh(nv, Some((ha, f))));
            let l = lech_max(&p, &vang[f * n..(f + 1) * n]);
            assert!(l <= NGUONG_M, "{ca}: {khoa} khung {f} lệch {l} m");
            lech = lech.max(l);
        }
    }
    lech
}

#[test]
fn doc_moi_ca_vang() {
    let ds = ds_ca();
    if ds.is_empty() {
        println!("bỏ qua: không có ca vàng trong {}", thu_muc().display());
        return;
    }
    for ca in &ds {
        let Some(v) = xuong_vang::nap::nap("xuat", ca).unwrap_or_else(|e| panic!("{ca}: {e}")) else {
            println!("bỏ qua: {ca}");
            continue;
        };
        let kq = doc_tep(&thu_muc().join(format!("{ca}.glb"))).unwrap_or_else(|e| panic!("{ca}: {e}"));
        let lech = so_mot_ca(ca, &kq, &v);
        println!("DO lech_{ca}={lech:.3e} (xương {}, đỉnh {}, cảnh báo {:?})", kq.nhan_vat.khung.so_xuong(), kq.nhan_vat.dinh.len(), kq.canh_bao);
    }
    println!("đã so {} ca", ds.len());
}

/// Đo một lần: `cargo test --release -p xuong-glb --test doc_vang -- --ignored --nocapture`.
#[test]
#[ignore = "đo tốc độ: chạy tay bằng --release -- --ignored --nocapture"]
fn do_thoi_gian_doc_nguoi() {
    let p = thu_muc().join("nguoi_phu.glb");
    let Ok(byte) = std::fs::read(&p) else {
        println!("bỏ qua: không có {}", p.display());
        return;
    };
    let _ = doc(&byte).expect("đọc lần đầu");
    let bat_dau = std::time::Instant::now();
    let kq = doc(&byte).expect("đọc");
    let ms = bat_dau.elapsed().as_secs_f64() * 1e3;
    println!("DO doc_ms={ms:.1} ({} đỉnh, {} xương)", kq.nhan_vat.dinh.len(), kq.nhan_vat.khung.so_xuong());
    assert!(ms <= 300.0, "đọc người thật {ms} ms > 300 ms");
}
