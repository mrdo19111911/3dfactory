//! Xuất lưới từng LỚP áo để đo chồng lấn giữa các mảnh (lượt 2, 2026-12-16): mỗi bộ ghi lưới tệp gốc, lưới đã mặc ở dáng
//! nghỉ và lưới ở 6 tư thế theo ĐÚNG đường mặc định của app (LBS `manh.da`, mảnh cứng bám xương `AoNhanh::cach`).
//! Ra `<XUONG_DO_LOP>/<bộ>.json` + `.bin` (f32/u32 liền nhau). Đo bằng `kiem/anh_moi/…/dot6/ao2/do_lop.py`.
//! Chạy: `XUONG_DO_LOP=<thư mục> cargo test --profile thu --offline -p xuong-vai --test do_lop_ao -- --ignored`.

mod chung_that;
mod chung_vua;

use chung_that::kho::KhoThat;
use chung_that::tu_the::than_va_ma_tran;
use chung_vua::mac;
use std::path::{Path, PathBuf};
use xuong_vai::ao_nhanh::{AoNhanh, CachDi};
use xuong_vai::kieu::{Da, Vec3};
use xuong_vai::mac_nghi::mac_nghi_co_da;

/// Tệp nhị phân + mục lục (tên, số phần tử, kiểu).
#[derive(Default)]
struct Ghi {
    b: Vec<u8>,
    muc: Vec<serde_json::Value>,
}

impl Ghi {
    fn diem(&mut self, ten: String, d: &[Vec3]) {
        self.muc.push(serde_json::json!([ten, self.b.len(), d.len(), "f"]));
        d.iter().for_each(|p| [p.x, p.y, p.z].iter().for_each(|x| self.b.extend(x.to_le_bytes())));
    }
    fn tam(&mut self, ten: String, t: &[[u32; 3]]) {
        self.muc.push(serde_json::json!([ten, self.b.len(), t.len(), "u"]));
        t.iter().flatten().for_each(|x| self.b.extend(x.to_le_bytes()));
    }
    fn luu(&self, p: &Path, bo_sung: serde_json::Value) {
        std::fs::write(p.with_extension("bin"), &self.b).expect("ghi bin");
        std::fs::write(p.with_extension("json"), serde_json::json!({ "muc": self.muc, "them": bo_sung }).to_string()).expect("ghi json");
    }
}

#[test]
#[ignore = "xuất lưới đo chồng lấn giữa các lớp áo"]
fn do_lop_ao() {
    let ra = PathBuf::from(std::env::var("XUONG_DO_LOP").expect("đặt XUONG_DO_LOP"));
    std::fs::create_dir_all(&ra).expect("tạo thư mục");
    let t = chung_that::than_bat_buoc();
    let than = mac(&t.nv);
    let mut g = Ghi::default();
    g.tam("tam".into(), than.tam);
    g.diem("nghi".into(), than.dinh);
    let mut tt = Vec::new();
    for (ten, p) in &t.tu_the {
        let (mut d, mut mt) = (Vec::new(), Vec::new());
        than_va_ma_tran(&t.nv, p, &mut d, &mut mt);
        g.diem(ten.clone(), &d);
        tt.push((ten.clone(), mt));
    }
    g.luu(&ra.join("than"), serde_json::json!(tt.iter().map(|x| &x.0).collect::<Vec<_>>()));
    let kho = KhoThat::mo();
    for b in ["do_chien", "bo_cong_so"] {
        let (bo, cao) = kho.nap(b).expect("nạp bộ");
        let tho = bo.clone();
        let t0 = std::time::Instant::now();
        let (moi, hong) = mac_nghi_co_da(bo, &than, &t.kc, cao);
        println!("{b}: mặc {:.2} s, loại {hong:?}", t0.elapsed().as_secs_f32());
        let ao = AoNhanh::moi(&moi, &than);
        let mut g = Ghi::default();
        let mut mo_ta = Vec::new();
        for (k, m) in tho.manh.iter().enumerate() {
            g.diem(format!("tho{k}"), &m.dinh);
            g.tam(format!("tho_tam{k}"), &m.tam);
        }
        for (k, (m, c)) in moi.manh.iter().zip(&ao.cach).enumerate() {
            g.tam(format!("tam{k}"), &m.tam);
            g.diem(format!("nghi{k}"), &m.dinh);
            let da: Option<&Da> = match c {
                CachDi::Da => m.da.as_ref(),
                CachDi::Cung { da, .. } => Some(da),
            };
            for (ten, mt) in &tt {
                let mut r = Vec::new();
                xuong_kieu::kieu::lbs_dinh(&m.dinh, da.expect("da mảnh"), mt, &mut r);
                g.diem(format!("{ten}{k}"), &r);
            }
            mo_ta.push(serde_json::json!({ "ten": m.ten, "loai": m.loai.ten(), "lop": m.lop.ten(), "vl": m.vat_lieu }));
        }
        let vl: Vec<_> = moi.vat_lieu.iter().map(|v| serde_json::json!({ "ten": v.ten })).collect();
        g.luu(&ra.join(b), serde_json::json!({ "manh": mo_ta, "tho": tho.manh.iter().map(|m| &m.ten).collect::<Vec<_>>(), "vl": vl }));
    }
}

/// Như trên cho các DÁNG NGƯỜI khác (đường kéo thanh của app: mặc ở dáng gốc rồi `theo_dang`), tên dáng thay tên tư thế.
#[test]
#[ignore = "xuất lưới đo chồng lấn giữa các lớp áo khi đổi dáng"]
fn do_lop_dang() {
    use xuong_kieu::kieu::{MayHinhNguoi, NhanVat, TuyChonDung};
    use xuong_nguon::{doc_ncm, kieu::MayHinh};
    use xuong_va_cham::kc_hop::KcHop;
    let ra = PathBuf::from(std::env::var("XUONG_DO_LOP").expect("đặt XUONG_DO_LOP"));
    std::fs::create_dir_all(&ra).expect("tạo thư mục");
    let mut may = MayHinh::moi(std::sync::Arc::new(doc_ncm::nap(&doc_ncm::tep_mac_dinh(&chung_vua::goc_du_an())).expect("nạp Antonia")));
    let dang: [(&str, &[&str], f32); 5] = [
        ("nghi", &[], 0.0), ("eohong", &["Waist narrow", "Hip wide"], 1.0), ("eohong2", &["Waist narrow", "Hip wide"], 2.0),
        ("mum2", &["Chubby"], 2.0), ("chan", &["MR dai dui L", "MR dai dui R", "MR dai cang chan L", "MR dai cang chan R"], 1.0),
    ];
    let tho: Vec<(&str, f32, NhanVat)> = dang.iter().map(|&(nhan, ten, f)| {
        for k in 0..may.thanh().len() {
            let t = may.thanh()[k].clone();
            MayHinhNguoi::dat_thanh(&mut may, k, if ten.contains(&t.ten.as_str()) { t.lon_nhat } else { t.mac_dinh });
        }
        (nhan, f, may.dung_nhan_vat(&TuyChonDung::default()).expect("dựng"))
    }).collect();
    // `dung_nhan_vat` kẹp ở mức thường: kéo vượt mức (f > 1) = nhân độ dời của mức thường (dáng cộng tuyến tính).
    let d0 = tho[0].2.dinh.clone();
    let nguoi: Vec<(&str, NhanVat)> = tho.into_iter().map(|(n, f, mut nv)| {
        nv.dinh.iter_mut().zip(&d0).for_each(|(p, g)| *p = *g + f.max(1.0) * (*p - *g));
        (n, nv)
    }).collect();
    let goc = &nguoi[0].1;
    let mut g = Ghi::default();
    g.tam("tam".into(), &goc.tam);
    nguoi.iter().for_each(|(n, nv)| g.diem((*n).into(), &nv.dinh));
    g.luu(&ra.join("than"), serde_json::json!([]));
    let kho = KhoThat::mo();
    for b in ["do_chien", "bo_cong_so"] {
        let (bo, cao) = kho.nap(b).expect("nạp bộ");
        let kc = KcHop::moi(&goc.dinh, &goc.tam, 1e-6);
        let moi = mac_nghi_co_da(bo, &mac(goc), &kc, cao).0;
        let mut g = Ghi::default();
        moi.manh.iter().enumerate().for_each(|(k, m)| g.tam(format!("tam{k}"), &m.tam));
        for (n, nv) in &nguoi {
            let (mut d, kc) = (moi.clone(), KcHop::moi(&nv.dinh, &nv.tam, 1e-6));
            let t0 = std::time::Instant::now();
            if *n != "nghi" { xuong_vai::theo_dang::theo_dang(&mut d, &goc.dinh, &nv.dinh, &kc); }
            println!("{b} {n}: theo dáng {} ms", t0.elapsed().as_millis());
            d.manh.iter().enumerate().for_each(|(k, m)| g.diem(format!("{n}{k}"), &m.dinh));
        }
        g.luu(&ra.join(b), serde_json::json!({ "manh": moi.manh.iter().map(|m| serde_json::json!({ "ten": m.ten })).collect::<Vec<_>>() }));
    }
}
