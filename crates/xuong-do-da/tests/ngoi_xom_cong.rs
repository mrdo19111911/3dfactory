//! DA-5.2 đợt 14 "bẹp đùi ngồi xổm" — đo ứng viên `xuong_phu::cau_hinh_20::DE_XUAT_20` trên TOÀN cổng (67 ô P + N, nền v6 =
//! cấu hình cổng mặc định), LBS, không đổi ngưỡng/cách chấm. Hai cặp: (1) app mặc định (`them_mac_dinh`) → ứng viên;
//! (2) app tốt nhất (+ ngón `GOC_GON` + cái `DE_XUAT_CAI`) → ứng viên + cùng ngón. Bảng ô chi dưới trước → sau, P/N, toàn cục,
//! ô đạt → trượt (phải 0), (ô, chỉ số) tệ > 5 %. `NX_UV="rong,vong,tran_dai,k_tran"` thay ứng viên (như `ngoi_xom_cd`).
//! Chạy: `cargo test -p xuong-do-da --release --test ngoi_xom_cong -- --ignored --nocapture --test-threads=1`.

mod chung_cong;
#[path = "ngoi_xom_cd/bien.rs"]
mod bien;
#[allow(dead_code)]
#[path = "ngon_cai_cong/so.rs"]
mod so;

use xuong_do_da::kieu::{CapCong, KetQuaCong};
use xuong_kieu::kieu::NhanVat;
use xuong_phu::cau_hinh_20::{them_theo_20, DE_XUAT_20};
use xuong_phu::ngon::{CauHinhNgon, CauHinhNgon2};
use xuong_phu::ngon_cai::{them_vao, CauHinhNgonCai};

fn ngon(nv: &NhanVat) -> NhanVat {
    let co_so = CauHinhNgon2 { ngon: CauHinhNgon::GOC_GON, ..Default::default() };
    them_vao(nv, &CauHinhNgonCai { co_so, ..CauHinhNgonCai::DE_XUAT_CAI }).unwrap()
}

fn tom(ten: &str, p: &KetQuaCong, n: &KetQuaCong) {
    println!("[{ten}] P {}/{} · N {}/{} · |V thân−1| {:.4} · lệch T/P {:.3} mm · chung P {:?} N {:?}", so::dat(p, None), p.o.len(),
             so::dat(n, None), n.o.len(), p.the_tich_than, p.lech_trai_phai_mm, p.chung.truot, n.chung.truot);
    bien::in_o_chi_duoi(p);
}

/// Bảng ô chi dưới: mỗi (ô, chỉ số) trước → sau (P).
fn bang(a: &KetQuaCong, b: &KetQuaCong) {
    println!("| ô | V | lat | xuyen | bep | nep | gian2 | cmax | lồi | lõm | đạt |");
    for (t, v) in bien::O_IN {
        let tim = |k: &KetQuaCong| k.o.iter().find(|o| o.tu_the == t && o.vung == v).cloned().unwrap();
        let (x, y) = (tim(a), tim(b));
        let (c, d) = (&x.chi_so, &y.chi_so);
        let dat = |o: &xuong_do_da::kieu::KetQuaTuThe| if o.truot.is_empty() { "✓".to_string() } else { format!("✗{:?}", o.truot) };
        println!("| {t} {v} | {:.3}→{:.3} | {}→{} | {}→{} | {}→{} | {}→{} | {}→{} | {:.2}→{:.2} | {:.2}→{:.2} | {:.2}→{:.2} | {}→{} |",
                 c.v_v0, d.v_v0, c.lat, d.lat, c.xuyen_them, d.xuyen_them, c.bep05, d.bep05, c.nep_moi, d.nep_moi, c.gian2,
                 d.gian2, c.canh_max, d.canh_max, c.loi_mm, d.loi_mm, c.lom_mm, d.lom_mm, dat(&x), dat(&y));
    }
}

fn so_sanh(ten: &str, moc: &[KetQuaCong; 2], uv: &[KetQuaCong; 2]) -> usize {
    let mut mat_tong = 0;
    for (c, cap) in ["P", "N"].iter().enumerate() {
        let (mat, duoc, te) = so::so(&moc[c], &uv[c]);
        println!("--- {ten} cổng {cap}: đạt→trượt {mat}, trượt→đạt {duoc}, (ô, chỉ số) tệ > 5 %: {}", te.len());
        te.iter().for_each(|s| println!("    {s}"));
        mat_tong += mat;
    }
    mat_tong
}

#[test]
#[ignore = "nặng (vài phút): --release -- --ignored --nocapture --test-threads=1"]
fn ngoi_xom_cong() {
    let goc = chung_cong::antonia();
    let ch = std::env::var("NX_UV").map(|s| bien::cau_hinh(&s)).unwrap_or(DE_XUAT_20);
    println!("ứng viên: {ch:?}");
    let app = xuong_phu::cau_hinh::them_mac_dinh(&goc).unwrap();
    let uv = them_theo_20(&goc, &ch).unwrap();
    let ds = [("APP", app.clone()), ("UV", uv.clone()), ("APP+ngon", ngon(&app)), ("UV+ngon", ngon(&uv))];
    let kq: Vec<[KetQuaCong; 2]> = ds.iter().map(|(ten, nv)| {
        let r = [so::chay(nv, CapCong::P), so::chay(nv, CapCong::N)];
        tom(ten, &r[0], &r[1]);
        r
    }).collect();
    println!("\n## APP → UV (P)");
    bang(&kq[0][0], &kq[1][0]);
    println!("\n## APP+ngon → UV+ngon (P)");
    bang(&kq[2][0], &kq[3][0]);
    let mat = so_sanh("UV so APP", &kq[0], &kq[1]) + so_sanh("UV+ngon so APP+ngon", &kq[2], &kq[3]);
    println!("DO ngoi_xom_cong_dat_truot={mat}");
}
