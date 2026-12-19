//! DA-5.2 vòng 2 (phần C/D): ô đạt cổng P (67 ô) khi thêm HÌNH SỬA (DA-4.2) lên A hoặc B.
//!  C = A (LBS + phụ #14) + hình sửa;  D = B (A + xương ngón KHUYEN_DUNG) + hình sửa (hình dựng TRÊN nhân vật đã bật ngón).
//! Cùng thước/ngưỡng như `xuong-do-da/tests/da_5_2_v2.rs` (A, B đo ở đó). Không nới ngưỡng.
//! Chạy: `cargo test -p xuong-hinh-sua --release --test da_5_2_cd -- --ignored --nocapture --test-threads=1`.
//! In: bảng ô trượt kèm chỉ số, `DO so_o_p_<C|D>=`, `DO ty_le_o_p_<C|D>=`, chỉ số toàn cục.

use xuong_do_da::cong::{chay_cong_k, CauHinhCong};
use xuong_do_da::kieu::*;
use xuong_hinh_sua::dich::{dung_dich, CauHinhDich};
use xuong_hinh_sua::sinh::sinh;
use xuong_hinh_sua::GanHinhSua;
use xuong_kieu::kieu::*;
use xuong_phu::ngon::{them_vao, CauHinhNgon};

/// Antonia từ golden `xuong/vang/da/lbs_antonia` (như `tests/antonia.rs`).
fn antonia() -> NhanVat {
    let g = xuong_vang::nap::nap("da", "lbs_antonia").expect("đọc golden").expect("thiếu xuong/vang/da/lbs_antonia");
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

/// Số đo / ngưỡng các chỉ số trượt của một ô (như `da_5_2_v2.rs`).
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

/// Chạy cổng P trên `nv` (đã có phụ; D: đã có ngón), gắn LBS + hình sửa dựng lại ở mỗi nhân vật đã cắt k.
fn chay_p(nv: &NhanVat) -> (KetQuaCong, usize, f64) {
    let phu = xuong_phu::chuoi::mac_dinh();
    let so_hinh = std::cell::Cell::new(0usize);
    let tao = |nvk: &NhanVat| -> Box<dyn GanDa> {
        let kq = dung_dich(nvk, &phu, &CauHinhDich::default()).expect("chọn đích");
        let (bo, bo_qua) = sinh(nvk, &kq.mau).expect("sinh hình");
        if !bo_qua.is_empty() {
            println!("  bo_qua {bo_qua:?}");
        }
        so_hinh.set(bo.so_hinh());
        Box::new(GanHinhSua::moi(xuong_da::kieu::tao(xuong_da::kieu::CachGan::Lbs), bo, nvk))
    };
    let t = std::time::Instant::now();
    let kq = chay_cong_k(nv, &tao, &phu, CapCong::P, &CauHinhCong::default());
    (kq, so_hinh.get(), t.elapsed().as_secs_f64())
}

fn in_to_hop(ten: &str, mo_ta: &str, nv: &NhanVat) -> usize {
    let (p, so_hinh, giay) = chay_p(nv);
    let dat = p.o.iter().filter(|o| o.truot.is_empty()).count();
    let tong = p.o.len();
    let pt = 100.0 * dat as f64 / tong.max(1) as f64;
    println!("[{ten}] {mo_ta}: P {dat}/{tong} ô = {pt:.2} % (cổng >= 90 %: {}); {so_hinh} hình, {giay:.0} s", if pt >= 90.0 { "ĐẠT" } else { "TRƯỢT" });
    for o in p.o.iter().filter(|o| !o.truot.is_empty()) {
        println!("  TRUOT[{ten}] {} {} | {}", o.tu_the, o.vung, ly_do(o));
    }
    let kc = p.chung.cat_k.as_ref().map(|k| k.w_cat_max);
    println!("  TOAN_CUC[{ten}] truot {:?}; lech T/P {:.3} mm; |V than-1| {:.5}; cat_k_w_max {kc:?}", p.chung.truot, p.lech_trai_phai_mm, p.the_tich_than);
    println!("DO so_o_p_{ten}={dat}");
    println!("DO ty_le_o_p_{ten}={pt:.2}");
    println!("DO lech_tp_mm_{ten}={:.3} DO v_than_{ten}={:.5} DO cat_k_w_max_{ten}={kc:?} DO chung_truot_{ten}={:?}", p.lech_trai_phai_mm, p.the_tich_than, p.chung.truot);
    dat
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture --test-threads=1"]
fn bang_c_d() {
    let a = xuong_phu::cau_hinh::them_mac_dinh(&antonia()).expect("xương phụ mặc định");
    let c = in_to_hop("C", "A + hình sửa", &a);
    let b = them_vao(&a, &CauHinhNgon::KHUYEN_DUNG).expect("bật xương ngón");
    println!("xương: A {} -> B {}", a.khung.so_xuong(), b.khung.so_xuong());
    let d = in_to_hop("D", "B (ngón) + hình sửa dựng trên nhân vật có ngón", &b);
    println!("DO tom_tat C={c}/67 D={d}/67");
}
