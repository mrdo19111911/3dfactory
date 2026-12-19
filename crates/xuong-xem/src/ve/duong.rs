//! Đường thẳng có màu: bộ đệm tự nới (dùng cho đoạn xương và sàn) + hàm dựng lưới sàn.

use crate::kieu::Doan;
use glam::Vec3;

/// Một đầu mút: vị trí + màu.
pub type DinhDuong = [f32; 6];

const O_SAN: f32 = 0.1;
const NUA_SAN: i32 = 20; // 20 ô mỗi phía = rộng 4 m
const MAU_SAN: [f32; 3] = [0.76, 0.78, 0.80];
const MAU_SAN_DAM: [f32; 3] = [0.64, 0.66, 0.68];

fn dinh(p: Vec3, m: [f32; 3]) -> DinhDuong {
    [p.x, p.y, p.z, m[0], m[1], m[2]]
}

pub fn tu_doan(doan: &[Doan], ra: &mut Vec<DinhDuong>) {
    ra.clear();
    ra.extend(doan.iter().flat_map(|&(a, b, m)| [dinh(a, m), dinh(b, m)]));
}

/// Lưới ô 10 cm rộng 4 m tại đáy hộp bao, tâm bám theo tâm hộp (làm tròn theo ô); cứ 5 ô một vạch đậm.
pub fn luoi_san(hop: (Vec3, Vec3)) -> Vec<DinhDuong> {
    if !(hop.0.is_finite() && hop.1.is_finite()) {
        return Vec::new();
    }
    let lam_tron = |v: f32| (v / O_SAN).round() * O_SAN;
    let (cx, cz, y) = (lam_tron((hop.0.x + hop.1.x) * 0.5), lam_tron((hop.0.z + hop.1.z) * 0.5), hop.0.y);
    let nua = NUA_SAN as f32 * O_SAN;
    let mut ra = Vec::with_capacity((NUA_SAN as usize * 2 + 1) * 4);
    for i in -NUA_SAN..=NUA_SAN {
        let (d, m) = (i as f32 * O_SAN, if i % 5 == 0 { MAU_SAN_DAM } else { MAU_SAN });
        ra.push(dinh(Vec3::new(cx + d, y, cz - nua), m));
        ra.push(dinh(Vec3::new(cx + d, y, cz + nua), m));
        ra.push(dinh(Vec3::new(cx - nua, y, cz + d), m));
        ra.push(dinh(Vec3::new(cx + nua, y, cz + d), m));
    }
    ra
}

#[derive(Default)]
pub struct BoDuong {
    bo_dem: Option<wgpu::Buffer>,
    suc_chua: usize,
    so: u32,
}

impl BoDuong {
    /// Ghi lại toàn bộ; bộ đệm tự nới gấp rưỡi khi không đủ chỗ.
    pub fn ghi(&mut self, may: &wgpu::Device, hang: &wgpu::Queue, d: &[DinhDuong]) {
        self.so = d.len() as u32;
        if d.is_empty() {
            return;
        }
        if self.bo_dem.is_none() || d.len() > self.suc_chua {
            self.suc_chua = (d.len() * 3 / 2).max(64);
            self.bo_dem = Some(may.create_buffer(&wgpu::BufferDescriptor {
                label: Some("duong_mau"),
                size: self.suc_chua as u64 * 24,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        if let Some(b) = &self.bo_dem {
            hang.write_buffer(b, 0, bytemuck::cast_slice(d));
        }
    }

    pub fn ve(&self, luot: &mut wgpu::RenderPass<'_>) {
        if let (Some(b), true) = (&self.bo_dem, self.so > 0) {
            luot.set_vertex_buffer(0, b.slice(..self.so as u64 * 24));
            luot.draw(0..self.so, 0..1);
        }
    }
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn san_rong_4m_tai_day_hop() {
        let s = luoi_san((Vec3::new(-0.33, 0.25, -0.1), Vec3::new(0.41, 1.9, 0.1)));
        assert_eq!(s.len(), 41 * 4);
        let (mut nho, mut lon) = (f32::MAX, f32::MIN);
        for d in &s {
            assert_eq!(d[1], 0.25);
            nho = nho.min(d[0]);
            lon = lon.max(d[0]);
        }
        assert!((lon - nho - 4.0).abs() < 1e-4);
        assert!(luoi_san((Vec3::NAN, Vec3::ONE)).is_empty());
    }

    #[test]
    fn doan_thanh_hai_dinh() {
        let mut ra = vec![[9.0; 6]];
        tu_doan(&[(Vec3::ZERO, Vec3::X, [1.0, 0.5, 0.0])], &mut ra);
        assert_eq!(ra, vec![[0.0, 0.0, 0.0, 1.0, 0.5, 0.0], [1.0, 0.0, 0.0, 1.0, 0.5, 0.0]]);
    }
}
