//! Phần dùng chung của các test đọc GLB: dựng GLB tay (JSON tự do, kể cả accessor thưa/hỏng),
//! FK + LBS THAM CHIẾU riêng (f64, không phụ thuộc `dong_hoc`/`lbs` của lõi), kiểm bất biến.
#![allow(dead_code)]
use glam::{DMat4, DQuat, DVec3, Mat4, Vec3};
use xuong_glb::kieu::{HoatAnh, NhanVat};

/// Gom dữ liệu nhị phân + bufferView + accessor cho GLB tự dựng.
#[derive(Default)]
pub struct Dung {
    pub bin: Vec<u8>,
    pub view: Vec<String>,
    pub acc: Vec<String>,
}

impl Dung {
    /// Thêm một bufferView (căn 4); trả chỉ số view.
    pub fn view(&mut self, du: &[u8]) -> usize {
        let dau = self.bin.len();
        self.bin.extend_from_slice(du);
        while self.bin.len() % 4 != 0 {
            self.bin.push(0);
        }
        self.view.push(format!(r#"{{"buffer":0,"byteOffset":{dau},"byteLength":{}}}"#, du.len()));
        self.view.len() - 1
    }
    /// Thêm view + accessor; `them` = đuôi JSON thêm vào accessor (vd `,"min":[..],"max":[..]`).
    pub fn them(&mut self, du: &[u8], so: usize, kieu_so: u32, kieu: &str, them: &str) -> usize {
        let v = self.view(du);
        self.acc_tho(format!(r#"{{"bufferView":{v},"componentType":{kieu_so},"count":{so},"type":"{kieu}"{them}}}"#))
    }
    pub fn f32(&mut self, v: &[f32], thanh_phan: usize, kieu: &str, them: &str) -> usize {
        let b: Vec<u8> = v.iter().flat_map(|x| x.to_le_bytes()).collect();
        self.them(&b, v.len() / thanh_phan, 5126, kieu, them)
    }
    pub fn u32(&mut self, v: &[u32]) -> usize {
        let b: Vec<u8> = v.iter().flat_map(|x| x.to_le_bytes()).collect();
        self.them(&b, v.len(), 5125, "SCALAR", "")
    }
    /// Accessor JSON tự viết; trả chỉ số accessor.
    pub fn acc_tho(&mut self, s: String) -> usize {
        self.acc.push(s);
        self.acc.len() - 1
    }
    /// GLB từ phần JSON còn lại (không gồm ngoặc ngoài, không gồm buffers/bufferViews/accessors).
    pub fn glb(&self, phan: &str) -> Vec<u8> {
        let json = format!(
            r#"{{"asset":{{"version":"2.0"}},{phan},"buffers":[{{"byteLength":{}}}],"bufferViews":[{}],"accessors":[{}]}}"#,
            self.bin.len(),
            self.view.join(","),
            self.acc.join(",")
        );
        let mut json = json.into_bytes();
        while json.len() % 4 != 0 {
            json.push(b' ');
        }
        let tong = 12 + 8 + json.len() + 8 + self.bin.len();
        let mut ra = Vec::with_capacity(tong);
        ra.extend_from_slice(b"glTF");
        ra.extend_from_slice(&2u32.to_le_bytes());
        ra.extend_from_slice(&(tong as u32).to_le_bytes());
        ra.extend_from_slice(&(json.len() as u32).to_le_bytes());
        ra.extend_from_slice(b"JSON");
        ra.extend_from_slice(&json);
        ra.extend_from_slice(&(self.bin.len() as u32).to_le_bytes());
        ra.extend_from_slice(b"BIN\0");
        ra.extend_from_slice(&self.bin);
        ra
    }
}

/// Ma trận thế giới (f64) mọi xương: tư thế nghỉ (`ha = None`) hoặc khung `f` của hoạt ảnh.
/// Xương không có kênh giữ ma trận cục bộ nghỉ = nghi_cha⁻¹·nghi; có kênh: thành phần thiếu lấy từ nghỉ.
pub fn the_gioi(nv: &NhanVat, ha: Option<(&HoatAnh, usize)>) -> Vec<DMat4> {
    let k = &nv.khung;
    let mut ra: Vec<DMat4> = Vec::with_capacity(k.so_xuong());
    for (b, x) in k.xuong.iter().enumerate() {
        let nghi = x.nghi.as_dmat4();
        let l_nghi = match x.cha {
            Some(c) => k.xuong[c].nghi.as_dmat4().inverse() * nghi,
            None => nghi,
        };
        let kenh = ha.and_then(|(h, f)| h.kenh.iter().find(|kx| kx.xuong == b).map(|kx| (kx, f)));
        let l = match kenh {
            None => l_nghi,
            Some((kx, f)) => {
                let (s, r, t) = l_nghi.to_scale_rotation_translation();
                let t = kx.t.as_ref().map_or(t, |v| v[f].as_dvec3());
                let r = kx.r.as_ref().map_or(r, |v| v[f].as_dquat().normalize());
                let s = kx.s.as_ref().map_or(s, |v| v[f].as_dvec3());
                DMat4::from_scale_rotation_translation(s, r, t)
            }
        };
        let w = match x.cha {
            Some(c) => ra[c] * l,
            None => l,
        };
        ra.push(w);
    }
    ra
}

/// Giá trị nút gạt ở khung `f` (cùng thứ tự `nv.hinh`).
pub fn gia_tri_hinh(nv: &NhanVat, ha: Option<(&HoatAnh, usize)>) -> Vec<f32> {
    let mut v = vec![0.0; nv.hinh.len()];
    if let Some((h, f)) = ha {
        for (i, gt) in &h.hinh {
            v[*i] = gt[f];
        }
    }
    v
}

/// Gắn da tham chiếu: đỉnh nghỉ + Σ nút gạt, rồi Σ w·(W·nghịch_gắn)·p (f64). Không da → chỉ cộng nút gạt.
pub fn gan_da(nv: &NhanVat, tg: &[DMat4], hinh: &[f32]) -> Vec<Vec3> {
    let mut p: Vec<DVec3> = nv.dinh.iter().map(|v| v.as_dvec3()).collect();
    for (h, &g) in nv.hinh.iter().zip(hinh) {
        for (&i, d) in h.chi_so.iter().zip(&h.delta) {
            p[i as usize] += g as f64 * d.as_dvec3();
        }
    }
    let Some(da) = &nv.da else { return p.iter().map(|v| v.as_vec3()).collect() };
    let m: Vec<DMat4> = (0..nv.khung.so_xuong()).map(|b| tg[b] * nv.khung.nghich_gan_cua(b).as_dmat4()).collect();
    p.iter()
        .enumerate()
        .map(|(i, &x)| {
            let (xs, ws) = da.hang(i);
            if xs.is_empty() {
                return x.as_vec3();
            }
            xs.iter().zip(ws).map(|(&b, &w)| w as f64 * m[b as usize].transform_point3(x)).sum::<DVec3>().as_vec3()
        })
        .collect()
}

/// Lệch lớn nhất (m) giữa hai lưới cùng cỡ.
pub fn lech_max(a: &[Vec3], b: &[Vec3]) -> f32 {
    assert_eq!(a.len(), b.len(), "khác số đỉnh");
    a.iter().zip(b).map(|(x, y)| (*x - *y).abs().max_element()).fold(0.0, f32::max)
}

/// Bất biến mọi kết quả đọc phải giữ.
pub fn kiem_chung(nv: &NhanVat, ds_ha: &[HoatAnh]) {
    nv.kiem().unwrap_or_else(|e| panic!("NhanVat::kiem: {e}"));
    for (i, x) in nv.khung.xuong.iter().enumerate() {
        assert!(x.cha.is_none_or(|c| c < i), "xương {i} có cha đứng sau");
    }
    if let Some(da) = &nv.da {
        for i in 0..da.so_dinh() {
            let w = da.hang(i).1;
            assert!(w.iter().all(|&x| x > 0.0) && w.windows(2).all(|c| c[0] >= c[1]), "đỉnh {i}: trọng số ≤ 0 hoặc không giảm dần");
            let tong: f64 = w.iter().map(|&x| x as f64).sum();
            assert!(w.is_empty() || (tong - 1.0).abs() <= 1e-5, "đỉnh {i}: Σw = {tong}");
        }
    }
    for h in &nv.hinh {
        assert!(h.delta.iter().all(|d| *d != Vec3::ZERO), "nút gạt '{}' giữ delta 0", h.ten);
    }
    for a in ds_ha {
        for k in &a.kenh {
            assert!(k.xuong < nv.khung.so_xuong());
            for n in [k.t.as_ref().map(Vec::len), k.r.as_ref().map(Vec::len), k.s.as_ref().map(Vec::len)].into_iter().flatten() {
                assert_eq!(n, a.so_khung);
            }
        }
        assert!(a.hinh.iter().all(|(h, v)| *h < nv.hinh.len() && v.len() == a.so_khung));
    }
}

/// Ma trận đơn vị lệch tối đa (để kiểm nghi·nghịch_gắn ≈ I).
pub fn gan_don_vi(m: Mat4, sai: f32) -> bool {
    m.abs_diff_eq(Mat4::IDENTITY, sai)
}

/// Xoay quanh z (f64) — tiện cho test tư thế.
pub fn xoay_z(goc: f64) -> DQuat {
    DQuat::from_rotation_z(goc)
}

pub mod anh;
pub mod vl;
