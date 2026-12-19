//! XEM-4.2: bóng đổ đèn chính (bản đồ bóng 2048², PCF 3×3). Phần thuần toán chạy không cần GPU;
//! phần GPU không có thiết bị → in "BỎ QUA" và qua. Ảnh ứng viên: `xuong/kiem/anh_moi/xem_4_2/bong.png`
//! (KHÔNG ghi vào `kiem/anh_chuan`).

use std::path::PathBuf;

mod so_chuan;
use so_chuan::so_chuan;
use std::time::Instant;

use xuong_ve::bong::{den_bong, khung_bong, CO_BONG};
use xuong_ve::gia::{luoi_gia, UngDungGia};
use xuong_ve::kieu::*;
use xuong_ve::nen::NEN_MOI;
use xuong_ve::ngoai_man::{gpu_chung, ve_ngoai, NgoaiMan};
use xuong_ve::thiet_bi::so_loi_gpu;

/// Máy quay mặc định, đổi góc ngẩng (rad).
fn may_nghieng(n: f32) -> MayQuay {
    let mut m = MayQuay::default();
    m.nghieng = n;
    m
}

fn co_gpu() -> bool {
    gpu_chung().map_err(|e| println!("BỎ QUA: không có GPU ({e})")).is_ok()
}

#[test]
fn den_bong_theo_luat_dong_goi() {
    let h = Den::default();
    let hong = Den { huong: Vec3::ZERO, ..h.clone() };
    let khong = Den { bong: false, ..h.clone() };
    let diem = Den { diem: Some(Vec3::ONE), ..h.clone() };
    assert_eq!(den_bong(&[]), None);
    assert_eq!(den_bong(&[khong.clone()]), None, "không đèn nào bật bóng → không lượt bóng");
    assert_eq!(den_bong(&[hong, khong.clone(), h.clone()]), Some(h.huong.normalize()), "bỏ đèn hỏng, lấy đèn bóng đầu tiên");
    assert_eq!(den_bong(&[diem, h.clone()]), None, "đèn bóng đầu tiên là đèn điểm → không bóng");
    let mut nhieu = vec![khong; 8];
    nhieu.push(h);
    assert_eq!(den_bong(&nhieu), None, "đèn thứ 9 bị bỏ như `dong_goi`");
}

fn dinh_hop(hop: (Vec3, Vec3)) -> impl Iterator<Item = Vec3> {
    (0..8).map(move |i| Vec3::new([hop.0.x, hop.1.x][i & 1], [hop.0.y, hop.1.y][(i >> 1) & 1], [hop.0.z, hop.1.z][(i >> 2) & 1]))
}

#[test]
fn khung_bong_om_khit_va_khong_bo_i() {
    let hop = (Vec3::new(-0.72, -0.02, -0.55), Vec3::new(0.55, 1.02, 0.34));
    let huong = Den::default().huong;
    let (mt, texel) = khung_bong(huong, hop, CO_BONG).unwrap();
    let (mut nho, mut lon) = (Vec3::splat(9.0), Vec3::splat(-9.0));
    for p in dinh_hop(hop) {
        let q = mt.project_point3(p);
        assert!(q.x.abs() <= 1.0 && q.y.abs() <= 1.0 && (0.0..=1.0).contains(&q.z), "đỉnh hộp ngoài khung bóng: {q}");
        nho = nho.min(q);
        lon = lon.max(q);
    }
    // ôm khít: hộp chiếm ≥ 95 % mỗi trục của khung (lề 1 cm + làm tròn 1 cm trên khung ~1,5 m)
    let phu = (lon - nho) * 0.5;
    println!("[bong] khung phủ x {:.3}, y {:.3}, z {:.3}; texel {:.3} mm", phu.x, phu.y, phu.z, texel * 1e3);
    assert!(phu.x >= 0.95 && phu.y >= 0.95 && phu.z * 2.0 >= 0.95, "khung bóng không khít: {phu}");
    // ổn định: hộp nhích dưới một texel → một điểm cố định dời đúng số nguyên texel (không "bơi" lẻ)
    let p = Vec3::new(0.1, 0.2, 0.05);
    let goc = mt.project_point3(p);
    for k in 1..20 {
        let d = Vec3::new(0.37, -0.21, 0.13) * texel * k as f32 * 0.1;
        let (m2, t2) = khung_bong(huong, (hop.0 + d, hop.1 + d), CO_BONG).unwrap();
        assert_eq!(t2, texel, "cỡ texel phải giữ nguyên khi hộp nhích nhỏ");
        let doi = (m2.project_point3(p) - goc) * (CO_BONG as f32 * 0.5);
        assert!((doi.x - doi.x.round()).abs() < 0.02 && (doi.y - doi.y.round()).abs() < 0.02, "dời lẻ texel: {doi}");
    }
    assert!(khung_bong(Vec3::ZERO, hop, CO_BONG).is_none());
    assert!(khung_bong(huong, (Vec3::NAN, Vec3::ONE), CO_BONG).is_none());
    assert!(khung_bong(huong, (Vec3::ONE, Vec3::ZERO), CO_BONG).is_none());
}

/// Cảnh giả, đổi đèn (bật/tắt bóng).
struct GiaDen {
    trong: UngDungGia,
    den: Vec<Den>,
}

impl UngDung for GiaDen {
    fn giao_dien(&mut self, _ctx: &egui::Context) {}
    fn khung(&mut self, dt: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        let c = self.trong.khung(dt, bv);
        // nền/sàn MỚI (cảnh giả tự ghim `NEN_KIEM_CU` cho ảnh chuẩn cũ)
        Canh { den: &self.den, nen: NEN_MOI, ..c }
    }
    fn tieu_de(&self) -> String {
        "cảnh giả · bóng".into()
    }
}

fn gia(bong: bool) -> GiaDen {
    GiaDen { trong: UngDungGia::moi_vat_lieu_that(), den: vec![Den { bong, ..Den::default() }] }
}

/// Hộp bao như `UngDungGia::nap`.
fn hop_gia() -> (Vec3, Vec3) {
    let (mut a, mut b) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
    for (l, _) in luoi_gia() {
        for p in &l.vi_tri {
            a = a.min(*p);
            b = b.max(*p);
        }
    }
    (a - Vec3::splat(0.02), b + Vec3::splat(0.02))
}

/// Độ sáng trung bình (0..255) ô 3×3 quanh điểm thế giới `p` trên ảnh vẽ bằng máy `cam`.
fn sang_tai(a: &AnhRgba8, cam: &MayQuay, p: Vec3) -> f32 {
    let q = cam.nhin_chieu().project_point3(p);
    let (x, y) = (((q.x * 0.5 + 0.5) * a.rong as f32) as i32, ((0.5 - q.y * 0.5) * a.cao as f32) as i32);
    let mut s = 0.0;
    for dy in -1..=1 {
        for dx in -1..=1 {
            let i = (((y + dy) as u32 * a.rong + (x + dx) as u32) * 4) as usize;
            s += (a.dl[i] as f32 + a.dl[i + 1] as f32 + a.dl[i + 2] as f32) / 3.0;
        }
    }
    s / 9.0
}

/// Máy nhìn gần thẳng xuống (để thấy bóng trên sàn), như `ve_ngoai` sẽ đặt ở khung đầu.
fn may_tren(rong: u32, cao: u32) -> (MayQuay, MayQuay) {
    let may = may_nghieng(1.45);
    let mut cam = may.clone();
    cam.ti_le = rong as f32 / cao as f32;
    cam.lenh(LenhCam::VuaKhung, hop_gia());
    (may, cam)
}

#[test]
fn bong_duoi_khoi_cau_toi_hon_40_phan_tram() {
    if !co_gpu() {
        return;
    }
    let (w, h) = (640, 400);
    let (may, cam) = may_tren(w, h);
    let a = ve_ngoai(&mut gia(true), w, h, &may, 0.0).unwrap();
    let b = ve_ngoai(&mut gia(true), w, h, &may, 0.0).unwrap();
    assert_eq!(xuong_anh::so::so_anh(&a, &b, 0).unwrap().so_diem_lech, 0, "hai lần vẽ phải trùng từng byte");
    let tat = ve_ngoai(&mut gia(false), w, h, &may, 0.0).unwrap();
    // tâm bóng khối cầu (tâm (0; 0,3; 0), r = 0,25) trên sàn y = hop.0.y, rồi lùi 0,2 m theo hướng đèn (ngoài chân cầu)
    let y0 = hop_gia().0.y;
    let l = Den::default().huong.normalize();
    let tam = Vec3::new(0.0, 0.3, 0.0) + l * ((y0 - 0.3) / l.y);
    // đặt điểm đo vào giữa ô lưới sàn (vạch mỗi 10 cm) để vạch không lẫn vào số đo
    let giua_o = |p: Vec3| Vec3::new(((p.x - 0.05) / 0.1).round() * 0.1 + 0.05, p.y, ((p.z - 0.05) / 0.1).round() * 0.1 + 0.05);
    let duoi = giua_o(tam + Vec3::new(l.x, 0.0, l.z).normalize() * 0.2);
    let ngoai = giua_o(Vec3::new(0.35, y0, 0.5));
    let (s_duoi, s_ngoai, s_tat) = (sang_tai(&a, &cam, duoi), sang_tai(&a, &cam, ngoai), sang_tai(&tat, &cam, duoi));
    println!("[bong] dưới cầu {s_duoi:.1}, ngoài {s_ngoai:.1} → tối hơn {:.1} %; tắt bóng: dưới cầu {s_tat:.1}", (1.0 - s_duoi / s_ngoai) * 100.0);
    assert!(s_duoi <= 0.6 * s_ngoai, "dưới cầu {s_duoi} chưa tối hơn ngoài {s_ngoai} ≥ 40 %");
    assert!(s_tat > 0.9 * s_ngoai, "tắt bóng mà điểm dưới cầu vẫn tối ({s_tat}) — tối do thứ khác");
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_moi/xem_4_2");
    std::fs::create_dir_all(&d).unwrap();
    let truoc = ve_ngoai(&mut gia(true), w, h, &may_nghieng(0.45), 0.0).unwrap();
    std::fs::write(d.join("bong.png"), xuong_anh::png::ghi_png(&truoc).unwrap()).unwrap();
    std::fs::write(d.join("bong_tren.png"), xuong_anh::png::ghi_png(&a).unwrap()).unwrap();
    so_chuan(&truoc, "xem_4_2_bong.png");
    so_chuan(&a, "xem_4_2_bong_tren.png");
    assert_eq!(so_loi_gpu(), 0);
}

/// Một tấm phẳng lớn (vừa đổ vừa nhận bóng), đèn chếch 60° so với pháp tuyến: bật bóng không được làm đổi ảnh
/// (mụn bóng / sọc) — chỉ khác ≤ 0,5 % điểm.
struct TamPhang {
    vat: Vec<VatVe>,
    den: Vec<Den>,
}

impl UngDung for TamPhang {
    fn giao_dien(&mut self, _ctx: &egui::Context) {}
    fn khung(&mut self, _dt: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        if self.vat.is_empty() {
            let p = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, z)| Vec3::new(x, 0.0, z));
            let l = LuoiVe { vi_tri: p.to_vec(), phap: vec![Vec3::Y; 4], uv: None, tam: vec![[0, 2, 1], [0, 3, 2]], dong: false };
            self.vat.push(VatVe { luoi: bv.tai_luoi(&l), vat_lieu: VatLieu::Don([0.5; 3]), hien: true, ma_chon: 1 });
        }
        Canh { vat: &self.vat, den: &self.den, nen: Nen::Phang([0.1; 3]), hop: (Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 0.01, 1.0)), lenh_cam: Some(LenhCam::VuaKhung), ..Default::default() }
    }
    fn tieu_de(&self) -> String {
        "tấm phẳng".into()
    }
}

#[test]
fn khong_mun_bong_tren_mat_cheo() {
    if !co_gpu() {
        return;
    }
    let huong = Vec3::new(0.75, -0.45, 0.3).normalize();
    let tam = |bong| TamPhang { vat: Vec::new(), den: vec![Den { huong, bong, ..Den::default() }] };
    let may = may_nghieng(0.6);
    let co = ve_ngoai(&mut tam(true), 640, 400, &may, 0.0).unwrap();
    let khong = ve_ngoai(&mut tam(false), 640, 400, &may, 0.0).unwrap();
    let so = xuong_anh::so::so_anh(&co, &khong, 2).unwrap();
    println!("[bong] tấm chếch 60°: bật/tắt bóng lệch {:.4} % điểm ({} điểm)", so.ti_le_lech * 100.0, so.so_diem_lech);
    assert!(so.ti_le_lech <= 0.005, "mụn bóng: lệch {:.3} %", so.ti_le_lech * 100.0);
    assert_eq!(so_loi_gpu(), 0);
}

#[test]
fn ton_it_hon_1_5_ms_moi_khung() {
    if !co_gpu() {
        return;
    }
    // MỘT ứng dụng, chỉ lật cờ bóng giữa các khung (hai ứng dụng xen kẽ sẽ làm `NgoaiMan` dọn lưới của nhau)
    let mut nm = NgoaiMan::moi(gpu_chung().unwrap());
    let may = MayQuay::default();
    let mut u = gia(true);
    let (mut t_co, mut t_khong) = (f64::MAX, f64::MAX);
    for i in 0..60 {
        let bong = i % 2 == 0;
        u.den[0].bong = bong;
        let bat_dau = Instant::now();
        nm.ve(&mut u, 1280, 800, &may, 1.0 / 60.0).unwrap();
        let t = bat_dau.elapsed().as_secs_f64() * 1e3;
        if i >= 4 {
            let dich = if bong { &mut t_co } else { &mut t_khong };
            *dich = dich.min(t);
        }
    }
    println!("[bong] 1280×800 nhanh nhất: có bóng {t_co:.3} ms, không bóng {t_khong:.3} ms → lượt bóng ≈ {:.3} ms", t_co - t_khong);
    // bản debug: thời gian khung bị chép/đổi ảnh CPU chậm chi phối, nhiễu hơn cả lượt bóng → chỉ chấm ở --release
    if cfg!(debug_assertions) {
        return println!("[bong] bản debug: chỉ in số đo; chấm ngưỡng 1,5 ms bằng `cargo test --release -p xuong-ve --offline --test bong`");
    }
    assert!(t_co - t_khong <= 1.5, "lượt bóng tốn {:.3} ms > 1,5 ms", t_co - t_khong);
}
