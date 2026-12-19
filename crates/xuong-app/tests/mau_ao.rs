//! Màu + ảnh vải của áo (`ghep::mau_ao`): mỗi mảnh đúng màu, ảnh tải một lần, đồ lót vẫn là lưới đầu.
//! `#[ignore]`: hai bộ áo thật (cần `D:\single-person-v4\quan_ao`).
use std::path::PathBuf;
use std::sync::Arc;
use xuong_app::canh::DuLieuCanh;
use xuong_app::ghep::mau_ao::MauAo;
use xuong_app::ghep::vai_glb::DocGlbApp;
use xuong_app::kieu::{KetQuaTang, LuoiVe, TangId};
use xuong_kieu::kieu::{Anh, AnhRgba8, MoTaVatLieu, Vec2, Vec3};
use xuong_vai::kieu::{BoDo, DocGlb, Manh};
use xuong_ve::gia::BoVeGia;
use xuong_ve::kieu::{VatLieu, VlVai};

fn anh(p: [u8; 4]) -> Anh {
    Anh::Tho(AnhRgba8 { rong: 2, cao: 2, dl: p.repeat(4), srgb: true })
}

/// 3 mảnh (một tam giác mỗi mảnh): đỏ trơn; ảnh màu + pháp tuyến đúng; ảnh màu dùng nhầm làm pháp tuyến.
fn bo_gia() -> BoDo {
    let manh = |x: f32, v: u32| Manh {
        dinh: [Vec3::ZERO, Vec3::X, Vec3::Y].map(|p| p + Vec3::X * x).to_vec(),
        tam: vec![[0, 1, 2]],
        uv: vec![Vec2::ZERO; 3],
        vat_lieu: Some(v),
        ..Default::default()
    };
    let vl = |mau: [f32; 3], anh_mau, anh_phap| MoTaVatLieu { mau_goc: [mau[0], mau[1], mau[2], 1.0], anh_mau, anh_phap, ..Default::default() };
    BoDo {
        manh: vec![manh(0.0, 0), manh(2.0, 1), manh(4.0, 2)],
        vat_lieu: vec![vl([0.8, 0.1, 0.1], None, None), vl([1.0; 3], Some(0), Some(1)), vl([0.5; 3], Some(0), Some(0))],
        anh: vec![anh([200, 40, 30, 255]), anh([128, 128, 250, 255])].into(),
        ..Default::default()
    }
}

/// Lưới gộp như `KhoVaiThat` (các mảnh nối tiếp), dời `x`.
fn gop(bo: &BoDo, x: f32) -> LuoiVe {
    let mut l = LuoiVe { uv: Some(Vec::new()), ..Default::default() };
    for m in &bo.manh {
        let dau = l.vi_tri.len() as u32;
        l.tam.extend(m.tam.iter().map(|t| t.map(|i| i + dau)));
        l.vi_tri.extend(m.dinh.iter().map(|p| *p + Vec3::X * x));
        l.uv.as_mut().unwrap().extend_from_slice(&m.uv);
    }
    l.phap = vec![Vec3::Z; l.vi_tri.len()];
    l
}

fn vai(c: &DuLieuCanh) -> Vec<VlVai> {
    c.vat.iter().map(|v| if let VatLieu::Vai(x) = &v.vat_lieu { x.clone() } else { panic!("không phải vải: {v:?}") }).collect()
}

#[test]
fn moi_manh_dung_mau_cua_no() {
    let m = MauAo::tu_bo(&Arc::new(bo_gia()));
    assert_eq!(m.phan.iter().map(|p| (p.dinh.clone(), p.tam.clone())).collect::<Vec<_>>(), [(0..3, 0..1), (3..6, 1..2), (6..9, 2..3)]);
    assert_eq!(m.phan[0].mau_goc, [0.8, 0.1, 0.1]);
    assert_eq!((m.phan[0].anh_mau, m.phan[0].anh_phap), (None, None));
    assert_eq!(m.so_anh, 2, "ảnh màu dùng chung chỉ giải một lần; ảnh màu ở chỗ pháp tuyến bị bỏ");
    assert_eq!((m.phan[2].anh_mau, m.phan[2].anh_phap), (m.phan[1].anh_mau, None));
    let anh: Vec<_> = (0..m.so_anh).map(|_| loop { if let Ok(a) = m.nhan_anh() { break a } std::thread::sleep(std::time::Duration::from_millis(1)) }).collect();
    assert!(anh[m.phan[1].anh_mau.unwrap()].0.srgb && !anh[m.phan[1].anh_phap.unwrap()].0.srgb, "ảnh pháp tuyến phải đọc tuyến tính");
    assert!(anh.iter().all(|a| a.1.len() == xuong_ve::kho_anh::so_muc(a.0.rong, a.0.cao) as usize - 1), "mipmap tính sẵn ở luồng nền");
}

#[test]
fn len_canh_tach_manh_va_tai_anh_mot_lan() {
    let bo = bo_gia();
    let bo = Arc::new(bo);
    let mau = Arc::new(MauAo::tu_bo(&bo));
    let mut bv = BoVeGia::default();
    let mut c = DuLieuCanh::default();
    let lot = LuoiVe { vi_tri: vec![Vec3::ZERO, Vec3::X, Vec3::Y], phap: vec![Vec3::Z; 3], tam: vec![[0, 1, 2]], ..Default::default() };
    let kq = |g: u64, x: f32| {
        let mut k = KetQuaTang { tang: Some(TangId::Vai), the_he: g, luoi: vec![lot.clone(), gop(&bo, x)], ..Default::default() };
        k.du_lieu.mau_ao = vec![None, Some(mau.clone())];
        k.du_lieu.do_lot = Some([0.2, 0.3, 0.4]);
        k
    };
    c.cap_nhat(&[&kq(1, 0.0)], &mut bv);
    while c.cho_anh() {
        std::thread::sleep(std::time::Duration::from_millis(1));
        c.cap_nhat(&[], &mut bv);
    }
    let v = vai(&c);
    assert_eq!(v.len(), 4, "đồ lót + 3 mảnh");
    assert_eq!((v[0].mau_goc, v[0].mau), ([0.2, 0.3, 0.4], None), "đồ lót vẫn là lưới đầu, đúng màu");
    assert_eq!((v[1].mau_goc, v[1].mau), ([0.8, 0.1, 0.1], None));
    assert!(v[2].mau.is_some() && v[2].phap.is_some() && v[2].mau == v[3].mau && v[3].phap.is_none());
    assert_eq!((bv.so_tai_anh, bv.so_tai_luoi), (2, 4));
    // đổi dáng: cùng màu → chỉ ghi đỉnh
    assert!(c.cap_nhat(&[&kq(2, 0.1)], &mut bv));
    assert_eq!((bv.so_tai_anh, bv.so_tai_luoi, bv.so_ghi_dinh), (2, 4, 3), "đổi dáng không tải lại ảnh hay lưới");
    assert_eq!(vai(&c), v);
    // đổi màu da của người không làm mất màu áo
    c.dat_ngoai_hinh(&xuong_app::kieu::NgoaiHinh { mau_toc: Some([0.1; 3]), ..Default::default() });
    assert_eq!(vai(&c), v);
    // cởi hết → bỏ lưới và ảnh
    assert!(c.cap_nhat(&[&KetQuaTang { tang: Some(TangId::Vai), the_he: 3, ..Default::default() }], &mut bv));
    assert!(c.vat.is_empty() && bv.so_bo_anh == 2 && bv.loi.is_empty(), "{:?}", bv.loi);
}

#[test]
#[ignore = "cần quan_ao thật"]
fn hai_bo_that_co_mau_va_anh() {
    let goc = std::env::var_os("SP4_GOC").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"D:\single-person-v4"));
    for (tep, manh, co_mau, co_phap) in [("quiet__do_chien.glb", 13, 9, 0), ("gloria__bo_cong_so.glb", 5, 5, 4)] {
        let bo = DocGlbApp.doc(&goc.join("quan_ao").join(tep)).expect(tep);
        let t = std::time::Instant::now();
        let bo = Arc::new(bo);
        let m = MauAo::tu_bo(&bo);
        println!("{tep}: {} mảnh, {} ảnh, đọc {:.2} s", m.phan.len(), m.so_anh, t.elapsed().as_secs_f32());
        let dem = |f: &dyn Fn(&xuong_app::ghep::mau_ao::PhanAo) -> bool| m.phan.iter().filter(|p| f(p)).count();
        assert_eq!((m.phan.len(), dem(&|p| p.anh_mau.is_some()), dem(&|p| p.anh_phap.is_some())), (manh, co_mau, co_phap), "{tep}");
        assert!(m.phan.iter().all(|p| p.anh_mau.is_some() || p.mau_goc != VlVai::default().mau_goc), "{tep}: còn mảnh màu xám mặc định");
    }
}

#[test]
#[ignore = "đo tốc độ, cần quan_ao thật"]
fn do_len_canh_moi_khung() {
    let goc = std::env::var_os("SP4_GOC").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"D:\single-person-v4"));
    for tep in ["quiet__do_chien.glb", "gloria__bo_cong_so.glb"] {
        let bo = DocGlbApp.doc(&goc.join("quan_ao").join(tep)).expect(tep);
        let bo = Arc::new(bo);
        let mau = Arc::new(MauAo::tu_bo(&bo));
        for co_mau in [false, true] {
            let (mut bv, mut c) = (BoVeGia::default(), DuLieuCanh::default());
            let mut ms = Vec::new();
            for g in 1..=21u64 {
                let mut k = KetQuaTang { tang: Some(TangId::Vai), the_he: g, luoi: vec![gop(&bo, g as f32 * 0.01)], ..Default::default() };
                k.du_lieu.mau_ao = vec![co_mau.then(|| mau.clone())];
                let t = std::time::Instant::now();
                c.cap_nhat(&[&k], &mut bv);
                while c.cho_anh() {
                    c.cap_nhat(&[], &mut bv);
                }
                ms.push(t.elapsed().as_secs_f32() * 1e3);
            }
            let dau = ms.remove(0);
            ms.sort_by(f32::total_cmp);
            println!("{tep} {} đỉnh, màu {co_mau}: lần đầu {dau:.2} ms, mỗi khung {:.2} ms (tệ nhất {:.2})", bo.manh.iter().map(|m| m.dinh.len()).sum::<usize>(), ms[10], ms[19]);
        }
    }
}
