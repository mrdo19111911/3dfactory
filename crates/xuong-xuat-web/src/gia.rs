//! Dữ liệu GIẢ để crate chạy và thử độc lập (XUAT-5.1): đầu giả 2 xương thân (cổ, đầu) + 6 xương mặt (con của
//! đầu), lưới 60 đỉnh có da trỏ cả xương mặt, `BieuCamGia` 3 biểu cảm, chuyển động 10 khung có khoá thừa.
//! Hệ glTF (mét, y lên, mặt +z, +x = bên trái nhân vật). Dựng trực tiếp bằng trường struct.

use crate::kieu::{GoiXuat, HoatAnhXuat};
use std::f64::consts::PI;
use xuong_kieu::kieu::*;

#[path = "gia_bieu_cam.rs"]
mod bieu_cam;
pub use bieu_cam::BieuCamGia;

pub const SO_XUONG_THAN: usize = 2;
pub const SO_XUONG_MAT: usize = 6;
/// Tâm và bán kính khối cầu đầu; số đỉnh mỗi vòng, số vòng (60 đỉnh).
pub const TAM_DAU: [f32; 3] = [0.0, 1.65, 0.0];
pub const BAN_KINH: f64 = 0.1;
pub const SO_VONG: usize = 10;
pub const SO_TANG: usize = 6;
/// Bán kính ảnh hưởng của một xương mặt lên đỉnh (mét).
pub const TAM_ANH_HUONG: f64 = 0.05;
/// Chuyển động giả: số khung, fps; khoá CẦN GIỮ sau khi rút (còn lại nằm đúng trên nội suy).
pub const SO_KHUNG: usize = 10;
pub const FPS: f32 = 30.0;
pub const KHOA_GIU_XOAY_DAU: [usize; 3] = [0, 4, 9];
pub const KHOA_GIU_TINH_TIEN_CO: [usize; 2] = [0, 9];
/// Tên 3 biểu cảm của `BieuCamGia` (chính tả ARKit).
pub const TEN_BIEU_CAM: [&str; 3] = ["jawOpen", "mouthSmileLeft", "browInnerUp"];

/// (tên, vị trí đầu xương) của 6 xương mặt — đặt sát mặt trước khối cầu.
const XUONG_MAT: [(&str, [f32; 3]); SO_XUONG_MAT] = [
    ("ham", [0.0, 1.58, 0.07]),
    ("khoe_mieng_trai", [0.035, 1.60, 0.09]),
    ("khoe_mieng_phai", [-0.035, 1.60, 0.09]),
    ("ma_trai", [0.06, 1.65, 0.08]),
    ("long_may_trai", [0.035, 1.72, 0.09]),
    ("long_may_phai", [-0.035, 1.72, 0.09]),
];

fn xuong(ten: &str, cha: Option<usize>, dau: [f32; 3], dai: f32, lop: LopXuong) -> Xuong {
    Xuong { ten: ten.into(), cha, nghi: Mat4::from_translation(Vec3::from(dau)), dai, lop }
}

/// Khung: 0 cổ (gốc), 1 đầu, 2..8 xương mặt (cha = đầu, lớp Mat). VRM: Neck, Head, Jaw (= "ham").
pub fn khung_gia() -> BoKhung {
    let mut ds = vec![
        xuong("co", None, [0.0, 1.45, 0.0], 0.10, LopXuong::Chinh),
        xuong("dau", Some(0), [0.0, 1.55, 0.0], 0.20, LopXuong::Chinh),
    ];
    ds.extend(XUONG_MAT.iter().map(|(t, p)| xuong(t, Some(1), *p, 0.02, LopXuong::Mat)));
    let vrm = vec![(TenVrm::Neck, 0), (TenVrm::Head, 1), (TenVrm::Jaw, 2)];
    BoKhung::moi(ds, vrm).expect("khung giả hợp lệ")
}

/// Một hàng da: xương mặt lấy 0,5·(1 − d/TAM_ANH_HUONG)⁺ (tổng ≤ 0,9), phần còn lại cho thân
/// (vòng dưới cùng: cổ/đầu chia đôi). Σ = 1 ở f64; sắp giảm dần, bỏ ô 0.
fn hang_da(p: Vec3, tang: usize) -> Vec<(u32, f64)> {
    let mut mat: Vec<(u32, f64)> = XUONG_MAT
        .iter()
        .enumerate()
        .map(|(j, (_, q))| {
            let d = p.distance(Vec3::from(*q)) as f64;
            ((SO_XUONG_THAN + j) as u32, 0.5 * (1.0 - d / TAM_ANH_HUONG).max(0.0))
        })
        .collect();
    let s: f64 = mat.iter().map(|h| h.1).sum();
    if s > 0.9 {
        mat.iter_mut().for_each(|h| h.1 *= 0.9 / s);
    }
    let con = 1.0 - mat.iter().map(|h| h.1).sum::<f64>();
    let mut hang = if tang == 0 { vec![(0, con * 0.5), (1, con * 0.5)] } else { vec![(1, con)] };
    hang.extend(mat);
    hang.retain(|h| h.1 > 0.0);
    hang.sort_by(|a, b| b.1.total_cmp(&a.1));
    hang
}

/// Đầu giả: khối cầu hở 6 vòng × 10 đỉnh (vĩ độ −50°..75°), 100 tam giác, da CSR trỏ cả 6 xương mặt.
pub fn nhan_vat_gia() -> NhanVat {
    let (mut dinh, mut da) = (Vec::new(), Da { con_tro: vec![0], ..Default::default() });
    for t in 0..SO_TANG {
        let phi = (-50.0 + 25.0 * t as f64).to_radians();
        for v in 0..SO_VONG {
            let th = 2.0 * PI * v as f64 / SO_VONG as f64; // v = 0 → mặt trước (+z)
            let r = BAN_KINH * phi.cos();
            let p = Vec3::from(TAM_DAU) + Vec3::new((r * th.sin()) as f32, (BAN_KINH * phi.sin()) as f32, (r * th.cos()) as f32);
            for (b, w) in hang_da(p, t) {
                da.xuong.push(b);
                da.trong_so.push(w as f32);
            }
            da.con_tro.push(da.xuong.len() as u32);
            dinh.push(p);
        }
    }
    let mut tam = Vec::new();
    let n = SO_VONG as u32;
    for t in 0..SO_TANG as u32 - 1 {
        for v in 0..n {
            let (a, b) = (t * n + v, t * n + (v + 1) % n);
            tam.push([a, a + n, b]);
            tam.push([b, a + n, b + n]);
        }
    }
    NhanVat { ten: "dau_gia".into(), dinh, tam, khung: khung_gia(), da: Some(da), ..Default::default() }
}

/// 10 khung, 30 fps, không lặp: đầu gật quanh X 0 → 20° (khung 0..4, tuyến tính theo góc) rồi giữ 20°;
/// cổ trượt +x 2 mm/khung suốt. Khoá cần giữ: `KHOA_GIU_XOAY_DAU`, `KHOA_GIU_TINH_TIEN_CO`.
pub fn chuyen_dong_gia(nv: &NhanVat) -> ChuyenDong {
    let mut cd = ChuyenDong::nghi(&nv.khung, SO_KHUNG, FPS, "gat_dau");
    cd.lap = false;
    for f in 0..SO_KHUNG {
        let goc = 20f32.to_radians() * (f.min(4) as f32 / 4.0);
        let o = cd.o(f, 1);
        cd.xoay[o] = Quat::from_rotation_x(goc);
        let o = cd.o(f, 0);
        cd.tinh_tien[o] = Vec3::new(0.002 * f as f32, 0.0, 0.0);
    }
    cd
}

/// `chuyen_dong_gia` dưới dạng `HoatAnhXuat` (giá trị tuyệt đối cục bộ), kênh xoay + tịnh tiến của cổ và đầu.
pub fn hoat_anh_gia() -> HoatAnhXuat {
    let nv = nhan_vat_gia();
    let cd = chuyen_dong_gia(&nv);
    let nghi = nghi_cuc_bo(&nv.khung);
    let kenh = |b: usize| {
        let q = (0..SO_KHUNG).map(|f| (nghi[b].r * cd.xoay[cd.o(f, b)]).normalize()).collect();
        let t = (0..SO_KHUNG).map(|f| nghi[b].t + cd.tinh_tien[cd.o(f, b)]).collect();
        ((b as u32, q), (b as u32, t))
    };
    let ((x0, t0), (x1, t1)) = (kenh(0), kenh(1));
    HoatAnhXuat {
        ten: cd.ten.clone(),
        thoi_gian: (0..SO_KHUNG).map(|f| f as f32 / FPS).collect(),
        xoay: vec![x0, x1],
        tinh_tien: vec![t0, t1],
        hinh: None,
        ..Default::default()
    }
}

/// Ảnh `rong × cao` RGBA8 sRGB bàn cờ ô 4 điểm ảnh.
pub fn anh_gia(rong: u32, cao: u32) -> Anh {
    let dl = (0..rong * cao)
        .flat_map(|i| if ((i % rong) / 4 + (i / rong) / 4) % 2 == 0 { [204, 158, 133, 255] } else { [150, 110, 90, 255] });
    Anh::Tho(AnhRgba8 { rong, cao, dl: dl.collect(), srgb: true })
}

/// Gói dữ liệu giả sở hữu mọi thứ; `goi()` mượn ra `GoiXuat` (có `bieu_cam`, không vật liệu).
#[derive(Clone, Debug, PartialEq)]
pub struct DuLieuGiaWeb {
    pub nhan_vat: NhanVat,
    pub chuyen_dong: Vec<ChuyenDong>,
    pub bieu_cam: BieuCamGia,
    pub anh: Vec<Anh>,
}

impl DuLieuGiaWeb {
    pub fn moi() -> Self {
        let nv = nhan_vat_gia();
        let cd = chuyen_dong_gia(&nv);
        let bc = BieuCamGia::moi(&nv);
        DuLieuGiaWeb { nhan_vat: nv, chuyen_dong: vec![cd], bieu_cam: bc, anh: vec![anh_gia(64, 32)] }
    }

    pub fn goi(&self) -> GoiXuat<'_> {
        GoiXuat {
            ten: "dau_gia",
            nhan_vat: &self.nhan_vat,
            chuyen_dong: &self.chuyen_dong,
            vat_lieu: &[],
            anh: &self.anh,
            vrm: None,
            bieu_cam: Some(&self.bieu_cam),
        }
    }
}

#[cfg(test)]
#[path = "gia_thu.rs"]
mod thu;
