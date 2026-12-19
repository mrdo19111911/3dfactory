//! Nạp nóng shader (`BoVe::dung_lai_shader`, `shader_nong`): nguồn y hệt bản nhúng → ảnh trùng từng byte; nguồn hỏng
//! → `Err`, ống cũ giữ nguyên, không lỗi GPU nào lọt ra; nguồn đổi → ảnh đổi. Vẽ ngoài màn hình, KHÔNG mở cửa sổ.
//! Không lấy được card đồ hoạ → in "BỎ QUA" và qua.

use std::time::{Duration, Instant};

use xuong_ve::canh_ve::BoVeGpu;
use xuong_ve::chup::AnhChup;
use xuong_ve::gia::luoi_gia;
use xuong_ve::kieu::*;
use xuong_ve::nen::NEN_APP;
use xuong_ve::thiet_bi::{so_loi_gpu, DichVe, Gpu, KIEU_NGOAI_MAN};
use xuong_ve::toc_soi_luoi::{luoi_soi, soi_gia};

const W: u32 = 200;
const H: u32 = 160;

struct Ve {
    gpu: Gpu,
    bv: BoVeGpu,
    dich: DichVe,
    anh: AnhChup,
    may: MayQuay,
    vat: Vec<VatVe>,
    hop: (Vec3, Vec3),
}

/// Bộ vẽ + cảnh đủ 6 loại ống vật liệu (5 vật của `luoi_gia` + tóc sợi), có đèn bóng, nền dải, sàn.
fn mo() -> Option<Ve> {
    let gpu = match Gpu::ngoai_man() {
        Ok(g) => g,
        Err(e) => {
            println!("BỎ QUA: không có GPU ({e})");
            return None;
        }
    };
    let mut bv = BoVeGpu::moi(&gpu.may, &gpu.hang, KIEU_NGOAI_MAN);
    let mut ds = luoi_gia();
    let soi = luoi_soi(&soi_gia(300, 16, Vec3::new(0.0, 0.3, 0.0), 0.26, 7), 16, 0.003);
    ds.push((soi, VatLieu::Toc(VlToc { anh_alpha: Some(ANH_SOI), ..VlToc::default() })));
    let (mut nho, mut lon) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    let vat = ds
        .iter()
        .map(|(l, vl)| {
            l.vi_tri.iter().for_each(|p| (nho, lon) = (nho.min(*p), lon.max(*p)));
            VatVe { luoi: bv.tai_luoi(l), vat_lieu: vl.clone(), ..VatVe::default() }
        })
        .collect();
    let dich = DichVe::moi(&gpu.may, W, H, KIEU_NGOAI_MAN);
    let anh = AnhChup::moi(&gpu.may, W, H, KIEU_NGOAI_MAN);
    let mut may = MayQuay::default();
    may.ti_le = W as f32 / H as f32;
    may.lenh(LenhCam::Truoc, (nho, lon));
    Some(Ve { gpu, bv, dich, anh, may, vat, hop: (nho, lon) })
}

impl Ve {
    fn chup(&mut self) -> Vec<u8> {
        let den = [Den::default()];
        let canh = Canh { vat: &self.vat, den: &den, nen: NEN_APP, san: true, hop: self.hop, ..Canh::default() };
        self.bv.cap_nhat(&canh, &self.may);
        let mut lenh = self.gpu.may.create_command_encoder(&Default::default());
        self.bv.ve_vao(&mut lenh, &self.dich, &self.anh.nhin, [0, 0, W, H]);
        self.gpu.hang.submit([lenh.finish()]);
        self.bv.kho.het_khung();
        self.anh.doc_rgb(&self.gpu.may, &self.gpu.hang).unwrap()
    }
}

/// Nguồn đủ 9 tệp, đúng bằng bản nhúng.
fn nguon_nhung_du() -> NguonShader {
    SHADER_NONG.iter().map(|t| (t.to_string(), nguon_nhung(t).unwrap().to_string())).collect()
}

/// Nguồn nhúng với tệp `ten` thay bằng `doi(nguồn nhúng)`.
fn nguon_sua(ten: &str, doi: impl Fn(&str) -> String) -> NguonShader {
    let mut n = nguon_nhung_du();
    let moi = doi(nguon_nhung(ten).unwrap());
    assert_ne!(moi, nguon_nhung(ten).unwrap(), "chỗ sửa không khớp nguồn {ten}.wgsl");
    n.insert(ten.into(), moi);
    n
}

#[test]
fn nguon_y_het_anh_khong_doi() {
    let Some(mut v) = mo() else { return };
    let truoc = v.chup();
    let t = Instant::now();
    assert_eq!(v.bv.dung_lai_shader(&nguon_nhung_du()), Ok(true));
    let ms = t.elapsed().as_secs_f64() * 1e3;
    println!("[dung_lai_shader] dựng lại đủ 9 tệp (6 ống vật liệu + nền/sàn): {ms:.1} ms");
    assert!(ms <= 2000.0, "dựng lại {ms:.1} ms > 2000 ms");
    let sau = v.chup();
    assert!(truoc.iter().any(|&b| b != truoc[0]), "ảnh trống — cảnh không vẽ gì");
    assert!(truoc == sau, "nguồn y hệt mà ảnh đổi");
    assert_eq!(so_loi_gpu(), 0);
}

#[test]
fn nguon_hong_giu_ong_cu() {
    let Some(mut v) = mo() else { return };
    let truoc = v.chup();
    let ca = [
        ("cú pháp", nguon_sua("da", |s| format!("{s}\nfn hong( {{"))),
        ("thiếu entry point", nguon_sua("don", |s| s.replace("fn fs(", "fn fs_khac("))),
        ("cú pháp chung", nguon_sua("chung", |s| format!("{s}\n@@@"))),
        ("thiếu entry point nền", nguon_sua("nen", |s| s.replace("fn fs_san(", "fn fs_san_khac("))),
    ];
    for (ten, n) in ca {
        let kq = v.bv.dung_lai_shader(&n);
        println!("[dung_lai_shader] {ten}: {kq:?}");
        let loi = kq.expect_err(ten);
        assert!(!loi.is_empty() && !loi.contains('\n'), "{ten}: lỗi rỗng hoặc nhiều dòng: {loi:?}");
        assert!(v.chup() == truoc, "{ten}: nguồn hỏng mà ảnh đổi");
    }
    assert_eq!(so_loi_gpu(), 0);
}

#[test]
fn nguon_doi_anh_doi() {
    let Some(mut v) = mo() else { return };
    let truoc = v.chup();
    let n = nguon_sua("don", |s| s.replace("return ra_man(v.t0.rgb * khuech_tan(v.the_gioi, n));", "return ra_man(vec3<f32>(1.0, 0.0, 1.0) + 0.0 * n);"));
    assert_eq!(v.bv.dung_lai_shader(&n), Ok(true));
    assert!(v.chup() != truoc, "nguồn đổi mà ảnh không đổi");
    // trả lại nguồn nhúng → ảnh như cũ
    assert_eq!(v.bv.dung_lai_shader(&NguonShader::new()), Ok(true));
    assert!(v.chup() == truoc, "trả nguồn nhúng mà ảnh không về như cũ");
    assert_eq!(so_loi_gpu(), 0);
}

#[test]
fn dung_san_roi_cho_xong_dung_lai_duoc() {
    let Some(mut v) = mo() else { return };
    v.bv.dung_san();
    // Không đòi `Ok(false)` ở lần đầu: cache shader ấm thì luồng dựng sẵn có thể xong trước (nhánh false đã có test ở xuong-app).
    let t = Instant::now();
    loop {
        match v.bv.dung_lai_shader(&nguon_nhung_du()) {
            Ok(true) => break,
            Ok(false) => assert!(t.elapsed() < Duration::from_secs(60), "ống dựng sẵn không xong sau 60 s"),
            Err(e) => panic!("nguồn nhúng mà lỗi: {e}"),
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(v.chup().iter().any(|&b| b != 0));
    assert_eq!(so_loi_gpu(), 0);
}
