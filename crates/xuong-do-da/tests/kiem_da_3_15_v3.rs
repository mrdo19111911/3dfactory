//! KIỂM ĐỘC LẬP DA-3.15 vòng 3 (cổng N/P ở k = 6, thước xuyên v3). Chạy từng phần (release, tuần tự):
//! `cargo test -p xuong-do-da --release --test kiem_da_3_15_v3 -- --ignored --nocapture --test-threads=1 <tên>`.
//! `g_ghi_cat` cần biến môi trường KIEM_RA (thư mục ghi da cắt cho bản Python so).

mod chung_cong;

use chung_cong::{antonia, lbs, nap_nen, phong, vrm_cua_ten};
use xuong_do_da::cong::{chay_cong_k, gan_tu_the, CauHinhCong};
use xuong_do_da::kieu::*;
use xuong_do_da::{gia, tu_the_chuan, xuyen};
use xuong_kieu::kieu::*;

type Phu = Vec<Box<dyn xuong_phu::kieu::XuongPhu>>;

fn them_phu(nv: &NhanVat) -> (NhanVat, Phu) {
    let phu = xuong_phu::chuoi::mac_dinh();
    (xuong_phu::chuoi::them_chuoi(nv, &phu).expect("thêm xương phụ"), phu)
}

fn chay(nv: &NhanVat, phu: &Phu, cap: CapCong) -> KetQuaCong {
    chay_cong_k(nv, &lbs, phu, cap, &CauHinhCong::v1())
}

fn tom_tat(ten: &str, kq: &KetQuaCong) -> usize {
    let t: Vec<String> = kq.o.iter().filter(|o| !o.truot.is_empty()).map(|o| format!("{}/{}", o.tu_the, o.vung)).collect();
    println!("{ten}: dat={} trượt {}/{} ô; toàn cục {:?}", kq.dat, t.len(), kq.o.len(), kq.chung.truot);
    t.len()
}

/// (C) cổng N ở k=6: từng ô so golden (đếm TRÙNG tuyệt đối, kể cả xuyên), bật phụ vs tắt phụ.
#[test]
#[ignore = "nặng: cổng N k=6 so golden, chạy tay --release -- --ignored"]
fn c_cong_n() {
    let nv = antonia();
    let (nvp, phu) = them_phu(&nv);
    let kq = chay(&nvp, &phu, CapCong::N);
    let (vang, lech_tp, vthan) = nap_nen("nen_antonia_phu_k6_v4");
    let (mut khac_dem, mut khac_xuyen, mut mv, mut mc, mut ml) = (0, 0, 0f64, 0f64, 0f64);
    for o in &kq.o {
        let vr = vrm_cua_ten(&nvp.khung, &o.vung);
        let g = vang.iter().find(|g| g.tu_the == o.tu_the && g.vung == vr).expect("ô golden");
        let c = &o.chi_so;
        let d = [c.lat, c.nep_moi, c.gian2, c.bep05].map(|x| x as i64);
        khac_dem += (d != [g.dem[0], g.dem[2], g.dem[3], g.dem[4]]) as u32;
        khac_xuyen += (c.xuyen_them as i64 != g.dem[1]) as u32;
        let rel = |a: f32, b: f64| (a as f64 - b).abs() / b.abs().max(1.0);
        mv = mv.max(rel(c.v_v0, g.v)).max(rel(c.r_r0, g.r));
        mc = mc.max(rel(c.canh_max, g.canh_max));
        ml = ml.max((c.loi_mm as f64 - g.loi).abs()).max((c.lom_mm as f64 - g.lom).abs());
    }
    println!("C BẬT: {} ô; ô đếm khác (lật/nếp/giãn/bẹp) {khac_dem}; ô xuyên KHÁC golden (không ngoại lệ) {khac_xuyen}; sai tương đối V,r {mv:.2e} cạnh {mc:.2e}; lồi/lõm {ml:.2e} mm", kq.o.len());
    println!("C toàn cục Rust: lệch T/P {:.4} (golden {lech_tp:.4}) V thân {:.5} (golden {vthan:.5}) cat_k {:?}", kq.chung.lech_trai_phai_mm, kq.chung.the_tich_than, kq.chung.cat_k);
    tom_tat("C N bật phụ", &kq);
    assert!(kq.dat && khac_xuyen == 0 && khac_dem == 0);
    tom_tat("C N TẮT phụ", &chay(&nv, &Vec::new(), CapCong::N));
}

/// (G) cổng P bật phụ k=6: số toàn cục, ngưỡng có bị nới không.
#[test]
#[ignore = "nặng: cổng P k=6 bật phụ, chạy tay --release -- --ignored"]
fn g_cong_p() {
    let nv = antonia();
    let (nvp, phu) = them_phu(&nv);
    let kq = chay(&nvp, &phu, CapCong::P);
    tom_tat("G P bật phụ", &kq);
    let c = &kq.chung;
    println!("G toàn cục: lệch T/P {:.4} mm; V thân {:.5}; cat_k {:?}; ngưỡng {:?}", c.lech_trai_phai_mm, c.the_tich_than, c.cat_k, c.nguong);
}

/// (E) phóng 0,8 / 1,0 / 1,2: số ô trượt cổng N, bật và tắt xương phụ.
#[test]
#[ignore = "nặng: phóng 0,8/1,0/1,2, chạy tay --release -- --ignored"]
fn e_phong() {
    let nv = antonia();
    for s in [0.8f32, 1.0, 1.2] {
        let to = if s == 1.0 { nv.clone() } else { phong(&nv, s) };
        let (top, phu) = them_phu(&to);
        tom_tat(&format!("E {s}× BẬT phụ"), &chay(&top, &phu, CapCong::N));
        tom_tat(&format!("E {s}× TẮT phụ"), &chay(&to, &Vec::new(), CapCong::N));
    }
}

/// (F) thử phá ở k=6: B1 w xương sửa nặng nhất = 0; B2 dời khớp 1 cm (forearm.L theo x; upper_arm.R theo z).
#[test]
#[ignore = "nặng: thử phá ở k=6, chạy tay --release -- --ignored"]
fn f_thu_pha() {
    let nv = antonia();
    let (nvp, phu) = them_phu(&nv);
    let da = nvp.da.as_ref().unwrap();
    let mut tong = vec![0f32; nvp.khung.so_xuong()];
    for (x, w) in da.xuong.iter().zip(&da.trong_so) {
        tong[*x as usize] += w;
    }
    let n0 = nv.khung.so_xuong();
    let nang = (n0..tong.len()).max_by(|&a, &b| tong[a].total_cmp(&tong[b])).unwrap();
    println!("F xương phụ nặng nhất {} (Σw {:.1})", nvp.khung.xuong[nang].ten, tong[nang]);
    let mut d2 = da.clone();
    for i in 0..d2.so_dinh() {
        let (a, b) = (d2.con_tro[i] as usize, d2.con_tro[i + 1] as usize);
        for j in a..b {
            if d2.xuong[j] as usize == nang {
                d2.trong_so[j] = 0.0;
            }
        }
        let s: f32 = d2.trong_so[a..b].iter().sum();
        if s > 0.0 {
            d2.trong_so[a..b].iter_mut().for_each(|w| *w /= s);
        }
    }
    let mut p1 = nvp.clone();
    p1.da = Some(d2);
    tom_tat("F1 w xương phụ nặng nhất = 0", &chay(&p1, &phu, CapCong::N));
    for (ten, tr) in [("forearm.L", 0usize), ("upper_arm.R", 2), ("thigh.L", 1)] {
        let i = nv.khung.vi_tri(ten).expect(ten);
        let xs = nv.khung.xuong.iter().enumerate().map(|(k, x)| {
            let mut x = x.clone();
            if k == i {
                x.nghi.w_axis[tr] += 0.01;
            }
            x
        }).collect();
        let mut n2 = nv.clone();
        n2.khung = BoKhung::moi(xs, nv.khung.ten_vrm.clone()).unwrap();
        let (p2, phu2) = them_phu(&n2);
        tom_tat(&format!("F2 dời khớp {ten} 1 cm (trục {tr})"), &chay(&p2, &phu2, CapCong::N));
    }
}

fn dem_cap(nghi: &[Vec3], moi: &[Vec3], tam: &[[u32; 3]], ten: &str) {
    let bo = xuyen::tam_cham(nghi, tam);
    let loai = bo.iter().filter(|&&b| b).count();
    let (c0, c1) = (xuyen::cap_tu_xuyen(nghi, tam).len(), xuyen::cap_tu_xuyen(moi, tam).len());
    let v3 = xuyen::xuyen_them_bo_cham_nghi(nghi, moi, tam);
    println!("D {ten}: tam giác {} loại lúc nghỉ {loai} ({:.3} %); cặp xuyên nghỉ {c0}, tư thế {c1}, v2 (hiệu) {}, v3 {v3}", tam.len(), 100.0 * loai as f64 / tam.len() as f64, c1.saturating_sub(c0));
}

/// (D) thước xuyên v3 vẫn đếm > 0 ở tư thế xuyên rõ; số tam giác bị loại lúc nghỉ.
#[test]
#[ignore = "nặng: thước xuyên v3, chạy tay --release -- --ignored"]
fn d_thuoc_xuyen() {
    let o = gia::ong_gap_90(0.04, 0.4, 48, 20);
    dem_cap(&o.nghi, &o.gap, &o.tam, "ống gập 90");
    let nv = antonia();
    let g = lbs(&nv);
    let (hai, tt) = (tu_the_chuan::gap_ban_le, ());
    let _ = tt;
    for (ten, t) in [
        ("khuỷu L 150", hai(&nv.khung, TenVrm::LeftLowerArm, 150.0).unwrap()),
        ("khuỷu L 90", hai(&nv.khung, TenVrm::LeftLowerArm, 90.0).unwrap()),
        ("gối L 140", hai(&nv.khung, TenVrm::LeftLowerLeg, 140.0).unwrap()),
    ] {
        let (d, _, _) = gan_tu_the(&nv, g.as_ref(), &[], &t).unwrap();
        dem_cap(&nv.dinh, &d, &nv.tam, &format!("Antonia LBS {ten}"));
    }
    let m = xuyen::tam_cham(&nv.dinh, &nv.tam);
    let n = m.iter().filter(|&&b| b).count();
    println!("D Antonia nghỉ: {n} / {} tam giác bị loại = {:.4} %", nv.tam.len(), 100.0 * n as f64 / nv.tam.len() as f64);
    let ra = std::env::var("KIEM_RA").unwrap_or_default();
    if !ra.is_empty() {
        let s: Vec<String> = m.iter().enumerate().filter(|(_, &b)| b).map(|(i, _)| i.to_string()).collect();
        std::fs::write(format!("{ra}/mask_antonia.txt"), s.join(" ")).unwrap();
    }
}

fn ghi_da(d: &Da, tep: &str) {
    let j = |v: Vec<String>| v.join(" ");
    let s = format!("{}\n{}\n{}\n", j(d.con_tro.iter().map(|x| x.to_string()).collect()), j(d.xuong.iter().map(|x| x.to_string()).collect()), j(d.trong_so.iter().map(|x| format!("{x:e}")).collect()));
    std::fs::write(tep, s).unwrap();
}

/// (g) ghi da cắt k=6 của Rust trên (1) da phụ golden f32 và (2) da phụ Rust `them_chuoi`, để Python so.
#[test]
#[ignore = "ghi file cho Python so (cần KIEM_RA), chạy tay --release -- --ignored"]
fn g_ghi_cat() {
    let ra = std::env::var("KIEM_RA").expect("KIEM_RA=<thư mục>");
    let g = xuong_vang::nap::nap("da", "phu_antonia_f32").unwrap().unwrap();
    let u = |k: &str| g.i64(&format!("ra.da_phu.{k}")).unwrap().into_iter().map(|x| x as u32).collect::<Vec<u32>>();
    let da = Da { con_tro: u("con_tro"), xuong: u("xuong"), trong_so: g.f32("ra.da_phu.trong_so").unwrap() };
    let k = "ra.khung_phu";
    let (ten, cha, lop) = (g.chuoi(&format!("{k}.ten")).unwrap(), g.i64(&format!("{k}.cha")).unwrap(), g.chuoi(&format!("{k}.lop")).unwrap());
    let (nghi, dai) = (g.mat4(&format!("{k}.nghi")).unwrap(), g.f64(&format!("{k}.dai")).unwrap());
    let xs = (0..ten.len()).map(|i| Xuong { ten: ten[i].clone(), cha: usize::try_from(cha[i]).ok(), nghi: nghi[i], dai: dai[i] as f32, lop: LopXuong::tu_ten(&lop[i]).unwrap() }).collect();
    let kh = BoKhung::moi(xs, Vec::new()).unwrap();
    ghi_da(&xuong_da::cat_k::cat_k_chi_tiet(&da, &kh, 6).0, &format!("{ra}/rs_cat6_f32.txt"));
    let (nvp, _) = them_phu(&antonia());
    ghi_da(&xuong_da::cat_k::cat_k_chi_tiet(nvp.da.as_ref().unwrap(), &nvp.khung, 6).0, &format!("{ra}/rs_cat6_themchuoi.txt"));
    ghi_da(nvp.da.as_ref().unwrap(), &format!("{ra}/rs_da_themchuoi_k0.txt"));
    println!("g đã ghi vào {ra}");
}
