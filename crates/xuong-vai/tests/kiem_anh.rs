//! ẢNH CHO NGƯỜI DUYỆT (VAI-3.5/3.6, người kiểm độc lập): dựng PNG lưới HIỂN THỊ của 3 bộ cố định trên thân A sau
//! đúng đường ống của `ba_bo`: mảnh ôm qua `BamOm::khung` (`OmChay`), mảnh rộng qua XPBD + `DayDep` (lặp lại vòng
//! khung của `RongChay`, vì `RongChay::dep` không công khai), mảnh cứng qua `CungTheo::dat`. Thân vẽ màu da, bỏ
//! tam giác bị mặt nạ ẩn (như người dùng thấy); áo: ôm xanh dương, rộng xanh lá, cứng cam; mặt SAU của áo tô đỏ.
//! Mỗi ảnh 4 ô: trước, bên, chéo, cận cảnh. Ghi `xuong/_thu/vai/cho_duyet/<bo>_<tu_the>_<bat|tat>.png` (tắt/bật =
//! giới hạn giãn mảnh ôm). Chạy: `cargo test --release --offline -p xuong-vai --test kiem_anh -- --ignored --nocapture`.

mod chung_that;
mod chung_vua;

use chung_that::bo::{ThanThat, RONG_CHUYEN, RONG_LANG};
use chung_that::buoc::{buoc_om, than_cuoi};
use chung_that::cung::CungGoc;
use chung_that::kho::KhoThat;
use chung_that::om::{OmChay, OmGoc};
use chung_that::rong::{xuyen_luoi, RongGoc};
use chung_that::tu_the::{khung_chuyen, than_va_ma_tran};
use chung_that::{than_bat_buoc, thu_muc_ra, DT};
use chung_vua::mac;
use xuong_kieu::kieu::TuThe;
use xuong_va_cham::kc_hop::KcHop;
use xuong_va_cham::kc_luoi::KcLuoi;
use xuong_vai::do_xuyen::thu_do_xuyen_than;
use xuong_vai::kieu::{LoaiManh, Manh, ThamSoAn, ThanMac, Vec3};
use xuong_vai::kieu_rong::BoMoPhongRong;
use xuong_vai::kiem_dau_vao::loc_manh_hong;
use xuong_vai::mat_na_an::thu_mat_na_an;
use xuong_vai::om_gioi_han::ThamSoGioiHan;
use xuong_vai::phan_loai_manh::phan_loai_bo;
use xuong_vai::vua_dang::{ti_le_cao, vua_dang_do, ThamSoVua};

const PW: usize = 480;
const PH: usize = 640;

/// Một lưới để vẽ: màu, có tô mặt sau đỏ không, tam giác ẩn (nếu có).
struct Luoi<'a> {
    d: &'a [Vec3],
    t: &'a [[u32; 3]],
    mau: [f32; 3],
    ao: bool,
    an: &'a [bool],
}

/// Camera trực giao nhìn theo `fwd`, khung ô `(PW, PH)` ôm điểm `pts`.
struct Cam {
    r: Vec3,
    u: Vec3,
    fwd: Vec3,
    c: Vec3,
    s: f32,
}

impl Cam {
    fn moi(fwd: Vec3, pts: &[Vec3]) -> Cam {
        let fwd = fwd.normalize();
        let r = fwd.cross(Vec3::Y).normalize();
        let u = r.cross(fwd);
        let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
        for p in pts {
            for (k, x) in [p.dot(r), p.dot(u)].into_iter().enumerate() {
                (lo[k], hi[k]) = (lo[k].min(x), hi[k].max(x));
            }
        }
        let s = 0.92 * (PW as f32 / (hi[0] - lo[0]).max(1e-3)).min(PH as f32 / (hi[1] - lo[1]).max(1e-3));
        Cam { r, u, fwd, c: r * (0.5 * (lo[0] + hi[0])) + u * (0.5 * (lo[1] + hi[1])), s }
    }
    fn chieu(&self, p: Vec3) -> (f32, f32, f32) {
        let q = p - self.c;
        (PW as f32 * 0.5 + q.dot(self.r) * self.s, PH as f32 * 0.5 - q.dot(self.u) * self.s, q.dot(self.fwd))
    }
}

struct Anh {
    w: usize,
    px: Vec<u8>,
    z: Vec<f32>,
}

impl Anh {
    fn ve(&mut self, ox: usize, cam: &Cam, l: &Luoi) {
        let luc = Vec3::new(-0.4, 0.7, 0.6).normalize();
        for (i, t) in l.t.iter().enumerate() {
            if l.an.get(i).copied().unwrap_or(false) {
                continue;
            }
            let [a, b, c] = t.map(|k| l.d[k as usize]);
            let n = (b - a).cross(c - a);
            if !n.is_finite() || n.length() < 1e-14 {
                continue;
            }
            let n = n.normalize();
            let sau = n.dot(cam.fwd) > 0.0;
            let no = if sau { -n } else { n };
            let sang = 0.3 + 0.5 * no.dot(-cam.fwd).max(0.0) + 0.3 * no.dot(luc).max(0.0);
            let mau = if l.ao && sau { [0.9, 0.1, 0.1] } else { l.mau };
            let rgb = mau.map(|x| (x * sang).clamp(0.0, 1.0) * 255.0);
            let p = [cam.chieu(a), cam.chieu(b), cam.chieu(c)];
            let (x0, x1) = (p.iter().map(|q| q.0).fold(f32::MAX, f32::min).floor().max(0.0), p.iter().map(|q| q.0).fold(f32::MIN, f32::max).ceil().min(PW as f32 - 1.0));
            let (y0, y1) = (p.iter().map(|q| q.1).fold(f32::MAX, f32::min).floor().max(0.0), p.iter().map(|q| q.1).fold(f32::MIN, f32::max).ceil().min(PH as f32 - 1.0));
            let dien = (p[1].0 - p[0].0) * (p[2].1 - p[0].1) - (p[2].0 - p[0].0) * (p[1].1 - p[0].1);
            if dien.abs() < 1e-9 {
                continue;
            }
            for y in y0 as usize..=y1 as usize {
                for x in x0 as usize..=x1 as usize {
                    let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                    let w0 = ((p[1].0 - fx) * (p[2].1 - fy) - (p[2].0 - fx) * (p[1].1 - fy)) / dien;
                    let w1 = ((p[2].0 - fx) * (p[0].1 - fy) - (p[0].0 - fx) * (p[2].1 - fy)) / dien;
                    let w2 = 1.0 - w0 - w1;
                    if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                        continue;
                    }
                    let z = w0 * p[0].2 + w1 * p[1].2 + w2 * p[2].2;
                    let k = y * self.w + ox + x;
                    if z < self.z[k] {
                        self.z[k] = z;
                        (self.px[k * 3], self.px[k * 3 + 1], self.px[k * 3 + 2]) = (rgb[0] as u8, rgb[1] as u8, rgb[2] as u8);
                    }
                }
            }
        }
    }
}

fn crc32(d: &[u8]) -> u32 {
    let bang: Vec<u32> = (0..256u32).map(|n| (0..8).fold(n, |c, _| if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 })).collect();
    !d.iter().fold(!0u32, |c, &b| bang[((c ^ b as u32) & 255) as usize] ^ (c >> 8))
}

/// PNG RGB 8 bit, deflate dạng "stored" (không nén): đủ cho ảnh duyệt.
fn ghi_png(duong: &std::path::Path, w: usize, h: usize, px: &[u8]) {
    let mut raw = Vec::with_capacity((w * 3 + 1) * h);
    for y in 0..h {
        raw.push(0);
        raw.extend_from_slice(&px[y * w * 3..(y + 1) * w * 3]);
    }
    let mut z = vec![0x78, 0x01];
    let khoi: Vec<&[u8]> = raw.chunks(65535).collect();
    for (i, k) in khoi.iter().enumerate() {
        z.push((i + 1 == khoi.len()) as u8);
        z.extend_from_slice(&(k.len() as u16).to_le_bytes());
        z.extend_from_slice(&(!(k.len() as u16)).to_le_bytes());
        z.extend_from_slice(k);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &x in &raw {
        a = (a + x as u32) % 65521;
        b = (b + a) % 65521;
    }
    z.extend_from_slice(&((b << 16) | a).to_be_bytes());
    let mut out = vec![0x89, b'P', b'N', b'G', 13, 10, 26, 10];
    let mut chunk = |ten: &[u8; 4], d: &[u8]| {
        out.extend_from_slice(&(d.len() as u32).to_be_bytes());
        let mut t = ten.to_vec();
        t.extend_from_slice(d);
        out.extend_from_slice(&t);
        out.extend_from_slice(&crc32(&t).to_be_bytes());
    };
    let mut ih = Vec::new();
    ih.extend_from_slice(&(w as u32).to_be_bytes());
    ih.extend_from_slice(&(h as u32).to_be_bytes());
    ih.extend_from_slice(&[8, 2, 0, 0, 0]);
    chunk(b"IHDR", &ih);
    chunk(b"IDAT", &z);
    chunk(b"IEND", &[]);
    std::fs::write(duong, out).expect("ghi png");
}

/// Dựng ảnh 4 ô từ các lưới; ô 4 = cận cảnh theo `zoom` (điểm), nhìn từ trước.
fn dung_anh(duong: &std::path::Path, luoi: &[Luoi], zoom: &[Vec3]) {
    let tat: Vec<Vec3> = luoi.iter().flat_map(|l| l.d.iter().copied().filter(|p| p.is_finite())).collect();
    let w = PW * 4;
    let mut a = Anh { w, px: vec![235; w * PH * 3], z: vec![f32::MAX; w * PH] };
    let zv: Vec<Vec3> = if zoom.is_empty() { tat.clone() } else { zoom.to_vec() };
    let huong = [(Vec3::new(0.0, 0.0, -1.0), &tat), (Vec3::new(-1.0, 0.0, 0.0), &tat), (Vec3::new(-0.7, -0.15, -0.7), &tat), (Vec3::new(0.0, 0.0, -1.0), &zv)];
    for (k, (f, pts)) in huong.iter().enumerate() {
        let cam = Cam::moi(*f, pts);
        luoi.iter().for_each(|l| a.ve(k * PW, &cam, l));
    }
    ghi_png(duong, w, PH, &a.px);
}

fn manh_loai<'a>(moi: &'a [Manh], l: LoaiManh) -> Vec<&'a Manh> {
    moi.iter().filter(|m| m.loai == l).collect()
}

/// Dựng một bộ ở các tư thế `(tên, bật giới hạn giãn)`; `zoom` = loại mảnh cận cảnh.
fn lam_bo(t: &ThanThat, than: &ThanMac, kho: &KhoThat, ten: &str, ca: &[(&str, bool)], zoom: LoaiManh, ra: &std::path::Path) {
    let (mut bo, cao) = kho.nap(ten).expect("nạp bộ");
    phan_loai_bo(&mut bo, than, &t.kc, &[]);
    let (bo, _) = loc_manh_hong(&bo, &t.kc, ti_le_cao(than, cao));
    let (moi, _) = vua_dang_do(&bo, than, &t.kc, &ThamSoVua { cao_nguon: cao, ..Default::default() });
    let (om, rong, cung) = (manh_loai(&moi.manh, LoaiManh::Om), manh_loai(&moi.manh, LoaiManh::Rong), manh_loai(&moi.manh, LoaiManh::Cung));
    let an = if om.is_empty() { Vec::new() } else { thu_mat_na_an(than, &om, &ThamSoAn::default()).expect("mặt nạ ẩn") };
    let rg: Vec<RongGoc> = rong.iter().map(|m| RongGoc::moi(m, than)).collect();
    let kcl0 = KcLuoi::moi(than.dinh, than.tam);
    let cg: Vec<CungGoc> = cung.iter().map(|m| CungGoc::moi(m, than, &kcl0)).collect();
    for &(tt, bat) in ca {
        let den: &TuThe = &t.tu_the.iter().find(|x| x.0 == tt).expect("tư thế").1;
        let tg = ThamSoGioiHan { bat, vong: if bat { ThamSoGioiHan::default().vong } else { 0 }, ..Default::default() };
        let og: Vec<OmGoc> = om.iter().map(|m| OmGoc::moi_ts(m, than, tg)).collect();
        let mut oc: Vec<OmChay> = og.iter().map(|g| OmChay::moi(g, than)).collect();
        buoc_om(t, &mut t.tk.clone(), &mut oc, den);
        // Mảnh rộng: lặp lại vòng khung của `RongChay` (XPBD + `DayDep`), giữ lưới hiển thị cuối.
        let mut bs: Vec<BoMoPhongRong> = rg.iter().map(|g| BoMoPhongRong::tu_mp(g.mp0.clone(), 0)).collect();
        let mut ds: Vec<_> = rg.iter().map(|g| g.day.clone()).collect();
        let mut dep: Vec<Vec<Vec3>> = vec![Vec::new(); rg.len()];
        let (mut tm, mut mt) = (Vec::new(), Vec::new());
        for f in 1..=RONG_CHUYEN + RONG_LANG {
            than_va_ma_tran(&t.nv, &khung_chuyen(&t.nghi, den, f.min(RONG_CHUYEN), RONG_CHUYEN), &mut tm, &mut mt);
            let kc = KcLuoi::moi(&tm, &t.nv.tam);
            let kch = KcHop::moi(&tm, &t.nv.tam, 1e-6);
            for i in 0..bs.len() {
                bs[i].buoc(&tm, &t.nv.tam, &kc, DT).expect("bước vải");
                dep[i] = match &mut ds[i] {
                    Some(d) => d.dinh_voi(&bs[i].mp, &tm, &t.nv.tam, &kch).0,
                    None => bs[i].dinh_dep(),
                };
            }
        }
        let fin = than_cuoi(t, den);
        let tp = ThanMac { dinh: &fin, tam: &t.nv.tam, khung: &t.nv.khung, da: t.nv.da.as_ref().expect("da"), moc: &[] };
        let (kch, kcl) = (KcHop::moi(&fin, &t.nv.tam, 1e-6), KcLuoi::moi(&fin, &t.nv.tam));
        let cd: Vec<Vec<Vec3>> = cg.iter().map(|g| { let mut d = Vec::new(); g.ct.dat(&fin, &kcl, &mut d); d }).collect();
        let (mut luoi, mut zoom_pts) = (vec![Luoi { d: &fin, t: &t.nv.tam, mau: [0.85, 0.68, 0.58], ao: false, an: &an }], Vec::new());
        let mut them = |loai: LoaiManh, m: &Manh, d: &[Vec3]| {
            let x = thu_do_xuyen_than(d, &m.tam, &tp, &kch, &an).map(|x| (x.so_dinh_xuyen, x.xuyen_max_mm)).unwrap_or((u32::MAX, -1.0));
            let x = if loai == LoaiManh::Rong { let r = xuyen_luoi(d, &kch); (r.0, r.1) } else { x };
            println!("  {ten} {tt} {} {:?} {}: {} đỉnh, xuyên {} đỉnh max {:.3} mm", if bat { "bật" } else { "tắt" }, loai, m.ten, d.len(), x.0, x.1);
            if loai == zoom {
                zoom_pts.extend(d.iter().copied().filter(|p| p.is_finite()));
            }
        };
        for (g, c) in og.iter().zip(&oc) {
            them(LoaiManh::Om, g.m, &c.dinh);
        }
        for (g, d) in rg.iter().zip(&dep) {
            them(LoaiManh::Rong, g.m, d);
        }
        for (g, d) in cg.iter().zip(&cd) {
            them(LoaiManh::Cung, g.m, d);
        }
        let ds_mau: Vec<(&[Vec3], &[[u32; 3]], [f32; 3])> = og.iter().zip(&oc).map(|(g, c)| (&c.dinh[..], &g.m.tam[..], [0.25f32, 0.45, 0.9]))
            .chain(rg.iter().zip(&dep).map(|(g, d)| (&d[..], &g.m.tam[..], [0.3, 0.75, 0.35])))
            .chain(cg.iter().zip(&cd).map(|(g, d)| (&d[..], &g.m.tam[..], [0.95, 0.6, 0.15]))).collect();
        luoi.extend(ds_mau.iter().map(|(d, tam, mau)| Luoi { d, t: tam, mau: *mau, ao: true, an: &[] }));
        let ten_tep = format!("{ten}_{tt}_{}.png", if bat { "bat" } else { "tat" });
        dung_anh(&ra.join(&ten_tep), &luoi, &zoom_pts);
        println!("ĐÃ GHI {ten_tep}");
    }
}

#[test]
#[ignore = "dựng ảnh duyệt bằng mắt: chạy --release -- --ignored --nocapture"]
fn dung_anh_cho_duyet() {
    let t = than_bat_buoc();
    let kho = KhoThat::mo();
    let than = mac(&t.nv);
    let ra = thu_muc_ra().join("cho_duyet");
    std::fs::create_dir_all(&ra).expect("tạo cho_duyet");
    // Ảnh chính = mặc định MỚI (giới hạn giãn mảnh ôm TẮT: `*_tat.png`); `*_bat.png` = giới hạn BẬT (cũ), để so.
    lam_bo(&t, &than, &kho, "bo_cong_so", &[("squat", false), ("gio_tay_160", false), ("A", false), ("squat", true), ("gio_tay_160", true)], LoaiManh::Om, &ra);
    lam_bo(&t, &than, &kho, "do_chien", &[("squat", false), ("A", false)], LoaiManh::Cung, &ra);
    lam_bo(&t, &than, &kho, "vay_xanh_mu", &[("squat", false), ("ngoi", false), ("A", false)], LoaiManh::Rong, &ra);
}
