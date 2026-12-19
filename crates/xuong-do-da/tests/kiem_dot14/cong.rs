//! (1)(4)(5)(7) Bảng P /67, nắm tay /30, N /67 trên cổng hiện tại cho các cấu hình; P bảng Cũ vs Mới; thước kề cũ vs mới.
use super::cfg::*;
use xuong_do_da::cong::vung_ke::voi_thuoc_ke_cu;
use xuong_do_da::kieu::*;
use xuong_do_da::nguong::BangP;
use xuong_kieu::kieu::NhanVat;

fn cau_hinh(chon: &str) -> Vec<(String, NhanVat)> {
    let app = mac_dinh();
    let mut ds: Vec<(String, NhanVat)> = Vec::new();
    let g = ngon(&app, false);
    let gc = ngon(&app, true);
    for t in chon.split(',') {
        let nv = match t {
            "A" => app.clone(),
            "B" => g.clone(),
            "C" => gc.clone(),
            "D" => co_ngua(&app),
            "E" => co_ngua(&g),
            "F" => co_ngua(&gc),
            "G20" => xuong_phu::cau_hinh_20::them_theo_20(&crate::chung_cong::antonia(), &xuong_phu::cau_hinh_20::DE_XUAT_20).expect("20"),
            "GOC" => xuong_phu::ngon::goc4::them_vao(&app, &xuong_phu::ngon::goc4::CauHinhGoc4::DE_XUAT_GOC).expect("goc4"),
            x => panic!("cấu hình lạ {x}"),
        };
        let ten = match t {
            "A" => "A mặc định", "B" => "B +GOC_GON", "C" => "C +GOC_GON+CAI", "D" => "D mặc định+CO", "E" => "E GOC_GON+CO",
            "F" => "F GOC_GON+CAI+CO", "G20" => "G mặc định+DE_XUAT_20", _ => "H GOC_GON+DE_XUAT_GOC",
        };
        ds.push((ten.into(), nv));
    }
    ds
}

fn bep_ngoi_xom(kq: &KetQuaCong) -> String {
    let v: Vec<String> = kq.o.iter().filter(|o| o.tu_the == "ngoi_xom" && o.chi_so.bep05 > 20).map(|o| format!("{}:bep{}/lat{}", o.vung, o.chi_so.bep05, o.chi_so.lat)).collect();
    v.join(" ")
}

/// Chạy: `K_CH=A,B,C,...` (mặc định A,B,C,D,E,F); `K_KECU=1` thêm hàng P với thước kề cũ.
#[test]
#[ignore = "nặng"]
fn k7_bang() {
    let chon = std::env::var("K_CH").unwrap_or_else(|_| "A,B,C,D,E,F".into());
    let ke_cu = std::env::var("K_KECU").is_ok();
    let moc_n = chay(&mac_dinh(), CapCong::N);
    for (ten, nv) in cau_hinh(&chon) {
        let t = std::time::Instant::now();
        let (p, n) = (chay(&nv, CapCong::P), chay(&nv, CapCong::N));
        let (pc, pm) = (dat_bang(&nv, &p, BangP::Cu), dat_bang(&nv, &p, BangP::Moi));
        assert_eq!(pm, dat(&p), "bảng Mới tính lại ≠ cổng");
        let (tc, tm) = (truot_bang(&nv, &p, BangP::Cu), truot_bang(&nv, &p, BangP::Moi));
        let mat = tc.iter().zip(&tm).filter(|(a, b)| a.2.is_empty() && !b.2.is_empty()).count();
        let nt = |k: &KetQuaCong| nam_tay_dat(k);
        let ntc = tc.iter().filter(|x| x.0 == "nam_tay" && x.2.is_empty()).count();
        println!("DO [{ten}] P cũ {pc}/67 → mới {pm}/67 (ô đạt→trượt khi siết: {mat}) · nắm tay P cũ {ntc}/30 mới {}/30 · N {}/67 · chung P {:?} N {:?} · {:.0}s",
                 nt(&p).0, dat(&n), p.chung.truot, n.chung.truot, t.elapsed().as_secs_f64());
        let moi_dat: Vec<String> = tm.iter().zip(&tc).filter(|(m, c)| c.2.is_empty() != m.2.is_empty()).map(|(m, _)| format!("{}/{}", m.0, m.1)).collect();
        println!("DO [{ten}] ô đổi trạng thái cũ→mới: {moi_dat:?}");
        let n_mat: Vec<String> = n.o.iter().zip(&moc_n.o).filter(|(a, b)| b.truot.is_empty() && !a.truot.is_empty()).map(|(a, _)| format!("{}/{}{:?}", a.tu_the, a.vung, a.truot)).collect();
        println!("DO [{ten}] N: ô đạt→trượt so với mặc định: {n_mat:?}");
        println!("DO [{ten}] ngồi xổm đùi: {}", bep_ngoi_xom(&p));
        if ke_cu {
            let pk = voi_thuoc_ke_cu(|| chay(&nv, CapCong::P));
            println!("DO [{ten}] THƯỚC KỀ CŨ: P cũ {}/67 mới {}/67", dat_bang(&nv, &pk, BangP::Cu), dat(&pk));
        }
        for o in p.o.iter().filter(|o| !o.truot.is_empty()) {
            println!("DO   [{ten}] trượt {}/{} : {}", o.tu_the, o.vung, thieu(o));
        }
    }
}
