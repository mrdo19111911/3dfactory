//! KIỂM ĐỘC LẬP DA-4.1/4.2: hình sửa ở tư thế NGOÀI tập mẫu (so TẮT/BẬT theo ô, ngưỡng P của bảng A theo tư thế mẫu
//! gần nhất), CoR thuần làm đích (đúng chữ kế hoạch), và một dáng cực trị (luật chung).
//! Chạy: `cargo test -p xuong-hinh-sua --release --test kiem_da_4_ngoai_mau -- --ignored --nocapture --test-threads=1`.

#[path = "kiem_da_4_ngoai_mau/nap.rs"]
mod nap;
#[path = "kiem_da_4_ngoai_mau/tu_the.rs"]
mod tu_the;

use tu_the::{dung, Phan};
use xuong_do_da::cong::{ban_kinh_vung::ti_le_co, cat::cat_nhan_vat, chay_cong_k, chuan_bi_vung, do_mot_o, gan_tu_the, CauHinhCong};
use xuong_do_da::kieu::{CapCong, ChiSo, KetQuaCong};
use xuong_do_da::nen_o::{nguong_o_voi, BoNen};
use xuong_do_da::nguong::{kiem, nhan_mm};
use xuong_do_da::tu_the_chuan::{bo_17, TuTheChuan};
use xuong_hinh_sua::dich::{dung_dich, CauHinhDich};
use xuong_hinh_sua::kieu::*;
use xuong_hinh_sua::phong::mat_na;
use xuong_hinh_sua::sinh::sinh;
use xuong_hinh_sua::GanHinhSua;
use xuong_phu::kieu::XuongPhu;

struct Co {
    nvk: NhanVat,
    phu: Vec<Box<dyn XuongPhu>>,
    bo: BoHinhSua,
}

fn lbs(nv: &NhanVat) -> Box<dyn GanDa> {
    let mut g = xuong_da::kieu::tao(xuong_da::kieu::CachGan::Lbs);
    g.chuan_bi(nv);
    g
}

fn them_phu(nv: &NhanVat) -> NhanVat {
    xuong_phu::cau_hinh::them_mac_dinh(nv).expect("xương phụ mặc định")
}

/// Nhân vật + hình sửa dựng như tác giả (đích theo ô, 17 tư thế chuẩn, k = 6).
fn dung_co(nv: &NhanVat) -> Co {
    let nvk = cat_nhan_vat(&them_phu(nv), CauHinhCong::default().k);
    let phu = xuong_phu::chuoi::mac_dinh();
    let kq = dung_dich(&nvk, &phu, &CauHinhDich::default()).expect("chọn đích");
    let (bo, _) = sinh(&nvk, &kq.mau).expect("sinh hình");
    println!("DO dich_dat_truoc={} DO dich_dat_sau={} DO so_o={} DO so_hinh={}", kq.dat_truoc, kq.dat_sau, kq.so_o, bo.so_hinh());
    Co { nvk, phu, bo }
}

fn antonia_co() -> Co {
    dung_co(&nap::nap_nv("lbs_antonia", "antonia").expect("golden Antonia"))
}

/// Chỉ số một ô cho một bộ gắn: (tên vùng, chỉ số, trượt P theo ngưỡng của tư thế chuẩn gần nhất).
fn do_tu_the(co: &Co, gan: &dyn GanDa, t: &TuTheChuan, nguong: &[(&str, &str)]) -> Vec<(String, ChiSo, Vec<String>)> {
    let nv = &co.nvk;
    let (x, tg, m) = gan_tu_the(nv, gan, &co.phu, t).expect("đặt tư thế");
    let s = ti_le_co(&nv.dinh);
    t.vung
        .iter()
        .map(|v| {
            let vrm = nv.khung.vrm_cua(v.xuong).map(|t| t.ten().to_lowercase()).unwrap_or_default();
            let tt = nguong.iter().find(|(k, _)| vrm.contains(k)).expect("thiếu luật ngưỡng").1;
            let ng = nhan_mm(&nguong_o_voi(BoNen::V5, tt, "", CapCong::P), s);
            let cs = do_mot_o(nv, &chuan_bi_vung(nv, v), &m, &tg, &x);
            (nv.khung.xuong[v.xuong].ten.clone(), cs.clone(), kiem(&cs, &ng))
        })
        .collect()
}

/// Tệ đi > 5 % (có sàn đo): V lệch 1, các số đếm, lồi mm.
fn te_di(a: &ChiSo, b: &ChiSo) -> Vec<String> {
    let mut r = Vec::new();
    let dv = |c: &ChiSo| (c.v_v0 - 1.0).abs();
    if dv(b) > dv(a) * 1.05 + 0.001 {
        r.push(format!("V {:.3}->{:.3}", a.v_v0, b.v_v0));
    }
    for (n, x, y) in [("lat", a.lat, b.lat), ("xuyen", a.xuyen_them, b.xuyen_them), ("nep", a.nep_moi, b.nep_moi), ("gian2", a.gian2, b.gian2), ("bep", a.bep05, b.bep05)] {
        if y as f64 > x as f64 * 1.05 && y > x {
            r.push(format!("{n} {x}->{y}"));
        }
    }
    if b.loi_mm > a.loi_mm * 1.05 + 0.1 {
        r.push(format!("loi {:.1}->{:.1}", a.loi_mm, b.loi_mm));
    }
    r
}

struct Ca {
    ten: &'static str,
    phan: Vec<Phan>,
    nguong: Vec<(&'static str, &'static str)>,
    trong_mau: bool,
}

fn cac_ca() -> Vec<Ca> {
    use Phan::*;
    let ca = |ten, phan, nguong, trong_mau| Ca { ten, phan, nguong, trong_mau };
    vec![
        ca("[mau] khuyu 90", vec![Khuyu(90.0)], vec![("", "khuyu_90")], true),
        ca("[mau] vai 90", vec![Vai(90.0)], vec![("", "vai_90")], true),
        ca("[mau] goi 120", vec![Goi(120.0)], vec![("", "goi_120")], true),
        ca("khuyu 100", vec![Khuyu(100.0)], vec![("", "khuyu_90")], false),
        ca("khuyu 130", vec![Khuyu(130.0)], vec![("", "khuyu_120")], false),
        ca("vai 60", vec![Vai(60.0)], vec![("", "vai_90")], false),
        ca("vai 120", vec![Vai(120.0)], vec![("", "vai_150")], false),
        ca("goi 90", vec![Goi(90.0)], vec![("", "goi_120")], false),
        ca("co ngua 20", vec![CoNgua(20.0)], vec![("", "co_ngua_40")], false),
        ca("khuyu 100 + vai 60", vec![Khuyu(100.0), Vai(60.0)], vec![("lowerarm", "khuyu_90"), ("upperarm", "vai_90")], false),
        ca("ngoi xom nua + khuyu 90", vec![Hang(60.0), Goi(80.0), CoChan(15.0), Khuyu(90.0)], vec![("lowerarm", "khuyu_90"), ("upperleg", "hang_90"), ("lowerleg", "goi_120"), ("foot", "ngoi_xom")], false),
    ]
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture --test-threads=1"]
fn ngoai_mau_tat_bat() {
    let co = &antonia_co();
    let bat: Box<dyn GanDa> = Box::new(GanHinhSua::moi(lbs(&co.nvk), co.bo.clone(), &co.nvk));
    let tat = lbs(&co.nvk);
    let (mut xau_ngoai, mut xau_mau, mut tong) = (0, 0, [(0usize, 0usize, 0usize); 2]);
    println!("| ca | ô | đạt TẮT | đạt BẬT |\n|---|---|---|---|");
    for c in cac_ca() {
        let t = dung(&co.nvk, c.ten, &c.phan);
        let (a, b) = (do_tu_the(co, tat.as_ref(), &t, &c.nguong), do_tu_the(co, bat.as_ref(), &t, &c.nguong));
        let (da, db) = (a.iter().filter(|o| o.2.is_empty()).count(), b.iter().filter(|o| o.2.is_empty()).count());
        println!("| {} | {} | {da} | {db} |", c.ten, a.len());
        println!("DO ca={} o={} tat={da} bat={db}", c.ten, a.len());
        for (x, y) in a.iter().zip(&b) {
            let (p, q) = (&x.1, &y.1);
            println!(
                "  {:<22} TẮT V {:.3} lat {} xuy {} nep {} gi2 {} bep {} loi {:.1} {:?} | BẬT V {:.3} lat {} xuy {} nep {} gi2 {} bep {} loi {:.1} {:?}",
                x.0, p.v_v0, p.lat, p.xuyen_them, p.nep_moi, p.gian2, p.bep05, p.loi_mm, x.2, q.v_v0, q.lat, q.xuyen_them, q.nep_moi, q.gian2, q.bep05, q.loi_mm, y.2
            );
            let mut xau = te_di(p, q);
            if x.2.is_empty() && !y.2.is_empty() {
                xau.push("ĐẠT->TRƯỢT".into());
            }
            if !xau.is_empty() {
                println!("  !! XẤU HƠN {} ({}): {xau:?}", x.0, c.ten);
                if c.trong_mau { xau_mau += 1 } else { xau_ngoai += 1 }
            }
        }
        let k = usize::from(!c.trong_mau);
        tong[k] = (tong[k].0 + a.len(), tong[k].1 + da, tong[k].2 + db);
    }
    println!("DO mau_o={} tat={} bat={} | ngoai_mau_o={} tat={} bat={}", tong[0].0, tong[0].1, tong[0].2, tong[1].0, tong[1].1, tong[1].2);
    println!("DO o_xau_hon_trong_mau={xau_mau} DO o_xau_hon_ngoai_mau={xau_ngoai}");
}

/// Đích = CoR thuần (+ phụ) trên mặt nạ mềm của MỌI ô (đúng chữ kế hoạch), không chọn theo cổng.
fn bo_cor_thuan(nvk: &NhanVat, phu: &[Box<dyn XuongPhu>]) -> Result<BoHinhSua, LoiHinhSua> {
    let mut cor = xuong_da::kieu::GanCor { so_luong: 8, ..Default::default() };
    cor.chuan_bi(nvk);
    let l = lbs(nvk);
    let mut mau = Vec::new();
    for t in bo_17(nvk).expect("17 tư thế") {
        let (mut y, _, m) = gan_tu_the(nvk, l.as_ref(), phu, &t).expect("lbs");
        let c = gan_tu_the(nvk, &cor, phu, &t).expect("cor").0;
        let mut ms = MauSua { ten: t.ten.clone(), ma_tran_da: m, sua: Vec::new() };
        for v in &t.vung {
            let (mut cs, mut ds) = (Vec::new(), Vec::new());
            for (i, w) in mat_na(nvk, v, CauHinhDich::default().mo) {
                let d = (c[i as usize] - y[i as usize]) * w;
                if d.length() > 1e-7 {
                    cs.push(i);
                    ds.push(d);
                    y[i as usize] += d;
                }
            }
            ms.sua.push((v.xuong, cs, ds));
        }
        mau.push(ms);
    }
    sinh(nvk, &mau).map(|r| r.0)
}

fn dem(k: &KetQuaCong) -> usize {
    k.o.iter().filter(|o| o.truot.is_empty()).count()
}

fn cong_p(nv: &NhanVat, bo: Option<BoHinhSua>) -> KetQuaCong {
    let phu = xuong_phu::chuoi::mac_dinh();
    let tao = |nvk: &NhanVat| -> Box<dyn GanDa> {
        match &bo {
            Some(b) => Box::new(GanHinhSua::moi(lbs(nvk), b.clone(), nvk)),
            None => lbs(nvk),
        }
    };
    chay_cong_k(&them_phu(nv), &tao, &phu, CapCong::P, &CauHinhCong::default())
}

#[test]
#[ignore = "nặng"]
fn cor_thuan_cong_p() {
    let nv = nap::nap_nv("lbs_antonia", "antonia").expect("golden");
    let co = antonia_co();
    let tat = cong_p(&nv, None);
    let bo = bo_cor_thuan(&co.nvk, &co.phu);
    let cor = bo.as_ref().ok().map(|b| cong_p(&nv, Some(b.clone())));
    let tac_gia = cong_p(&nv, Some(co.bo.clone()));
    println!("DO cor_thuan_sinh={:?}", bo.as_ref().map(|b| (b.so_hinh(), b.hinh_moi_khop_max())).map_err(|e| e.to_string()));
    println!("DO p_tat={} DO p_tac_gia={} DO p_cor_thuan={:?}", dem(&tat), dem(&tac_gia), cor.as_ref().map(dem));
    if let Some(k) = &cor {
        println!("DO cor_lech_tp_mm={} DO cor_v_than={} DO cor_chung_truot={:?}", k.lech_trai_phai_mm, k.the_tich_than, k.chung.truot);
    }
}

#[test]
#[ignore = "nặng"]
fn cuc_tri_1_cong_p() {
    let Some(nv) = nap::nap_nv("dang_cuc_tri_1", "cuc_tri_1") else { return println!("DO cuc_tri_1=THIEU_GOLDEN") };
    let co = dung_co(&nv);
    let (tat, bat) = (cong_p(&nv, None), cong_p(&nv, Some(co.bo.clone())));
    println!("DO cuc_tri_1 p_tat={} p_bat={} lech_tp_tat={} lech_tp_bat={} vthan_tat={} vthan_bat={}", dem(&tat), dem(&bat), tat.lech_trai_phai_mm, bat.lech_trai_phai_mm, tat.the_tich_than, bat.the_tich_than);
}

/// Thử phá (DA-4.1): đo lại đúng chỉ số của test tác giả (lệch RBF tại mẫu; kích khi vặn/lắc) sau khi cố ý làm hỏng
/// dữ liệu — chỉ số phải nhảy vọt, tức oracle của tác giả bắt được lỗi.
#[test]
fn pha_thu_rbf_va_kich() {
    use xuong_hinh_sua::gia::{ma_tran_gap, nv_gia, tam_gia, xuong};
    use xuong_hinh_sua::kich::{do_lon, khop_lai, kich_mot};
    let lech = |r: &Rbf, tam: &[[f64; 3]]| {
        let mut w = vec![0.0; r.so_hinh];
        let mut m = 0.0f64;
        for (k, x) in tam.iter().enumerate() {
            r.trong_so(x, &mut w);
            for (i, wi) in w.iter().enumerate() {
                m = m.max((wi - f64::from(k == i + 1)).abs());
            }
        }
        m
    };
    let tam = tam_gia(8);
    let r = Rbf::dung(tam.clone(), None).unwrap();
    let (tot, mut hong, mut doi_mau) = (lech(&r, &tam), r.clone(), tam.clone());
    hong.he_so[5] += 1e-3;
    let sai = lech(&hong, &tam);
    doi_mau[3][0] += 0.01;
    println!("DO pha_rbf_tot={tot:e} pha_rbf_doi_he_so={sai:e} pha_rbf_doi_mau={:e}", lech(&r, &doi_mau));
    assert!(tot <= 1e-9 && sai > 1e-6 && lech(&r, &doi_mau) > 1e-6, "oracle RBF không bắt lỗi");
    let nv = nv_gia();
    let kh = khop_lai(&nv.khung).into_iter().find(|k| k.xuong == xuong(&nv, "cang_tay")).unwrap();
    let x0 = kich_mot(&ma_tran_gap(&nv, 75.0, 0.0), &kh);
    let van = kich_mot(&ma_tran_gap(&nv, 75.0, 60.0), &kh);
    let lac = kich_mot(&ma_tran_gap(&nv, 80.0, 0.0), &kh);
    let d = |a: &[f64; 3], b: &[f64; 3]| do_lon(&[a[0] - b[0], a[1] - b[1], a[2] - b[2]]);
    println!("DO pha_kich_van={:e} pha_kich_them_lac_5do={:e}", d(&x0, &van), d(&x0, &lac));
    assert!(d(&x0, &van) < 1e-5 && d(&x0, &lac) > 0.05, "kích: vặn không đổi, thêm lắc phải đổi");
}
