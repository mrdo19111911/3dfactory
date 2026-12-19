//! DA-5.2 vòng 5 (người kiểm đợt 12): bảng cổng P 67 ô theo TỔ HỢP, tư thế cổng HIỆN TẠI (ngưỡng/cách chấm giữ nguyên;
//! nền Antonia, LBS, k = 6, `CauHinhCong::default()`, hình sửa dựng lại trên từng nhân vật đã cắt k, mặc định `CauHinhDich`):
//! A mặc định (#14) · A+16 (`DE_XUAT_16`) · E = A + ngón `GOC_GON` · E+16 · C = A + hình sửa · C+16 · F = E + hình sửa ·
//! F+16 · I = `DE_XUAT_15` + `GOC_KE` + hình sửa (tổ hợp tốt nhất cũ của vòng 4) · I+16 (K khớp cầu đoạn chi trên I) ·
//! F+vc (F + cờ `va_cham`). Mỗi dòng `DO` MỘT DÒNG RIÊNG. Cột nắm tay vòng 2 (chỉ thông tin) nằm ở `nam_tay_vat_ly`/`kiem_nam_tay`.
//! Chạy: `cargo test -p xuong-hinh-sua --release --test da_5_2_v5 -- --ignored --nocapture --test-threads=1`.

use xuong_do_da::cong::{chay_cong_k, CauHinhCong};
use xuong_do_da::kieu::*;
use xuong_hinh_sua::dich::{dung_dich, CauHinhDich};
use xuong_hinh_sua::sinh::sinh;
use xuong_hinh_sua::va_cham::CauHinhVaCham;
use xuong_hinh_sua::GanHinhSua;
use xuong_kieu::kieu::*;
use xuong_phu::ngon::{them_vao, CauHinhNgon};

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

/// Cổng P trên `nv`; `hinh` = Some(cấu hình đích) → gắn hình sửa dựng lại ở nhân vật đã cắt k, None = LBS thuần.
fn chay_p(nv: &NhanVat, hinh: Option<&CauHinhDich>) -> (KetQuaCong, usize, f64) {
    let phu = xuong_phu::chuoi::mac_dinh();
    let so_hinh = std::cell::Cell::new(0usize);
    let tao = |nvk: &NhanVat| -> Box<dyn GanDa> {
        let mut lbs = xuong_da::kieu::tao(xuong_da::kieu::CachGan::Lbs);
        let Some(ch) = hinh else {
            lbs.chuan_bi(nvk);
            return lbs;
        };
        let kq = dung_dich(nvk, &phu, ch).expect("chọn đích");
        let (bo, _) = sinh(nvk, &kq.mau).expect("sinh hình");
        so_hinh.set(bo.so_hinh());
        Box::new(GanHinhSua::moi(lbs, bo, nvk))
    };
    let t = std::time::Instant::now();
    let kq = chay_cong_k(nv, &tao, &phu, CapCong::P, &CauHinhCong::default());
    (kq, so_hinh.get(), t.elapsed().as_secs_f64())
}

fn in_to_hop(ten: &str, mo_ta: &str, nv: &NhanVat, hinh: Option<&CauHinhDich>) -> usize {
    let (p, so_hinh, giay) = chay_p(nv, hinh);
    let dat = p.o.iter().filter(|o| o.truot.is_empty()).count();
    let nt = p.o.iter().filter(|o| o.tu_the == "nam_tay" && o.truot.is_empty()).count();
    let (mut lat, mut xuyen) = (0u32, 0u32);
    p.o.iter().for_each(|o| (lat, xuyen) = (lat + o.chi_so.lat, xuyen + o.chi_so.xuyen_them));
    println!("[{ten}] {mo_ta}: P {dat}/{} = {:.2} %; {} xương, {so_hinh} hình, {giay:.0} s", p.o.len(), 100.0 * dat as f64 / p.o.len() as f64, nv.khung.so_xuong());
    println!("DO so_o_p_{ten}={dat}");
    println!("DO nam_tay_dat_{ten}={nt}");
    println!("DO lech_tp_mm_{ten}={:.3}", p.lech_trai_phai_mm);
    println!("DO v_than_{ten}={:.5}", p.the_tich_than);
    println!("DO chung_truot_{ten}={:?}", p.chung.truot);
    println!("DO tong_lat_{ten}={lat}");
    println!("DO tong_xuyen_{ten}={xuyen}");
    let vai: Vec<String> = p.o.iter().filter(|o| o.tu_the.starts_with("vai_") && !o.truot.is_empty()).map(|o| format!("{}/{}", o.tu_the, o.vung)).collect();
    println!("DO vai_truot_{ten}={vai:?}");
    dat
}

#[test]
#[ignore = "nặng (~15–25 phút): --release -- --ignored --nocapture --test-threads=1"]
fn bang_to_hop() {
    use xuong_phu::cau_hinh_15::{them_theo_15, DE_XUAT_15};
    use xuong_phu::cau_hinh_16::{do_lai_cau_doan, them_theo_16, CauHinhPhu16, DE_XUAT_16};
    let goc = antonia();
    let a = xuong_phu::cau_hinh::them_mac_dinh(&goc).expect("#14");
    let a16 = them_theo_16(&goc, &DE_XUAT_16).expect("DE_XUAT_16");
    assert_eq!(CauHinhPhu16::default().la_tat(), true);
    let i15 = them_theo_15(&goc, &DE_XUAT_15).expect("DE_XUAT_15");
    let i16 = do_lai_cau_doan(&i15, DE_XUAT_15.k_tran_cau).expect("K đoạn chi trên I");
    let gg = |n: &NhanVat, c: CauHinhNgon| them_vao(n, &c).expect("ghép ngón");
    let hs = CauHinhDich::default();
    let vc = CauHinhDich { va_cham: Some(CauHinhVaCham::default()), ..CauHinhDich::default() };
    let mut kq: Vec<(&str, usize)> = Vec::new();
    for (t, m, nv, h) in [
        ("A", "mặc định #14, LBS", a.clone(), None),
        ("A16", "A + DE_XUAT_16", a16.clone(), None),
        ("E", "A + ngón GOC_GON", gg(&a, CauHinhNgon::GOC_GON), None),
        ("E16", "E + DE_XUAT_16", gg(&a16, CauHinhNgon::GOC_GON), None),
        ("C", "A + hình sửa", a.clone(), Some(&hs)),
        ("C16", "C + DE_XUAT_16", a16.clone(), Some(&hs)),
        ("F", "E + hình sửa", gg(&a, CauHinhNgon::GOC_GON), Some(&hs)),
        ("F16", "F + DE_XUAT_16", gg(&a16, CauHinhNgon::GOC_GON), Some(&hs)),
        ("I", "DE_XUAT_15 + GOC_KE + hình sửa", gg(&i15, CauHinhNgon::GOC_KE), Some(&hs)),
        ("I16", "I + K đoạn chi khớp cầu (DE_XUAT_16 trên nền 15)", gg(&i16, CauHinhNgon::GOC_KE), Some(&hs)),
        ("Fvc", "F + cờ va_cham", gg(&a, CauHinhNgon::GOC_GON), Some(&vc)),
    ] {
        kq.push((t, in_to_hop(t, m, &nv, h)));
    }
    println!("DO tom_tat {}", kq.iter().map(|(t, d)| format!("{t}={d}/67")).collect::<Vec<_>>().join(" "));
}
