//! Đợt 13 (đổi cổng da): ĐO nền cổng N v6 + bảng trước/sau. Mặc định cũ = #14 (`them_theo(DE_XUAT_14)`) + tư thế
//! `nam_tay` CŨ, nền v5; mặc định mới = `them_mac_dinh` (#14 + #18 + #16) + tư thế `nam_tay` MỚI (ngón cái theo bảng).
//! Luật đổi nền (điều phối quyết): CHỈ ô #16/#18 tác động — mọi ô khuỷu, gối 120°, ngồi xổm cẳng chân (phần gối), vai 90° —
//! và 30 ô nắm tay (tư thế đổi) lấy số đo mới; MỌI ô khác giữ nền v5 từng số; nền toàn cục giữ v5. Trần lồi ô đổi nền:
//! khuỷu/gối ≤ 7 mm, vai 90° ≤ 4 mm (vượt → in `DUNG` và test trượt). Ghi:
//! - `NEN_V6_TSV` (đường dẫn): số đo ô đổi nền (f32 in khứ hồi), đầu vào của `vang_py/_sinh_da_do_nen_v6.py`;
//! - `NEN_V6_MD` (đường dẫn): bảng trước/sau 67 ô (→ `ke_hoach/bao_cao/da_nen_v6.md`).
//! Chạy: `cargo test -p xuong-do-da --release --test nen_v6 -- --ignored --nocapture --test-threads=1`.

mod chung_cong;
#[path = "nen_v6/bang.rs"]
mod bang;

use bang::{Cot, Ket};
use chung_cong::{antonia, lbs, so_o_dat, vrm_cua_ten};
use xuong_do_da::cong::tam_cha::voi_thuoc_cu;
use xuong_do_da::cong::{chay_cong_k, CauHinhCong};
use xuong_do_da::kieu::*;
use xuong_do_da::nen_o::{nen_o_voi, BoNen};
use xuong_do_da::nguong::{kiem, nguong_n, Nen};
use xuong_do_da::tu_the_chuan::{voi_tu_the_cu, voi_vai_150_cu};
use xuong_kieu::kieu::NhanVat;
use xuong_phu::cau_hinh::{them_mac_dinh, them_theo, CauHinhPhu};
use xuong_phu::ngon::{them_vao, CauHinhNgon};

/// Ô (tư thế, vùng VRM) được đổi nền ở v6 (lượt 2 thêm `vai_150`: tư thế đổi sang nhịp vai–đòn).
pub fn doi_nen(tu_the: &str, vrm: &str) -> bool {
    tu_the.starts_with("khuyu_") || ["goi_120", "vai_90", "vai_150", "nam_tay"].contains(&tu_the) || (tu_the == "ngoi_xom" && vrm.ends_with("LowerLeg"))
}

/// Trần lồi tuyệt đối (mm) của ô đổi nền; nắm tay, vai 150° (đổi vì tư thế) không có trần riêng (vai 150° chỉ CẢNH BÁO).
pub fn tran_loi(tu_the: &str) -> f32 {
    match tu_the {
        "vai_90" => 4.0,
        "nam_tay" | "vai_150" => f32::INFINITY,
        _ => 7.0,
    }
}

fn cong(nv: &NhanVat, cap: CapCong, cu: bool) -> KetQuaCong {
    let ch = CauHinhCong { nen: BoNen::V5, ..CauHinhCong::default() };
    let chay = || chay_cong_k(nv, &lbs, &xuong_phu::chuoi::mac_dinh(), cap, &ch);
    if cu { voi_tu_the_cu(|| voi_thuoc_cu(chay)) } else { chay() }
}

/// Nền từ số đo một ô.
pub fn nen_tu(c: &ChiSo) -> Nen {
    Nen { v: Some(c.v_v0), r: Some(c.r_r0), lat: Some(c.lat), xuyen: Some(c.xuyen_them), nep: Some(c.nep_moi), gian2: Some(c.gian2),
          bep05: Some(c.bep05), canh_max: Some(c.canh_max), loi: Some(c.loi_mm), lom: Some(c.lom_mm) }
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture --test-threads=1"]
fn do_nen_v6() {
    let goc = antonia();
    let (nv14, nvm) = (them_theo(&goc, &CauHinhPhu::DE_XUAT_14).unwrap(), them_mac_dinh(&goc).unwrap());
    let (p_cu, n_cu) = (cong(&nv14, CapCong::P, true), cong(&nv14, CapCong::N, true));
    let (p_moi, n_moi) = (cong(&nvm, CapCong::P, false), cong(&nvm, CapCong::N, false));
    let k = &nvm.khung;
    let mut tsv = String::from("tu_the\tvung\tv\tr\tlat\txuyen\tnep\tgian2\tbep05\tcanh_max\tcanh_min\tloi\tlom\n");
    let (mut dung, mut canh_bao) = (Vec::new(), Vec::new());
    let mut n6 = Vec::with_capacity(67);
    for o in &n_moi.o {
        let vr = vrm_cua_ten(k, &o.vung);
        let doi = doi_nen(&o.tu_the, &vr);
        let c = &o.chi_so;
        let nen = if doi { nen_tu(c) } else { nen_o_voi(BoNen::V5, &o.tu_the, &vr).expect("ô v5") };
        if doi {
            tsv += &format!("{}\t{vr}\t{:?}\t{:?}\t{}\t{}\t{}\t{}\t{}\t{:?}\t{:?}\t{:?}\t{:?}\n", o.tu_the, c.v_v0, c.r_r0, c.lat, c.xuyen_them,
                            c.nep_moi, c.gian2, c.bep05, c.canh_max, c.canh_min, c.loi_mm, c.lom_mm);
            let v5 = nen_o_voi(BoNen::V5, &o.tu_the, &vr).expect("ô v5");
            let bat_thuong = |x: f32, y: Option<f32>| x.abs() > 7.0 || x.abs() > 2.0 * y.unwrap_or(0.0).abs().max(1.0);
            if o.tu_the == "vai_150" && (bat_thuong(c.loi_mm, v5.loi) || bat_thuong(c.lom_mm, v5.lom)) {
                canh_bao.push(format!("{} {vr}: lồi {:.2} / lõm {:.2} mm (v5, tư thế cũ: {:.2} / {:.2}) — > 2× v5 hoặc > 7 mm",
                                      o.tu_the, c.loi_mm, c.lom_mm, v5.loi.unwrap_or(f32::NAN), v5.lom.unwrap_or(f32::NAN)));
            }
            if c.loi_mm > tran_loi(&o.tu_the) {
                dung.push(format!("{} {vr} lồi {:.3} > {}", o.tu_the, c.loi_mm, tran_loi(&o.tu_the)));
            }
        }
        n6.push((nen, kiem(c, &nguong_n(&nen))));
    }
    // Nền toàn cục |V thân − 1| (điều phối quyết lượt 3): đo lại RIÊNG chỉ số này ở mặc định mới; phải < 1,0 %, không thì DỪNG.
    let vthan = n_moi.chung.the_tich_than;
    if vthan < 0.01 {
        tsv += &format!("_chung\tthe_tich_than\t{vthan:?}\n");
    } else {
        println!("DUNG_VTHAN |V thân − 1| mới {vthan:.5} ≥ 1,0 % → KHÔNG ghi nền toàn cục (giữ v5), chờ quyết");
    }
    let ket = Ket { p_cu: &p_cu, n_cu: &n_cu, p_moi: &p_moi, n_moi: &n_moi, n6: &n6, khung: k };
    let mut md = bang::tom_tat(&ket);
    // Tổ hợp + ngón GOC_GON, + GOC_GON + DE_XUAT_19 (P; N tính bằng nền v6 vừa dựng trên chính số đo; hình sửa không chạy ở đây).
    let nen6: Vec<Nen> = n6.iter().map(|x| x.0).collect();
    let (g14, gm) = (them_vao(&nv14, &CauHinhNgon::GOC_GON).unwrap(), them_vao(&nvm, &CauHinhNgon::GOC_GON).unwrap());
    let g19 = them_vao(&xuong_phu::cau_hinh_19::them_theo_19(&goc, &xuong_phu::cau_hinh_19::DE_XUAT_19).unwrap(), &CauHinhNgon::GOC_GON).unwrap();
    let (pg_cu, pg_moi, pg19) = (cong(&g14, CapCong::P, true), cong(&gm, CapCong::P, false), cong(&g19, CapCong::P, false));
    md += &bang::dong_to_hop("+ ngón GOC_GON", &Cot::tu(&pg_cu, None), &Cot::tu_n6(&pg_moi, &nen6));
    md += &bang::dong_to_hop("+ GOC_GON + DE_XUAT_19 (thông tin)", &Cot::tu(&pg_cu, None), &Cot::tu_n6(&pg19, &nen6));
    md += &bang::nam_tay_goc_gon(&pg_cu, &pg_moi, k);
    // Ô vai 150°: cùng mặc định mới, tư thế cũ → mới.
    let p_vai_cu = voi_vai_150_cu(|| cong(&nvm, CapCong::P, false));
    md += &bang::o_truoc_sau("vai_150", "mặc định mới, tư thế cũ → mới (đòn theo `xuong_don.rs`)", &p_vai_cu, &p_moi, k);
    md += &bang::o_truoc_sau("vai_150", "tư thế mới, mặc định mới → `DE_XUAT_19` (+ GOC_GON, ô vai không đổi theo ngón)", &p_moi, &pg19, k);
    if !canh_bao.is_empty() {
        md += &format!("\n**CẢNH BÁO lồi/lõm nền `vai_150` lớn bất thường (ghi số thật, KHÔNG sửa thước):**\n\n- {}\n", canh_bao.join("\n- "));
    }
    md += &bang::v_than_17(&nv14, &nvm, vthan);
    md += &bang::bang_67(&ket);
    println!("{md}");
    for c in &canh_bao { println!("CANH_BAO {c}"); }
    let dat_truot = p_cu.o.iter().zip(&p_moi.o).filter(|(a, b)| a.truot.is_empty() && !b.truot.is_empty()).count();
    println!("DO p_dat_thanh_truot={dat_truot}");
    for (ten, kq) in [("p_cu", &p_cu), ("p_moi", &p_moi), ("pg_cu", &pg_cu), ("pg_moi", &pg_moi), ("pg19", &pg19)] {
        println!("DO {ten}={} nam_tay={} lech_tp={:.4}", so_o_dat(kq, None), so_o_dat(kq, Some("nam_tay")), kq.chung.lech_trai_phai_mm);
    }
    let n6_dat = n6.iter().filter(|x| x.1.is_empty()).count();
    println!("DO n_cu_v5={} n_moi_v5={} n_moi_v6={n6_dat} chung_moi_truot={:?}", so_o_dat(&n_cu, None), so_o_dat(&n_moi, None), n_moi.chung.truot);
    for (o, (_, t)) in n_moi.o.iter().zip(&n6).filter(|(_, x)| !x.1.is_empty()) {
        println!("N6_TRUOT {} {} {t:?} (đổi nền: {})", o.tu_the, o.vung, doi_nen(&o.tu_the, &vrm_cua_ten(k, &o.vung)));
    }
    if let Ok(p) = std::env::var("NEN_V6_MD") { std::fs::write(&p, &md).expect("ghi md"); println!("ĐÃ GHI {p}"); }
    for d in &dung { println!("DUNG trần lồi: {d}"); }
    assert!(dung.is_empty(), "vượt trần lồi → DỪNG, không ghi nền v6: {dung:?}");
    if let Ok(p) = std::env::var("NEN_V6_TSV") { std::fs::write(&p, &tsv).expect("ghi tsv"); println!("ĐÃ GHI {p}"); }
}
