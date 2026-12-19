//! Dữ liệu GIẢ để crate chạy và thử độc lập: người 4 xương (bản glTF của `bo_xuong/gia.py`), 1 nút gạt thưa,
//! chuyển động 16 khung, ảnh 4×4, 1 vật liệu; `BoXuatGia` trả byte cố định.
//! Đổi trục Python (x, y, z) → glTF (x, z, −y): đổi hệ THẾ GIỚI, hệ cục bộ xương giữ nguyên (loi_interface §5).
//! Dựng trực tiếp bằng trường struct (các hàm lõi `nhan_vat_gia`, `Da::tu_bang_k`, `NhanVat::kiem` còn `todo!`).

use crate::kieu::{BoXuat, GoiXuat, KetQuaXuat, LoiXuat, ThongKeXuat, TuyChonXuat};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use glam::Vec4;
use xuong_kieu::kieu::*;

/// Khuỷu, cổ tay, cuối ống (x, mét), bán kính ống, độ cao trục ống (y glTF).
pub const KHUYU: f64 = 0.30;
pub const CO_TAY: f64 = 0.55;
pub const CUOI: f64 = 0.65;
pub const BAN_KINH: f64 = 0.04;
pub const CAO: f64 = 1.2;
/// Số đỉnh mỗi vòng, số tầng, số khung chuyển động giả.
pub const SO_VONG: usize = 12;
pub const SO_TANG: usize = 25;
pub const SO_KHUNG: usize = 16;
/// Byte cố định `BoXuatGia` trả về.
pub const BYTE_GIA: &[u8] = b"xuong-xuat:gia";

fn diem(x: f64, goc: f64, r: f64) -> Vec3 {
    // Python (x, r·cos g, 1.2 + r·sin g) → glTF (x, 1.2 + r·sin g, −r·cos g)
    Vec3::new(x as f32, (CAO + r * goc.sin()) as f32, (-r * goc.cos()) as f32)
}

fn khung_gia() -> BoKhung {
    // Mọi xương dọc +x: cột Y = +x, cột Z = truc_phu = +z glTF, cột X = Y × Z = −y.
    let xuong = |ten: &str, cha: Option<usize>, dau: f64, dai: f64| Xuong {
        ten: ten.into(),
        cha,
        nghi: Mat4::from_cols(Vec4::NEG_Y, Vec4::X, Vec4::Z, Vec4::new(dau as f32, CAO as f32, 0.0, 1.0)),
        dai: dai as f32,
        lop: LopXuong::Chinh,
    };
    let ds = vec![
        xuong("goc", None, -0.1, 0.1),
        xuong("canh_tay", Some(0), 0.0, KHUYU),
        xuong("cang_tay", Some(1), KHUYU, CO_TAY - KHUYU),
        xuong("ban_tay", Some(2), CO_TAY, CUOI - CO_TAY),
    ];
    let vrm = vec![(TenVrm::LeftUpperArm, 1), (TenVrm::LeftLowerArm, 2), (TenVrm::LeftHand, 3)];
    BoKhung::moi(ds, vrm).expect("khung giả hợp lệ")
}

fn tron(x: f64, tam_khop: f64) -> f64 {
    ((x - tam_khop) / 0.06 * 0.5 + 0.5).clamp(0.0, 1.0)
}

/// Da CSR: mỗi đỉnh xếp ỔN ĐỊNH giảm dần trọng số, bỏ ô 0.
fn da_gia(xs: &[f64]) -> Da {
    let mut da = Da { con_tro: vec![0], ..Default::default() };
    for &x in xs {
        let (w2, w3) = (tron(x, KHUYU) * (1.0 - tron(x, CO_TAY)), tron(x, CO_TAY));
        let mut hang = [(0u32, 0.0), (1, 1.0 - w2 - w3), (2, w2), (3, w3)];
        hang.sort_by(|a, b| b.1.total_cmp(&a.1));
        for (b, w) in hang.into_iter().filter(|h| h.1 > 0.0) {
            da.xuong.push(b);
            da.trong_so.push(w as f32);
        }
        da.con_tro.push(da.xuong.len() as u32);
    }
    da
}

/// Người giả: ống 12 × 25 đỉnh dọc +x, 4 xương goc → canh_tay → cang_tay → ban_tay, nút gạt thưa "phinh".
pub fn nhan_vat_gia() -> NhanVat {
    let (mut dinh, mut xs) = (Vec::new(), Vec::new());
    let mut phinh = Hinh { ten: "phinh".into(), ..Default::default() };
    for t in 0..SO_TANG {
        let x = CUOI * t as f64 / (SO_TANG - 1) as f64;
        for v in 0..SO_VONG {
            let g = 2.0 * PI * v as f64 / SO_VONG as f64;
            if (x - 0.42).abs() < 0.08 {
                phinh.chi_so.push(dinh.len() as u32);
                let r = BAN_KINH * 0.5; // Python: (dinh − (0,0,1.2)) bỏ x, × 0,5
                phinh.delta.push(Vec3::new(0.0, (r * g.sin()) as f32, (-r * g.cos()) as f32));
            }
            dinh.push(diem(x, g, BAN_KINH));
            xs.push(x);
        }
    }
    let mut tam = Vec::new();
    for t in 0..SO_TANG - 1 {
        for v in 0..SO_VONG {
            let (a, b) = ((t * SO_VONG + v) as u32, (t * SO_VONG + (v + 1) % SO_VONG) as u32);
            let n = SO_VONG as u32;
            tam.push([a, b, a + n]);
            tam.push([b, b + n, a + n]);
        }
    }
    let ghi_chu = BTreeMap::from([("nguon".to_string(), "gia".to_string())]);
    NhanVat {
        ten: "gia".into(),
        da: Some(da_gia(&xs)),
        dinh,
        tam,
        khung: khung_gia(),
        hinh: vec![phinh],
        ghi_chu,
        ..Default::default()
    }
}

/// 16 khung, 30 fps: gập khuỷu 0 → 90° → 0 quanh Z cục bộ cẳng tay, vặn cổ tay ±60° quanh Y cục bộ bàn tay,
/// "phinh" 0 → 1 → 0 (như `chuyen_dong_gia` Python; trục cục bộ không đổi khi đổi hệ thế giới).
pub fn chuyen_dong_gia(nv: &NhanVat) -> ChuyenDong {
    let mut cd = ChuyenDong::nghi(&nv.khung, SO_KHUNG, 30.0, "gia");
    let mut pha = Vec::with_capacity(SO_KHUNG);
    for f in 0..SO_KHUNG {
        let s = f as f64 / (SO_KHUNG - 1) as f64;
        let p = (PI * s).sin();
        let o = cd.o(f, 2);
        cd.xoay[o] = Quat::from_axis_angle(Vec3::Z, (p * PI / 2.0) as f32);
        let o = cd.o(f, 3);
        cd.xoay[o] = Quat::from_axis_angle(Vec3::Y, ((2.0 * PI * s).sin() * PI / 3.0) as f32);
        pha.push(p as f32);
    }
    cd.hinh.push(("phinh".into(), pha));
    cd
}

/// Ảnh 4×4 RGBA8 sRGB, ô bàn cờ hai màu da.
pub fn anh_gia() -> Anh {
    let dl = (0..16).flat_map(|i| if (i % 4 + i / 4) % 2 == 0 { [204, 158, 133, 255] } else { [150, 110, 90, 255] });
    Anh::Tho(AnhRgba8 { rong: 4, cao: 4, dl: dl.collect(), srgb: true })
}

/// Vật liệu "da" dùng ảnh 0.
pub fn vat_lieu_gia() -> MoTaVatLieu {
    MoTaVatLieu { ten: "da".into(), mau_goc: [0.80, 0.62, 0.52, 1.0], nham: 0.6, anh_mau: Some(0), ..Default::default() }
}

/// Gói dữ liệu giả sở hữu mọi thứ; `goi()` mượn ra `GoiXuat`.
#[derive(Clone, Debug, PartialEq)]
pub struct DuLieuGia {
    pub nhan_vat: NhanVat,
    pub chuyen_dong: Vec<ChuyenDong>,
    pub vat_lieu: Vec<MoTaVatLieu>,
    pub anh: Vec<Anh>,
}

impl DuLieuGia {
    pub fn moi() -> Self {
        let nv = nhan_vat_gia();
        let cd = chuyen_dong_gia(&nv);
        DuLieuGia { nhan_vat: nv, chuyen_dong: vec![cd], vat_lieu: vec![vat_lieu_gia()], anh: vec![anh_gia()] }
    }

    pub fn goi(&self) -> GoiXuat<'_> {
        GoiXuat {
            ten: "nhan_vat",
            nhan_vat: &self.nhan_vat,
            chuyen_dong: &self.chuyen_dong,
            vat_lieu: &self.vat_lieu,
            anh: &self.anh,
            vrm: None,
            bieu_cam: None,
        }
    }
}

/// Bộ xuất giả "gia" (đuôi "gia"): trả `BYTE_GIA` + thống kê đếm từ gói; lưới rỗng → `DauVaoSai`.
#[derive(Clone, Copy, Debug, Default)]
pub struct BoXuatGia;

impl BoXuat for BoXuatGia {
    fn ten(&self) -> &'static str {
        "gia"
    }
    fn duoi(&self) -> &'static str {
        "gia"
    }
    fn xuat(&self, goi: &GoiXuat, _tc: &TuyChonXuat) -> Result<KetQuaXuat, LoiXuat> {
        let nv = goi.nhan_vat;
        if nv.dinh.is_empty() || nv.tam.is_empty() {
            return Err(LoiXuat::DauVaoSai("lưới rỗng".into()));
        }
        let thong_ke = ThongKeXuat {
            so_xuong: nv.khung.so_xuong() as u32,
            so_dinh: nv.dinh.len() as u32,
            so_tam: nv.tam.len() as u32,
            so_hinh: nv.hinh.len() as u32,
            so_hoat_anh: goi.chuyen_dong.len() as u32,
            so_khung: goi.chuyen_dong.iter().map(|c| c.so_khung as u32).sum(),
            co_tep: BYTE_GIA.len() as u64,
            ..Default::default()
        };
        Ok(KetQuaXuat { byte: BYTE_GIA.to_vec(), thong_ke, canh_bao: Vec::new() })
    }
}

#[cfg(test)]
#[path = "gia_thu.rs"]
mod thu;
