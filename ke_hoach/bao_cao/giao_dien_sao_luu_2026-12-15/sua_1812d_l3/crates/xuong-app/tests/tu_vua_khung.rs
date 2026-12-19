//! D38: đổi dáng / Chiều cao mà chưa tự xoay máy → máy tự vừa khung (giữ hướng nhìn); đã xoay → máy đứng yên;
//! đổi tư thế / clip / biểu cảm hoặc không đổi gì → máy trùng từng bit. Máy quay do bộ vẽ giữ, nên test mô phỏng
//! đúng các bước của `Vong::lay_canh` (ti_le, dat_co, tu_dong, lenh_cam). Dữ liệu giả, không GPU.
use std::time::Duration;
use xuong_app::gia_ghep::CLIP_GIA;
use xuong_app::kieu::{DuAn, Lenh, LenhXem, TangId};
use xuong_app::kieu_ghep::NguonGhep;
use xuong_app::ung_dung::UngDungXuong;
use xuong_bang::kieu::GocNhin;
use xuong_kieu::kieu::Quat;
use xuong_ve::gia::BoVeGia;
use xuong_ve::kieu::{LenhCam, MayQuay, UngDung, Vec3};

struct Mo {
    u: UngDungXuong,
    ctx: egui::Context,
    bv: BoVeGia,
    may: MayQuay,
    gio: f64,
    hop: (Vec3, Vec3),
    lenh: Vec<LenhCam>,
}

impl Mo {
    fn moi() -> Mo {
        let mut m = Mo { u: UngDungXuong::moi_ghep(NguonGhep::gia(), None), ctx: xuong_bang::chay_thu::ctx_moi(), bv: BoVeGia::default(), may: MayQuay::default(), gio: 0.0, hop: Default::default(), lenh: vec![] };
        m.xong();
        m
    }
    /// Một khung: UI + app + máy quay như bộ vẽ.
    fn chay(&mut self) {
        self.gio += 1.0 / 60.0;
        let vao = xuong_bang::chay_thu::dau_vao(1280.0, 800.0, Vec::new(), self.gio);
        self.ctx.run_pass(vao, |c| self.u.giao_dien(c)).drop_without_applying_deltas();
        let c = self.u.khung(1.0 / 60.0, &mut self.bv);
        self.hop = c.hop;
        self.may.ti_le = 1.6;
        self.may.dat_co(c.co());
        self.may.tu_dong(!c.vat.is_empty(), 0, c.hop);
        if let Some(l) = c.lenh_cam {
            self.may.lenh(l, c.hop);
            self.lenh.push(l);
        }
    }
    fn khung(&mut self, n: usize) {
        (0..n).for_each(|_| self.chay());
    }
    fn xong(&mut self) {
        assert!(self.u.cho_tinh_xong(Duration::from_secs(30)));
        self.khung(4);
    }
    fn lenh(&mut self, l: Lenh) {
        self.u.xu_ly(&[l]);
        self.xong();
    }
    fn cao(&mut self, k: f32) {
        let cu = self.u.du_an.co_nguoi;
        self.lenh(Lenh::DatCoNguoi { cu, moi: k });
    }
    fn tu_vua(&self) -> usize {
        self.lenh.iter().filter(|l| **l == LenhCam::TuVua).count()
    }
    /// Cả 8 góc hộp bao nằm trong khung (toạ độ chuẩn hoá). Hộp ở cỡ gốc, máy cũng ở cỡ gốc (`dat_co`).
    fn trong_khung(&self) -> bool {
        let (a, b) = self.hop;
        let vc = self.may.nhin_chieu();
        (0..8).all(|i| {
            let p = Vec3::new(if i & 1 == 0 { a.x } else { b.x }, if i & 2 == 0 { a.y } else { b.y }, if i & 4 == 0 { a.z } else { b.z });
            let q = vc * p.extend(1.0);
            q.w > 0.0 && (q.x / q.w).abs() <= 1.0 && (q.y / q.w).abs() <= 1.0
        })
    }
}

const K_MAX: f32 = 1.4;

#[test]
fn a_chieu_cao_lon_nhat_van_vua_khung() {
    let mut m = Mo::moi();
    assert!(m.trong_khung());
    m.cao(K_MAX);
    assert!(m.trong_khung(), "đầu không được cắt khỏi khung");
    assert!(m.tu_vua() >= 1);
    // đối chứng: máy không tự vừa (cờ bật) thì Chiều cao lớn làm tràn khung → test này nhạy với mã cũ
    let mut c = Mo::moi();
    c.may.xoay(0.0, 0.01); // xoay thật (xoay(0,0) không bật cờ nữa)
    c.cao(K_MAX);
    assert!(!c.trong_khung(), "đối chứng: máy cũ cắt mất người");
}

#[test]
fn b_da_xoay_thi_may_dung_yen() {
    let mut m = Mo::moi();
    m.may.xoay(30.0, 10.0);
    m.may.phong(0.5);
    let truoc = m.may.clone();
    m.lenh(Lenh::DatThanh { tang: TangId::Than, ten: "phinh".into(), cu: None, moi: Some(3.0) });
    assert_eq!(m.may, truoc, "đổi dáng (thanh) không đụng máy");
    m.cao(K_MAX);
    let mut mong = truoc;
    mong.dat_co(K_MAX);
    assert_eq!(m.may, mong, "đổi Chiều cao chỉ có phép co cũ của dat_co");
}

#[test]
fn c_bam_vua_khung_roi_lai_tu_vua() {
    let mut m = Mo::moi();
    m.may.xoay(30.0, 10.0);
    m.u.xu_ly(&[Lenh::Xem(LenhXem::Goc(GocNhin::VuaKhung))]);
    m.xong();
    assert!(!m.may.tu_chinh);
    m.cao(K_MAX);
    assert!(m.trong_khung());
}

#[test]
fn d_doi_tu_the_clip_bieu_cam_khong_dung_may() {
    let mut m = Mo::moi();
    let truoc = m.may.clone();
    let xuong = m.u.canh.ten_doan.first().cloned().expect("có xương");
    m.lenh(Lenh::XoayXuong { xuong, cu: None, moi: Some(Quat::from_rotation_y(0.4)) });
    m.lenh(Lenh::DatThanh { tang: TangId::Mat, ten: "jawOpen".into(), cu: None, moi: Some(0.7) });
    m.lenh(Lenh::ChonClip { cu: None, moi: Some(CLIP_GIA.into()) });
    m.u.xu_ly(&[Lenh::Phat(true)]);
    m.khung(60);
    assert_eq!(m.may, truoc, "trùng từng bit");
    assert_eq!(m.tu_vua(), 0);
}

#[test]
fn e_khong_doi_gi_may_trung_bit() {
    let mut m = Mo::moi();
    let truoc = m.may.clone();
    m.khung(120);
    assert_eq!(m.may, truoc);
    assert_eq!(m.tu_vua(), 0);
}

#[test]
fn f_giu_huong_nhin_qua_lan_tu_vua() {
    let mut m = Mo::moi();
    m.u.xu_ly(&[Lenh::Xem(LenhXem::Goc(GocNhin::Ben))]);
    m.xong();
    let huong = (m.may.huong, m.may.nghieng);
    assert!((huong.0 - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
    m.cao(K_MAX);
    assert!(m.tu_vua() >= 1);
    assert_eq!((m.may.huong, m.may.nghieng), huong, "vẫn nhìn từ bên");
    assert!(m.trong_khung());
}

#[test]
fn g_keo_thanh_lien_tuc_khong_panic_va_vua_o_khung_cuoi() {
    let mut m = Mo::moi();
    for i in 0..30 {
        let k = 1.0 + 0.4 * (i + 1) as f32 / 30.0;
        let cu = m.u.du_an.co_nguoi;
        m.u.xu_ly(&[Lenh::DatCoNguoi { cu, moi: k }]);
        m.chay();
    }
    m.xong();
    assert!((m.u.du_an.co_nguoi - K_MAX).abs() < 1e-5);
    assert!(m.trong_khung());
}

fn tep_du_an(ten: &str, co_nguoi: f32) -> std::path::PathBuf {
    let p = std::env::temp_dir().join(format!("xuong_tu_vua_{ten}_{}.xuong.json", std::process::id()));
    xuong_app::tep::luu(&DuAn { co_nguoi, ..Default::default() }, &p).unwrap();
    p
}

#[test]
fn h_luu_du_an_khong_mat_goc_may_nguoi_dung() {
    let mut m = Mo::moi();
    m.may.xoay(30.0, 10.0);
    let p = std::env::temp_dir().join(format!("xuong_tu_vua_luu_{}.xuong.json", std::process::id()));
    m.u.luu(&p).unwrap(); // None → Some, dự án y nguyên
    m.khung(4);
    assert!(m.may.tu_chinh, "lưu không hạ cờ");
    assert!(!m.lenh.contains(&LenhCam::BoTuChinh));
    let truoc = m.may.clone();
    m.lenh(Lenh::DatThanh { tang: TangId::Than, ten: "phinh".into(), cu: None, moi: Some(3.0) });
    assert_eq!(m.may, truoc);
    let _ = std::fs::remove_file(&p);
}

#[test]
fn i_mo_du_an_khac_ha_co() {
    let mut m = Mo::moi();
    m.may.xoay(30.0, 10.0);
    let p = tep_du_an("mo", 1.2);
    m.u.mo(&p).unwrap();
    m.xong();
    assert!(m.lenh.contains(&LenhCam::BoTuChinh));
    assert!(m.tu_vua() >= 1, "mở dự án dáng khác → tự vừa khung ở khung sau");
    let _ = std::fs::remove_file(&p);
}

#[test]
fn l_mo_du_an_cung_dang_van_ha_co() {
    let mut m = Mo::moi();
    m.may.xoay(30.0, 10.0);
    let p = std::env::temp_dir().join(format!("xuong_tu_vua_cung_{}.xuong.json", std::process::id()));
    xuong_app::tep::luu(&m.u.du_an, &p).unwrap(); // đúng dáng đang có
    m.u.mo(&p).unwrap();
    m.khung(4);
    assert!(m.lenh.contains(&LenhCam::BoTuChinh), "mở dự án cùng dáng vẫn bỏ cờ");
    assert!(!m.may.tu_chinh);
    let _ = std::fs::remove_file(&p);
}

#[test]
fn m_tao_moi_ha_co_ca_khi_chua_co_duong_dan() {
    let mut m = Mo::moi();
    m.may.xoay(30.0, 10.0);
    assert!(m.u.duong_du_an.is_none());
    m.u.doi_nguon(NguonGhep::gia()); // dự án mới cùng dáng, đường dẫn vẫn None
    m.khung(4);
    assert!(m.lenh.contains(&LenhCam::BoTuChinh), "tạo mới bỏ cờ");
    assert!(!m.may.tu_chinh);
}

#[test]
fn k_nhuong_lenh_nguoi_dung_khong_bi_tu_vua_de() {
    let mut m = Mo::moi();
    // đổi dáng + bấm Cận mặt cùng một lượt: Cận mặt phải còn nguyên, không có TuVua ghi đè
    m.u.xu_ly(&[Lenh::DatCoNguoi { cu: 1.0, moi: K_MAX }, Lenh::Xem(LenhXem::Goc(GocNhin::CanMat))]);
    m.xong();
    m.khung(10);
    let sau = m.lenh.iter().rposition(|l| *l == LenhCam::CanMat).expect("có lệnh Cận mặt");
    assert!(!m.lenh[sau..].contains(&LenhCam::TuVua), "TuVua chờ sẵn không được ghi đè Cận mặt");
}

#[test]
fn n_doi_dang_luc_dang_phat_clip_tu_vua_it_lan() {
    let mut m = Mo::moi();
    m.lenh(Lenh::ChonClip { cu: None, moi: Some(CLIP_GIA.into()) });
    m.u.xu_ly(&[Lenh::Phat(true)]);
    m.xong();
    let truoc = m.tu_vua();
    m.u.xu_ly(&[Lenh::DatThanh { tang: TangId::Than, ten: "phinh".into(), cu: None, moi: Some(3.0) }]);
    m.khung(120);
    let n = m.tu_vua() - truoc;
    assert!(n <= 2, "đổi dáng khi đang phát clip: TuVua bắn {n} lần (mong ≤ 2)");
}

#[test]
fn o_bam_can_mat_luc_dang_tinh_ap_lai_khi_dang_ve() {
    let mut m = Mo::moi();
    // dáng mới đang tính + bấm Cận mặt (lệnh áp lên hộp cũ)
    m.u.xu_ly(&[Lenh::DatCoNguoi { cu: 1.0, moi: K_MAX }, Lenh::Xem(LenhXem::Goc(GocNhin::CanMat))]);
    m.xong();
    m.khung(10);
    let so = |l: LenhCam| m.lenh.iter().filter(|x| **x == l).count();
    assert!(so(LenhCam::CanMat) >= 2, "Cận mặt áp lại khi dáng về: {:?}", m.lenh);
    assert_eq!(so(LenhCam::TuVua), 0);
}
