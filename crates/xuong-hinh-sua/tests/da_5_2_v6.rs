//! DA-5.2 vòng 6 (người kiểm đợt 13, miền DA): bảng cổng P 67 ô theo TỔ HỢP trên CỔNG MỚI (mặc định = #14 + #18 + #16 =
//! `them_mac_dinh`; tư thế `nam_tay` mới + `vai_150` mới; ngưỡng P và cách chấm giữ nguyên; nền Antonia, LBS, k = 6,
//! hình sửa dựng lại trên từng nhân vật đã cắt k, mặc định `CauHinhDich`). Phỏng theo `da_5_2_v5.rs`.
//! Tổ hợp: A = mặc định · E = A + ngón `GOC_GON` · C = A + hình sửa · F = E + hình sửa ·
//! G = F với xương phụ `DE_XUAT_19` (thay cho mặc định) — "đích" = 61/67.
//! Mỗi dòng `DO` MỘT DÒNG RIÊNG; với tổ hợp tốt nhất in DANH SÁCH ô còn trượt: chỉ số, giá trị, ngưỡng, khoảng thiếu.
//! Chạy: `cargo test -p xuong-hinh-sua --release --test da_5_2_v6 -- --ignored --nocapture --test-threads=1`.

use xuong_do_da::cong::{chay_cong_k, CauHinhCong};
use xuong_do_da::kieu::*;
use xuong_hinh_sua::dich::{dung_dich, CauHinhDich};
use xuong_hinh_sua::sinh::sinh;
use xuong_hinh_sua::GanHinhSua;
use xuong_kieu::kieu::*;
use xuong_phu::ngon::{them_vao, CauHinhNgon};

const DICH: usize = 61;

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

/// "chỉ số giá trị so ngưỡng (khoảng thiếu)" cho từng chỉ số trượt của ô.
fn khoang_thieu(o: &KetQuaTuThe) -> Vec<String> {
    let (c, n) = (&o.chi_so, &o.nguong);
    let so = |ten: &str, v: f64, ng: Option<f64>, cao: bool| ng.map(|g| format!("{ten} {v:.3} {} {g:.3} (thiếu {:.3})", if cao { ">" } else { "<" }, (v - g).abs()));
    let u = |x: Option<u32>| x.map(|x| x as f64);
    let f = |x: Option<f32>| x.map(|x| x as f64);
    o.truot
        .iter()
        .filter_map(|t| match t.as_str() {
            "v_min" => so(t, c.v_v0 as f64, f(n.v_min), false),
            "v_max" => so(t, c.v_v0 as f64, f(n.v_max), true),
            "r_min" => so(t, c.r_r0 as f64, f(n.r_min), false),
            "lat" => so(t, c.lat as f64, u(n.lat_max), true),
            "xuyen" => so(t, c.xuyen_them as f64, u(n.xuyen_max), true),
            "nep" => so(t, c.nep_moi as f64, u(n.nep_max), true),
            "gian2" => so(t, c.gian2 as f64, u(n.gian2_max), true),
            "bep05" => so(t, c.bep05 as f64, u(n.bep05_max), true),
            "canh_max" => so(t, c.canh_max as f64, f(n.canh_max_max), true),
            "canh_min" => so(t, c.canh_min as f64, f(n.canh_min_min), false),
            "loi" => so(t, c.loi_mm as f64, f(n.loi_max_mm), true),
            "lom" => so(t, c.lom_mm as f64, f(n.lom_min_mm), false),
            _ => Some(t.clone()),
        })
        .collect()
}

fn in_to_hop(ten: &str, mo_ta: &str, nv: &NhanVat, hinh: Option<&CauHinhDich>) -> usize {
    let (p, so_hinh, giay) = chay_p(nv, hinh);
    let dat = p.o.iter().filter(|o| o.truot.is_empty()).count();
    let nt = p.o.iter().filter(|o| o.tu_the == "nam_tay" && o.truot.is_empty()).count();
    println!("[{ten}] {mo_ta}: P {dat}/{} = {:.2} %; nắm tay {nt}/30; {} xương, {so_hinh} hình, {giay:.0} s; còn thiếu {} tới đích {DICH}", p.o.len(), 100.0 * dat as f64 / p.o.len() as f64, nv.khung.so_xuong(), DICH as i64 - dat as i64);
    println!("DO so_o_p_{ten}={dat}");
    println!("DO nam_tay_dat_{ten}={nt}");
    println!("DO lech_tp_mm_{ten}={:.3}", p.lech_trai_phai_mm);
    println!("DO v_than_{ten}={:.5}", p.the_tich_than);
    println!("DO chung_truot_{ten}={:?}", p.chung.truot);
    for o in p.o.iter().filter(|o| !o.truot.is_empty()) {
        println!("DO truot_{ten} {}/{} {:?}", o.tu_the, vrm(nv, &o.vung), khoang_thieu(o));
    }
    dat
}

fn vrm(nv: &NhanVat, ten: &str) -> String {
    nv.khung.vi_tri(ten).and_then(|i| nv.khung.vrm_cua(i)).map(|t| t.ten().to_string()).unwrap_or_else(|| ten.to_string())
}

#[test]
#[ignore = "nặng (~10 phút): --release -- --ignored --nocapture --test-threads=1"]
fn bang_to_hop() {
    let goc = antonia();
    let a = xuong_phu::cau_hinh::them_mac_dinh(&goc).expect("mặc định mới (#14 + #18 + #16)");
    let a19 = xuong_phu::cau_hinh_19::them_theo_19(&goc, &xuong_phu::cau_hinh_19::DE_XUAT_19).expect("DE_XUAT_19");
    let gg = |n: &NhanVat| them_vao(n, &CauHinhNgon::GOC_GON).expect("ghép ngón GOC_GON");
    let hs = CauHinhDich::default();
    let mut kq: Vec<(&str, usize)> = Vec::new();
    for (t, m, nv, h) in [
        ("A", "mặc định mới, LBS", a.clone(), None),
        ("E", "A + ngón GOC_GON", gg(&a), None),
        ("C", "A + hình sửa", a.clone(), Some(&hs)),
        ("F", "E + hình sửa", gg(&a), Some(&hs)),
        ("G", "F + DE_XUAT_19 (thay mặc định)", gg(&a19), Some(&hs)),
    ] {
        kq.push((t, in_to_hop(t, m, &nv, h)));
    }
    println!("DO tom_tat {}", kq.iter().map(|(t, d)| format!("{t}={d}/67")).collect::<Vec<_>>().join(" "));
}
