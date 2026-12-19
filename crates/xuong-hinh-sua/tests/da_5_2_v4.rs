//! DA-5.2 vòng 4 (người kiểm đợt 11): cổng P 67 ô + chỉ số toàn cục cho 4 tổ hợp (nền Antonia, LBS, k = 6, hình sửa dựng
//! lại trên từng nhân vật): F = phụ #14 + ngón `GOC_GON`; G = phụ `DE_XUAT_15` + `GOC_GON`; H = #14 + `GOC_KE`;
//! I = `DE_XUAT_15` + `GOC_KE` (mọi tổ hợp + hình sửa). Tổ hợp không chạy được ghi lý do (bắt panic). Ngưỡng giữ nguyên.
//! Chạy: `cargo test -p xuong-hinh-sua --release --test da_5_2_v4 -- --ignored --nocapture --test-threads=1`.
//! In: mỗi `DO` MỘT DÒNG RIÊNG, danh sách ô trượt của tổ hợp tốt nhất.

use xuong_do_da::cong::{chay_cong_k, CauHinhCong};
use xuong_do_da::kieu::*;
use xuong_hinh_sua::dich::{dung_dich, CauHinhDich};
use xuong_hinh_sua::sinh::sinh;
use xuong_hinh_sua::GanHinhSua;
use xuong_kieu::kieu::*;
use xuong_phu::ngon::{them_vao, CauHinhNgon};

/// Antonia từ golden `xuong/vang/da/lbs_antonia` (như `tests/antonia.rs`).
fn antonia() -> NhanVat {
    let g = xuong_vang::nap::nap("da", "lbs_antonia").expect("đọc golden").expect("thiếu golden lbs_antonia");
    let u = |k: &str| g.i64(k).unwrap().into_iter().map(|x| x as u32).collect::<Vec<u32>>();
    let (t, cha, nghi, dai) = (g.chuoi("vao.khung.ten").unwrap(), g.i64("vao.khung.cha").unwrap(), g.mat4("vao.khung.nghi").unwrap(), g.f64("vao.khung.dai").unwrap());
    let xuong = (0..t.len())
        .map(|i| Xuong { ten: t[i].clone(), cha: (cha[i] >= 0).then(|| cha[i] as usize), nghi: nghi[i], dai: dai[i] as f32, lop: LopXuong::Chinh })
        .collect();
    let (vt, vx) = (g.chuoi("vao.khung.vrm_ten").unwrap(), g.i64("vao.khung.vrm_xuong").unwrap());
    let vrm = vt.iter().zip(&vx).map(|(t, &i)| (TenVrm::tu_ten(t).expect("tên VRM"), i as usize)).collect();
    let da = Da { con_tro: u("vao.da.con_tro"), xuong: u("vao.da.xuong"), trong_so: g.f32("vao.da.trong_so").unwrap() };
    NhanVat {
        ten: "antonia".into(),
        dinh: g.vec3("vao.dinh").unwrap(),
        tam: u("vao.tam").chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect(),
        khung: BoKhung::moi(xuong, vrm).expect("khung"),
        da: Some(da),
        ..Default::default()
    }
}

/// Số đo / ngưỡng các chỉ số trượt của một ô (như `da_5_2_cd.rs`).
fn ly_do(o: &KetQuaTuThe) -> String {
    let (c, n) = (&o.chi_so, &o.nguong);
    o.truot.iter().map(|t| match t.as_str() {
        "v_min" => format!("V {:.3} (>= {:?})", c.v_v0, n.v_min),
        "v_max" => format!("V {:.3} (<= {:?})", c.v_v0, n.v_max),
        "lat" => format!("lat {} (<= {:?})", c.lat, n.lat_max),
        "xuyen" => format!("xuyen {} (<= {:?})", c.xuyen_them, n.xuyen_max),
        "bep05" => format!("bep {} (<= {:?})", c.bep05, n.bep05_max),
        "canh_max" => format!("canhmax {:.2} (<= {:?})", c.canh_max, n.canh_max_max),
        "canh_min" => format!("canhmin {:.2} (>= {:?})", c.canh_min, n.canh_min_min),
        "loi" => format!("loi {:.2} mm (<= {:?})", c.loi_mm, n.loi_max_mm),
        x => x.to_string(),
    }).collect::<Vec<_>>().join("; ")
}

/// Cổng P trên `nv` (đã có phụ [+ ngón]); `hinh` = có gắn hình sửa dựng lại ở mỗi nhân vật đã cắt k.
fn chay_p(nv: &NhanVat, hinh: bool) -> (KetQuaCong, usize, f64) {
    let phu = xuong_phu::chuoi::mac_dinh();
    let so_hinh = std::cell::Cell::new(0usize);
    let tao = |nvk: &NhanVat| -> Box<dyn GanDa> {
        let lbs = xuong_da::kieu::tao(xuong_da::kieu::CachGan::Lbs);
        if !hinh {
            let mut lbs = lbs;
            lbs.chuan_bi(nvk);
            return lbs;
        }
        let kq = dung_dich(nvk, &phu, &CauHinhDich::default()).expect("chọn đích");
        let (bo, bo_qua) = sinh(nvk, &kq.mau).expect("sinh hình");
        if !bo_qua.is_empty() {
            println!("  bo_qua {bo_qua:?}");
        }
        so_hinh.set(bo.so_hinh());
        Box::new(GanHinhSua::moi(lbs, bo, nvk))
    };
    let t = std::time::Instant::now();
    let kq = chay_cong_k(nv, &tao, &phu, CapCong::P, &CauHinhCong::default());
    (kq, so_hinh.get(), t.elapsed().as_secs_f64())
}

/// Chạy + in một tổ hợp (hình sửa luôn bật); trả (số ô đạt, kết quả cổng).
fn do_to_hop(ten: &str, mo_ta: &str, nv: &NhanVat) -> (usize, KetQuaCong) {
    let (p, so_hinh, giay) = chay_p(nv, true);
    let dat = p.o.iter().filter(|o| o.truot.is_empty()).count();
    let tong = p.o.len();
    let pt = 100.0 * dat as f64 / tong.max(1) as f64;
    println!("[{ten}] {mo_ta}: P {dat}/{tong} ô = {pt:.2} % (cổng >= 90 %: {}); {} xương, {so_hinh} hình, {giay:.0} s", if pt >= 90.0 { "ĐẠT" } else { "TRƯỢT" }, nv.khung.so_xuong());
    println!("DO so_o_p_{ten}={dat}");
    println!("DO ty_le_o_p_{ten}={pt:.2}");
    println!("DO lech_tp_mm_{ten}={:.3}", p.lech_trai_phai_mm);
    println!("DO v_than_{ten}={:.5}", p.the_tich_than);
    println!("DO cat_k_w_max_{ten}={:?}", p.chung.cat_k.as_ref().map(|k| k.w_cat_max));
    println!("DO chung_truot_{ten}={:?}", p.chung.truot);
    let (mut lat, mut xuyen, mut loi) = (0u32, 0u32, 0f32);
    for o in &p.o {
        lat += o.chi_so.lat;
        xuyen += o.chi_so.xuyen_them;
        loi = loi.max(o.chi_so.loi_mm);
    }
    println!("DO tong_lat_{ten}={lat}");
    println!("DO tong_xuyen_{ten}={xuyen}");
    println!("DO loi_max_mm_{ten}={loi:.2}");
    (dat, p)
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture --test-threads=1"]
fn bang_f_i() {
    use xuong_phu::cau_hinh_15::{them_theo_15, DE_XUAT_15};
    let a14 = xuong_phu::cau_hinh::them_mac_dinh(&antonia()).expect("xương phụ #14");
    let a15 = them_theo_15(&antonia(), &DE_XUAT_15).expect("xương phụ DE_XUAT_15");
    let ca = [
        ("F", "phụ #14 + GOC_GON + hình sửa", &a14, CauHinhNgon::GOC_GON),
        ("G", "phụ DE_XUAT_15 + GOC_GON + hình sửa", &a15, CauHinhNgon::GOC_GON),
        ("H", "phụ #14 + GOC_KE + hình sửa", &a14, CauHinhNgon::GOC_KE),
        ("I", "phụ DE_XUAT_15 + GOC_KE + hình sửa", &a15, CauHinhNgon::GOC_KE),
    ];
    let mut kq: Vec<(&str, usize, KetQuaCong)> = Vec::new();
    for (t, m, nen, ngon) in ca {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let nv = them_vao(nen, &ngon).expect("ghép ngón");
            do_to_hop(t, m, &nv)
        }));
        match r {
            Ok((d, p)) => kq.push((t, d, p)),
            Err(e) => println!("KHONG_GHEP [{t}] {m}: {:?}", e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string()))),
        }
    }
    let tom_tat: Vec<String> = kq.iter().map(|(t, d, _)| format!("{t}={d}/67")).collect();
    println!("DO tom_tat {}", tom_tat.join(" "));
    let (ten, dat, p) = kq.iter().max_by_key(|(_, d, _)| *d).expect("có kết quả");
    println!("TOT_NHAT {ten}: {dat}/67; ô trượt:");
    for o in p.o.iter().filter(|o| !o.truot.is_empty()) {
        println!("  TRUOT[{ten}] {} {} | {}", o.tu_the, o.vung, ly_do(o));
    }
}
