//! KIỂM ĐỘC LẬP đợt 12 phần D: nguồn đích "vc" có THẬT SỰ được dùng không.
//! - `kiem_vc_bit` (nặng, ~4 phút): dựng đích cờ TẮT và cờ BẬT, so TỪNG BIT (`KetQuaDich ==`, mọi đích từng tư thế),
//!   in tư thế nào khác, độ lệch max (mm), các ô chọn cách có "vc".
//! - `kiem_vc_4_o`: ở háng 90 / ngồi xổm: bộ giải có sinh lưới "vc" không (số đỉnh dời, lệch max mm, cặp xuyên trước/sau),
//!   rồi thử lại ĐÚNG các ứng viên "vc" (× mượt × thổi) trên ô đùi T/P bằng thước + luật không-làm-xấu, in lý do bác.
//! Chạy: `cargo test -p xuong-hinh-sua --release --test kiem_va_cham -- --ignored --nocapture --test-threads=1`.

#[path = "kiem_da_4_ngoai_mau/nap.rs"]
mod nap;

use xuong_do_da::cong::{ban_kinh_vung::ti_le_co, cat::cat_nhan_vat, chuan_bi_vung, gan_tu_the, CauHinhCong};
use xuong_do_da::nen_o::{nguong_o_voi, BoNen};
use xuong_do_da::kieu::CapCong;
use xuong_do_da::nguong::nhan_mm;
use xuong_do_da::the_tich::the_tich_kin;
use xuong_do_da::tu_the_chuan::bo_17;
use xuong_hinh_sua::cham::{co_o_te, te_hon, tot_hon, Bien, Dat};
use xuong_hinh_sua::dich::{dung_dich, CauHinhDich};
use xuong_hinh_sua::guong::{bang_guong, doi_xung_hoa, o_guong};
use xuong_hinh_sua::kieu::*;
use xuong_hinh_sua::phong::{kep_loi, lam_muot, mat_na, tam_vung, thoi, trong_bu, Ke};
use xuong_hinh_sua::va_cham::{giai_va_cham, CauHinhVaCham, DauVaoVaCham};

fn nvk() -> NhanVat {
    let nv = nap::nap_nv("lbs_antonia", "antonia").expect("golden Antonia");
    cat_nhan_vat(&xuong_phu::cau_hinh::them_mac_dinh(&nv).expect("phụ"), CauHinhCong::default().k)
}

fn max_mm(a: &[Vec3], b: &[Vec3]) -> f32 {
    a.iter().zip(b).map(|(p, q)| p.distance(*q)).fold(0.0, f32::max) * 1e3
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture --test-threads=1"]
fn kiem_vc_bit() {
    let nv = nvk();
    let phu = xuong_phu::chuoi::mac_dinh();
    let tat = dung_dich(&nv, &phu, &CauHinhDich::default()).expect("tắt");
    let bat = dung_dich(&nv, &phu, &CauHinhDich { va_cham: Some(CauHinhVaCham::default()), ..CauHinhDich::default() }).expect("bật");
    println!("KT trùng từng bit toàn bộ KetQuaDich: {}", tat == bat);
    println!("KT số mẫu tắt {} bật {}; đạt trước/sau tắt {}/{} bật {}/{}", tat.mau.len(), bat.mau.len(), tat.dat_truoc, tat.dat_sau, bat.dat_truoc, bat.dat_sau);
    let (mut khac, mut dd) = (0, 0);
    for (i, (a, b)) in tat.dich.iter().zip(&bat.dich).enumerate() {
        if a != b {
            khac += 1;
            println!("KT đích khác ở mẫu #{i} {}: lệch max {:.3} mm", bat.mau[i].ten, max_mm(a, b));
        }
        dd += usize::from(a == b);
    }
    println!("KT số đích khác {khac}, trùng bit {dd}/{}", tat.dich.len());
    println!("KT mẫu sửa trùng: {}", tat.mau == bat.mau);
    let vc: Vec<_> = bat.chon.iter().filter(|c| c.cach.starts_with("vc")).collect();
    println!("KT số lựa chọn dùng nguồn vc: {} / {} lựa chọn", vc.len(), bat.chon.len());
    for c in vc { println!("   chon vc: {} {} {} (trượt trước {:?})", c.tu_the, c.vung, c.cach, c.truot_truoc) }
    println!("KT giua_xau tắt {:?} bật {:?}", tat.giua_xau, bat.giua_xau);
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture --test-threads=1"]
fn kiem_vc_4_o() {
    let nv = nvk();
    let phu = xuong_phu::chuoi::mac_dinh();
    let mut g = xuong_da::kieu::tao(xuong_da::kieu::CachGan::Lbs);
    g.chuan_bi(&nv);
    let (ke, s) = (Ke::moi(&nv), ti_le_co(&nv.dinh));
    let doi = bang_guong(&nv);
    let ch = CauHinhDich::default();
    let vcch = CauHinhVaCham::default();
    for t in bo_17(&nv).unwrap().iter().filter(|t| t.ten == "hang_90" || t.ten == "ngoi_xom") {
        let (x, tg, m) = gan_tu_the(&nv, g.as_ref(), &phu, t).unwrap();
        let vrm = |i: usize| nv.khung.vrm_cua(i).map(|t| t.ten()).unwrap_or("");
        let ng = t.vung.iter().map(|v| nhan_mm(&nguong_o_voi(BoNen::V5, &t.ten, vrm(v.xuong), CapCong::P), s)).collect();
        let d = Dat { vd: t.vung.iter().map(|v| chuan_bi_vung(&nv, v)).collect(), ng, tg, m };
        let cs0 = d.do_het(&nv, &x);
        let (dat0, v0, tr0) = d.diem_tu(&cs0);
        // nguồn vc đúng như `thu::nguon_va_cham`
        let mut mm = vec![0f32; nv.dinh.len()];
        for (v, w) in t.vung.iter().flat_map(|vg| mat_na(&nv, vg, ch.mo)) { mm[v as usize] = mm[v as usize].max(w) }
        let mn: Vec<(u32, f32)> = (0..mm.len()).filter(|&v| mm[v] > 0.0).map(|v| (v as u32, mm[v])).collect();
        let kq = giai_va_cham(&DauVaoVaCham { nghi: &nv.dinh, tam: &nv.tam, x: &x, mat_na: &mn, ke: &ke, co: s }, &vcch);
        println!("=== {} : ô đạt {dat0}/{}; vc: cặp xuyên khác-mảng {}→{} vòng {} đỉnh dời {} lệch max {:.3} mm → ứng viên vc {}",
                 t.ten, t.vung.len(), kq.cap_truoc, kq.cap_sau, kq.so_vong, kq.dinh_doi, kq.doi_max * 1e3,
                 if kq.dinh_doi > 0 { "ĐƯỢC SINH" } else { "KHÔNG sinh (trả lưới gốc)" });
        if kq.dinh_doi == 0 { continue }
        // thử lại vc trên từng ô (cặp gương cùng lúc) như thu_o
        for r in 0..t.vung.len() {
            let ten = &nv.khung.xuong[t.vung[r].xuong].ten;
            if tr0[r].is_empty() || !ten.contains("thigh") { continue }
            let Some(gu) = o_guong(&nv, t, r).filter(|&k| k > r) else { continue };
            let o = [r, gu];
            let vung: Vec<_> = o.iter().map(|&k| {
                let tv = tam_vung(&nv, &t.vung[k]);
                let v0 = the_tich_kin(&nv.dinh, &tv);
                let b = t.vung[k].xuong;
                let c = (nv.khung.dau(b), d.tg.get(b).map_or(nv.khung.dau(b), |w| w.w_axis.truncate()));
                let l = (cs0[k].loi_mm.max(0.0) * 1e-3).min(1.0);
                let vd = d.ng[k].v_min.map_or(1.0, |m| (m as f64 + 0.005).min(1.0));
                (mat_na(&nv, &t.vung[k], ch.mo), tv, (v0, vd), (c.0, c.1, l))
            }).collect();
            println!("  cặp ô {} / {}: lưới gốc trượt {:?} | {:?}", ten, nv.khung.xuong[t.vung[gu].xuong].ten, tr0[r], tr0[gu]);
            let (mut dem, mut phap) = (Vec::new(), Vec::new());
            let tran = ch.tran_phong * s;
            for (mu, thn) in (0..2).flat_map(|a| (0..4).map(move |b| (a, b))) {
                let mut y = x.clone();
                for (mn, tv, (v0, vd), (c0, c1, l)) in &vung {
                    mn.iter().for_each(|&(v, w)| y[v as usize] = x[v as usize] + (kq.y[v as usize] - x[v as usize]) * w);
                    if mu == 1 { lam_muot(&mut y, mn, &ke, ch.lan_muot, ch.lam, &mut dem) }
                    if thn == 0 { continue }
                    let truoc: Vec<Vec3> = mn.iter().map(|&(v, _)| y[v as usize]).collect();
                    if thn == 1 { thoi(&mut y, &nv.tam, mn, tv, (*v0, *vd), (-tran, tran), &mut phap); } else {
                        let w = trong_bu(&y, &nv.dinh, mn, (*c0, *c1), if thn == 2 { *l } else { 0.0 });
                        thoi(&mut y, &nv.tam, &w, tv, (*v0, *vd), (0.0, 1.0), &mut phap);
                    }
                    kep_loi(&mut y, &truoc, &nv.dinh, mn, (*c0, *c1), *l);
                }
                doi_xung_hoa(&mut y, &x, &doi);
                let cs = d.do_het(&nv, &y);
                let (n, v, tr) = d.diem_tu(&cs);
                let te: Vec<(usize, Vec<&str>)> = (0..cs.len()).map(|k| (k, te_hon(&cs0[k], &cs[k], &Bien::default()))).filter(|(_, e)| !e.is_empty()).collect();
                let ten_c = format!("vc{}{}", ["", "+muot"][mu], ["", "+thoi", "+bu", "+bulom"][thn]);
                println!("    {ten_c:<14} lệch so gốc {:>6.2} mm | đạt {n} (gốc {dat0}) vượt {v:.2} (gốc {v0:.2}) tốt hơn {} | bác {} | ô tệ hơn: {}",
                         max_mm(&x, &y), tot_hon((n, v), (dat0, v0)), co_o_te(&cs0, &cs, &Bien::default()),
                         te.iter().take(4).map(|(k, e)| format!("{}#{k} {e:?}", nv.khung.xuong[t.vung[*k].xuong].ten)).collect::<Vec<_>>().join("; "));
                println!("        trượt cặp: {:?} / {:?}", tr[r], tr[gu]);
            }
        }
    }
}
