//! Đối tượng đo + tư thế đã gắn sẵn (cache): mỗi đối tượng cắt k một lần, 17 tư thế gắn một lần.
use crate::chung_cong::{antonia, lbs};
use crate::nap;
use xuong_do_da::cong::{ban_kinh_vung::ti_le_co, cat::cat_nhan_vat, gan_tu_the, CauHinhCong};
use xuong_do_da::tu_the_chuan::bo_17;
use xuong_kieu::kieu::*;

pub struct Doi {
    pub ma: &'static str,
    pub nv: NhanVat,
    pub phu: bool,
}

/// Một tư thế đã gắn: lưới, thế giới, ma trận da, các ô gốc chi (tên VRM, chỉ số xương, vùng).
pub struct Tu {
    pub ten: String,
    pub dinh: Vec<Vec3>,
    pub tg: Vec<Mat4>,
    pub m: Vec<Mat4>,
    pub o: Vec<(String, xuong_do_da::kieu::VungKhop)>,
}

pub struct Ca {
    pub ma: &'static str,
    pub nvk: NhanVat,
    pub s: f32,
    pub tu: Vec<Tu>,
}

impl Ca {
    pub fn tu(&self, ten: &str) -> &Tu {
        self.tu.iter().find(|t| t.ten == ten).expect("tư thế")
    }
}

pub fn vrm_ten(nvk: &NhanVat, x: usize) -> String {
    nvk.khung.vrm_cua(x).map(|t| t.ten().to_string()).unwrap_or_default()
}

pub fn la_goc_chi(v: &str) -> bool {
    v.ends_with("UpperLeg") || v.ends_with("UpperArm")
}

/// `them`: thêm C_A18 + các ứng viên xương phụ (DE_XUAT_19, DE_XUAT_20, DE_XUAT_GOC, DE_XUAT_CO).
pub fn cac_doi(them: bool) -> Vec<Doi> {
    let goc = antonia();
    let phu = xuong_phu::chuoi::mac_dinh();
    let app = xuong_phu::cau_hinh::them_mac_dinh(&goc).expect("mặc định");
    let app_e = xuong_phu::ngon::them_vao(&app, &xuong_phu::ngon::CauHinhNgon::GOC_GON).expect("GOC_GON");
    let nv14 = xuong_phu::cau_hinh::them_theo(&goc, &xuong_phu::cau_hinh::CauHinhPhu::DE_XUAT_14).expect("#14");
    let v1 = xuong_phu::chuoi::them_chuoi(&goc, &phu).expect("V1");
    let mut r = vec![
        Doi { ma: "APP", nv: app.clone(), phu: true },
        Doi { ma: "APP_E", nv: app_e, phu: true },
        Doi { ma: "A14", nv: nap::da_python(&nv14, "phu14_antonia_f32"), phu: true },
        Doi { ma: "AV1", nv: nap::da_python(&v1, "phu_antonia"), phu: true },
        Doi { ma: "B_LBS", nv: goc.clone(), phu: false },
    ];
    if them {
        r.push(Doi { ma: "C_A18", nv: nap::nhan_vat("moc_a18"), phu: false });
        r.push(Doi { ma: "G19", nv: xuong_phu::cau_hinh_19::them_theo_19(&goc, &xuong_phu::cau_hinh_19::DE_XUAT_19).expect("19"), phu: true });
        r.push(Doi { ma: "G20", nv: xuong_phu::cau_hinh_20::them_theo_20(&goc, &xuong_phu::cau_hinh_20::DE_XUAT_20).expect("20"), phu: true });
        r.push(Doi { ma: "GOC4", nv: xuong_phu::ngon::goc4::them_vao(&app, &xuong_phu::ngon::goc4::CauHinhGoc4::DE_XUAT_GOC).expect("goc4"), phu: true });
        r.push(Doi { ma: "CO", nv: xuong_phu::co_ngua::them_vao(&app, &xuong_phu::co_ngua::DE_XUAT_CO).expect("cổ"), phu: true });
    }
    r
}

pub fn phu_cua(co: bool) -> Vec<Box<dyn xuong_phu::kieu::XuongPhu>> {
    if co { xuong_phu::chuoi::mac_dinh() } else { Vec::new() }
}

/// Cắt k (cổng mặc định) + gắn 17 tư thế.
pub fn dung(d: &Doi) -> Ca {
    let nvk = cat_nhan_vat(&d.nv, CauHinhCong::default().k);
    let (g, phu) = (lbs(&nvk), phu_cua(d.phu));
    let tu = bo_17(&nvk).expect("17").iter().map(|t| {
        let (dinh, tg, m) = gan_tu_the(&nvk, g.as_ref(), &phu, t).expect("gắn");
        let o = t.vung.iter().map(|v| (vrm_ten(&nvk, v.xuong), v.clone())).filter(|(n, _)| la_goc_chi(n)).collect();
        Tu { ten: t.ten.clone(), dinh, tg, m, o }
    }).collect();
    Ca { ma: d.ma, s: ti_le_co(&nvk.dinh), nvk, tu }
}

/// Băm bit toàn bộ lưới (FNV-1a) để so tất định.
pub fn bam(v: &[Vec3]) -> u64 {
    v.iter().flat_map(|p| [p.x, p.y, p.z]).fold(0xcbf29ce484222325u64, |h, f| (h ^ f.to_bits() as u64).wrapping_mul(0x100000001b3))
}
