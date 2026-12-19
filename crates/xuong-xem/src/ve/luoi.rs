//! Bộ đệm của lưới da: vị trí + pháp tuyến ghi lại mỗi khung; chỉ số tam giác và chỉ số cạnh dựng lại khi `the_he` đổi.

use crate::kieu::KhungHinh;
use std::borrow::Cow;

/// Bỏ các tam giác trỏ ra ngoài `so_dinh` (file hỏng) để GPU không đọc bậy. Lưới lành thì không sao chép gì.
pub fn tam_hop_le(tam: &[[u32; 3]], so_dinh: usize) -> Cow<'_, [[u32; 3]]> {
    let tot = |t: &[u32; 3]| t.iter().all(|&i| (i as usize) < so_dinh);
    if tam.iter().all(tot) {
        Cow::Borrowed(tam)
    } else {
        Cow::Owned(tam.iter().filter(|t| tot(t)).copied().collect())
    }
}

/// Danh sách cạnh (cặp chỉ số) của lưới tam giác, mỗi cạnh một lần.
pub fn canh_tu_tam(tam: &[[u32; 3]]) -> Vec<u32> {
    let mut khoa: Vec<u64> = Vec::with_capacity(tam.len() * 3);
    for t in tam {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            if a != b {
                khoa.push(((a.min(b) as u64) << 32) | a.max(b) as u64);
            }
        }
    }
    khoa.sort_unstable();
    khoa.dedup();
    khoa.iter().flat_map(|k| [(k >> 32) as u32, *k as u32]).collect()
}

fn bo_dem(may: &wgpu::Device, nhan: &str, byte: u64, dung: wgpu::BufferUsages) -> wgpu::Buffer {
    may.create_buffer(&wgpu::BufferDescriptor { label: Some(nhan), size: byte.max(4), usage: dung | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false })
}

#[derive(Default)]
pub struct Luoi {
    vi_tri: Option<wgpu::Buffer>,
    phap: Option<wgpu::Buffer>,
    chi_so: Option<wgpu::Buffer>,
    canh: Option<wgpu::Buffer>,
    so_dinh: usize,
    so_chi_so: u32,
    so_canh: u32,
    the_he: Option<u64>,
    canh_cu: bool,
}

impl Luoi {
    pub fn cap_nhat(&mut self, may: &wgpu::Device, hang: &wgpu::Queue, k: &KhungHinh) {
        let n = k.dinh.len();
        if self.the_he != Some(k.the_he) || self.so_dinh != n {
            self.dung_lai(may, hang, k);
        }
        if n == 0 {
            return;
        }
        if let (Some(v), Some(p)) = (&self.vi_tri, &self.phap) {
            hang.write_buffer(v, 0, bytemuck::cast_slice(k.dinh));
            // pháp tuyến thiếu/thừa: ghi phần khớp, phần còn lại là 0 → shader tự tính pháp tuyến phẳng
            hang.write_buffer(p, 0, bytemuck::cast_slice(&k.phap[..k.phap.len().min(n)]));
        }
        if k.khung_day && self.canh_cu {
            let canh = canh_tu_tam(&tam_hop_le(k.tam, n));
            self.so_canh = canh.len() as u32;
            self.canh = (!canh.is_empty()).then(|| {
                let b = bo_dem(may, "chi_so_canh", canh.len() as u64 * 4, wgpu::BufferUsages::INDEX);
                hang.write_buffer(&b, 0, bytemuck::cast_slice(&canh));
                b
            });
            self.canh_cu = false;
        }
    }

    fn dung_lai(&mut self, may: &wgpu::Device, hang: &wgpu::Queue, k: &KhungHinh) {
        let n = k.dinh.len();
        *self = Luoi { the_he: Some(k.the_he), so_dinh: n, canh_cu: true, ..Default::default() };
        if n == 0 {
            return;
        }
        // bộ đệm mới toàn 0, nên pháp tuyến chưa ghi coi như "không có"
        self.vi_tri = Some(bo_dem(may, "dinh_vi_tri", n as u64 * 12, wgpu::BufferUsages::VERTEX));
        self.phap = Some(bo_dem(may, "dinh_phap", n as u64 * 12, wgpu::BufferUsages::VERTEX));
        let tam = tam_hop_le(k.tam, n);
        self.so_chi_so = (tam.len() * 3) as u32;
        if !tam.is_empty() {
            let b = bo_dem(may, "chi_so_tam", tam.len() as u64 * 12, wgpu::BufferUsages::INDEX);
            hang.write_buffer(&b, 0, bytemuck::cast_slice(&tam[..]));
            self.chi_so = Some(b);
        }
    }

    /// Vẽ mặt tam giác (ống dẫn đã đặt sẵn).
    pub fn ve_mat(&self, luot: &mut wgpu::RenderPass<'_>) {
        if let (Some(v), Some(p), Some(i)) = (&self.vi_tri, &self.phap, &self.chi_so) {
            luot.set_vertex_buffer(0, v.slice(..));
            luot.set_vertex_buffer(1, p.slice(..));
            luot.set_index_buffer(i.slice(..), wgpu::IndexFormat::Uint32);
            luot.draw_indexed(0..self.so_chi_so, 0, 0..1);
        }
    }

    /// Vẽ cạnh tam giác dạng đường (ống dẫn đã đặt sẵn).
    pub fn ve_canh(&self, luot: &mut wgpu::RenderPass<'_>) {
        if let (Some(v), Some(i)) = (&self.vi_tri, &self.canh) {
            luot.set_vertex_buffer(0, v.slice(..));
            luot.set_index_buffer(i.slice(..), wgpu::IndexFormat::Uint32);
            luot.draw_indexed(0..self.so_canh, 0, 0..1);
        }
    }
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn canh_khong_lap() {
        // hai tam giác chung cạnh 1–2 → 5 cạnh
        let c = canh_tu_tam(&[[0, 1, 2], [2, 1, 3]]);
        assert_eq!(c.len(), 10);
        assert_eq!(c, vec![0, 1, 0, 2, 1, 2, 1, 3, 2, 3]);
        assert!(canh_tu_tam(&[]).is_empty());
        assert_eq!(canh_tu_tam(&[[4, 4, 5]]), vec![4, 5]);
    }

    #[test]
    fn bo_tam_tro_ra_ngoai() {
        let tam = [[0, 1, 2], [1, 2, 9]];
        assert!(matches!(tam_hop_le(&tam, 10), Cow::Borrowed(_)));
        assert_eq!(&tam_hop_le(&tam, 3)[..], &[[0, 1, 2]]);
        assert!(tam_hop_le(&tam, 0).is_empty());
    }
}
