//! XEM-8.3 gắn da GPU compute (feature "gpu"): chạy bằng `cargo test -p xuong-ve --offline --features gpu --test gpu_da`.
//! - khớp `xuong_kieu::lbs::lbs_dinh` ≤ 1e-5 m mọi đỉnh (1 triệu đỉnh, 1–8 xương/đỉnh, có đỉnh không da);
//! - 1 triệu đỉnh ≤ 1,5 ms GPU (truy vấn thời điểm trên thiết bị tự mở có bật `TIMESTAMP_QUERY`; không có → đồng hồ CPU, cận trên);
//! - BoVe vẽ thẳng bộ đệm kết quả: từ khung 2 số byte ghi lên GPU = 0, ảnh trùng ảnh gắn da CPU.
//! DỮ LIỆU GIẢ: lưới/da/ma trận sinh bằng code (chưa nối nhân vật thật — đó là việc của ứng dụng/DA).
#![cfg(feature = "gpu")]

use glam::{Mat4, Quat};
use xuong_kieu::da::Da;
use xuong_kieu::lbs::lbs_dinh;
use xuong_ve::gpu_da::GanDaGpu;
use xuong_ve::kho_luoi::byte_ghi_khung_cuoi;
use xuong_ve::kieu::*;
use xuong_ve::ngoai_man::{gpu_chung, NgoaiMan};
use xuong_ve::thiet_bi::so_loi_gpu;

fn co_gpu() -> bool {
    gpu_chung().map_err(|e| println!("BỎ QUA: không có GPU ({e})")).is_ok()
}

struct Ngau(u32);

impl Ngau {
    fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }
}

/// Lưới giả `n` đỉnh trong hộp người (cao 1,8 m), pháp tuyến đơn vị ngẫu nhiên, da `k_xuong` xương: số xương/đỉnh 0..=8
/// (đỉnh không da ~3 %), trọng số chuẩn hoá.
fn luoi_gia(n: usize, k_xuong: u32, hat: u32) -> (Vec<Vec3>, Vec<Vec3>, Da) {
    let mut g = Ngau(hat);
    let dinh: Vec<Vec3> = (0..n).map(|_| Vec3::new(g.f() - 0.5, g.f() * 1.8, g.f() * 0.4 - 0.2)).collect();
    let phap: Vec<Vec3> = (0..n).map(|_| Vec3::new(g.f() - 0.5, g.f() - 0.5, g.f() - 0.5).try_normalize().unwrap_or(Vec3::Y)).collect();
    let mut da = Da { con_tro: vec![0], xuong: Vec::new(), trong_so: Vec::new() };
    for _ in 0..n {
        let so = if g.f() < 0.03 { 0 } else { 1 + (g.f() * g.f() * 8.0) as usize % 8 };
        let w: Vec<f32> = (0..so).map(|_| 0.05 + g.f()).collect();
        let tong: f32 = w.iter().sum();
        for x in w {
            da.xuong.push((g.f() * k_xuong as f32) as u32 % k_xuong);
            da.trong_so.push(x / tong);
        }
        da.con_tro.push(da.xuong.len() as u32);
    }
    (dinh, phap, da)
}

fn ma_tran_gia(k: u32, hat: u32) -> Vec<Mat4> {
    let mut g = Ngau(hat);
    (0..k)
        .map(|_| {
            let q = Quat::from_axis_angle(Vec3::new(g.f() - 0.5, g.f() - 0.5, g.f() - 0.5).try_normalize().unwrap_or(Vec3::Y), (g.f() - 0.5) * 2.0);
            Mat4::from_scale_rotation_translation(Vec3::splat(0.9 + 0.2 * g.f()), q, Vec3::new(g.f() - 0.5, g.f() - 0.5, g.f() - 0.5) * 0.6)
        })
        .collect()
}

/// Pháp tuyến tham chiếu CPU: chuẩn hoá Σ w · (M3 · n); hàng rỗng / tổng ~0 → giữ nguyên.
fn phap_cpu(phap: &[Vec3], da: &Da, m: &[Mat4]) -> Vec<Vec3> {
    phap.iter()
        .enumerate()
        .map(|(i, &n)| {
            let (xs, ws) = da.hang(i);
            if xs.is_empty() {
                return n;
            }
            let s: Vec3 = xs.iter().zip(ws).map(|(&b, &w)| w * m[b as usize].transform_vector3(n)).sum();
            if s.length_squared() > 1e-20 { s.normalize() } else { n }
        })
        .collect()
}

fn lech_max(a: &[Vec3], b: &[Vec3]) -> f32 {
    a.iter().zip(b).map(|(x, y)| (*x - *y).abs().max_element()).fold(0.0, f32::max)
}

#[test]
fn gpu_khop_lbs_mot_trieu_dinh() {
    if !co_gpu() {
        return;
    }
    let g = gpu_chung().unwrap();
    let (n, k) = (1_000_000usize, 110u32);
    let (dinh, phap, da) = luoi_gia(n, k, 0x1234_5678);
    let mt = ma_tran_gia(k, 99);
    let gan = GanDaGpu::moi(&g.may, &g.hang, &dinh, &phap, &da).unwrap();
    gan.gan(&mt).unwrap();
    let (vt, ph) = gan.doc_ket_qua().unwrap();
    let mut cpu = Vec::new();
    lbs_dinh(&dinh, &da, &mt, &mut cpu);
    let (lv, lp) = (lech_max(&vt, &cpu), lech_max(&ph, &phap_cpu(&phap, &da, &mt)));
    println!("[gpu_da] {n} đỉnh, {} ảnh hưởng, {k} xương: lệch vị trí lớn nhất {lv:.3e} m (ngưỡng 1e-5), lệch pháp tuyến {lp:.3e}", da.xuong.len());
    assert_eq!(vt.len(), n);
    assert!(lv <= 1e-5, "lệch {lv:e} m > 1e-5");
    assert!(lp <= 1e-4, "pháp tuyến lệch {lp:e}");
    // đỉnh không da giữ nguyên
    let khong_da = (0..n).filter(|&i| da.hang(i).0.is_empty()).count();
    assert!(khong_da > 1000 && (0..n).filter(|&i| da.hang(i).0.is_empty()).all(|i| vt[i] == dinh[i] && ph[i] == phap[i]));
    assert_eq!(so_loi_gpu(), 0);
}

#[test]
fn gpu_loi_ro_rang_khong_panic() {
    if !co_gpu() {
        return;
    }
    let g = gpu_chung().unwrap();
    let (dinh, phap, da) = luoi_gia(100, 10, 5);
    assert!(GanDaGpu::moi(&g.may, &g.hang, &dinh, &phap[..50], &da).is_err(), "pháp tuyến lệch độ dài");
    let mut hong = da.clone();
    hong.con_tro.pop();
    assert!(GanDaGpu::moi(&g.may, &g.hang, &dinh, &phap, &hong).is_err(), "CSR thiếu con trỏ");
    let gan = GanDaGpu::moi(&g.may, &g.hang, &dinh, &phap, &da).unwrap();
    assert!(gan.gan(&ma_tran_gia(2, 1)).is_err(), "thiếu ma trận da");
    // lưới rỗng, mọi đỉnh không da
    let rong = GanDaGpu::moi(&g.may, &g.hang, &[], &[], &Da { con_tro: vec![0], xuong: vec![], trong_so: vec![] }).unwrap();
    rong.gan(&[]).unwrap();
    assert!(rong.doc_ket_qua().unwrap().0.is_empty());
    assert_eq!(so_loi_gpu(), 0);
}

/// Mở thiết bị RIÊNG có `TIMESTAMP_QUERY` (nếu card có) để đo thời gian GPU.
fn thiet_bi_do() -> Option<(wgpu::Device, wgpu::Queue)> {
    let card = &gpu_chung().ok()?.card;
    if !card.features().contains(wgpu::Features::TIMESTAMP_QUERY) {
        return None;
    }
    let d = wgpu::DeviceDescriptor { label: Some("do_gan_da"), required_features: wgpu::Features::TIMESTAMP_QUERY, ..Default::default() };
    pollster::block_on(card.request_device(&d)).ok()
}

#[test]
fn gpu_mot_trieu_dinh_duoi_1_5_ms() {
    if !co_gpu() {
        return;
    }
    let g = gpu_chung().unwrap();
    let (n, k) = (1_000_000usize, 110u32);
    let (dinh, phap, da) = luoi_gia(n, k, 0xBEEF);
    let mt = ma_tran_gia(k, 7);
    let rieng = thiet_bi_do();
    let (may, hang) = rieng.as_ref().map_or((&g.may, &g.hang), |(m, h)| (m, h));
    let gan = GanDaGpu::moi(may, hang, &dinh, &phap, &da).unwrap();
    for _ in 0..5 {
        gan.gan(&mt).unwrap();
    }
    let mut ms: Vec<f64> = (0..21).filter_map(|_| gan.do_gpu_ms(&mt).unwrap()).collect();
    let cpu = gan.do_cpu_ms(&mt, 50).unwrap();
    if ms.is_empty() {
        println!("[gpu_da] KHÔNG có truy vấn thời điểm — dùng đồng hồ CPU (cận trên)");
        ms.push(cpu);
    }
    ms.sort_by(f64::total_cmp);
    let trung_vi = ms[ms.len() / 2];
    println!("[gpu_da] {n} đỉnh ({} ảnh hưởng): GPU trung vị {trung_vi:.3} ms (nhỏ nhất {:.3}, lớn nhất {:.3}); đồng hồ CPU nộp+chờ {cpu:.3} ms/khung (ngưỡng ≤ 1,5 ms GPU)", da.xuong.len(), ms[0], ms[ms.len() - 1]);
    assert!(trung_vi <= 1.5, "GPU {trung_vi:.3} ms > 1,5 ms");
    assert_eq!(so_loi_gpu(), 0);
}

/// Ống đứng cao 1 m, `vong` × `hang` đỉnh, 3 xương xếp theo chiều cao (2 xương/đỉnh), uv theo lưới.
fn ong_gia(vong: u32, hang: u32) -> (Vec<Vec3>, Vec<Vec3>, Da, Vec<Vec2>, Vec<[u32; 3]>) {
    let (mut dinh, mut phap, mut uv, mut tam) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut da = Da { con_tro: vec![0], xuong: Vec::new(), trong_so: Vec::new() };
    for j in 0..hang {
        let y = j as f32 / (hang - 1) as f32;
        for i in 0..vong {
            let a = std::f32::consts::TAU * i as f32 / vong as f32;
            dinh.push(Vec3::new(0.12 * a.cos(), y, 0.12 * a.sin()));
            phap.push(Vec3::new(a.cos(), 0.0, a.sin()));
            uv.push(Vec2::new(i as f32 / vong as f32, y));
            let t = y * 2.0;
            let b = (t as u32).min(1);
            let w = t - b as f32;
            da.xuong.extend([b, b + 1]);
            da.trong_so.extend([1.0 - w, w]);
            da.con_tro.push(da.xuong.len() as u32);
        }
    }
    for j in 0..hang - 1 {
        for i in 0..vong {
            let (a, b) = (j * vong + i, j * vong + (i + 1) % vong);
            tam.push([a, a + vong, b]);
            tam.push([b, a + vong, b + vong]);
        }
    }
    (dinh, phap, da, uv, tam)
}

fn tu_the(t: f32) -> Vec<Mat4> {
    (0..3).map(|k| Mat4::from_rotation_translation(Quat::from_rotation_z(0.5 * (t + k as f32).sin()), Vec3::new(0.05 * k as f32 * t.cos(), 0.0, 0.0))).collect()
}

/// Cảnh dùng một lưới. `gpu`: Some = gắn da GPU rồi vẽ thẳng bộ đệm; None = gắn da CPU (`lbs_dinh`) rồi `tai_luoi` thường.
struct Canh1 {
    gpu: Option<GanDaGpu>,
    t: f32,
    vat: Vec<VatVe>,
    den: Vec<Den>,
}

impl UngDung for Canh1 {
    fn giao_dien(&mut self, _ctx: &egui::Context) {}
    fn khung(&mut self, _dt: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        let (dinh, phap, da, uv, tam) = ong_gia(64, 200);
        let mt = tu_the(self.t);
        if self.vat.is_empty() {
            let id = match &self.gpu {
                Some(g) => g.dang_ky(bv, Some(uv.clone()), tam.clone()).expect("bộ vẽ phải nhận lưới GPU"),
                None => {
                    let (mut vt, mut ph) = (Vec::new(), phap_cpu(&phap, &da, &mt));
                    lbs_dinh(&dinh, &da, &mt, &mut vt);
                    ph.truncate(vt.len());
                    bv.tai_luoi(&LuoiVe { vi_tri: vt, phap: ph, uv: Some(uv), tam, dong: false })
                }
            };
            self.vat.push(VatVe { luoi: id, vat_lieu: VatLieu::Don([0.7, 0.5, 0.4]), hien: true, ma_chon: 0 });
        }
        if let Some(g) = &self.gpu {
            g.gan(&mt).unwrap(); // mỗi khung: chỉ ghi 3 ma trận + chạy compute
        }
        let den = &self.den;
        Canh { vat: &self.vat, den, nen: Nen::Phang([0.05; 3]), hop: (Vec3::new(-0.4, 0.0, -0.4), Vec3::new(0.4, 1.0, 0.4)), ..Default::default() }
    }
    fn tieu_de(&self) -> String {
        "ống gắn da".into()
    }
}

fn canh1(gpu: Option<GanDaGpu>, t: f32) -> Canh1 {
    let den = vec![Den { huong: Vec3::new(-0.3, -0.5, -0.8).normalize(), mau: [1.0; 3], cuong_do: 2.0, bong: false, diem: None, ..Den::default() }];
    Canh1 { gpu, t, vat: Vec::new(), den }
}

#[test]
fn bo_ve_ve_thang_bo_dem_gan_da_khong_chep_cpu() {
    if !co_gpu() {
        return;
    }
    let g = gpu_chung().unwrap();
    let (dinh, phap, da, _, _) = ong_gia(64, 200);
    let gan = GanDaGpu::moi(&g.may, &g.hang, &dinh, &phap, &da).unwrap();
    let mut may = MayQuay::default();
    (may.tam, may.khoang_cach, may.ban_kinh) = (Vec3::new(0.0, 0.5, 0.0), 2.0, 0.6);
    let t_cuoi = 1.3;
    let mut a = canh1(Some(gan), t_cuoi);
    let mut nm = NgoaiMan::moi(g);
    nm.tu_don(false);
    let a1 = nm.ve(&mut a, 320, 240, &may, 0.0).unwrap();
    let b1 = byte_ghi_khung_cuoi();
    a.t = t_cuoi + 0.4; // đổi tư thế rồi vẽ lại, rồi trở về t_cuoi
    let a2 = nm.ve(&mut a, 320, 240, &may, 0.0).unwrap();
    let b2 = byte_ghi_khung_cuoi();
    a.t = t_cuoi;
    let a3 = nm.ve(&mut a, 320, 240, &may, 0.0).unwrap();
    let b3 = byte_ghi_khung_cuoi();
    println!("[gpu_da] byte ghi lên GPU qua bộ vẽ: khung 1 (tải uv + chỉ số) {b1}, khung 2 {b2}, khung 3 {b3} (cần 0 từ khung 2)");
    assert!(b1 > 0);
    assert_eq!((b2, b3), (0, 0), "khung sau còn ghi dữ liệu đỉnh lên GPU");
    let doi = xuong_anh::so::so_anh(&a1, &a2, 8).unwrap().ti_le_lech;
    assert!(doi > 0.005, "đổi tư thế mà ảnh không đổi ({doi})");
    // gắn da CPU rồi tải lưới thường: phải ra cùng ảnh
    let cpu = nm.ve(&mut canh1(None, t_cuoi), 320, 240, &may, 0.0).unwrap();
    let (l3, l1, lc) = (xuong_anh::so::so_anh(&a3, &cpu, 2).unwrap().ti_le_lech, xuong_anh::so::so_anh(&a1, &a3, 0).unwrap().ti_le_lech, xuong_anh::so::so_anh(&a3, &cpu, 8).unwrap().ti_le_lech);
    println!("[gpu_da] ảnh GPU (khung 3) vs gắn da CPU: lệch {:.4} % (kênh >2/255), {:.4} % (>8/255); khung 1 vs 3 cùng tư thế: {:.4} %", l3 * 100.0, lc * 100.0, l1 * 100.0);
    assert!(lc <= 0.0005, "ảnh GPU lệch ảnh CPU {:.4} %", lc * 100.0);
    assert_eq!(l1, 0.0, "cùng tư thế phải trùng từng byte");
    assert_eq!(so_loi_gpu(), 0);
}
