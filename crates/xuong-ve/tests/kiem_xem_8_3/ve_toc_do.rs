//! XEM-8.3 (kiểm độc lập đợt 7) — (3) vẽ thẳng bộ đệm gắn da có bóng/sàn + (4) tốc độ 1 triệu đỉnh. Module con của `kiem_xem_8_3.rs`.
use super::*;

// ---------------------------------------------------------------- (3) vẽ thẳng

fn ong(vong: u32, hang: u32) -> (Vec<Vec3>, Vec<Vec3>, Da, Vec<Vec2>, Vec<[u32; 3]>) {
    let (mut dinh, mut phap, mut uv, mut tam) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut da = Da { con_tro: vec![0], xuong: vec![], trong_so: vec![] };
    for j in 0..hang {
        let y = j as f32 / (hang - 1) as f32;
        for i in 0..vong {
            let a = std::f32::consts::TAU * i as f32 / vong as f32;
            dinh.push(Vec3::new(0.12 * a.cos(), y, 0.12 * a.sin()));
            phap.push(Vec3::new(a.cos(), 0.0, a.sin()));
            uv.push(Vec2::new(i as f32 / vong as f32, y));
            let (t, b) = (y * 2.0, ((y * 2.0) as u32).min(1));
            da.xuong.extend([b, b + 1]);
            da.trong_so.extend([1.0 - (t - b as f32), t - b as f32]);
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

struct Canh1 {
    gpu: Option<GanDaGpu>,
    t: f32,
    vat: Vec<VatVe>,
    den: Vec<Den>,
    vl: VatLieu,
    /// `Some(k)`: ở khung thứ k gọi `ghi_dinh` + `bo` lên lưới GPU (phải bị bỏ qua / không hỏng).
    pha: bool,
    so_khung: u32,
}

impl UngDung for Canh1 {
    fn giao_dien(&mut self, _ctx: &egui::Context) {}
    fn khung(&mut self, _dt: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        let (dinh, phap, da, uv, tam) = ong(64, 100);
        let m = tu_the(self.t);
        self.so_khung += 1;
        if self.vat.is_empty() {
            let id = match &self.gpu {
                Some(g) => g.dang_ky(bv, Some(uv.clone()), tam.clone()).expect("bộ vẽ phải nhận lưới GPU"),
                None => {
                    let (mut vt, mut ph) = (Vec::new(), phap.clone());
                    lbs_dinh(&dinh, &da, &m, &mut vt);
                    // pháp tuyến CPU: như tác giả — tính lại cùng công thức
                    ph = ph.iter().enumerate().map(|(i, &n)| {
                        let (xs, ws) = da.hang(i);
                        let s: Vec3 = xs.iter().zip(ws).map(|(&b, &w)| w * m[b as usize].transform_vector3(n)).sum();
                        s.normalize_or(n)
                    }).collect();
                    bv.tai_luoi(&LuoiVe { vi_tri: vt, phap: ph, uv: Some(uv), tam, dong: false })
                }
            };
            self.vat.push(VatVe { luoi: id, vat_lieu: self.vl.clone(), hien: true, ma_chon: 0 });
        }
        if let Some(g) = &self.gpu {
            g.gan(&m).unwrap();
        }
        if self.pha && self.gpu.is_some() && self.so_khung == 2 {
            // lưới GPU không được ghi bằng `ghi_dinh` (chủ bộ đệm tự cập nhật)
            bv.ghi_dinh(self.vat[0].luoi, 0, &[Vec3::splat(9.0); 4], &[Vec3::Y; 4]);
        }
        Canh { vat: &self.vat, den: &self.den, nen: Nen::DaiMau([0.3, 0.3, 0.4], [0.05, 0.05, 0.06]), san: true, hop: (Vec3::new(-0.4, 0.0, -0.4), Vec3::new(0.4, 1.0, 0.4)), ..Default::default() }
    }
    fn tieu_de(&self) -> String {
        "kiểm 8.3".into()
    }
}

fn canh(gpu: Option<GanDaGpu>, vl: VatLieu, bong: bool) -> Canh1 {
    let den = vec![Den { huong: Vec3::new(-0.3, -0.6, -0.8).normalize(), mau: [1.0; 3], cuong_do: 2.0, bong, diem: None, ..Den::default() }];
    Canh1 { gpu, t: 1.3, vat: Vec::new(), den, vl, pha: false, so_khung: 0 }
}

fn may() -> MayQuay {
    let mut m = MayQuay::default();
    (m.tam, m.khoang_cach, m.ban_kinh, m.nghieng) = (Vec3::new(0.0, 0.5, 0.0), 2.0, 0.6, 0.5);
    m
}

/// (3) GPU vẽ thẳng cũng đúng khi có BÓNG ĐỔ + SÀN + BÓNG TIẾP XÚC (các lượt phụ đọc cùng bộ đệm), với vật liệu da.
/// `ghi_dinh` lên lưới GPU bị bỏ qua; bỏ lưới rồi gắn tiếp không hỏng.
#[test]
fn ve_thang_dung_ca_khi_co_bong_san_va_ghi_dinh_bi_bo_qua() {
    if !co_gpu() {
        return;
    }
    let g = gpu_chung().unwrap();
    let (dinh, phap, da, _, _) = ong(64, 100);
    let mut nm = NgoaiMan::moi(g);
    nm.tu_don(false);
    let truoc = so_loi_gpu();
    let vl_da = VatLieu::Da(VlDa::default());
    for (ten, vl) in [("Don", VatLieu::Don([0.7, 0.5, 0.4])), ("Da", vl_da)] {
        let gan = GanDaGpu::moi(&g.may, &g.hang, &dinh, &phap, &da).unwrap();
        let mut a = canh(Some(gan), vl.clone(), true);
        a.pha = true;
        let _a1 = nm.ve(&mut a, 320, 240, &may(), 0.0).unwrap();
        let a2 = nm.ve(&mut a, 320, 240, &may(), 0.0).unwrap(); // khung 2: ghi_dinh bị bỏ qua
        let a3 = nm.ve(&mut a, 320, 240, &may(), 0.0).unwrap();
        assert!(byte_ghi_khung_cuoi() == 0, "{ten}: khung 3 còn ghi {} byte", byte_ghi_khung_cuoi());
        let cpu = nm.ve(&mut canh(None, vl, true), 320, 240, &may(), 0.0).unwrap();
        let (l8, l2) = (xuong_anh::so::so_anh(&a3, &cpu, 8).unwrap().ti_le_lech, xuong_anh::so::so_anh(&a3, &cpu, 2).unwrap().ti_le_lech);
        let ghi = xuong_anh::so::so_anh(&a2, &a3, 0).unwrap().so_diem_lech;
        println!("[kiem_8_3] {ten}: GPU vs CPU (bóng+sàn): lệch {:.4} % (>8/255), {:.4} % (>2/255); khung có ghi_dinh vs không: {ghi} điểm", l8 * 100.0, l2 * 100.0);
        assert!(l8 <= 0.0005, "{ten}: ảnh GPU lệch CPU {:.4} %", l8 * 100.0);
        assert_eq!(ghi, 0, "{ten}: ghi_dinh lên lưới GPU làm đổi ảnh");
    }
    assert_eq!(so_loi_gpu(), truoc);
}

// ---------------------------------------------------------------- (4) tốc độ

/// 1 triệu đỉnh, 4–8 xương/đỉnh: thời gian khung. GPU timestamp nếu có (mọi chế độ), đồng hồ CPU (cận trên) chỉ chấm ở `--release`.
#[test]
fn mot_trieu_dinh_toc_do() {
    if !co_gpu() {
        return;
    }
    let g = gpu_chung().unwrap();
    let n = 1_000_000usize;
    let (dinh, phap, _) = ((0..n).map(|i| Vec3::new((i % 1000) as f32 * 1e-3, (i / 1000) as f32 * 1.8e-3, 0.1)).collect::<Vec<_>>(), vec![Vec3::Y; n], ());
    for k in [4u32, 8] {
        let hang: Vec<Vec<(u32, f32)>> = (0..n).map(|i| (0..k).map(|j| (((i as u32).wrapping_mul(2654435761).wrapping_add(j * 7)) % 110, 1.0 / k as f32)).collect()).collect();
        let da = da_don(&hang);
        let b = GanDaGpu::moi(&g.may, &g.hang, &dinh, &phap, &da).unwrap();
        let m = mt(110);
        for _ in 0..5 {
            b.gan(&m).unwrap();
        }
        let cpu = b.do_cpu_ms(&m, 60).unwrap();
        let (mut gpu, so) = (Vec::new(), b.co_truy_van_thoi_diem());
        if so {
            for _ in 0..15 {
                gpu.extend(b.do_gpu_ms(&m).unwrap());
            }
        }
        println!("[kiem_8_3] 1 000 000 đỉnh × {k} xương/đỉnh ({} ảnh hưởng): đồng hồ CPU nộp+chờ {cpu:.3} ms/khung; truy vấn GPU trên thiết bị chung: {}", da.xuong.len(), if so { format!("{gpu:?}") } else { "không có".into() });
        // K ≤ 4 là giới hạn của dự án (xuong-kieu `Da`); 8 xương/đỉnh chỉ in số đo, không chấm
        if !cfg!(debug_assertions) && k <= 4 {
            assert!(cpu <= 1.5, "{k} xương/đỉnh: {cpu:.3} ms");
        }
    }
}
