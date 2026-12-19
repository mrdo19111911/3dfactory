//! `impl BoVe for KhoLuoi` — con của `kho_luoi` để dùng được các trường riêng của `KhoLuoi`/`LuoiGpu`.

use super::*;
use crate::doan_doi::{doan_doi, GOP};
use crate::kieu::{AnhRgba8, BoVe, IdAnh, LuoiVe};

/// Tải ảnh lỗi → cảnh báo + id 0 (ảnh không lên bộ vẽ, vật liệu coi như không có ảnh).
fn id_hoac_0(id: IdAnh, r: Result<(), String>) -> IdAnh {
    r.map_or_else(
        |e| {
            eprintln!("xuong-ve: CẢNH BÁO tai_anh: {e} — bỏ qua, trả id 0");
            0
        },
        |()| id,
    )
}

impl BoVe for KhoLuoi {
    fn tai_luoi(&mut self, l: &LuoiVe) -> IdLuoi {
        let n = l.vi_tri.len();
        let tam = tam_hop_le(&l.tam, n).into_owned();
        let vi_tri = bo_dem(&self.may, "dinh_vi_tri", n as u64 * 12, wgpu::BufferUsages::VERTEX);
        // bộ đệm mới toàn 0: pháp tuyến thiếu → shader tự tính pháp tuyến phẳng (như crate cũ)
        let phap = bo_dem(&self.may, "dinh_phap", n as u64 * 12, wgpu::BufferUsages::VERTEX);
        let uv = bo_dem(&self.may, "dinh_uv", n as u64 * 8, wgpu::BufferUsages::VERTEX);
        let chi_so = (!tam.is_empty()).then(|| bo_dem(&self.may, "chi_so_tam", tam.len() as u64 * 12, wgpu::BufferUsages::INDEX));
        if n > 0 {
            self.ghi(&vi_tri, 0, bytemuck::cast_slice(&l.vi_tri), false);
            self.ghi(&phap, 0, bytemuck::cast_slice(&l.phap[..l.phap.len().min(n)]), false);
            if let Some(t) = l.uv.as_deref().filter(|t| !t.is_empty()) {
                self.ghi(&uv, 0, bytemuck::cast_slice(&t[..t.len().min(n)]), false);
            }
        }
        if let Some(b) = &chi_so {
            self.ghi(b, 0, bytemuck::cast_slice(&tam), false);
        }
        let id = self.cap_id();
        let ban = l.dong.then(|| {
            let mut p = l.phap[..l.phap.len().min(n)].to_vec();
            p.resize(n, Vec3::ZERO); // khớp bộ đệm GPU: phần thiếu là 0
            (l.vi_tri.clone(), p)
        });
        let lg = LuoiGpu { vi_tri, phap, uv, chi_so, so_dinh: n as u32, so_chi_so: tam.len() as u32 * 3, canh: None, tam, ban, ngoai: false };
        self.luoi.insert(id, lg);
        id
    }

    fn ghi_dinh(&mut self, id: IdLuoi, dau: u32, vi_tri: &[Vec3], phap: &[Vec3]) {
        let Some(l) = self.luoi.get(&id) else {
            return eprintln!("xuong-ve: CẢNH BÁO ghi_dinh: lưới {id} không có — bỏ qua");
        };
        if l.ngoai {
            return eprintln!("xuong-ve: CẢNH BÁO ghi_dinh: lưới {id} do bên ngoài giữ bộ đệm (gắn da GPU) — bỏ qua");
        }
        if vi_tri.len() != phap.len() || dau as usize + vi_tri.len() > l.so_dinh as usize {
            return eprintln!("xuong-ve: CẢNH BÁO ghi_dinh: lưới {id} ({} đỉnh), đầu {dau}, {} vị trí, {} pháp — bỏ qua", l.so_dinh, vi_tri.len(), phap.len());
        }
        if vi_tri.is_empty() {
            return;
        }
        let (v, p, d) = (l.vi_tri.clone(), l.phap.clone(), dau as usize);
        let mut doan = std::mem::take(&mut self.nhap_doan);
        doan.clear();
        match self.luoi.get_mut(&id).and_then(|l| l.ban.as_mut()) {
            Some((bv, bp)) => {
                let (bv, bp) = (&mut bv[d..d + vi_tri.len()], &mut bp[d..d + vi_tri.len()]);
                doan_doi((bv, bp), (vi_tri, phap), GOP, |r| doan.push(r));
                for r in &doan {
                    bv[r.clone()].copy_from_slice(&vi_tri[r.clone()]);
                    bp[r.clone()].copy_from_slice(&phap[r.clone()]);
                }
            }
            None => doan.push(0..vi_tri.len()),
        }
        for r in &doan {
            let o = (d + r.start) as u64 * 12;
            self.ghi(&v, o, bytemuck::cast_slice(&vi_tri[r.clone()]), true);
            self.ghi(&p, o, bytemuck::cast_slice(&phap[r.clone()]), true);
        }
        self.nhap_doan = doan;
    }

    fn tai_anh(&mut self, a: &AnhRgba8) -> IdAnh {
        let id = self.cap_id();
        id_hoac_0(id, self.anh.tai(id, a))
    }

    fn tai_anh_san(&mut self, a: &AnhRgba8, nho: &[AnhRgba8]) -> IdAnh {
        let id = self.cap_id();
        id_hoac_0(id, self.anh.tai_san(id, a, nho))
    }

    fn tai_luoi_gpu(&mut self, l: &LuoiGpuNgoai) -> Option<IdLuoi> {
        KhoLuoi::tai_luoi_gpu(self, l)
    }

    fn bo(&mut self, id: IdLuoi) {
        if self.luoi.remove(&id).is_none() {
            eprintln!("xuong-ve: CẢNH BÁO bo: lưới {id} không có");
        }
    }

    fn bo_anh(&mut self, id: IdAnh) {
        if !self.anh.bo(id) {
            eprintln!("xuong-ve: CẢNH BÁO bo_anh: ảnh {id} không có");
        }
    }
}
