//! DA đợt 13 — đo ứng viên da ngón cái (`xuong_phu::ngon_cai::CauHinhNgonCai::DE_XUAT_CAI`) trên TOÀN cổng (67 ô P + N,
//! nền v6 = cấu hình cổng mặc định), LBS, mặc định mới (`them_mac_dinh`), không đổi ngưỡng/cách chấm. Nền ngón: `GOC_GON` và
//! `GOC_KE2`; thêm hàng "rò thử" (`RO_THU`). Ô theo dõi: thumb.01/.02/.03 + f_index.01 hai tay. Mỗi số một dòng `DO`.
//! Kiểm thêm tư thế nắm tay CŨ (`voi_nam_tay_cu`, cổng P) để biết luật không chỉ khớp một tư thế.
//! Chạy: `cargo test -p xuong-do-da --release --test ngon_cai_cong -- --ignored --nocapture --test-threads=1`.
#![allow(dead_code)]

mod chung_cong;
#[path = "ngon_cai_cong/so.rs"]
mod so;

use xuong_do_da::kieu::{CapCong, KetQuaCong};
use xuong_kieu::kieu::NhanVat;
use xuong_phu::ngon::{CauHinhNgon, CauHinhNgon2};
use xuong_phu::ngon_cai::{them_vao, CauHinhNgonCai};

const THEO_DOI: [&str; 4] = ["thumb.01", "thumb.02", "thumb.03", "f_index.01"];

fn dung(nvp: &NhanVat, co_so: CauHinhNgon2, ung_vien: Option<CauHinhNgonCai>) -> NhanVat {
    let ch = ung_vien.map_or(CauHinhNgonCai { co_so, ..Default::default() }, |u| CauHinhNgonCai { co_so, ..u });
    them_vao(nvp, &ch).unwrap()
}

fn tom(ten: &str, p: &KetQuaCong, n: &KetQuaCong) {
    println!("[{ten}] P {}/{} · nắm {}/30 · N {}/{} · chung P {:?} N {:?}", so::dat(p, None), p.o.len(), so::dat(p, Some("nam_tay")),
             so::dat(n, None), n.o.len(), p.chung.truot, n.chung.truot);
    println!("DO {ten}_P={}", so::dat(p, None));
    println!("DO {ten}_nam={}", so::dat(p, Some("nam_tay")));
    println!("DO {ten}_N={}", so::dat(n, None));
    so::in_o(ten, p, &THEO_DOI);
}

fn so_sanh(ten: &str, moc: &[KetQuaCong; 2], uv: &[KetQuaCong; 2]) -> usize {
    let mut mat_p = 0;
    for (c, cap) in ["P", "N"].iter().enumerate() {
        let (mat, duoc, te) = so::so(&moc[c], &uv[c]);
        println!("--- {ten} cổng {cap}: đạt→trượt {mat}, trượt→đạt {duoc}, (ô, chỉ số) tệ > 5 %: {}", te.len());
        println!("DO {ten}_{cap}_dat_truot={mat}");
        println!("DO {ten}_{cap}_te5={}", te.len());
        te.iter().for_each(|s| println!("    {s}"));
        if c == 0 {
            mat_p = mat;
        }
    }
    mat_p
}

#[test]
#[ignore = "nặng (vài phút): --release -- --ignored --nocapture --test-threads=1"]
fn cong_67() {
    let nvp = xuong_phu::cau_hinh::them_mac_dinh(&chung_cong::antonia()).unwrap();
    let gg = CauHinhNgon2 { ngon: CauHinhNgon::GOC_GON, ..Default::default() };
    let de = CauHinhNgonCai::DE_XUAT_CAI;
    let ro = CauHinhNgonCai { ro: CauHinhNgonCai::RO_THU, ..de };
    let ds: [(&str, CauHinhNgon2, Option<CauHinhNgonCai>); 5] = [
        ("GOC_GON", gg, None), ("GOC_GON+cai", gg, Some(de)), ("GOC_GON+cai+ro", gg, Some(ro)),
        ("GOC_KE2", CauHinhNgon2::GOC_KE2, None), ("GOC_KE2+cai", CauHinhNgon2::GOC_KE2, Some(de)),
    ];
    let kq: Vec<[KetQuaCong; 2]> = ds.iter().map(|(ten, co, u)| {
        let nv = dung(&nvp, *co, *u);
        let r = [so::chay(&nv, CapCong::P), so::chay(&nv, CapCong::N)];
        tom(ten, &r[0], &r[1]);
        r
    }).collect();
    let mat = so_sanh("GOC_GON+cai so GOC_GON", &kq[0], &kq[1]) + so_sanh("GOC_KE2+cai so GOC_KE2", &kq[3], &kq[4]);
    so_sanh("GOC_GON+cai+ro so GOC_GON", &kq[0], &kq[2]);
    println!("DO ngon_cai_cong_dat_truot_P={mat}");
    // tư thế nắm tay CŨ (chỉ cổng P)
    xuong_do_da::tu_the_chuan::voi_nam_tay_cu(|| {
        let p: Vec<KetQuaCong> = [(gg, None), (gg, Some(de))].iter().map(|(c, u)| so::chay(&dung(&nvp, *c, *u), CapCong::P)).collect();
        for (t, k) in ["cu_GOC_GON", "cu_GOC_GON+cai"].iter().zip(&p) {
            println!("[{t}] P {}/67 · nắm {}/30", so::dat(k, None), so::dat(k, Some("nam_tay")));
            println!("DO {t}_P={}", so::dat(k, None));
            println!("DO {t}_nam={}", so::dat(k, Some("nam_tay")));
            so::in_o(t, k, &THEO_DOI);
        }
        let (mat, duoc, te) = so::so(&p[0], &p[1]);
        println!("--- tư thế cũ, cổng P: đạt→trượt {mat}, trượt→đạt {duoc}, tệ > 5 %: {}", te.len());
        println!("DO cu_P_dat_truot={mat}");
        te.iter().for_each(|s| println!("    {s}"));
    });
}
