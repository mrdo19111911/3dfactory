//! Chẩn đoán nhanh `giai_va_cham` trên Antonia (háng 90, ngồi xổm): số cặp xuyên sau k vòng, độ dời.
//! Chạy: `cargo test -p xuong-hinh-sua --release --test va_cham_chan -- --ignored --nocapture`.

#[path = "kiem_da_4_ngoai_mau/nap.rs"]
mod nap;

use xuong_do_da::cong::{ban_kinh_vung::ti_le_co, cat::cat_nhan_vat, chuan_bi_vung, do_mot_o, gan_tu_the, CauHinhCong};
use xuong_hinh_sua::cham::{te_hon, Bien};
use xuong_do_da::tu_the_chuan::bo_17;
use xuong_hinh_sua::kieu::*;
use xuong_hinh_sua::phong::{mat_na, Ke};
use xuong_hinh_sua::va_cham::{giai_va_cham, CauHinhVaCham, DauVaoVaCham};

#[test]
#[ignore = "chẩn đoán: --release -- --ignored --nocapture"]
fn chan_doan_vc() {
    let nv = nap::nap_nv("lbs_antonia", "antonia").expect("golden Antonia");
    let nvk = cat_nhan_vat(&xuong_phu::cau_hinh::them_mac_dinh(&nv).expect("phụ"), CauHinhCong::default().k);
    let phu = xuong_phu::chuoi::mac_dinh();
    let mut g = xuong_da::kieu::tao(xuong_da::kieu::CachGan::Lbs);
    g.chuan_bi(&nvk);
    let ke = Ke::moi(&nvk);
    let s = ti_le_co(&nvk.dinh);
    let tam_nv = nvk.dinh.iter().sum::<Vec3>() / nvk.dinh.len() as f32;
    let mut phap = Vec::new();
    xuong_kieu::kieu::phap_tuyen(&nvk.dinh, &nvk.tam, &mut phap);
    let huong: f32 = nvk.dinh.iter().zip(&phap).map(|(p, n)| n.dot(*p - tam_nv)).sum::<f32>() / nvk.dinh.len() as f32;
    println!("co={s} so_dinh={} so_tam={} huong_phap_tb={huong}", nvk.dinh.len(), nvk.tam.len());
    for t in bo_17(&nvk).unwrap().iter().filter(|t| t.ten == "hang_90" || t.ten == "ngoi_xom") {
        let (x, tg, mt) = gan_tu_the(&nvk, g.as_ref(), &phu, t).unwrap();
        let mut m = vec![0f32; x.len()];
        for (v, w) in t.vung.iter().flat_map(|vg| mat_na(&nvk, vg, 0.3)) {
            m[v as usize] = m[v as usize].max(w);
        }
        let mn: Vec<(u32, f32)> = (0..m.len()).filter(|&v| m[v] > 0.0).map(|v| (v as u32, m[v])).collect();
        for xa in [0.03f32, 0.01, 0.005] {
        let kq = giai_va_cham(&DauVaoVaCham { nghi: &nvk.dinh, tam: &nvk.tam, x: &x, mat_na: &mn, ke: &ke, co: s }, &CauHinhVaCham { xa_nghi: xa, ..CauHinhVaCham::default() });
        println!("xa={xa} {} cap {}->{} vong {} dinh_doi {} doi_max_mm {:.2}", t.ten, kq.cap_truoc, kq.cap_sau, kq.so_vong, kq.dinh_doi, kq.doi_max * 1e3);
        for v in &t.vung {
            let vd = chuan_bi_vung(&nvk, v);
            let (a, b) = (do_mot_o(&nvk, &vd, &mt, &tg, &x), do_mot_o(&nvk, &vd, &mt, &tg, &kq.y));
            let ten = &nvk.khung.xuong[v.xuong].ten;
            println!("  {ten}: lat {}->{} xuy {}->{} bep {}->{} nep {}->{} gian2 {}->{} V {:.3}->{:.3} loi {:.2}->{:.2} lom {:.2}->{:.2} canh {:.2}/{:.2}->{:.2}/{:.2} te {:?}",
                a.lat, b.lat, a.xuyen_them, b.xuyen_them, a.bep05, b.bep05, a.nep_moi, b.nep_moi, a.gian2, b.gian2, a.v_v0, b.v_v0, a.loi_mm, b.loi_mm, a.lom_mm, b.lom_mm,
                a.canh_min, a.canh_max, b.canh_min, b.canh_max, te_hon(&a, &b, &Bien::default()));
        }
        }
    }
}
