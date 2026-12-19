//! DA-4.2 trên Antonia (nguồn mặc định) + xương phụ mặc định #14, cổng P, k = 6 (như `xuong-do-da/tests/chot_da.rs`):
//! đo ô P khi TẮT / BẬT hình sửa (cùng thước cổng), áp lại tại mẫu lệch đích, số hình mỗi khớp.
//! Chạy: `cargo test -p xuong-hinh-sua --release --test antonia -- --ignored --nocapture --test-threads=1`.

use std::cell::RefCell;
use std::collections::BTreeMap;
use xuong_do_da::cong::{cat::cat_nhan_vat, chay_cong_k, gan_tu_the, CauHinhCong};
use xuong_do_da::kieu::{CapCong, KetQuaCong};
use xuong_do_da::tu_the_chuan::bo_17;
use xuong_hinh_sua::dich::{dung_dich, CauHinhDich, KetQuaDich};
use xuong_hinh_sua::kieu::*;
use xuong_hinh_sua::sinh::sinh;
use xuong_hinh_sua::GanHinhSua;
use xuong_kieu::kieu::*;

/// Antonia từ golden `xuong/vang/da/lbs_antonia` (như `xuong-do-da/tests/chung_cong`).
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
        tam: u("vao.tam").as_chunks::<3>().0.to_vec(),
        khung: BoKhung::moi(xuong, vrm).expect("khung"),
        da: Some(da),
        ..Default::default()
    }
}

fn lbs(nv: &NhanVat) -> Box<dyn GanDa> {
    let mut g = xuong_da::kieu::tao(xuong_da::kieu::CachGan::Lbs);
    g.chuan_bi(nv);
    g
}

/// Ô đạt theo tư thế: tên → (đạt, tổng).
fn theo_tu_the(kq: &KetQuaCong) -> BTreeMap<String, (usize, usize)> {
    let mut m = BTreeMap::new();
    for o in &kq.o {
        let e = m.entry(o.tu_the.clone()).or_insert((0, 0));
        e.0 += o.truot.is_empty() as usize;
        e.1 += 1;
    }
    m
}

/// (kết quả chọn đích, bộ hình, mẫu bỏ qua, giây dựng).
type Luu = (KetQuaDich, BoHinhSua, Vec<String>, f64);

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture --test-threads=1"]
fn cong_p_tat_bat_hinh_sua() {
    let nvp = xuong_phu::cau_hinh::them_mac_dinh(&antonia()).expect("xương phụ mặc định");
    let phu = xuong_phu::chuoi::mac_dinh();
    let ch = CauHinhCong::default();
    let t0 = std::time::Instant::now();
    let tat = chay_cong_k(&nvp, &lbs, &phu, CapCong::P, &ch);
    let s_tat = t0.elapsed().as_secs_f64();
    let luu: RefCell<Option<Luu>> = RefCell::new(None);
    let tao = |nvk: &NhanVat| -> Box<dyn GanDa> {
        let t = std::time::Instant::now();
        let kq = dung_dich(nvk, &phu, &CauHinhDich::default()).expect("chọn đích");
        let (bo, bo_qua) = sinh(nvk, &kq.mau).expect("sinh hình");
        let g = GanHinhSua::moi(xuong_da::kieu::tao(xuong_da::kieu::CachGan::Lbs), bo.clone(), nvk);
        *luu.borrow_mut() = Some((kq, bo, bo_qua, t.elapsed().as_secs_f64()));
        Box::new(g)
    };
    let t1 = std::time::Instant::now();
    let bat = chay_cong_k(&nvp, &tao, &phu, CapCong::P, &ch);
    let s_bat = t1.elapsed().as_secs_f64();
    let (kqd, bo, bo_qua, s_sinh) = luu.into_inner().expect("đã sinh");
    let dem = |k: &KetQuaCong| k.o.iter().filter(|o| o.truot.is_empty()).count();
    let (a, b) = (theo_tu_the(&tat), theo_tu_the(&bat));
    println!("| tư thế | tắt | bật |\n|---|---|---|");
    for (t, x) in &a {
        println!("| {t} | {}/{} | {}/{} |", x.0, x.1, b[t].0, b[t].1);
        println!("DO p_tat_{t}={} DO p_bat_{t}={}", x.0, b[t].0);
    }
    for c in &kqd.chon {
        println!("chọn {} {} ← {} (trượt trước {:?})", c.tu_the, c.vung, c.cach, c.truot_truoc);
    }
    for o in bat.o.iter().filter(|o| !o.truot.is_empty()) {
        println!("còn trượt {} {} {:?}", o.tu_the, o.vung, o.truot);
    }
    // Áp lại tại mẫu: LBS + phụ + hình (đúng nhân vật đã cắt k) so đích.
    let nvk = cat_nhan_vat(&nvp, ch.k);
    let g = GanHinhSua::moi(xuong_da::kieu::tao(xuong_da::kieu::CachGan::Lbs), bo.clone(), &nvk);
    let mut lech = 0.0f32;
    for (t, d) in bo_17(&nvk).unwrap().iter().zip(&kqd.dich) {
        let x = gan_tu_the(&nvk, &g, &phu, t).unwrap().0;
        lech = lech.max(x.iter().zip(d).map(|(p, q)| p.distance(*q)).fold(0.0, f32::max));
    }
    println!("DO p_tat={} DO p_bat={} DO p_tren_dich={}/{} (trước {})", dem(&tat), dem(&bat), kqd.dat_sau, kqd.so_o, kqd.dat_truoc);
    println!("DO chung_truot_tat={:?} DO chung_truot_bat={:?}", tat.chung.truot, bat.chung.truot);
    println!("DO lech_tp_tat_mm={} DO lech_tp_bat_mm={} DO v_than_tat={} DO v_than_bat={}", tat.lech_trai_phai_mm, bat.lech_trai_phai_mm, tat.the_tich_than, bat.the_tich_than);
    println!("DO so_hinh={} DO so_khop={} DO hinh_moi_khop_max={} DO bo_qua={bo_qua:?}", bo.so_hinh(), bo.nhom.len(), bo.hinh_moi_khop_max());
    println!("DO ap_lai_mau_mm={} DO giay_tat={s_tat:.1} DO giay_bat={s_bat:.1} DO giay_sinh={s_sinh:.1}", lech * 1000.0);
    assert_eq!((tat.o.len(), bat.o.len()), (67, 67));
    assert!(bo.hinh_moi_khop_max() <= TOI_DA_HINH_MOI_KHOP);
    assert!(lech <= 1e-4, "áp lại tại mẫu lệch {} mm > 0,1", lech * 1000.0);
    println!("DO so_o_p_bat={} DO lech_trai_phai_mm_bat={}", dem(&bat), bat.lech_trai_phai_mm);
    assert!(dem(&bat) >= dem(&tat), "bật hình sửa không được làm giảm ô P");
    assert!(
        bat.lech_trai_phai_mm <= tat.lech_trai_phai_mm * 1.05,
        "bật làm lệch trái/phải tệ hơn tắt quá 5 %: {} > {} mm",
        bat.lech_trai_phai_mm,
        tat.lech_trai_phai_mm
    );
    // Tiêu chí "tư thế mẫu đạt cổng P" (67/67) — IN RA, không nới: hiện CHƯA ĐẠT (xem SO_SANH_HINH_SUA.md).
    println!("DO tieu_chi_p_67_dat={}", dem(&bat) == 67 && bat.dat);
    // Ngoài mẫu (nhẹ, đã đo sẵn lúc dựng): mọi trung điểm giữa tư thế mẫu liền kề không còn ô tệ hơn tắt > 5 %.
    println!("DO giua_kiem={} DO giua_them={} DO giua_xau={:?}", kqd.giua_kiem, kqd.giua_them.len(), kqd.giua_xau);
    assert!(kqd.giua_xau.is_empty(), "trung điểm còn ô tệ hơn tắt: {:?}", kqd.giua_xau);
}
