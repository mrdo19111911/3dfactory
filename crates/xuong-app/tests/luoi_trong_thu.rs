//! [ĐIỀU TRA 1812g, chỉ thử] Bản của chup_toc.rs có biến LT_CHE đổi MỘT yếu tố: kênh alpha của ảnh tóc (nhi | san:N | vang). Chụp ẩn từng kiểu tóc trên đầu Antonia (không cửa sổ): `cargo test --release --offline -p xuong-app --test chup_toc -- --ignored`.
//! Biến môi trường: `TOC_RA` = thư mục ra, `TOC_KIEU` = lọc id (chứa một trong các chuỗi cách nhau dấu phẩy; gồm cả kiểu của
//! danh mục tóc tệp `toc_tep::duong`), `TOC_MAU` = "r,g,b" tuyến tính, `TOC_MUC` = mức đậm nhạt 0..1.
//! `TOC_NANG_MM` = mức thanh "Chân tóc" (mm, vắng: 0).
//! `TOC_GOC` = góc chụp cách nhau dấu phẩy trong truoc,cheo,ben,sau,tren (vắng: cả 5).
//! Chỉ vẽ đầu + cổ + bờ vai: bỏ tam giác dưới ngang xương đòn (đầu xương LeftShoulder − 2 cm) và ngoài |x| = 0,2 m (tay).
use std::path::{Path, PathBuf};
use xuong_app::ghep::toc_that::{hop_dau, KhoTocThat};
use xuong_app::kieu_ghep::KhoToc;
use xuong_app::ngoai_hinh::NgoaiHinh;
use xuong_kieu::kieu::{NhanVat, TenVrm, TuyChonDung, Vec3};
use xuong_ve::kieu::*;

struct Canh1 {
    luoi: Vec<(LuoiVe, VatLieu)>,
    anh: Option<AnhRgba8>,
    vat: Vec<VatVe>,
    den: Vec<Den>,
    hop: (Vec3, Vec3),
}

impl UngDung for Canh1 {
    fn giao_dien(&mut self, _: &egui::Context) {}
    fn tieu_de(&self) -> String {
        "toc".into()
    }
    fn khung(&mut self, _: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        if self.vat.is_empty() {
            let anh = self.anh.as_ref().map(|a| bv.tai_anh(a));
            for (l, vl) in &self.luoi {
                let mut vl = vl.clone();
                if let VatLieu::Toc(t) = &mut vl {
                    t.anh_alpha = anh;
                }
                self.vat.push(VatVe { luoi: bv.tai_luoi(l), vat_lieu: vl, hien: true, ma_chon: 0 });
            }
        }
        Canh { vat: &self.vat, den: &self.den, moi_truong: 0.0, nen: Nen::default(), san: false, doan: &[], gizmo: None, khung_day: false, lenh_cam: None, hop: self.hop, co_nguoi: 1.0 }
    }
}

fn bien(t: &str) -> Option<String> {
    std::env::var(t).ok()
}

fn than_tren(nv: &NhanVat, y: f32) -> LuoiVe {
    let mut phap = Vec::new();
    xuong_kieu::kieu::phap_tuyen(&nv.dinh, &nv.tam, &mut phap);
    // tay chữ T nằm ngang tầm vai: bỏ cả phần ngoài bờ vai (|x| > 0,2 m) để ảnh bên không bị tay che
    let tam = nv.tam.iter().copied().filter(|t| t.iter().all(|&i| nv.dinh[i as usize].y > y && nv.dinh[i as usize].x.abs() < 0.2)).collect();
    LuoiVe { vi_tri: nv.dinh.clone(), phap, uv: None, tam, dong: false }
}

#[test]
#[ignore = "chụp ảnh, cần dữ liệu thật + GPU"]
fn chup_luoi_trong() {
    let g = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let ra = PathBuf::from(bien("TOC_RA").expect("TOC_RA"));
    std::fs::create_dir_all(&ra).unwrap();
    let ncm = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&g)).expect("nạp Antonia");
    let nv = xuong_nguon::dung::tu_newcharmorph(&ncm, &xuong_nguon::kieu::ThamSo::default(), &TuyChonDung::default()).expect("dựng").nv;
    let hop = hop_dau(&nv).unwrap();
    let mut k = KhoTocThat::moi(g.clone());
    let mut n = NgoaiHinh::default();
    n.mau_toc = bien("TOC_MAU").map(|s| s.split(',').map(|x| x.parse().unwrap()).collect::<Vec<f32>>().try_into().unwrap());
    n.muc.toc = bien("TOC_MUC").map_or(n.muc.toc, |s| s.parse().unwrap());
    // danh mục tóc tệp: đưa cho kho (kho không tự đọc); bảng của kho = 2 cũ → danh mục → gói (mã `an` cũng chụp được qua TOC_KIEU)
    let dm = xuong_app::ghep::toc_tep::duong(&g).map(|p| xuong_app::ghep::toc_tep::doc_tep(&p).0).unwrap_or_default();
    *k.tep().expect("kho thật có kênh danh mục").write().unwrap() = dm;
    let ids = k.danh_muc().into_iter().map(|m| m.id);
    let cat = nv.khung.vrm_xuong(TenVrm::LeftShoulder).map_or(hop.0.y - 0.14, |i| nv.khung.dau(i).y - 0.02);
    println!("cắt thân ở y = {cat:.3} m (hộp đầu y {:.3}…{:.3})", hop.0.y, hop.1.y);
    let goc_chup = bien("TOC_GOC");
    for id in ids.filter(|id| bien("TOC_KIEU").is_none_or(|b| b.split(',').any(|x| id.contains(x)))) {
        let t0 = std::time::Instant::now();
        let mut l = k.dung(&id, &nv).expect("dựng tóc").remove(0);
        if let Some(mm) = bien("TOC_NANG_MM") {
            // thanh "Chân tóc" (mm) qua đúng đường app dùng (`nang_va_day`)
            xuong_app::ghep::toc_vai::nang_toc(std::slice::from_mut(&mut l), &nv, mm.parse().unwrap()).expect("nâng chân tóc");
        }
        println!("{}: {:?}, {} đỉnh, {} tam giác", id, t0.elapsed(), l.vi_tri.len(), l.tam.len());
        let a = k.anh(&id);
        let vl = VatLieu::Toc(xuong_app::canh::vl_toc(a.as_deref().map(|a| (0, a)), &n));
        if let Some(ai) = a.as_ref() {
            sua_luoi(&mut l, ai.anh.rong as f32, ai.anh.cao as f32);
        }
        mieng(&mut l);
        if let Some(r) = bien("LT_TRI_AN") {
            // "a-b": ẩn tam giác chỉ số a..=b (theo thứ tự tệp)
            let (a, b) = r.split_once('-').map(|(x, y)| (x.parse::<usize>().unwrap(), y.parse::<usize>().unwrap())).unwrap();
            let mut k = 0;
            l.tam.retain(|_| { k += 1; !(a..=b).contains(&(k - 1)) });
        }
        let da = than_tren(&nv, cat);
        let day = l.vi_tri.iter().fold(hop.0.y - 0.16, |a, p| a.min(p.y)).max(hop.0.y - 0.5);
        let khung = (Vec3::new(-0.17, day, -0.17), Vec3::new(0.17, hop.1.y + 0.05, 0.17));
        let cac_goc = [("truoc", 0.0f32), ("cheo", 40.0), ("ben", 90.0), ("sau", 180.0), ("tren", 20.0)];
        for (ten, goc_do) in cac_goc.into_iter().filter(|(t, _)| goc_chup.as_ref().is_none_or(|g| g.split(',').any(|x| x == *t))) {
            let mut anh_a = a.as_ref().map(|a| a.anh.clone());
            if let (Some(im), Some(che)) = (anh_a.as_mut(), bien("LT_CHE")) {
                for p in im.dl.chunks_exact_mut(4) {
                    p[3] = match che.as_str() {
                        "nhi" => if p[3] >= 128 { 255 } else { 0 },
                        s if s.starts_with("san:") => if p[3] < s[4..].parse::<u8>().unwrap() { 0 } else { p[3] },
                        "dac" => 255,
                        s if s.starts_with("doc:") => {
                            // doc:k[:t]  a' = clamp((a-t)*k+0.5)
                            let mut it = s[4..].split(':');
                            let k: f32 = it.next().unwrap().parse().unwrap();
                            let t: f32 = it.next().map_or(0.5, |x| x.parse().unwrap());
                            (((p[3] as f32 / 255.0 - t) * k + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8
                        }
                        _ => p[3],
                    };
                }
            }
            if let (Some(im), true) = (anh_a.as_mut(), bien("LT_BIEN").is_some()) {
                let (w, h) = (im.rong as usize, im.cao as usize);
                for y in 0..h {
                    for x in 0..w {
                        if x == 0 || y == 0 || x == w - 1 || y == h - 1 {
                            im.dl[(y * w + x) * 4 + 3] = 0;
                        }
                    }
                }
            }
            let mut c1 = Canh1 { luoi: vec![(da.clone(), VatLieu::Da(VlDa::default())), (l.clone(), vl.clone())], anh: anh_a, vat: vec![], den: vec![Den { bong: true, ..Den::default() }], hop: khung };
            let mut q = MayQuay::default();
            q.ti_le = 0.8;
            q.vua_khung(khung);
            q.khoang_cach *= 0.62;
            q.huong = goc_do.to_radians();
            if ten == "tren" {
                q.nghieng = 0.9;
            }
            let anh = xuong_ve::ve_ngoai(&mut c1, 720, 900, &q, 1.0 / 60.0).expect("vẽ");
            std::fs::write(ra.join(format!("{id}_{ten}.png")), xuong_anh::png::ghi_png(&anh).unwrap()).unwrap();
        }
    }
}

/// Thử riêng từng yếu tố hình học (chỉ điều tra): LT_BO_UV = ẩn tam giác có diện tích UV (texel²) < ngưỡng;
/// LT_KEP = kẹp UV vào [0,5 texel, 1 − 0,5 texel]; LT_BO_DAI = ẩn tam giác có diện tích UV (texel²) ≥ ngưỡng.
fn sua_luoi(l: &mut LuoiVe, w: f32, h: f32) {
    let Some(uv) = l.uv.as_mut() else { return };
    let f = |t: &str| bien(t).map(|s| s.parse::<f32>().unwrap());
    if f("LT_KEP").is_some() {
        for u in uv.iter_mut() {
            u.x = u.x.clamp(0.5 / w, 1.0 - 0.5 / w);
            u.y = u.y.clamp(0.5 / h, 1.0 - 0.5 / h);
        }
    }
    let (nho, lon) = (f("LT_BO_UV"), f("LT_BO_DAI"));
    if nho.is_some() || lon.is_some() {
        let dt = |t: &[u32; 3]| {
            let (a, b, c) = (uv[t[0] as usize], uv[t[1] as usize], uv[t[2] as usize]);
            ((b - a).perp_dot(c - a)).abs() * 0.5 * w * h
        };
        l.tam.retain(|t| {
            let d = dt(t);
            nho.is_none_or(|n| d >= n) && lon.is_none_or(|n| d < n)
        });
    }
}

/// Tách lưới thành các miếng liền nhau (chung đỉnh), đánh số theo tam giác đầu. LT_LIET=1: in số tam giác + hộp từng miếng;
/// LT_AN="i,j,..": ẩn các miếng đó; LT_SOLO="i,j,..": chỉ giữ các miếng đó.
fn mieng(l: &mut LuoiVe) {
    if bien("LT_LIET").is_none() && bien("LT_AN").is_none() && bien("LT_SOLO").is_none() {
        return;
    }
    let mut cha: Vec<usize> = (0..l.vi_tri.len()).collect();
    fn goc(c: &mut Vec<usize>, mut x: usize) -> usize {
        while c[x] != x {
            c[x] = c[c[x]];
            x = c[x];
        }
        x
    }
    for t in &l.tam {
        let (a, b, c) = (goc(&mut cha, t[0] as usize), goc(&mut cha, t[1] as usize), goc(&mut cha, t[2] as usize));
        cha[b] = a;
        cha[c] = a;
    }
    let mut so: std::collections::HashMap<usize, usize> = Default::default();
    let id: Vec<usize> = l.tam.iter().map(|t| {
        let g = goc(&mut cha, t[0] as usize);
        let n = so.len();
        *so.entry(g).or_insert(n)
    }).collect();
    if bien("LT_LIET").is_some() {
        for m in 0..so.len() {
            let (mut lo, mut hi, mut n) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY), 0);
            for (t, _) in l.tam.iter().zip(&id).filter(|(_, i)| **i == m) {
                n += 1;
                for &v in t {
                    lo = lo.min(l.vi_tri[v as usize]);
                    hi = hi.max(l.vi_tri[v as usize]);
                }
            }
            println!("MIENG {m}: {n} tam giac, hop ({:.3},{:.3},{:.3})..({:.3},{:.3},{:.3})", lo.x, lo.y, lo.z, hi.x, hi.y, hi.z);
        }
    }
    let ds = |t: &str| bien(t).map(|s| s.split(',').map(|x| x.parse::<usize>().unwrap()).collect::<Vec<_>>());
    let (an, solo) = (ds("LT_AN"), ds("LT_SOLO"));
    let mut k = 0;
    l.tam.retain(|_| {
        let m = id[k];
        k += 1;
        an.as_ref().is_none_or(|a| !a.contains(&m)) && solo.as_ref().is_none_or(|a| a.contains(&m))
    });
}

#[test]
#[ignore = "điều tra: phân bố alpha của ảnh sợi sinh bằng mã (kiểu sinh)"]
fn alpha_anh_soi() {
    let a = &xuong_toc::sinh_anh::anh_soi().anh;
    let n = (a.rong * a.cao) as f32;
    let dem = |f: &dyn Fn(u8) -> bool| a.dl.chunks_exact(4).filter(|p| f(p[3])).count() as f32 * 100.0 / n;
    println!("ANH_SOI {}x{}: a=0 {:.1}% | 0<a<255 {:.1}% | 5..250 {:.1}% | a=255 {:.1}%", a.rong, a.cao, dem(&|x| x == 0), dem(&|x| x > 0 && x < 255), dem(&|x| (5..250).contains(&x)), dem(&|x| x == 255));
}

#[test]
#[ignore = "điều tra: chi phí làm sắc alpha so với tính mipmap, ảnh 2048²"]
fn chi_phi_lam_sac() {
    let mut a = AnhRgba8 { rong: 2048, cao: 2048, dl: (0..2048u32 * 2048 * 4).map(|i| (i.wrapping_mul(2654435761) >> 24) as u8).collect(), srgb: true };
    let t0 = std::time::Instant::now();
    let bang: [u8; 256] = std::array::from_fn(|i| (((i as f32 / 255.0 - 0.35) * 8.0 + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8);
    for p in a.dl.chunks_exact_mut(4) {
        p[3] = bang[p[3] as usize];
    }
    let t_sac = t0.elapsed();
    let t1 = std::time::Instant::now();
    let n = xuong_ve::kho_anh::cac_muc_nho(&a).unwrap().len();
    println!("CHI_PHI làm sắc (bảng tra 256) {:?} | mipmap CPU {n} mức {:?}", t_sac, t1.elapsed());
}
