//! XUAT-3.7 — dựng lại tư thế nghỉ chữ T cho VRM (tư thế nghỉ hiện hạ tay 50°, `ha_tay_do`; 07 mục 8 rủi ro 1).
//!
//! VÌ SAO KHÔNG NƯỚNG LẠI LƯỚI: nướng `v' = Σ_c w_c·D_c·v` với IBM mới `(D_b·nghi_b)⁻¹` cho da ở khung f là
//! `Σ_b w_b·M_b(f)·D_b⁻¹·Σ_c w_c·D_c·v`, chỉ bằng `Σ_b w_b·M_b(f)·v` khi mọi `D` của đỉnh trùng nhau → đỉnh trộn
//! vai/nách (tay ↔ thân) lệch tới 13 mm, và trong LBS (IBM theo XƯƠNG, không theo đỉnh) không có `v'`, IBM nào sửa
//! được. VRM 1.0 (khác 0.x) không buộc xoay cục bộ nghỉ = đơn vị, không buộc IBM = nghịch đảo nghỉ; chỉ đòi tư thế
//! NGHỈ CỦA NÚT (TRS mặc định) là chữ T. Nên: giữ NGUYÊN đỉnh, nút gạt, pháp tuyến, da và IBM cũ (`nghich_gan`);
//! chỉ đổi `nghi_b → D_b·nghi_b`. Ma trận da `W_b(f)·IBM_b` mọi khung không đổi ⇒ lưới hoạt ảnh trùng về lý thuyết
//! (sai số còn lại chỉ là làm tròn f32 khi đổi kênh xoay, cỡ 1e-4 mm); lưới hiển thị ở nghỉ = `Σ w·D_b·v` = LBS
//! của lưới cũ ở tư thế T đúng tuyệt đối.
//!
//! Thuật toán (mọi phép xoay ở f64):
//! 1. Phép dời cứng thế giới `D_b` mỗi xương: xoay quanh trục đứng qua hông cho mặt hướng +z (chỉ khi lệch); rồi
//!    mỗi bên xoay cây con upperArm quanh đầu upperArm cho đoạn upperArm→lowerArm về ±x, xoay tiếp cây con
//!    lowerArm quanh đầu lowerArm cho đoạn lowerArm→hand về ±x (thẳng TỪNG ĐOẠN, cung ngắn nhất).
//! 1b. Xương PHỤ đã ghi luật (`ghi_chu["xuong_phu"]`) đặt theo luật dẫn động của miền DA thay vì dời cứng
//!    (`tu_the_t_phu`, XUAT-3.8 vòng 5).
//! 2. Khung mới: `nghi' = D·nghi`, `nghich_gan` = IBM cũ (`tu_the_t_luoi`).
//! 3. Chuyển động: tư thế thế giới mỗi khung giữ nguyên ⇒ chỉ xương gốc nhóm dời đổi độ lệch (`tu_the_t_cd`).
//! Chi phí O(xương + khung × xương đổi), không phụ thuộc số đỉnh.

use crate::humanoid::thieu_bat_buoc;
use crate::kieu::{BoKhung, ChuyenDong, LechChuT, LoiXuat, NhanVat, TenVrm};
use glam::{DMat4, DQuat, DVec3};

#[path = "tu_the_t_cd.rs"]
mod chuyen_dong;
#[path = "tu_the_t_luoi.rs"]
mod luoi;
#[path = "tu_the_t_phu.rs"]
mod phu;

use luoi::Doi;

fn loi<T>(s: String) -> Result<T, LoiXuat> {
    Err(LoiXuat::DauVaoSai(format!("chữ T: {s}")))
}

/// Chỉ số xương của `t` (đã kiểm bắt buộc ở đầu hàm công khai; thiếu → lỗi chứ không panic).
fn xuong(k: &BoKhung, t: TenVrm) -> Result<usize, LoiXuat> {
    k.vrm_xuong(t).ok_or_else(|| LoiXuat::ThieuXuongVrm(vec![t.ten().to_string()]))
}

fn kiem_bat_buoc(k: &BoKhung) -> Result<(), LoiXuat> {
    let thieu = thieu_bat_buoc(k);
    if thieu.is_empty() { Ok(()) } else { Err(LoiXuat::ThieuXuongVrm(thieu.iter().map(|t| t.ten().to_string()).collect())) }
}

/// (upperArm, lowerArm, hand, dấu trục x) của hai bên: trái +x, phải −x.
const BEN: [(TenVrm, TenVrm, TenVrm, f64); 2] = [
    (TenVrm::LeftUpperArm, TenVrm::LeftLowerArm, TenVrm::LeftHand, 1.0),
    (TenVrm::RightUpperArm, TenVrm::RightLowerArm, TenVrm::RightHand, -1.0),
];

/// Hướng đầu xương `tren` → đầu xương `tay` (đơn vị, f64).
fn huong_tay(k: &BoKhung, tren: TenVrm, tay: TenVrm) -> Result<DVec3, LoiXuat> {
    let d = k.dau(xuong(k, tay)?).as_dvec3() - k.dau(xuong(k, tren)?).as_dvec3();
    d.try_normalize().map_or_else(|| loi(format!("{} trùng {}", tay.ten(), tren.ten())), Ok)
}

/// Hướng mặt nằm ngang (đơn vị): trục trái–phải (hông + vai, trái − phải) × y. Mặt +z ⇔ trái = +x.
fn huong_mat(k: &BoKhung) -> Result<DVec3, LoiXuat> {
    let dau = |t| xuong(k, t).map(|i| k.dau(i).as_dvec3());
    let ngang = dau(TenVrm::LeftUpperLeg)? - dau(TenVrm::RightUpperLeg)? + dau(TenVrm::LeftUpperArm)? - dau(TenVrm::RightUpperArm)?;
    let mat = DVec3::new(-ngang.z, 0.0, ngang.x);
    mat.try_normalize().map_or_else(|| loi("không xác định được hướng mặt (hai bên trùng nhau theo phương ngang)".into()), Ok)
}

/// Đo độ lệch khỏi chữ T của khung (xem `LechChuT`). Thiếu xương tay/hông → `LoiXuat::ThieuXuongVrm`.
///
/// `tay_ngang_do` = góc lớn nhất giữa hướng upperArm→hand và ±x (trái +x, phải −x); `doan_tay_do` = như thế cho
/// từng đoạn upperArm→lowerArm, lowerArm→hand; `mat_z_do` = góc giữa hướng mặt nằm ngang và +z.
///
/// **XUAT-3.7** (hàm đo dùng cho tiêu chuẩn pass).
pub fn do_lech_chu_t(khung: &BoKhung) -> Result<LechChuT, LoiXuat> {
    kiem_bat_buoc(khung)?;
    let goc = |c: f64| c.clamp(-1.0, 1.0).acos().to_degrees();
    let trai = huong_tay(khung, TenVrm::LeftUpperArm, TenVrm::LeftHand)?;
    let phai = huong_tay(khung, TenVrm::RightUpperArm, TenVrm::RightHand)?;
    let mat = huong_mat(khung)?;
    let mut doan = 0f64;
    for (tren, duoi, tay, dau) in BEN {
        for (a, b) in [(tren, duoi), (duoi, tay)] {
            doan = doan.max(goc(dau * huong_tay(khung, a, b)?.x));
        }
    }
    Ok(LechChuT {
        tay_ngang_do: goc(trai.x).max(goc(-phai.x)) as f32,
        doan_tay_do: doan as f32,
        mat_z_do: mat.x.abs().atan2(mat.z).to_degrees() as f32,
    })
}

/// Đầu xương `b` sau phép dời hiện có.
fn dau_moi(k: &BoKhung, doi: &Doi, b: usize) -> DVec3 {
    let p = k.dau(b).as_dvec3();
    doi[b].map_or(p, |m| m.transform_point3(p))
}

/// Xoay cả cây con của `goc` quanh đầu `goc` (sau phép dời hiện có) theo cung ngắn nhất đưa hướng đầu `goc` →
/// đầu `ngon` về `truc`. Mọi xương trong cây con đang cùng một phép dời nên kết quả cũng trùng nhau từng bit.
fn xoay_cay(k: &BoKhung, doi: &mut Doi, goc: usize, ngon: usize, truc: DVec3) -> Result<(), LoiXuat> {
    let tru = dau_moi(k, doi, goc);
    let Some(huong) = (dau_moi(k, doi, ngon) - tru).try_normalize() else {
        return loi(format!("xương {} trùng đầu với {}", k.xuong[ngon].ten, k.xuong[goc].ten));
    };
    let xoay = DQuat::from_rotation_arc(huong, truc);
    if xoay.angle_between(DQuat::IDENTITY) < 1e-12 {
        return Ok(());
    }
    let r = DMat4::from_translation(tru) * DMat4::from_quat(xoay) * DMat4::from_translation(-tru);
    let n = k.so_xuong();
    let mut trong = vec![false; n];
    for b in goc..n {
        trong[b] = b == goc || k.xuong[b].cha.is_some_and(|c| trong[c]);
        if trong[b] {
            doi[b] = Some(r * doi[b].unwrap_or(DMat4::IDENTITY));
        }
    }
    Ok(())
}

/// Phép dời cứng từng xương (bước 1 của thuật toán).
fn tinh_doi(k: &BoKhung) -> Result<Doi, LoiXuat> {
    let mat = huong_mat(k)?;
    let a = mat.x.atan2(mat.z);
    let hong = k.dau(xuong(k, TenVrm::Hips)?).as_dvec3() * DVec3::new(1.0, 0.0, 1.0);
    let quay = if a.abs() > 1e-9 {
        Some(DMat4::from_translation(hong) * DMat4::from_quat(DQuat::from_rotation_y(-a)) * DMat4::from_translation(-hong))
    } else {
        None
    };
    let mut doi: Doi = vec![quay; k.so_xuong()];
    for (tren, duoi, tay, dau) in BEN {
        let (tren, duoi, tay) = (xuong(k, tren)?, xuong(k, duoi)?, xuong(k, tay)?);
        xoay_cay(k, &mut doi, tren, duoi, DVec3::X * dau)?;
        xoay_cay(k, &mut doi, duoi, tay, DVec3::X * dau)?;
    }
    Ok(doi)
}

/// Đưa nhân vật về tư thế nghỉ chữ T: xoay xương vai/tay/ngón cho từng đoạn cánh tay nằm ngang ±x, mặt hướng
/// +z. Lưới (đỉnh, nút gạt, pháp tuyến), `Da` và ma trận gắn ngược GIỮ NGUYÊN (khung mới mang `nghich_gan` = IBM
/// cũ, xem chú thích đầu module); mọi `ChuyenDong` được đổi sang độ lệch so với nghỉ MỚI sao cho tư thế thế giới
/// mỗi khung — do đó lưới hoạt ảnh — không đổi. Đã là chữ T (không xương nào dời) → trả nguyên bản sao.
///
/// Lỗi: thiếu xương bắt buộc → `LoiXuat::ThieuXuongVrm`; chuyển động không khớp khung, nhân vật không hợp lệ,
/// đầu hai xương tay trùng nhau → `LoiXuat::DauVaoSai`.
///
/// **XUAT-3.7 — pass:** cánh tay lệch ngang ≤3° (từng đoạn ≤1°, XUAT-3.8), mặt hướng +Z ±2°; lưới T = LBS
/// ≤0,05 mm; lưới hoạt ảnh trước/sau mọi khung ≤0,05 mm.
pub fn ve_chu_t(nhan_vat: &NhanVat, chuyen_dong: &[ChuyenDong]) -> Result<(NhanVat, Vec<ChuyenDong>), LoiXuat> {
    ve_chu_t_lay(nhan_vat.clone(), chuyen_dong)
}

/// Như `ve_chu_t` nhưng NHẬN nhân vật (lưới chuyển thẳng sang kết quả, không sao chép lần nữa — đường `BoXuatVrm`).
pub(crate) fn ve_chu_t_lay(nhan_vat: NhanVat, chuyen_dong: &[ChuyenDong]) -> Result<(NhanVat, Vec<ChuyenDong>), LoiXuat> {
    let k = &nhan_vat.khung;
    kiem_bat_buoc(k)?;
    nhan_vat.kiem()?;
    for c in chuyen_dong {
        c.kiem(k)?;
    }
    let mut doi = tinh_doi(k)?;
    phu::dat_xuong_phu(&nhan_vat, &mut doi).map_err(LoiXuat::GhiXuongPhuHong)?;
    if doi.iter().all(Option::is_none) {
        return Ok((nhan_vat, chuyen_dong.to_vec()));
    }
    let khung = luoi::dung_khung(k, &doi);
    let cd = chuyen_dong.iter().map(|c| chuyen_dong::doi_nghi(c, k, &khung, &doi)).collect();
    Ok((NhanVat { khung, ..nhan_vat }, cd))
}
