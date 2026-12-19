//! Dữ liệu GIẢ để crate chạy và thử độc lập (XUAT-3.1): khung đủ 55 xương VRM (+2 xương tóc lớp Mềm) của một
//! người cao ~1,6 m ở tư thế chữ T, bản tư thế A (tay hạ 50°) cho XUAT-3.7, lưới nhỏ có da (mỗi xương một tam
//! giác gắn cứng), 3 nút gạt, chuyển động 4 khung, `ThemVrm` giả (meta, 3 biểu cảm, 1 chuỗi lò xo + 1 collider).
//! Hệ glTF: mét, y lên, mặt +z, +x = bên TRÁI nhân vật; cột Y của `nghi` = hướng đầu→đuôi xương.
//! Dựng thẳng bằng trường struct; chỉ gọi hàm lõi đã có thân thật (`BoKhung::moi`, `ChuyenDong::nghi`).

use crate::kieu::{BieuCamVrm, ChuThichNguoiDau, DaiNhin, KieuNguoiDau, KieuNhin, MetaVrm, NhinVrm, ThemVrm};
use glam::{Mat4, Quat, Vec3};
use std::collections::BTreeMap;
use xuong_kieu::kieu::{
    BoKhung, BoVaCham, Cau, ChuoiLoXo, ChuyenDong, Da, Hinh, HinhVaCham, KhopLoXo, LopXuong, NhanVat, TenVrm, Xuong,
};

/// Số xương humanoid VRM trong khung giả; hai xương tóc nằm sau (chỉ số 55, 56).
pub const SO_XUONG_VRM: usize = 55;
/// Tên hai xương tóc (lớp Mềm) dùng cho chuỗi lò xo giả.
pub const TEN_TOC: [&str; 2] = ["toc_0", "toc_1"];
/// Góc hạ tay của bản tư thế A (độ) — như `ha_tay_do` của tư thế nghỉ hiện tại.
pub const HA_TAY_DO: f32 = 50.0;
/// Tên 3 nút gạt của lưới giả (trên tam giác của xương head).
pub const TEN_HINH: [&str; 3] = ["mat_cuoi", "chop_mat", "mieng_a"];

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// (đầu, đuôi) 9 xương thân/đầu, theo thứ tự `TenVrm::TAT_CA`.
const THAN: [(Vec3, Vec3); 9] = [
    (v(0.0, 0.95, 0.0), v(0.0, 1.05, 0.0)),      // hips
    (v(0.0, 1.05, 0.0), v(0.0, 1.18, 0.0)),      // spine
    (v(0.0, 1.18, 0.0), v(0.0, 1.30, 0.0)),      // chest
    (v(0.0, 1.30, 0.0), v(0.0, 1.42, 0.0)),      // upperChest
    (v(0.0, 1.42, 0.0), v(0.0, 1.50, 0.0)),      // neck
    (v(0.0, 1.50, 0.0), v(0.0, 1.62, 0.0)),      // head
    (v(0.032, 1.56, 0.07), v(0.032, 1.56, 0.09)), // leftEye
    (v(-0.032, 1.56, 0.07), v(-0.032, 1.56, 0.09)), // rightEye
    (v(0.0, 1.52, 0.02), v(0.0, 1.48, 0.09)),    // jaw
];

/// (đầu, đuôi) 11 xương đầu của khối bên TRÁI (vai…ngón cái); 12 đốt bốn ngón dựng ở `ngon`.
const BEN: [(Vec3, Vec3); 11] = [
    (v(0.02, 1.38, 0.0), v(0.17, 1.38, 0.0)),      // shoulder
    (v(0.17, 1.38, 0.0), v(0.43, 1.38, 0.0)),      // upperArm
    (v(0.43, 1.38, 0.0), v(0.68, 1.38, 0.0)),      // lowerArm
    (v(0.68, 1.38, 0.0), v(0.77, 1.38, 0.008)),    // hand
    (v(0.09, 0.92, 0.0), v(0.09, 0.50, 0.0)),      // upperLeg
    (v(0.09, 0.50, 0.0), v(0.09, 0.08, 0.0)),      // lowerLeg
    (v(0.09, 0.08, 0.0), v(0.09, 0.02, 0.12)),     // foot
    (v(0.09, 0.02, 0.12), v(0.09, 0.02, 0.18)),    // toes
    (v(0.70, 1.37, 0.025), v(0.73, 1.365, 0.05)),  // thumbMetacarpal
    (v(0.73, 1.365, 0.05), v(0.755, 1.36, 0.065)), // thumbProximal
    (v(0.755, 1.36, 0.065), v(0.775, 1.355, 0.075)), // thumbDistal
];

/// Đốt `j` (0..12) của bốn ngón trỏ/giữa/áp út/út, bên trái: dọc +x, mỗi ngón một độ sâu z.
fn ngon(j: usize) -> (Vec3, Vec3) {
    const Z: [f32; 4] = [0.025, 0.008, -0.01, -0.028];
    const X: [f32; 4] = [0.77, 0.805, 0.83, 0.85];
    let (n, d) = (j / 3, j % 3);
    (v(X[d], 1.38, Z[n]), v(X[d + 1], 1.38, Z[n]))
}

/// (đầu, đuôi) của xương VRM `t`, tay (vai không tính) hạ `ha_do` độ quanh đầu upperArm, trục z.
pub fn dau_duoi(t: TenVrm, ha_do: f32) -> (Vec3, Vec3) {
    let i = t.chi_so();
    if i < 9 {
        return THAN[i];
    }
    let phai = i >= 9 + 23;
    let k = (i - 9) % 23;
    let (mut a, mut b) = if k < 11 { BEN[k] } else { ngon(k - 11) };
    let la_tay = matches!(k, 1..=3) || k >= 8;
    if la_tay && ha_do != 0.0 {
        let tru = BEN[1].0;
        let q = Quat::from_rotation_z(-ha_do.to_radians());
        a = tru + q * (a - tru);
        b = tru + q * (b - tru);
    }
    if phai {
        a.x = -a.x;
        b.x = -b.x;
    }
    (a, b)
}

/// Ma trận nghỉ từ đầu/đuôi: cột Y = hướng đầu→đuôi, cột X = Y × Z₀ (Z₀ = +z, hoặc −y khi xương gần dọc z),
/// cột Z = X × Y (hệ phải, trực chuẩn), cột W = đầu. Trả kèm độ dài.
pub fn ma_tran_nghi(dau: Vec3, duoi: Vec3) -> (Mat4, f32) {
    let y = (duoi - dau).normalize();
    let z0 = if y.z.abs() > 0.9 { Vec3::NEG_Y } else { Vec3::Z };
    let x = y.cross(z0).normalize();
    let z = x.cross(y);
    (Mat4::from_cols(x.extend(0.0), y.extend(0.0), z.extend(0.0), dau.extend(1.0)), (duoi - dau).length())
}

fn xuong(ten: &str, cha: Option<usize>, dau: Vec3, duoi: Vec3, lop: LopXuong) -> Xuong {
    let (nghi, dai) = ma_tran_nghi(dau, duoi);
    Xuong { ten: ten.to_string(), cha, nghi, dai, lop }
}

/// Khung 55 xương VRM (thứ tự `TenVrm::TAT_CA`, cha theo `cha_chuan`) + 2 xương tóc dưới head; tay hạ `ha_do`°.
pub fn dung_khung(ha_do: f32) -> BoKhung {
    let mut ds: Vec<Xuong> = TenVrm::TAT_CA
        .iter()
        .map(|&t| {
            let (a, b) = dau_duoi(t, ha_do);
            xuong(t.ten(), t.cha_chuan().map(TenVrm::chi_so), a, b, LopXuong::Chinh)
        })
        .collect();
    let dau = TenVrm::Head.chi_so();
    ds.push(xuong(TEN_TOC[0], Some(dau), v(0.0, 1.60, -0.08), v(0.0, 1.50, -0.11), LopXuong::Mem));
    ds.push(xuong(TEN_TOC[1], Some(SO_XUONG_VRM), v(0.0, 1.50, -0.11), v(0.0, 1.40, -0.12), LopXuong::Mem));
    let ten_vrm = TenVrm::TAT_CA.iter().map(|&t| (t, t.chi_so())).collect();
    BoKhung::moi(ds, ten_vrm).expect("khung giả hợp lệ")
}

/// Khung giả ở tư thế chữ T (tay ngang ±x).
pub fn khung_gia() -> BoKhung { dung_khung(0.0) }
/// Khung giả ở tư thế A (tay hạ `HA_TAY_DO`°) — đầu vào thử của XUAT-3.7.
pub fn khung_gia_a() -> BoKhung { dung_khung(HA_TAY_DO) }

/// Lưới giả trên khung: xương i có tam giác đỉnh 3i..3i+3 gắn cứng (w = 1) vào xương i; 3 nút gạt trên head.
pub fn nhan_vat_tren(khung: BoKhung, ten: &str) -> NhanVat {
    let n = khung.so_xuong();
    let (mut dinh, mut tam) = (Vec::with_capacity(3 * n), Vec::with_capacity(n));
    for i in 0..n {
        let (a, b, x) = (khung.dau(i), khung.duoi(i), khung.xuong[i].nghi.x_axis.truncate());
        let s = 3 * i as u32;
        dinh.extend([a + x * 0.01, a + (b - a) * 0.8, a - x * 0.01]);
        tam.push([s, s + 1, s + 2]);
    }
    let da = Da {
        con_tro: (0..=3 * n as u32).collect(),
        xuong: (0..3 * n as u32).map(|d| d / 3).collect(),
        trong_so: vec![1.0; 3 * n],
    };
    let h = 3 * TenVrm::Head.chi_so() as u32;
    let hinh_gia = |ten: &str, chi_so: Vec<u32>, d: Vec3| Hinh { ten: ten.into(), delta: vec![d; chi_so.len()], chi_so };
    let hinh = vec![
        hinh_gia(TEN_HINH[0], vec![h, h + 2], v(0.0, 0.004, 0.0)),
        hinh_gia(TEN_HINH[1], vec![h + 1], v(0.0, -0.005, 0.0)),
        hinh_gia(TEN_HINH[2], vec![h, h + 1, h + 2], v(0.0, 0.0, 0.003)),
    ];
    NhanVat {
        ten: ten.into(), dinh, tam, uv: None, phap: None, nhom: Vec::new(), khung, da: Some(da), hinh,
        ghi_chu: BTreeMap::new(),
    }
}

/// Người giả tư thế chữ T.
pub fn nhan_vat_t() -> NhanVat { nhan_vat_tren(khung_gia(), "nguoi_gia_t") }
/// Người giả tư thế A (tay hạ 50°).
pub fn nhan_vat_a() -> NhanVat { nhan_vat_tren(khung_gia_a(), "nguoi_gia_a") }

/// Chuyển động giả 4 khung, 30 fps: cẳng tay trái gập dần quanh trục z (0°, 20°, 40°, 60°), nút gạt "mieng_a".
pub fn chuyen_dong_gia(khung: &BoKhung) -> ChuyenDong {
    let mut cd = ChuyenDong::nghi(khung, 4, 30.0, "gap_tay");
    let b = TenVrm::LeftLowerArm.chi_so();
    for f in 0..4 {
        let o = cd.o(f, b);
        cd.xoay[o] = Quat::from_rotation_z((20.0 * f as f32).to_radians());
    }
    cd.hinh.push((TEN_HINH[2].to_string(), vec![0.0, 0.3, 0.6, 1.0]));
    cd
}

fn bieu_cam(ten: &str, hinh: &str) -> BieuCamVrm {
    BieuCamVrm { ten: ten.into(), preset: true, hinh: vec![(hinh.into(), 1.0)], ..Default::default() }
}

/// `ThemVrm` giả: meta (tên/tác giả giả, còn lại mặc định bảo thủ), 3 biểu cảm preset (happy, blink, aa), 1 chuỗi
/// lò xo trên 2 xương tóc + 1 collider cầu ở head (nhóm "dau"), lookAt kiểu xương, firstPerson: nút lưới đặt
/// ngay sau các nút xương (57), kiểu "auto".
pub fn them_vrm_gia() -> ThemVrm {
    let meta = MetaVrm { name: "nguoi_gia".into(), authors: vec!["xuong-vrm gia".into()], ..Default::default() };
    let khop = |xuong| KhopLoXo { xuong, r_cham: 0.02, cung: 1.0, luc_trong: 0.0, huong_trong: Vec3::NEG_Y, can: 0.4 };
    let lo_xo = vec![ChuoiLoXo { khop: vec![khop(SO_XUONG_VRM), khop(SO_XUONG_VRM + 1)], nhom_va_cham: vec![0], tam: None }];
    let cau = Cau { xuong: TenVrm::Head.chi_so() as u32, tam: v(0.0, 0.08, 0.0), r: 0.09 };
    let va_cham = BoVaCham { hinh: vec![HinhVaCham::Cau(cau)], nhom: vec![("dau".into(), vec![0])] };
    let dai = DaiNhin { vao_toi_da: 90.0, ti_le_ra: 10.0 };
    let nhin = NhinVrm {
        lech_dau: v(0.0, 0.06, 0.07), kieu: KieuNhin::Xuong, ngang_trong: dai, ngang_ngoai: dai, doc_xuong: dai, doc_len: dai,
    };
    let bieu_cam = vec![bieu_cam("happy", TEN_HINH[0]), bieu_cam("blink", TEN_HINH[1]), bieu_cam("aa", TEN_HINH[2])];
    let nguoi_dau = vec![ChuThichNguoiDau { nut_luoi: SO_XUONG_VRM as u32 + 2, kieu: KieuNguoiDau::TuDong }];
    ThemVrm { meta, bieu_cam, lo_xo, va_cham, nhin: Some(nhin), nguoi_dau }
}

#[cfg(test)]
#[path = "gia_thu.rs"]
mod thu;
