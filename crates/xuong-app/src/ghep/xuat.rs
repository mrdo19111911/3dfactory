//! GD-7.6 — Nút xuất: kết quả tầng của app (nhân vật của tầng Dong/Xuong + chuyển động clip đang chọn) → bộ xuất
//! THẬT của XUAT (`xuong_xuat::bo_glb::BoXuatGlb`, `xuong_vrm::bo_vrm::BoXuatVrm`, `xuong_xuat_web::bo_web::BoXuatWeb`)
//! qua `KhoBoXuat`. Không đọc trạng thái UI. Ghi tệp an toàn: ghi `<tệp>.tam` rồi đổi tên.
//! GD-9.1 dùng lại các hàm này cho lệnh `xuong xuat` (không chép logic): `xuat_byte_voi`, `ghi_tep`, `CachXuat`.
use std::path::Path;
use super::chia_xuat::{chia_nhan_vat, ThongKeChia};
use xuong_kieu::kieu::{ChuyenDong, Mat4, NhanVat, Vec3};
use xuong_phu::kieu::GhiPhu;
use xuong_xuat::dang_ky::KhoBoXuat;
use xuong_xuat::kieu::{GoiXuat, KetQuaXuat, MetaVrm, ThemVrm, TuyChonXuat};
use xuong_xuat_web::kieu::TuyChonWeb;

/// Cách xuất ra tệp. Mặc định = nút giao diện: bộ xuất chọn theo đuôi tệp, được ghi đè, K đủ dùng.
#[derive(Clone, Debug, PartialEq)]
pub struct CachXuat {
    /// Tên bộ xuất ("glb" | "vrm" | "web"); None = theo đuôi tệp.
    pub dang: Option<String>,
    /// false = tệp đích đã có thì lỗi (không ghi đè).
    pub cho_de: bool,
    /// Số xương mỗi đỉnh: glb 0 hoặc bội 4 (0 = đủ dùng); web 4 hoặc 8 (0 = mặc định 4).
    pub k: u8,
    /// Chia nhỏ tam giác trước khi xuất (da + vải); None = tắt, tệp trùng từng byte như cũ.
    pub chia: Option<xuong_chia::ThamSo>,
}

impl Default for CachXuat {
    fn default() -> Self {
        CachXuat { dang: None, cho_de: true, k: 0, chia: None }
    }
}

/// Kho có ba bộ "glb", "vrm", "web" (web K = 4).
pub fn kho_bo_xuat() -> KhoBoXuat {
    kho_bo_xuat_voi(TuyChonWeb::default())
}

/// Như `kho_bo_xuat` nhưng bộ web theo `web` (K, cạnh ảnh…).
pub fn kho_bo_xuat_voi(web: TuyChonWeb) -> KhoBoXuat {
    let mut k = KhoBoXuat::moi();
    let _ = k.dang_ky(Box::new(xuong_xuat::bo_glb::BoXuatGlb));
    let _ = k.dang_ky(Box::new(xuong_vrm::bo_vrm::BoXuatVrm));
    let _ = k.dang_ky(Box::new(xuong_xuat_web::bo_web::BoXuatWeb::moi(web)));
    k
}

/// Phần thêm VRM mặc định của app: tên = tên nhân vật; tác giả/giấy phép để chỗ chờ người dùng (bảo thủ).
pub fn them_vrm_mac_dinh(nv: &NhanVat) -> ThemVrm {
    let ten = if nv.ten.is_empty() { "xuong".to_string() } else { nv.ten.clone() };
    let bieu_cam = super::xuat_gop::bieu_cam_vrm(nv);
    ThemVrm { meta: MetaVrm { name: ten, ..Default::default() }, bieu_cam, ..Default::default() }
}

/// Phóng đều cả người `k` lần quanh gốc toạ độ: nhân mọi độ dài (đỉnh, độ dời hình, vị trí và chiều dài xương, độ dời
/// trong clip, bán kính khớp trong luật xương phụ). Góc xoay, pháp tuyến, trọng số, uv không đổi.
pub fn phong_deu(nv: &mut NhanVat, cd: &mut [ChuyenDong], k: f32) {
    let dich = |m: &mut xuong_kieu::kieu::Mat4| m.w_axis = (m.w_axis.truncate() * k).extend(m.w_axis.w);
    nv.dinh.iter_mut().chain(nv.hinh.iter_mut().flat_map(|h| &mut h.delta)).for_each(|p| *p *= k);
    for x in &mut nv.khung.xuong {
        dich(&mut x.nghi);
        x.dai *= k;
    }
    nv.khung.nghich_gan.iter_mut().flatten().for_each(dich);
    cd.iter_mut().flat_map(|c| &mut c.tinh_tien).for_each(|p| *p *= k);
    if let Ok(mut ghi) = GhiPhu::doc_tu(nv) {
        if !ghi.is_empty() {
            for g in &mut ghi {
                g.ban_kinh *= k;
                g.rong *= k;
            }
            GhiPhu::ghi_vao(&ghi, nv);
        }
    }
}

/// Nâng cả người `h` (m). Chuyển động không đổi: độ dời trong clip tính từ dáng nghỉ.
pub fn nang(nv: &mut NhanVat, h: f32) {
    nv.dinh.iter_mut().for_each(|p| p.y += h);
    nv.khung.xuong.iter_mut().for_each(|x| x.nghi.w_axis.y += h);
    nv.khung.nghich_gan.iter_mut().flatten().for_each(|m| *m *= Mat4::from_translation(Vec3::NEG_Y * h));
}

/// Xuất bằng bộ tên `dang` ("glb" | "vrm" | "web"). `them` None → `them_vrm_mac_dinh`.
pub fn xuat_byte(dang: &str, nv: &NhanVat, cd: &[ChuyenDong], them: Option<&ThemVrm>) -> Result<KetQuaXuat, String> {
    xuat_byte_voi(dang, nv, cd, them, 0)
}

/// Như `xuat_byte` có thêm `k` (xem `CachXuat::k`).
pub fn xuat_byte_voi(dang: &str, nv: &NhanVat, cd: &[ChuyenDong], them: Option<&ThemVrm>, k: u8) -> Result<KetQuaXuat, String> {
    let web = TuyChonWeb { k: if k == 0 { 4 } else { k }, ..TuyChonWeb::default() };
    let kho = kho_bo_xuat_voi(web);
    let bo = kho.theo_ten(dang).ok_or_else(|| format!("không có bộ xuất \"{dang}\" (có: {:?})", kho.ten_tat_ca()))?;
    let mac_dinh = them_vrm_mac_dinh(nv);
    let (vat_lieu, anh) = super::xuat_gop::vat_lieu_cho(nv); // rỗng khi không chia bộ phận và không có tóc/áo (byte như cũ)
    let goi = GoiXuat {
        ten: if nv.ten.is_empty() { "xuong" } else { &nv.ten },
        nhan_vat: nv,
        chuyen_dong: cd,
        vat_lieu: &vat_lieu,
        anh: &anh,
        vrm: Some(them.unwrap_or(&mac_dinh)),
        bieu_cam: None,
    };
    let tc = TuyChonXuat { so_xuong_moi_dinh: if dang == "glb" { k } else { 0 }, ..TuyChonXuat::default() };
    bo.xuat(&goi, &tc).map_err(|e| format!("xuất {dang}: {e}"))
}

/// Như `xuat_byte_voi` có thêm `chia`: None = gọi thẳng `xuat_byte_voi` (byte như cũ, thống kê None); Some = chia nhỏ
/// da + vải của `nv` (`chia_nhan_vat`) rồi xuất nhân vật đã chia. Gọi ở luồng nền, ngay trước bộ xuất.
pub fn xuat_byte_voi_chia(dang: &str, nv: &NhanVat, cd: &[ChuyenDong], them: Option<&ThemVrm>, k: u8, chia: Option<&xuong_chia::ThamSo>) -> Result<(KetQuaXuat, Option<ThongKeChia>), String> {
    let Some(ts) = chia else { return Ok((xuat_byte_voi(dang, nv, cd, them, k)?, None)) };
    let (da_chia, tk) = chia_nhan_vat(nv, ts)?;
    Ok((xuat_byte_voi(dang, &da_chia, cd, them, k)?, Some(tk)))
}

/// Tên gốc (phần trước dấu chấm đầu, bỏ khoảng trắng cuối) có phải tên thiết bị Windows (CON, PRN, AUX, NUL, COM1–9,
/// LPT1–9, kể cả COM¹²³; không phân biệt hoa thường) không. Windows coi `AUX.glb` cũng là thiết bị.
pub fn la_ten_goc_thiet_bi(ten: &str) -> bool {
    let goc = ten.split('.').next().unwrap_or("").trim_end().to_uppercase();
    let so = |p: &str| goc.strip_prefix(p).is_some_and(|r| r.chars().count() == 1 && r.chars().all(|c| matches!(c, '1'..='9' | '¹' | '²' | '³')));
    matches!(goc.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$") || so("COM") || so("LPT")
}

/// `la_ten_goc_thiet_bi` cho tên tệp cuối của `duong`.
pub fn la_ten_thiet_bi(duong: &Path) -> bool {
    duong.file_name().and_then(|t| t.to_str()).is_some_and(la_ten_goc_thiet_bi)
}

/// Ký tự cấm trong tên tệp Windows (`<>:"|?*` và ký tự điều khiển). `:` sẽ tạo luồng dữ liệu NTFS (`a:b.glb` → tệp rỗng `a`).
fn la_ky_tu_cam(c: char) -> bool {
    c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*')
}

/// Tên (không tính ổ đĩa) có ký tự cấm của Windows không → Some(thành phần xấu). Kiểm TRƯỚC khi ghi.
pub fn ten_co_ky_tu_cam(duong: &Path) -> Option<String> {
    duong
        .components()
        .filter_map(|c| match c {
            std::path::Component::Normal(t) => t.to_str().map(str::to_string).or_else(|| Some(t.to_string_lossy().into_owned())),
            _ => None,
        })
        .find(|t| t.chars().any(la_ky_tu_cam))
}

/// Lỗi ghi: `trung` = đích đã có (bị chiếm trước hoặc giữa chừng), phân biệt với lỗi tệp thật.
pub struct LoiGhi {
    pub trung: bool,
    pub noi_dung: String,
}

/// Ghi `byte` ra `duong` an toàn: ghi tệp tạm RIÊNG (tên có pid + số thứ tự) rồi đổi tên. `cho_de` = false → tệp đích đã
/// có thì lỗi và KHÔNG bị đổi (kể cả khi hai tiến trình cùng ghi: dùng liên kết cứng, thất bại nếu đích đã tồn tại).
pub fn ghi_tep(duong: &Path, byte: &[u8], cho_de: bool) -> Result<(), String> {
    ghi_tep_loai(duong, byte, cho_de).map_err(|e| e.noi_dung)
}

/// Như `ghi_tep` nhưng báo rõ lỗi "đã có" (`LoiGhi::trung`).
pub fn ghi_tep_loai(duong: &Path, byte: &[u8], cho_de: bool) -> Result<(), LoiGhi> {
    let loi = |trung: bool, noi_dung: String| LoiGhi { trung, noi_dung };
    if la_ten_thiet_bi(duong) {
        return Err(loi(false, format!("tên tệp trùng tên thiết bị của Windows, không ghi: {}", duong.display())));
    }
    if let Some(xau) = ten_co_ky_tu_cam(duong) {
        return Err(loi(false, format!("tên tệp có ký tự cấm của Windows (: * ? \" < > | hoặc ký tự điều khiển) ở \"{xau}\", không ghi: {}", duong.display())));
    }
    if !cho_de && duong.exists() {
        return Err(loi(true, format!("tệp đã có, không ghi đè: {}", duong.display())));
    }
    static SO: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = SO.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let duoi = duong.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let tam = duong.with_extension(format!("{duoi}.{}_{n}.tam", std::process::id()));
    std::fs::write(&tam, byte).map_err(|e| loi(false, format!("ghi {}: {e}", tam.display())))?;
    let xong = if cho_de { std::fs::rename(&tam, duong) } else { noi_khong_de(&tam, duong) };
    xong.map_err(|e| {
        let _ = std::fs::remove_file(&tam);
        loi(e.kind() == std::io::ErrorKind::AlreadyExists, format!("đổi tên {} → {}: {e}", tam.display(), duong.display()))
    })
}

/// Đưa `tam` thành `duong` mà không bao giờ đè: liên kết cứng (lỗi nếu đã có); hệ tệp không hỗ trợ thì kiểm lại rồi đổi tên.
fn noi_khong_de(tam: &Path, duong: &Path) -> std::io::Result<()> {
    match std::fs::hard_link(tam, duong) {
        Ok(()) => std::fs::remove_file(tam),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Err(e),
        Err(_) if duong.exists() => Err(std::io::Error::new(std::io::ErrorKind::AlreadyExists, "tệp đích đã có")),
        Err(_) => std::fs::rename(tam, duong),
    }
}

/// Xuất ra tệp; bộ xuất chọn theo `cach.dang` hoặc theo đuôi tệp (".glb" → glb, ".vrm" → vrm). Trả kết quả (byte đã ghi).
pub fn xuat_tep_voi(duong: &Path, nv: &NhanVat, cd: &[ChuyenDong], cach: &CachXuat) -> Result<KetQuaXuat, String> {
    xuat_tep_voi_chia(duong, nv, cd, cach).map(|(kq, _)| kq)
}

/// Như `xuat_tep_voi` nhưng trả thêm thống kê chia nhỏ (None khi `cach.chia` = None).
pub fn xuat_tep_voi_chia(duong: &Path, nv: &NhanVat, cd: &[ChuyenDong], cach: &CachXuat) -> Result<(KetQuaXuat, Option<ThongKeChia>), String> {
    let dang = match &cach.dang {
        Some(d) => d.clone(),
        None => {
            let duoi = duong.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
            match duoi.as_str() {
                "glb" | "vrm" => duoi,
                d => return Err(format!("đuôi tệp \"{d}\" không xuất được (cần .glb hoặc .vrm)")),
            }
        }
    };
    let (kq, tk) = xuat_byte_voi_chia(&dang, nv, cd, None, cach.k, cach.chia.as_ref())?;
    ghi_tep(duong, &kq.byte, cach.cho_de)?;
    Ok((kq, tk))
}

/// Xuất ra tệp theo đuôi (nút giao diện).
pub fn xuat_tep(duong: &Path, nv: &NhanVat, cd: &[ChuyenDong]) -> Result<KetQuaXuat, String> {
    xuat_tep_voi(duong, nv, cd, &CachXuat::default())
}
