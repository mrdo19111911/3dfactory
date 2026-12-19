//! DA-3.2: họ xương + tam giác/đỉnh của đoạn [tu, den] chọn ở tư thế nghỉ.
//! Giả: khung tự dựng có xương phụ, ống giả `xuong_kieu` (không cần file). Đáp án: `vang/da/do_*.npz`.

mod chung_vung;

use xuong_do_da::vung::*;
use xuong_kieu::kieu::*;

fn x(ten: &str, cha: Option<usize>, lop: LopXuong) -> Xuong {
    Xuong { ten: ten.into(), cha, nghi: Mat4::IDENTITY, dai: 1.0, lop }
}

#[test]
fn ho_khung_gia() {
    use LopXuong::*;
    // 0 goc; 1 phu_truoc (con goc, trước i); 2 canh; 3 cang; 4 tay; 5 xoan_canh (con goc, sau i); 6 dui (con goc)
    let k = BoKhung::moi(
        vec![x("goc", None, Chinh), x("phu_truoc", Some(0), Sua), x("canh", Some(0), Chinh), x("cang", Some(2), Chinh),
             x("tay", Some(3), Chinh), x("xoan_canh", Some(0), Xoan), x("dui", Some(0), Chinh), x("con_xoan", Some(5), Mem)],
        vec![],
    )
    .unwrap();
    let h = ho(&k, 2);
    // i, con cháu, cha, xương phụ con của cha nằm SAU i (+ con của nó); phụ nằm trước i và xương chính anh em bị loại.
    assert_eq!(h, vec![true, false, true, true, true, true, false, true]);
    assert_eq!(ho(&k, 0), vec![true; 8]);
    assert_eq!(ho(&k, 4), vec![false, false, false, true, true, false, false, false]);
}

#[test]
fn doan_ong_gia() {
    let nv = gia::nhan_vat_gia(12, 25);
    let i = nv.khung.vi_tri("cang_tay").unwrap();
    let t = doc_truc(&nv, i, &nv.dinh);
    let dv = dinh_doan(&nv, i, 0.0, 1.0);
    let hd = dinh_ho(&nv, i);
    assert!(!dv.is_empty());
    for (k, &tk) in t.iter().enumerate() {
        let trong = (0.0..=1.0).contains(&tk) && hd[k];
        assert_eq!(trong, dv.contains(&(k as u32)), "đỉnh {k} t={tk}");
    }
    let tam = tam_doan(&nv, i, 0.0, 1.0);
    let dem = nv.tam.iter().filter(|tg| tg.iter().all(|v| dv.contains(v))).count();
    assert_eq!(tam.len(), dem);
    assert!(tam.len() >= 12 * 2 * 8, "{}", tam.len());
    // t của đỉnh ở x = khuỷu ≈ 0, ở x = cổ tay ≈ 1
    let p = |xx: f32| doc_truc(&nv, i, &[Vec3::new(xx, 1.2, 0.0)])[0];
    assert!(p(gia_kieu::KHUYU).abs() < 1e-5 && (p(gia_kieu::CO_TAY) - 1.0).abs() < 1e-5);
}

#[test]
fn khung_rong_khong_panic() {
    let k = BoKhung::moi(vec![], vec![]).unwrap();
    assert!(ho(&k, 0).is_empty());
    let mut nv = gia::nhan_vat_gia(4, 5);
    nv.khung = k;
    let t = doc_truc(&nv, 0, &nv.dinh);
    assert_eq!(t.len(), nv.dinh.len());
    assert!(t.iter().all(|v| v.is_nan()));
    assert!(dinh_doan(&nv, 0, 0.0, 1.0).is_empty() && tam_doan(&nv, 0, 0.0, 1.0).is_empty());
}

mod gia_kieu {
    pub const KHUYU: f32 = 0.30;
    pub const CO_TAY: f32 = 0.55;
}

fn so_vang(b: &str) {
    let mut so_vung = 0;
    let mut sai = Vec::new();
    for tep in chung_vung::tat_ca() {
        let bt = chung_vung::lay(tep, b);
        for c in &bt.vung {
            let ra = tam_doan(&bt.nv, c.xuong, c.tu, c.den);
            so_vung += 1;
            if ra != c.tam {
                let thua = ra.iter().filter(|k| !c.tam.contains(k)).count();
                let thieu = c.tam.iter().filter(|k| !ra.contains(k)).count();
                sai.push(format!("{}/{}: {} tg (vàng {}), thừa {thua}, thiếu {thieu}", tep.ten, c.ten, ra.len(), c.tam.len()));
            }
        }
    }
    println!("{b}: {} file, {so_vung} vùng, {} vùng lệch tập tam giác", chung_vung::TEP.len(), sai.len());
    assert!(so_vung > 0, "không có vùng nào");
    assert!(sai.is_empty(), "lệch:\n{}", sai.join("\n"));
}

#[test]
fn vang_tat_tap_tam_giac() {
    so_vang("tat");
}

/// Biến thể có xương phụ: đáp án TẠM (Python đang sửa xương phụ).
#[test]
fn tam_vang_bat_tap_tam_giac() {
    so_vang("bat");
}
